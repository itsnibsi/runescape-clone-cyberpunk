//! A server others can join, over real sockets: dropped lines, taking a character over, and the line at the door.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use server::access::{Access, Limits};
use server::net::{RunningServer, ServerConfig, start_server};
use server::world::WorldConfig;
use server::world::demo::demo_map;
use shared::protocol::{
    ClientMessage, DisconnectReason, FrameBuffer, Hello, LoginRejection, LoginReply,
    PROTOCOL_VERSION, Password, ServerMessage, decode, encode_frame,
};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(10);
const PASSWORD: &str = "a long enough password";

async fn realm(players: usize) -> RunningServer {
    let limits = Limits {
        players,
        connections_per_address: 100,
        sign_ups: 100,
        failures: 100,
        ..Limits::default()
    };
    let cfg = ServerConfig {
        tick_interval: Duration::from_millis(10),
        access: Access::accounts(limits),
        world: WorldConfig::default().online(),
        ..ServerConfig::default()
    };
    start_server(cfg, demo_map()).await.expect("server starts")
}

struct Client {
    stream: TcpStream,
    fb: FrameBuffer,
}

impl Client {
    async fn send(&mut self, msg: &ClientMessage) {
        let _ = self.stream.write_all(&encode_frame(msg).unwrap()).await;
    }

    async fn recv(&mut self) -> Option<ServerMessage> {
        timeout(WAIT, async {
            loop {
                if let Some(frame) = self.fb.next_frame().unwrap() {
                    return Some(decode(&frame).unwrap());
                }
                let mut buf = [0u8; 1024];
                match self.stream.read(&mut buf).await {
                    Ok(0) | Err(_) => return None,
                    Ok(n) => self.fb.push(&buf[..n]),
                }
            }
        })
        .await
        .expect("timed out waiting for the server")
    }

    /// Say hello and sign in, without waiting for the answer.
    async fn ask(addr: SocketAddr, name: &str, create: bool, password: &str) -> Client {
        let stream = TcpStream::connect(addr).await.unwrap();
        let mut c = Client {
            stream,
            fb: FrameBuffer::new(),
        };
        c.send(&ClientMessage::Hello(Hello {
            protocol_version: PROTOCOL_VERSION,
            client_name: "test".into(),
        }))
        .await;
        assert!(matches!(c.recv().await, Some(ServerMessage::HelloReply(_))));
        c.send(&ClientMessage::SignIn {
            name: name.into(),
            password: Password(password.into()),
            create,
        })
        .await;
        c
    }

    /// The entity id, once let in.
    async fn welcome(&mut self) -> u32 {
        assert!(matches!(
            self.recv().await,
            Some(ServerMessage::LoginReply(LoginReply::Accepted { .. }))
        ));
        match self.recv().await {
            Some(ServerMessage::Welcome { player_id, .. }) => player_id,
            other => panic!("expected Welcome, got {other:?}"),
        }
    }

    async fn enter(addr: SocketAddr, name: &str, create: bool) -> (Client, u32) {
        let mut c = Client::ask(addr, name, create, PASSWORD).await;
        let id = c.welcome().await;
        (c, id)
    }

    /// Why the server hung up.
    async fn farewell(&mut self) -> Option<DisconnectReason> {
        let mut why = None;
        while let Some(msg) = self.recv().await {
            if let ServerMessage::Disconnect { reason } = msg {
                why = Some(reason);
            }
        }
        why
    }
}

async fn eventually(what: &str, mut cond: impl FnMut() -> bool) {
    for _ in 0..1000 {
        if cond() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("timed out waiting for: {what}");
}

#[tokio::test]
async fn a_dropped_line_is_picked_up_where_it_fell() {
    let server = realm(10).await;
    let (first, id) = Client::enter(server.addr, "Ann", true).await;
    drop(first);
    let (mut again, same) = Client::enter(server.addr, "Ann", false).await;
    assert_eq!(same, id);
    assert_eq!(server.player_count(), 1);
    // The new connection is the one that counts: its orders are obeyed.
    again
        .send(&ClientMessage::WalkTo {
            x: 34,
            y: 32,
            run: false,
        })
        .await;
    loop {
        if let Some(ServerMessage::Sync { moves, .. }) = again.recv().await {
            assert_eq!(moves[0].id, id);
            break;
        }
    }
    server.stop().await;
}

#[tokio::test]
async fn signing_in_somewhere_else_cuts_the_old_connection() {
    let server = realm(10).await;
    let (mut first, id) = Client::enter(server.addr, "Ann", true).await;
    // Not without the password.
    let mut thief = Client::ask(server.addr, "Ann", false, "not her password").await;
    assert_eq!(
        thief.recv().await,
        Some(ServerMessage::LoginReply(LoginReply::Rejected(
            LoginRejection::BadCredentials
        )))
    );
    let (mut second, same) = Client::enter(server.addr, "Ann", false).await;
    assert_eq!(same, id);
    assert_eq!(first.farewell().await, Some(DisconnectReason::TakenOver));
    // The old one going does not take the character with it.
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(server.player_count(), 1);
    second.send(&ClientMessage::Goodbye).await;
    eventually("she has left", || server.player_count() == 0).await;
    server.stop().await;
}

#[tokio::test]
async fn many_at_once_with_one_name_end_as_one_character() {
    let server = realm(10).await;
    let (_first, _) = Client::enter(server.addr, "Ann", true).await;
    let addr = server.addr;
    let tries: Vec<_> = (0..12u64)
        .map(|n| {
            tokio::spawn(async move {
                let mut c = Client::ask(addr, "Ann", false, PASSWORD).await;
                let got_in = matches!(
                    c.recv().await,
                    Some(ServerMessage::LoginReply(LoginReply::Accepted { .. }))
                );
                assert!(got_in, "everyone with the password is let in in turn");
                tokio::time::sleep(Duration::from_millis(n * 7 % 40)).await;
                if n % 2 == 0 {
                    c.send(&ClientMessage::Goodbye).await;
                }
            })
        })
        .collect();
    let mut most = 0;
    while !tries.iter().all(tokio::task::JoinHandle::is_finished) {
        most = most.max(server.player_count());
        tokio::time::sleep(Duration::from_millis(3)).await;
    }
    for one in tries {
        one.await.unwrap();
    }
    assert!(most <= 1, "{most} of her at once");
    // She can still come in, and leave for good.
    let (mut last, _) = Client::enter(addr, "Ann", false).await;
    assert_eq!(server.player_count(), 1);
    last.send(&ClientMessage::Goodbye).await;
    eventually("she has left", || server.player_count() == 0).await;
    server.stop().await;
}

#[tokio::test]
async fn a_full_server_says_how_many_are_before_you() {
    let server = realm(1).await;
    let (mut ann, _) = Client::enter(server.addr, "Ann", true).await;
    let mut bo = Client::ask(server.addr, "Bob", true, PASSWORD).await;
    assert_eq!(bo.recv().await, Some(ServerMessage::Queued { place: 1 }));
    let mut cy = Client::ask(server.addr, "Cyd", true, PASSWORD).await;
    assert_eq!(cy.recv().await, Some(ServerMessage::Queued { place: 2 }));
    // Her line drops: her place is kept, and she does not have to queue for it.
    drop(ann);
    (ann, _) = Client::enter(server.addr, "Ann", false).await;
    cy.send(&ClientMessage::Ping { nonce: 5 }).await;
    assert_eq!(cy.recv().await, Some(ServerMessage::Pong { nonce: 5 }));
    // Bo gives up; then Ann leaves.
    drop(bo);
    assert_eq!(cy.recv().await, Some(ServerMessage::Queued { place: 1 }));
    ann.send(&ClientMessage::Goodbye).await;
    cy.welcome().await;
    server.stop().await;
}
