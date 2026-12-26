use super::proto::RealmMsg;
use super::wire;
use crate::persist::moderation::Rank;
use crate::persist::{ForwardMsg, PersistHandle};
use crate::tick::{NetEvent, Seat};
use crate::world::player::{ConnId, PlayerProfile};
use shared::protocol::{ClientMessage, ServerMessage, decode, encode_frame};
use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};

pub struct RegionBridge {
    pub addr: std::net::SocketAddr,
    task: tokio::task::JoinHandle<()>,
}

impl RegionBridge {
    pub async fn stop(self) {
        self.task.abort();
        // A bridge that already ended (its gate went away) must not be awaited again:
        // polling a completed JoinHandle panics.
        if !self.task.is_finished() {
            let _ = self.task.await;
        }
    }

    /// Resolves when the bridge task ends: the gate disconnected (or the channel broke).
    /// A region process watches this so it exits with its gate instead of ticking on orphaned.
    pub async fn wait(&mut self) {
        let _ = std::pin::Pin::new(&mut self.task).await;
    }
}

/// Listen for one gate connection and bridge it into the tick event queue.
/// Returns a forwarding `PersistHandle` that must be given to the tick runner so saves flow to the gate.
pub async fn listen(
    bind: std::net::SocketAddr,
    events: mpsc::Sender<NetEvent>,
) -> io::Result<(RegionBridge, PersistHandle)> {
    let (bridge, persist, _handover_tx) = listen_named(bind, "region".into(), events).await?;
    Ok((bridge, persist))
}

/// Like `listen`, but names the region and returns a channel for world handovers.
pub async fn listen_named(
    bind: std::net::SocketAddr,
    region_id: String,
    events: mpsc::Sender<NetEvent>,
) -> io::Result<(
    RegionBridge,
    PersistHandle,
    std::sync::mpsc::SyncSender<crate::world::HandoverRequest>,
)> {
    listen_named_token(bind, region_id, events, None).await
}

/// Like `listen_named`, but expects a shared realm token in the gate's `Hello` (`None` accepts any).
/// A separate region process is started with one (ADR 0043); the gate must send the same token.
pub async fn listen_named_token(
    bind: std::net::SocketAddr,
    region_id: String,
    events: mpsc::Sender<NetEvent>,
    token: Option<String>,
) -> io::Result<(
    RegionBridge,
    PersistHandle,
    std::sync::mpsc::SyncSender<crate::world::HandoverRequest>,
)> {
    let listener = tokio::net::TcpListener::bind(bind).await?;
    let addr = listener.local_addr()?;
    let (save_tx, save_rx) = std::sync::mpsc::sync_channel::<ForwardMsg>(1024);
    let persist = PersistHandle::forwarding(save_tx);
    let (handover_tx, handover_rx) =
        std::sync::mpsc::sync_channel::<crate::world::HandoverRequest>(256);
    let task = tokio::spawn(async move {
        // Only one gate connection is supported; move receiver into it.
        if let Ok((stream, _)) = listener.accept().await
            && let Err(e) = run_bridge(stream, region_id, events, save_rx, handover_rx, token).await
        {
            tracing::debug!(error = %e, "realm bridge ended");
        }
    });
    Ok((RegionBridge { addr, task }, persist, handover_tx))
}

struct SessionInfo {
    key: String,
}

async fn run_bridge(
    stream: TcpStream,
    region_id: String,
    events: mpsc::Sender<NetEvent>,
    save_rx: std::sync::mpsc::Receiver<ForwardMsg>,
    handover_rx: std::sync::mpsc::Receiver<crate::world::HandoverRequest>,
    expected_token: Option<String>,
) -> io::Result<()> {
    let (mut read, mut write) = stream.into_split();
    let (out_tx, mut out_rx) = mpsc::channel::<RealmMsg>(256);

    let writer = tokio::spawn(async move {
        while let Some(msg) = out_rx.recv().await {
            let bytes = wire::encode(&msg)?;
            write.write_all(&bytes).await?;
        }
        io::Result::Ok(())
    });

    // Sessions this bridge has admitted, by gate session id. Shared with the save forwarder, which
    // learns from the tick when a character has really left and must drop its mapping then.
    let sessions: Arc<Mutex<HashMap<u64, SessionInfo>>> = Arc::new(Mutex::new(HashMap::new()));

    // Forward saves/records from the tick's PersistHandle to the gate on the same ordered channel.
    let out_tx_saves = out_tx.clone();
    let sessions_saves = sessions.clone();
    let save_forwarder = tokio::task::spawn_blocking(move || {
        while let Ok(msg) = save_rx.recv() {
            let out = match msg {
                ForwardMsg::Save(requests) => match serde_json::to_vec(&requests) {
                    Ok(bytes) => Some(RealmMsg::Save { requests: bytes }),
                    Err(e) => {
                        tracing::warn!(error = %e, "could not encode save for gate");
                        None
                    }
                },
                ForwardMsg::Record(audit) => match serde_json::to_vec(&audit) {
                    Ok(bytes) => Some(RealmMsg::Record { audit: bytes }),
                    Err(e) => {
                        tracing::warn!(error = %e, "could not encode audit for gate");
                        None
                    }
                },
                ForwardMsg::Gone(session) => {
                    // The character has left the world and its final save went ahead of this note on
                    // this same channel, so the gate may release the name claim now (ADR 0038).
                    let key = gone_key(&sessions_saves, session);
                    Some(RealmMsg::ClaimRelease { session, key })
                }
            };
            if let Some(msg) = out
                && out_tx_saves.blocking_send(msg).is_err()
            {
                break;
            }
        }
    });

    // Forward world handover requests to the gate.
    let out_tx_h = out_tx.clone();
    let handover_forwarder = tokio::task::spawn_blocking(move || {
        while let Ok(req) = handover_rx.recv() {
            let Ok(profile) = serde_json::to_vec(&req.profile) else {
                continue;
            };
            let msg = RealmMsg::HandoverOffer {
                token: req.token,
                to_region: req.to_region,
                session: req.session,
                key: req.key,
                rank: req.rank,
                mute_ticks: req.mute_ticks,
                profile,
            };
            if out_tx_h.blocking_send(msg).is_err() {
                break;
            }
        }
    });

    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let n = read.read(&mut tmp).await?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        while let Some((msg, used)) = wire::decode(&buf)? {
            buf.drain(..used);
            match msg {
                RealmMsg::Hello { token, .. } => {
                    let ok = expected_token.as_deref().is_none_or(|want| want == token);
                    let _ = out_tx
                        .send(RealmMsg::HelloAck {
                            ok,
                            reason: (!ok).then(|| "bad realm token".to_string()),
                        })
                        .await;
                    if !ok {
                        tracing::warn!(region = %region_id, "realm gate refused: bad token");
                        // Give the refusal a moment to reach the gate before the line drops.
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                        break;
                    }
                    tracing::info!(region = %region_id, "realm gate connected");
                }
                RealmMsg::Admit {
                    session,
                    key,
                    profile,
                    rank,
                    mute_ticks,
                } => {
                    admit_session(
                        &events, &out_tx, &sessions, session, key, profile, rank, mute_ticks,
                    )
                    .await;
                }
                RealmMsg::ClientFrame { session, bytes } => {
                    if let Ok(msg) = decode::<ClientMessage>(&bytes) {
                        let _ = events
                            .send(NetEvent::Message {
                                conn: ConnId(session),
                                msg,
                            })
                            .await;
                    }
                }
                RealmMsg::Disconnect { session, reason } => {
                    // The mapping stays: the character may linger in the world without its player, and a
                    // reconnect finds it here. It goes when the tick says the character has left
                    // (`ForwardMsg::Gone` above), never on the line dropping alone.
                    let _ = events
                        .send(NetEvent::Disconnected {
                            conn: ConnId(session),
                            on_purpose: reason == "leave",
                        })
                        .await;
                }
                RealmMsg::HandoverDeliver {
                    token,
                    from_region: _,
                    session,
                    key,
                    rank,
                    mute_ticks,
                    profile,
                } => {
                    if sessions
                        .lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .contains_key(&session)
                    {
                        let _ = out_tx
                            .send(RealmMsg::HandoverAccept { token, session })
                            .await;
                        continue;
                    }
                    admit_session(
                        &events, &out_tx, &sessions, session, key, profile, rank, mute_ticks,
                    )
                    .await;
                    let _ = out_tx
                        .send(RealmMsg::HandoverAccept { token, session })
                        .await;
                }
                RealmMsg::HandoverCommit { session, .. } => {
                    // Source world already removed the player when it emitted the handover.
                    // Drop session mapping without sending ClaimRelease.
                    sessions
                        .lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .remove(&session);
                }
                RealmMsg::HandoverAbort {
                    session, reason, ..
                } => {
                    tracing::warn!(session, %reason, "handover aborted");
                    // Skeleton: player was already removed on source; a full restore is follow-up work.
                }
                RealmMsg::PartySync { session, members } => {
                    let _ = events
                        .send(NetEvent::PartySync {
                            conn: ConnId(session),
                            members,
                        })
                        .await;
                }
                RealmMsg::TakeOver {
                    session,
                    old_session,
                    key,
                    rank,
                    mute_ticks,
                } => {
                    let tx = spawn_forwarder(&out_tx, session);
                    {
                        let mut held = sessions.lock().unwrap_or_else(|p| p.into_inner());
                        held.remove(&old_session);
                        held.insert(session, SessionInfo { key: key.clone() });
                    }
                    let (reply_tx, reply_rx) = oneshot::channel();
                    let _ = events
                        .send(NetEvent::TakeOver {
                            conn: ConnId(session),
                            key,
                            outbound: tx,
                            reply: reply_tx,
                            seat: Seat {
                                rank: Rank::from_number(i64::from(rank)),
                                mute_ticks,
                            },
                        })
                        .await;
                    // Answered from another task: the tick replies after its next tick, and this loop
                    // must keep bridging everyone else meanwhile.
                    let sessions_reply = sessions.clone();
                    let out_reply = out_tx.clone();
                    tokio::spawn(async move {
                        let ok = reply_rx.await.unwrap_or(false);
                        if !ok {
                            sessions_reply
                                .lock()
                                .unwrap_or_else(|p| p.into_inner())
                                .remove(&session);
                        }
                        let _ = out_reply
                            .send(RealmMsg::TakeOverReply { session, ok })
                            .await;
                    });
                }
                RealmMsg::Release { .. }
                | RealmMsg::HelloAck { .. }
                | RealmMsg::AdmitOk { .. }
                | RealmMsg::AdmitRefused { .. }
                | RealmMsg::ServerFrame { .. }
                | RealmMsg::Save { .. }
                | RealmMsg::Record { .. }
                | RealmMsg::ClaimRelease { .. }
                | RealmMsg::HandoverOffer { .. }
                | RealmMsg::HandoverAccept { .. }
                | RealmMsg::HandoverRefuse { .. }
                | RealmMsg::TakeOverReply { .. } => {}
            }
        }
    }
    // gate disconnected: drop all sessions
    let drained: Vec<u64> = sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .drain()
        .map(|(session, _)| session)
        .collect();
    for session in drained {
        let _ = events
            .send(NetEvent::Disconnected {
                conn: ConnId(session),
                on_purpose: false,
            })
            .await;
    }
    save_forwarder.abort();
    handover_forwarder.abort();
    writer.abort();
    Ok(())
}

/// Drop a session's mapping and give back its key (the tick says its character has left the world).
fn gone_key(sessions: &Arc<Mutex<HashMap<u64, SessionInfo>>>, session: u64) -> String {
    sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .remove(&session)
        .map(|s| s.key)
        .unwrap_or_default()
}

/// The tick's outbound queue for one session, forwarded to the gate as server frames under its id.
fn spawn_forwarder(
    out_tx: &mpsc::Sender<RealmMsg>,
    session: u64,
) -> mpsc::Sender<Vec<ServerMessage>> {
    let (tx, mut rx) = mpsc::channel::<Vec<ServerMessage>>(256);
    let out = out_tx.clone();
    tokio::spawn(async move {
        while let Some(parcel) = rx.recv().await {
            for msg in parcel {
                let Ok(bytes) = encode_frame(&msg) else {
                    return;
                };
                if out
                    .send(RealmMsg::ServerFrame { session, bytes })
                    .await
                    .is_err()
                {
                    return;
                }
            }
        }
    });
    tx
}

#[allow(clippy::too_many_arguments)]
async fn admit_session(
    events: &mpsc::Sender<NetEvent>,
    out_tx: &mpsc::Sender<RealmMsg>,
    sessions: &Arc<Mutex<HashMap<u64, SessionInfo>>>,
    session: u64,
    key: String,
    profile: Vec<u8>,
    rank: u8,
    mute_ticks: Option<u64>,
) {
    let Ok(profile) = serde_json::from_slice::<PlayerProfile>(&profile) else {
        let _ = out_tx
            .send(RealmMsg::AdmitRefused {
                session,
                reason: "bad profile".into(),
            })
            .await;
        return;
    };
    let tx = spawn_forwarder(out_tx, session);
    let conn = ConnId(session);
    sessions
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(session, SessionInfo { key: key.clone() });
    let rank = Rank::from_number(i64::from(rank));
    let _ = events
        .send(NetEvent::Connected {
            conn,
            outbound: tx,
            profile,
            claim: None,
            seat: Seat { rank, mute_ticks },
        })
        .await;
    let _ = out_tx.send(RealmMsg::AdmitOk { session }).await;
}
