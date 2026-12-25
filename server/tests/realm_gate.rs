//! Stage 5 slice: a gate in front of one region process (over the internal realm channel).
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use server::access::Access;
use server::persist::{PersistConfig, Persistence, SqliteStore};
use server::realm::{gate, region};
use server::tick::{TickBudget, TickRunner};
use server::world::WorldConfig;
use server::world::demo::demo_map;
use server::world::scene::Scene;
use shared::protocol::{
    ClientMessage, FrameBuffer, Hello, LoginReply, PROTOCOL_VERSION, Password, ServerMessage,
    decode, encode_frame,
};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(10);
const PASSWORD: &str = "a long enough password";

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

    async fn connect(addr: SocketAddr) -> Self {
        let stream = TcpStream::connect(addr).await.unwrap();
        Self {
            stream,
            fb: FrameBuffer::new(),
        }
    }

    async fn enter(addr: SocketAddr, name: &str) -> Self {
        let mut c = Self::connect(addr).await;
        c.send(&ClientMessage::Hello(Hello {
            protocol_version: PROTOCOL_VERSION,
            client_name: "test".into(),
        }))
        .await;
        assert!(matches!(c.recv().await, Some(ServerMessage::HelloReply(_))));
        c.send(&ClientMessage::SignIn {
            name: name.into(),
            password: Password(PASSWORD.into()),
            create: true,
        })
        .await;
        assert!(matches!(
            c.recv().await,
            Some(ServerMessage::LoginReply(LoginReply::Accepted { .. }))
        ));
        match c.recv().await {
            Some(ServerMessage::Welcome { .. }) => {}
            other => panic!("expected Welcome, got {other:?}"),
        }
        c
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn login_move_logout_through_gate() {
    let map = demo_map();
    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());
    let (events_tx, events_rx) = mpsc::channel(256);
    let world =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    let _tick = TickRunner::spawn_full(
        world,
        events_rx,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist.clone()),
        None,
        None,
    );

    let bridge = region::listen("127.0.0.1:0".parse().unwrap(), events_tx)
        .await
        .unwrap();

    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addr: bridge.addr,
        access: Access::Local,
        persist,
        spawn: shared::coords::TileCoord::new(10, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
    })
    .await
    .unwrap();

    let mut c = Client::enter(gate.addr, "Ada").await;
    c.send(&ClientMessage::WalkTo {
        x: 11,
        y: 10,
        run: false,
    })
    .await;
    // Drain a bit to ensure the server processed us.
    let mut saw_sync = false;
    for _ in 0..20 {
        match c.recv().await {
            Some(ServerMessage::Sync { .. } | ServerMessage::Visibility { .. }) => {
                saw_sync = true;
                break;
            }
            Some(_) => continue,
            None => break,
        }
    }
    assert!(saw_sync, "expected a sync/visibility after walking");
    c.send(&ClientMessage::Goodbye).await;
    // Give the server a moment to process goodbye.
    tokio::time::sleep(Duration::from_millis(100)).await;
}
