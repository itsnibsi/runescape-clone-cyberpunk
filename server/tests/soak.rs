//! A realm full of people who come, go, trade and lose their lines, on the real content over real sockets: at the end
//! nobody is left in the world twice and all the money is there to the last Scrip.
//!
//! `SOAK_SECONDS=600 cargo nextest run -p server --test soak --run-ignored only --no-capture`
#![allow(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "test code: a panic is the failure report, and the soak prints what happened"
)]

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use server::access::{Access, Limits};
use server::net::{ServerConfig, start_server};
use server::persist::SqliteStore;
use server::script::{ScriptHost, read_sources};
use server::world::scene::Scene;
use shared::content::Content;
use shared::inventory::SlotItem;
use shared::protocol::{
    ClientMessage, DisconnectReason, EntityKind, FrameBuffer, Hello, LoginReply, PROTOCOL_VERSION,
    Password, ServerMessage, TradeStage, decode, encode_frame,
};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};

const PEOPLE: usize = 300;
/// A few fewer places than people, so that somebody is always at the door.
const PLACES: usize = 290;
const PURSE: u64 = 1000;
/// `item.scrip` in `content/ids.lock`.
const SCRIP: u32 = 3;
const PATIENCE: Duration = Duration::from_secs(90);

#[derive(Default)]
struct Tally {
    entered: AtomicU64,
    queued: AtomicU64,
    cut: AtomicU64,
    taken_over: AtomicU64,
    left: AtomicU64,
    trades: AtomicU64,
    called_off: AtomicU64,
}

struct Line {
    stream: TcpStream,
    fb: FrameBuffer,
    /// Of the partner, once seen.
    partner: Option<u32>,
    pack: Vec<SlotItem>,
}

impl Line {
    async fn send(&mut self, msg: &ClientMessage) {
        let _ = self.stream.write_all(&encode_frame(msg).unwrap()).await;
    }

    /// The next message; `None` once hung up. Can be dropped half way without losing any.
    async fn recv(&mut self) -> Option<ServerMessage> {
        loop {
            if let Some(frame) = self.fb.next_frame().unwrap() {
                return Some(decode(&frame).unwrap());
            }
            let mut buf = [0u8; 4096];
            match self.stream.read(&mut buf).await {
                Ok(0) | Err(_) => return None,
                Ok(n) => self.fb.push(&buf[..n]),
            }
        }
    }

    /// In the world as bot `n`, however long the queue.
    async fn enter(addr: SocketAddr, n: usize, create: bool, tally: &Tally) -> Line {
        let stream = TcpStream::connect(addr).await.unwrap();
        let mut line = Line {
            stream,
            fb: FrameBuffer::new(),
            partner: None,
            pack: Vec::new(),
        };
        line.send(&ClientMessage::Hello(Hello {
            protocol_version: PROTOCOL_VERSION,
            client_name: "soak".into(),
        }))
        .await;
        line.send(&ClientMessage::SignIn {
            name: name(n),
            password: Password("a long enough password".into()),
            create,
        })
        .await;
        let mut waited = false;
        loop {
            let msg = timeout(PATIENCE, line.recv())
                .await
                .unwrap_or_else(|_| panic!("{} never heard back", name(n)))
                .unwrap_or_else(|| panic!("{} was hung up on at the door", name(n)));
            match msg {
                ServerMessage::Queued { .. } => waited = true,
                ServerMessage::LoginReply(LoginReply::Accepted { .. }) => break,
                ServerMessage::LoginReply(no) => panic!("{} was refused: {no:?}", name(n)),
                _ => {}
            }
        }
        tally.queued.fetch_add(u64::from(waited), Relaxed);
        tally.entered.fetch_add(1, Relaxed);
        line
    }

    /// Take in one message, and answer it if it is about a trade.
    async fn hear(&mut self, msg: ServerMessage, n: usize, rng: &mut StdRng, tally: &Tally) {
        match msg {
            ServerMessage::Visibility { entered, left, .. } => {
                if self.partner.is_some_and(|p| left.contains(&p)) {
                    self.partner = None;
                }
                let theirs = EntityKind::Player { name: name(n ^ 1) };
                if let Some(e) = entered.iter().find(|e| e.kind == theirs) {
                    self.partner = Some(e.id);
                }
            }
            ServerMessage::Inventory { items } => self.pack = items,
            ServerMessage::Trade {
                revision,
                stage,
                mine,
                accepted: false,
                ..
            } => {
                let purse = self.pack.iter().find(|s| s.item == SCRIP);
                let reply = match purse {
                    Some(purse) if stage == TradeStage::Offer && mine.is_empty() => {
                        ClientMessage::TradeOffer {
                            slot: purse.slot,
                            item: SCRIP,
                            amount: rng.random_range(1..60),
                        }
                    }
                    _ => ClientMessage::TradeAccept { revision },
                };
                self.send(&reply).await;
            }
            ServerMessage::TradeClosed { done } => {
                let to = if done {
                    &tally.trades
                } else {
                    &tally.called_off
                };
                to.fetch_add(1, Relaxed);
            }
            _ => {}
        }
    }

    /// Say goodbye and wait to be let go.
    async fn leave(mut self) {
        self.send(&ClientMessage::Goodbye).await;
        let gone = timeout(PATIENCE, async { while self.recv().await.is_some() {} });
        gone.await.expect("let go after a goodbye");
    }
}

/// Letters only, as names want.
fn name(n: usize) -> String {
    let letter = |n: usize| char::from(b'a' + u8::try_from(n % 26).unwrap());
    format!("Soak {}{}", letter(n / 26), letter(n))
}

/// Everything a character owns, wherever it is kept.
fn money(saved: &serde_json::Value) -> u64 {
    match saved {
        serde_json::Value::Object(o) => {
            let here = o.get("item").and_then(serde_json::Value::as_u64) == Some(u64::from(SCRIP));
            let count = o.get("count").and_then(serde_json::Value::as_u64);
            if here {
                return count.unwrap();
            }
            o.values().map(money).sum()
        }
        serde_json::Value::Array(all) => all.iter().map(money).sum(),
        _ => 0,
    }
}

async fn in_the_books(db: &Path) -> (usize, u64) {
    let store = SqliteStore::open(db).await.unwrap();
    let rows: Vec<(String,)> = sqlx::query_as("SELECT data FROM characters")
        .fetch_all(store.pool())
        .await
        .unwrap();
    let all = rows
        .iter()
        .map(|(data,)| money(&serde_json::from_str(data).unwrap()));
    (rows.len(), all.sum())
}

fn realm(db: &Path) -> (ServerConfig, shared::collision::CollisionMap) {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../content"));
    let content = Content::load(root).unwrap();
    let map = shared::map::load_maps(root, &content.defs).unwrap();
    // The developer commands hand out the money at the start.
    let world = server::setup::world_config(root, &content, &map, true).unwrap();
    let limits = Limits {
        players: PLACES,
        connections_per_address: 10_000,
        sign_ups: 10_000,
        failures: 10_000,
        ..Limits::default()
    };
    let cfg = ServerConfig {
        access: Access::accounts(limits),
        world: world.online(),
        scene: Scene::new(&content, &map),
        scripts: Some(ScriptHost::load(&read_sources(root).unwrap(), &content).unwrap()),
        fingerprint: map.fingerprint,
        db_path: db.to_path_buf(),
        ..ServerConfig::default()
    };
    (cfg, map.collision)
}

/// One person until `until`, and then out by the door.
async fn live(addr: SocketAddr, n: usize, until: Instant, tally: Arc<Tally>) {
    let mut rng = StdRng::seed_from_u64(n as u64);
    let mut line = Line::enter(addr, n, false, &tally).await;
    while Instant::now() < until {
        let pause = Duration::from_millis(rng.random_range(200..1500));
        let next = tokio::time::Instant::now() + pause;
        let mut hung_up = false;
        while let Ok(msg) = tokio::time::timeout_at(next, line.recv()).await {
            match msg {
                Some(ServerMessage::Disconnect { reason }) => {
                    panic!("{} was sent away: {reason:?}", name(n))
                }
                Some(msg) => line.hear(msg, n, &mut rng, &tally).await,
                None => {
                    hung_up = true;
                    break;
                }
            }
        }
        assert!(!hung_up, "{} was hung up on", name(n));
        match rng.random_range(0..100) {
            // The line goes, and they are back at once, soon, or after the character has left by itself.
            0..3 => {
                drop(line);
                tally.cut.fetch_add(1, Relaxed);
                let away = [0, 0, 500, 5_000, 40_000][rng.random_range(0..5usize)];
                sleep(Duration::from_millis(away)).await;
                line = Line::enter(addr, n, false, &tally).await;
            }
            // In from another machine while the first is still on.
            3..5 => {
                let new = Line::enter(addr, n, false, &tally).await;
                let mut why = None;
                let old = timeout(PATIENCE, async {
                    while let Some(msg) = line.recv().await {
                        if let ServerMessage::Disconnect { reason } = msg {
                            why = Some(reason);
                        }
                    }
                });
                old.await.expect("the old line is cut");
                assert_eq!(why, Some(DisconnectReason::TakenOver));
                tally.taken_over.fetch_add(1, Relaxed);
                line = new;
            }
            5..7 => {
                line.leave().await;
                tally.left.fetch_add(1, Relaxed);
                sleep(Duration::from_millis(rng.random_range(0..3000))).await;
                line = Line::enter(addr, n, false, &tally).await;
            }
            7..50 => {
                if let Some(entity) = line.partner {
                    line.send(&ClientMessage::TradeRequest { entity }).await;
                }
            }
            50..60 => {
                let text = format!("hello {n}");
                line.send(&ClientMessage::Say { text }).await;
            }
            _ => {}
        }
    }
    line.leave().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a soak: a minute, or as long as SOAK_SECONDS says"]
async fn three_hundred_people_come_and_go_and_nothing_is_lost() {
    let seconds: u64 = std::env::var("SOAK_SECONDS").map_or(60, |s| s.parse().unwrap());
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("realm.db");
    let tally = Arc::new(Tally::default());

    // Everybody makes an account, is given a purse and a spot beside their partner, and leaves.
    let (cfg, collision) = realm(&db);
    let server = start_server(cfg, collision).await.unwrap();
    let addr = server.addr;
    let moved_in: Vec<_> = (0..PEOPLE)
        .map(|n| {
            let tally = tally.clone();
            tokio::spawn(async move {
                let mut line = Line::enter(addr, n, true, &tally).await;
                let pair = i32::try_from(n / 2).unwrap();
                let (x, y) = (24 + pair % 16, 20 + pair / 16);
                for text in [format!("::item scrip {PURSE}"), format!("::tele {x} {y}")] {
                    line.send(&ClientMessage::Say { text }).await;
                    sleep(Duration::from_millis(600)).await;
                }
                line.leave().await;
            })
        })
        .collect();
    for one in moved_in {
        one.await.unwrap();
    }
    server.stop().await;
    let (people, start) = in_the_books(&db).await;
    assert_eq!(people, PEOPLE);
    assert!(start >= PURSE * PEOPLE as u64, "only {start} handed out");

    let (cfg, collision) = realm(&db);
    let server = start_server(cfg, collision).await.unwrap();
    let addr = server.addr;
    let (began, ticks) = (Instant::now(), server.ticks_completed());
    let until = began + Duration::from_secs(seconds);
    let everyone: Vec<_> = (0..PEOPLE)
        .map(|n| tokio::spawn(live(addr, n, until, tally.clone())))
        .collect();
    let mut most = 0;
    while Instant::now() < until {
        most = most.max(server.player_count());
        sleep(Duration::from_millis(20)).await;
    }
    let ran = server.ticks_completed() - ticks;
    let due = u64::try_from(began.elapsed().as_millis()).unwrap() / shared::constants::TICK_MS;
    for one in everyone {
        one.await.unwrap();
    }
    let left = server.player_count();
    server.stop().await;
    let (people, end) = in_the_books(&db).await;

    let n = |count: &AtomicU64| count.load(Relaxed);
    println!(
        "{seconds} s: {} came in ({} by the queue), {} lines cut, {} taken over, {} left; {} trade ends done, {} called off; \
         at most {most} at once; {ran} of {due} ticks; {start} Scrip before, {end} after",
        n(&tally.entered),
        n(&tally.queued),
        n(&tally.cut),
        n(&tally.taken_over),
        n(&tally.left),
        n(&tally.trades),
        n(&tally.called_off),
    );
    assert_eq!(left, 0, "somebody is still in the world");
    assert_eq!(people, PEOPLE);
    assert_eq!(end, start, "money was made or lost");
    assert!(most <= PLACES, "{most} in a world for {PLACES}");
    assert!(n(&tally.trades) > 0 && n(&tally.queued) > 0 && n(&tally.taken_over) > 0);
}
