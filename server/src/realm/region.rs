use super::proto::RealmMsg;
use super::wire;
use crate::persist::moderation::Rank;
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
pub async fn listen(
    bind: std::net::SocketAddr,
    events: mpsc::Sender<NetEvent>,
) -> io::Result<RegionBridge> {
    let listener = TcpListener::bind(bind).await?;
    let addr = listener.local_addr()?;
    let task = tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                break;
            };
            let events = events.clone();
            tokio::spawn(async move {
                if let Err(e) = run_bridge(stream, events).await {
                    tracing::debug!(error = %e, "realm bridge ended");
                }
            });
        }
    });
    Ok(RegionBridge { addr, task })
}

async fn run_bridge(stream: TcpStream, events: mpsc::Sender<NetEvent>) -> io::Result<()> {
    let (mut read, mut write) = stream.into_split();
    let (out_tx, mut out_rx) = mpsc::channel::<RealmMsg>(256);

    let writer = tokio::spawn(async move {
        while let Some(msg) = out_rx.recv().await {
            let bytes = wire::encode(&msg)?;
            write.write_all(&bytes).await?;
        }
        io::Result::Ok(())
    });

    let mut sessions: HashMap<u64, mpsc::Sender<Vec<ServerMessage>>> = HashMap::new();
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
                    key: _,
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
                    sessions.insert(session, tx.clone());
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
                    sessions.remove(&session);
                    let _ = events
                        .send(NetEvent::Disconnected {
                            conn: ConnId(session),
                            on_purpose: reason == "leave",
                        })
                        .await;
                }
                RealmMsg::Release { .. }
                | RealmMsg::HelloAck { .. }
                | RealmMsg::AdmitOk { .. }
                | RealmMsg::AdmitRefused { .. }
                | RealmMsg::ServerFrame { .. } => {}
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
    writer.abort();
    Ok(())
}
