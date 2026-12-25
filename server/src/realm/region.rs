use super::proto::RealmMsg;
use super::wire;
use crate::persist::moderation::Rank;
use crate::persist::{ForwardMsg, PersistHandle};
use crate::tick::{NetEvent, Seat};
use crate::world::player::{ConnId, PlayerProfile};
use shared::protocol::{ClientMessage, ServerMessage, decode, encode_frame};
use std::collections::HashMap;
use std::io;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

pub struct RegionBridge {
    pub addr: std::net::SocketAddr,
    task: tokio::task::JoinHandle<()>,
}

impl RegionBridge {
    pub async fn stop(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

/// Listen for one gate connection and bridge it into the tick event queue.
/// Returns a forwarding `PersistHandle` that must be given to the tick runner so saves flow to the gate.
pub async fn listen(
    bind: std::net::SocketAddr,
    events: mpsc::Sender<NetEvent>,
) -> io::Result<(RegionBridge, PersistHandle)> {
    let listener = TcpListener::bind(bind).await?;
    let addr = listener.local_addr()?;
    let (save_tx, save_rx) = std::sync::mpsc::sync_channel::<ForwardMsg>(1024);
    let persist = PersistHandle::forwarding(save_tx);
    let task = tokio::spawn(async move {
        // Only one gate connection is supported; move receiver into it.
        if let Ok((stream, _)) = listener.accept().await
            && let Err(e) = run_bridge(stream, events, save_rx).await
        {
            tracing::debug!(error = %e, "realm bridge ended");
        }
    });
    Ok((RegionBridge { addr, task }, persist))
}

struct SessionInfo {
    key: String,
}

async fn run_bridge(
    stream: TcpStream,
    events: mpsc::Sender<NetEvent>,
    save_rx: std::sync::mpsc::Receiver<ForwardMsg>,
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

    // Forward saves/records from the tick's PersistHandle to the gate on the same ordered channel.
    let out_tx_saves = out_tx.clone();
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
            };
            if let Some(msg) = out
                && out_tx_saves.blocking_send(msg).is_err()
            {
                break;
            }
        }
    });

    let mut sessions: HashMap<u64, SessionInfo> = HashMap::new();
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
                RealmMsg::Hello { region_id, .. } => {
                    tracing::info!(region = %region_id, "realm gate connected");
                    let _ = out_tx
                        .send(RealmMsg::HelloAck {
                            ok: true,
                            reason: None,
                        })
                        .await;
                }
                RealmMsg::Admit {
                    session,
                    key,
                    profile,
                    rank,
                    mute_ticks,
                } => {
                    let Ok(profile) = serde_json::from_slice::<PlayerProfile>(&profile) else {
                        let _ = out_tx
                            .send(RealmMsg::AdmitRefused {
                                session,
                                reason: "bad profile".into(),
                            })
                            .await;
                        continue;
                    };
                    let (tx, mut rx) = mpsc::channel::<Vec<ServerMessage>>(256);
                    let conn = ConnId(session);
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
                    sessions.insert(session, SessionInfo { key: key.clone() });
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
                    let key = sessions
                        .get(&session)
                        .map(|s| s.key.clone())
                        .unwrap_or_default();
                    sessions.remove(&session);
                    let _ = events
                        .send(NetEvent::Disconnected {
                            conn: ConnId(session),
                            on_purpose: reason == "leave",
                        })
                        .await;
                    // The tick will queue the final save through the forwarding PersistHandle. The forwarder
                    // writes Save messages to the same out_tx before this delayed ClaimRelease, so the gate
                    // sees Save then ClaimRelease (ADR 0038 invariant).
                    let out = out_tx.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                        let _ = out.send(RealmMsg::ClaimRelease { session, key }).await;
                    });
                }
                RealmMsg::Release { .. }
                | RealmMsg::HelloAck { .. }
                | RealmMsg::AdmitOk { .. }
                | RealmMsg::AdmitRefused { .. }
                | RealmMsg::ServerFrame { .. }
                | RealmMsg::Save { .. }
                | RealmMsg::Record { .. }
                | RealmMsg::ClaimRelease { .. } => {}
            }
        }
    }
    // gate disconnected: drop all sessions
    for (session, _) in sessions.drain() {
        let _ = events
            .send(NetEvent::Disconnected {
                conn: ConnId(session),
                on_purpose: false,
            })
            .await;
    }
    save_forwarder.abort();
    writer.abort();
    Ok(())
}
