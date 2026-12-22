//! Real-socket tests: handshake, walking over TCP, and hostile or broken clients.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use server::net::{RunningServer, ServerConfig, start_server};
use server::world::demo::demo_map;
use server::world::scene::{Scene, SceneNpc};
use shared::coords::TileCoord;
use shared::protocol::{
    ClientMessage, DisconnectReason, FrameBuffer, Hello, HelloReply, LoginReply, PROTOCOL_VERSION,
    ServerMessage, decode, encode_frame,
};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

const SPAWN: TileCoord = TileCoord::new(32, 32, 0);
const WAIT: Duration = Duration::from_secs(5);

fn fast_config() -> ServerConfig {
    ServerConfig {
        tick_interval: Duration::from_millis(5),
        ..ServerConfig::default()
    }
}

async fn start(cfg: ServerConfig) -> RunningServer {
    start_server(cfg, demo_map()).await.expect("server starts")
}

struct Client {
    stream: TcpStream,
    fb: FrameBuffer,
    /// Ids from every `Visibility` message seen while collecting moves.
    entered: Vec<u32>,
    left: Vec<u32>,
}

impl Client {
    async fn connect(addr: SocketAddr) -> Client {
        let stream = TcpStream::connect(addr).await.expect("connect");
        stream.set_nodelay(true).unwrap();
        Client {
            stream,
            fb: FrameBuffer::new(),
            entered: Vec::new(),
            left: Vec::new(),
        }
    }

    async fn send(&mut self, msg: &ClientMessage) {
        self.send_raw(&encode_frame(msg).unwrap()).await;
    }

    async fn send_raw(&mut self, bytes: &[u8]) {
        let _ = self.stream.write_all(bytes).await;
    }

    /// Next server message; `None` once the server closed the connection. Panics after 5 s of silence.
    async fn recv(&mut self) -> Option<ServerMessage> {
        timeout(WAIT, async {
            loop {
                if let Some(frame) = self.fb.next_frame().expect("server sent a valid frame") {
                    return Some(decode(&frame).expect("server sent a valid message"));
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

    /// Read until the server closes the connection, ignoring any messages on the way.
    async fn expect_closed(&mut self) {
        while self.recv().await.is_some() {}
    }

    async fn hello(&mut self, version: u16) {
        self.send(&ClientMessage::Hello(Hello {
            protocol_version: version,
            client_name: "test".into(),
        }))
        .await;
    }

    /// Handshake and log in as a fresh, unique character; returns `(player_id, position)`.
    async fn join(&mut self) -> (u32, TileCoord) {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let name = format!("Tester {}", NEXT.fetch_add(1, Ordering::Relaxed));
        self.join_as(&name).await
    }

    /// Handshake, log in as `name`, then wait for `Welcome`; returns `(player_id, position)`.
    async fn join_as(&mut self, name: &str) -> (u32, TileCoord) {
        self.hello(PROTOCOL_VERSION).await;
        assert!(matches!(
            self.recv().await,
            Some(ServerMessage::HelloReply(HelloReply::Accepted { .. }))
        ));
        self.send(&ClientMessage::Login { name: name.into() }).await;
        assert_eq!(
            self.recv().await,
            Some(ServerMessage::LoginReply(LoginReply::Accepted {
                fingerprint: 0
            }))
        );
        match self
            .recv()
            .await
            .expect("connection stays open until Welcome")
        {
            ServerMessage::Welcome {
                player_id,
                position,
                ..
            } => (player_id, position),
            other => panic!("expected Welcome, got {other:?}"),
        }
    }

    /// Collect `Sync` messages until `steps` tiles were reported for `id`; returns `(tick, tiles)` per message.
    async fn collect_steps(&mut self, id: u32, steps: usize) -> Vec<(u64, Vec<TileCoord>)> {
        let mut out = Vec::new();
        let mut total = 0;
        while total < steps {
            match self.recv().await {
                Some(ServerMessage::Sync { tick, moves }) => {
                    for m in moves.into_iter().filter(|m| m.id == id) {
                        total += m.steps.len();
                        out.push((tick, m.steps));
                    }
                }
                Some(ServerMessage::Visibility { entered, left, .. }) => {
                    self.entered.extend(entered.into_iter().map(|e| e.id));
                    self.left.extend(left);
                }
                Some(
                    ServerMessage::RunEnergy { .. }
                    | ServerMessage::Health { .. }
                    | ServerMessage::Charge { .. },
                ) => {}
                other => panic!("after {total} of {steps} steps got {other:?}"),
            }
        }
        out
    }
}

async fn eventually(what: &str, mut cond: impl FnMut() -> bool) {
    let deadline = tokio::time::Instant::now() + WAIT;
    while tokio::time::Instant::now() < deadline {
        if cond() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("timed out waiting for: {what}");
}

#[tokio::test]
async fn handshake_then_welcome() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    let (player_id, position) = c.join().await;
    assert_eq!(player_id, 1);
    assert_eq!(position, SPAWN);
    server.stop().await;
}

#[tokio::test]
async fn version_mismatch_is_refused() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    c.hello(PROTOCOL_VERSION + 1).await;
    assert_eq!(
        c.recv().await,
        Some(ServerMessage::HelloReply(HelloReply::VersionMismatch {
            server_version: PROTOCOL_VERSION
        }))
    );
    assert_eq!(
        c.recv().await,
        Some(ServerMessage::Disconnect {
            reason: DisconnectReason::VersionMismatch
        })
    );
    assert_eq!(c.recv().await, None);
    assert_eq!(server.player_count(), 0);
    server.stop().await;
}

#[tokio::test]
async fn walkto_before_hello_closes_connection() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    c.send(&ClientMessage::WalkTo {
        x: 40,
        y: 32,
        run: false,
    })
    .await;
    c.expect_closed().await;
    assert_eq!(server.player_count(), 0);
    server.stop().await;
}

#[tokio::test]
async fn garbage_before_handshake_closes_connection() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    c.send_raw(&[4, 0, 0, 0, 0xff, 0xff, 0xff, 0xff]).await;
    c.expect_closed().await;
    server.stop().await;
}

#[tokio::test]
async fn garbage_after_handshake_closes_connection_and_removes_player() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    c.join().await;
    eventually("player joined", || server.player_count() == 1).await;
    c.send_raw(&[4, 0, 0, 0, 0xff, 0xff, 0xff, 0xff]).await;
    c.expect_closed().await;
    eventually("player removed", || server.player_count() == 0).await;
    server.stop().await;
}

#[tokio::test]
async fn second_hello_after_handshake_is_a_protocol_error() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    c.join().await;
    c.hello(PROTOCOL_VERSION).await;
    c.expect_closed().await;
    eventually("player removed", || server.player_count() == 0).await;
    server.stop().await;
}

#[tokio::test]
async fn oversize_length_prefix_closes_connection_and_server_survives() {
    let server = start(fast_config()).await;
    let mut bad = Client::connect(server.addr).await;
    bad.send_raw(&[0xff, 0xff, 0xff, 0xff]).await;
    bad.expect_closed().await;
    let mut good = Client::connect(server.addr).await;
    assert_eq!(good.join().await.1, SPAWN);
    server.stop().await;
}

#[tokio::test]
async fn silent_client_times_out() {
    let mut cfg = fast_config();
    cfg.net.handshake_timeout = Duration::from_millis(100);
    let server = start(cfg).await;
    let mut c = Client::connect(server.addr).await;
    c.expect_closed().await;
    server.stop().await;
}

#[tokio::test]
async fn ping_pong_works_without_a_tick() {
    // One tick runs at startup, the next an hour later: the Pong cannot depend on the tick loop.
    let mut cfg = fast_config();
    cfg.tick_interval = Duration::from_secs(3600);
    let server = start(cfg).await;
    // Let the startup tick finish first; otherwise it could drain our connection and send a Welcome before the Pong.
    eventually("startup tick", || server.ticks_completed() >= 1).await;
    let mut c = Client::connect(server.addr).await;
    c.hello(PROTOCOL_VERSION).await;
    assert!(matches!(c.recv().await, Some(ServerMessage::HelloReply(_))));
    // Pings are answered during the login phase too, with no tick involved.
    c.send(&ClientMessage::Ping { nonce: 5 }).await;
    assert_eq!(c.recv().await, Some(ServerMessage::Pong { nonce: 5 }));
    server.stop().await;
}

#[tokio::test]
async fn walk_over_tcp() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    let (id, _) = c.join().await;
    c.send(&ClientMessage::WalkTo {
        x: 37,
        y: 32,
        run: false,
    })
    .await;
    let syncs = c.collect_steps(id, 5).await;
    let ticks: Vec<u64> = syncs.iter().map(|s| s.0).collect();
    assert!(
        ticks.windows(2).all(|w| w[0] < w[1]),
        "ticks strictly increase: {ticks:?}"
    );
    let tiles: Vec<TileCoord> = syncs.into_iter().flat_map(|s| s.1).collect();
    let expected: Vec<TileCoord> = (33..=37).map(|x| TileCoord::new(x, 32, 0)).collect();
    assert_eq!(tiles, expected);
    server.stop().await;
}

#[tokio::test]
async fn running_over_tcp_reports_each_tile() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    let (id, _) = c.join().await;
    c.send(&ClientMessage::WalkTo {
        x: 36,
        y: 32,
        run: true,
    })
    .await;
    let syncs = c.collect_steps(id, 4).await;
    assert_eq!(
        syncs.iter().map(|s| s.1.len()).collect::<Vec<_>>(),
        vec![1, 1, 1, 1]
    );
    server.stop().await;
}

#[tokio::test]
async fn fragmented_frames_work() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    let (id, _) = c.join().await;
    let frame = encode_frame(&ClientMessage::WalkTo {
        x: 34,
        y: 32,
        run: false,
    })
    .unwrap();
    for b in frame {
        c.send_raw(&[b]).await;
        c.stream.flush().await.unwrap();
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    assert_eq!(c.collect_steps(id, 2).await.len(), 2);
    server.stop().await;
}

#[tokio::test]
async fn two_clients_are_independent() {
    let server = start(fast_config()).await;
    let mut a = Client::connect(server.addr).await;
    let mut b = Client::connect(server.addr).await;
    let (ida, _) = a.join().await;
    let (idb, _) = b.join().await;
    assert_ne!(ida, idb);
    a.send(&ClientMessage::WalkTo {
        x: 35,
        y: 32,
        run: false,
    })
    .await;
    a.collect_steps(ida, 3).await;
    // Both are in range of each other: B is told about A (once) and sees A's moves; B itself never moved.
    let seen = b.collect_steps(ida, 3).await;
    assert_eq!(seen.iter().map(|s| s.1.len()).sum::<usize>(), 3);
    assert_eq!(a.entered, vec![idb]);
    assert_eq!(b.entered, vec![ida]);
    assert!(a.left.is_empty() && b.left.is_empty());
    server.stop().await;
}

#[tokio::test]
async fn disconnect_mid_walk_does_not_break_server() {
    let server = start(fast_config()).await;
    let mut a = Client::connect(server.addr).await;
    a.join().await;
    a.send(&ClientMessage::WalkTo {
        x: 100,
        y: 32,
        run: false,
    })
    .await;
    drop(a);
    eventually("departed player removed", || server.player_count() == 0).await;
    let mut b = Client::connect(server.addr).await;
    let (idb, _) = b.join().await;
    b.send(&ClientMessage::WalkTo {
        x: 35,
        y: 32,
        run: true,
    })
    .await;
    b.collect_steps(idb, 3).await;
    assert_eq!(server.player_count(), 1);
    server.stop().await;
}

#[tokio::test]
async fn shutdown_tells_clients() {
    let server = start(fast_config()).await;
    let mut c = Client::connect(server.addr).await;
    c.join().await;
    server.stop().await;
    let mut saw = false;
    while let Some(m) = c.recv().await {
        saw |= matches!(
            m,
            ServerMessage::Disconnect {
                reason: DisconnectReason::ServerShutdown
            }
        );
    }
    assert!(
        saw,
        "got Disconnect(ServerShutdown) before the socket closed"
    );
}

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../content");

#[test]
fn binary_prints_listening_line_and_accepts_connections() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    let mut child = Command::new(env!("CARGO_BIN_EXE_server"))
        .args(["--port", "0", "--db", ":memory:", "--content", CONTENT])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn server binary");
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let result = (|| {
        let addr: SocketAddr = line
            .trim()
            .strip_prefix("LISTENING ")
            .ok_or_else(|| format!("unexpected first line: {line:?}"))?
            .parse()
            .map_err(|e| format!("bad address: {e}"))?;
        assert!(addr.ip().is_loopback() && addr.port() != 0);
        std::net::TcpStream::connect_timeout(&addr, WAIT)
            .map(|_| ())
            .map_err(|e| e.to_string())
    })();
    let _ = child.kill();
    let _ = child.wait();
    result.unwrap();
}

/// Spawn the real binary and wait for its `LISTENING` line.
fn spawn_server(args: &[&str], stdin: std::process::Stdio) -> std::process::Child {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    let mut child = Command::new(env!("CARGO_BIN_EXE_server"))
        .args(args)
        .args(["--content", CONTENT])
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn server binary");
    let mut line = String::new();
    BufReader::new(child.stdout.as_mut().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(
        line.starts_with("LISTENING "),
        "unexpected first line: {line:?}"
    );
    child
}

/// Poll for the child's exit for up to `within`; `None` if it is still running.
fn wait_exit(
    child: &mut std::process::Child,
    within: Duration,
) -> Option<std::process::ExitStatus> {
    let deadline = std::time::Instant::now() + within;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().unwrap() {
            return Some(status);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

#[test]
fn server_exits_when_stdin_closes() {
    let mut child = spawn_server(
        &["--port", "0", "--db", ":memory:", "--exit-on-stdin-close"],
        std::process::Stdio::piped(),
    );
    assert!(
        wait_exit(&mut child, Duration::from_millis(500)).is_none(),
        "stays up while stdin is open"
    );
    drop(child.stdin.take()); // what happens when the parent client dies
    let status = wait_exit(&mut child, WAIT);
    if status.is_none() {
        let _ = child.kill();
    }
    assert!(status.expect("server exits after stdin closes").success());
}

#[test]
fn server_ignores_closed_stdin_without_the_flag() {
    let mut child = spawn_server(
        &["--port", "0", "--db", ":memory:"],
        std::process::Stdio::null(),
    );
    let exited = wait_exit(&mut child, Duration::from_secs(1));
    let _ = child.kill();
    let _ = child.wait();
    assert!(
        exited.is_none(),
        "must keep running when stdin is /dev/null"
    );
}

#[tokio::test]
async fn talking_to_an_npc_over_tcp_walks_there_and_answers() {
    let scene = Scene {
        npcs: vec![SceneNpc {
            when: None,
            npc: 1,
            name: "Mara".into(),
            pos: TileCoord::new(35, 32, 0),
            size: 1,
            options: vec!["Talk to".into()],
            life: server::world::scene::NpcLife {
                says: vec!["Mara is busy counting.".into()],
                ..Default::default()
            },
        }],
        ..Scene::default()
    };
    let server = start(ServerConfig {
        scene,
        ..fast_config()
    })
    .await;
    let mut c = Client::connect(server.addr).await;
    c.join().await;
    let mara = loop {
        match c.recv().await.expect("open") {
            ServerMessage::Visibility { entered, .. } => break entered[0].id,
            _ => continue,
        }
    };
    c.send(&ClientMessage::InteractNpc {
        entity: mara,
        option: 0,
        run: false,
    })
    .await;
    let (text, speaker) = loop {
        match c.recv().await.expect("open") {
            ServerMessage::GameMessage { text, speaker } => break (text, speaker),
            _ => continue,
        }
    };
    assert_eq!(
        (text.as_str(), speaker),
        ("Mara is busy counting.", Some(mara))
    );
    server.stop().await;
}
