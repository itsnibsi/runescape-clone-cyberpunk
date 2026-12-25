//! Login and persistence over real sockets and real database files: characters keep their place across logout,
//! graceful restarts and a killed process, and bad saves or names are handled without harm.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use server::net::{RunningServer, ServerConfig, start_server};
use server::persist::{SqliteStore, backup};
use server::world::demo::demo_map;
use shared::coords::TileCoord;
use shared::protocol::{
    ClientMessage, EntityKind, ExchangeOffer, FrameBuffer, Hello, LoginRejection, LoginReply,
    PROTOCOL_VERSION, ServerMessage, decode, encode_frame,
};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

const SPAWN: TileCoord = TileCoord::new(32, 32, 0);
const WAIT: Duration = Duration::from_secs(10);

fn config(db: &Path) -> ServerConfig {
    ServerConfig {
        tick_interval: Duration::from_millis(5),
        db_path: db.to_path_buf(),
        ..ServerConfig::default()
    }
}

async fn start(db: &Path) -> RunningServer {
    start_server(config(db), demo_map())
        .await
        .expect("server starts")
}

struct Client {
    stream: TcpStream,
    fb: FrameBuffer,
}

impl Client {
    async fn connect(addr: SocketAddr) -> Client {
        let stream = TcpStream::connect(addr).await.expect("connect");
        stream.set_nodelay(true).unwrap();
        Client {
            stream,
            fb: FrameBuffer::new(),
        }
    }

    async fn send(&mut self, msg: &ClientMessage) {
        let _ = self.stream.write_all(&encode_frame(msg).unwrap()).await;
    }

    async fn recv(&mut self) -> Option<ServerMessage> {
        timeout(WAIT, async {
            loop {
                if let Some(frame) = self.fb.next_frame().expect("valid frame") {
                    return Some(decode(&frame).expect("valid message"));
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

    async fn expect_closed(&mut self) {
        while self.recv().await.is_some() {}
    }

    async fn hello(&mut self) {
        self.send(&ClientMessage::Hello(Hello {
            protocol_version: PROTOCOL_VERSION,
            client_name: "test".into(),
        }))
        .await;
        assert!(matches!(
            self.recv().await,
            Some(ServerMessage::HelloReply(_))
        ));
    }

    /// Hello, then Login; returns the server's verdict.
    async fn login(&mut self, name: &str) -> LoginReply {
        self.hello().await;
        self.send(&ClientMessage::Login { name: name.into() }).await;
        match self.recv().await {
            Some(ServerMessage::LoginReply(r)) => r,
            other => panic!("expected LoginReply, got {other:?}"),
        }
    }

    /// Log in and wait for `Welcome`: `(player_id, position)`.
    async fn enter(&mut self, name: &str) -> (u32, TileCoord) {
        let reply = self.login(name).await;
        assert!(matches!(reply, LoginReply::Accepted { .. }), "{reply:?}");
        match self.recv().await {
            Some(ServerMessage::Welcome {
                player_id,
                position,
                ..
            }) => (player_id, position),
            other => panic!("expected Welcome, got {other:?}"),
        }
    }

    /// Walk to `(x, 32)` and wait until the server reports the arrival.
    async fn walk_to(&mut self, id: u32, x: i32, from: i32) {
        self.walk(id, x, 32, (x - from).unsigned_abs() as usize)
            .await;
    }

    /// Walk to `(x, y)` and wait until the server has reported `steps` tiles of it.
    async fn walk(&mut self, id: u32, x: i32, y: i32, steps: usize) {
        self.send(&ClientMessage::WalkTo { x, y, run: false }).await;
        let mut left = steps;
        while left > 0 {
            match self.recv().await {
                Some(ServerMessage::Sync { moves, .. }) => {
                    left -= moves
                        .iter()
                        .filter(|m| m.id == id)
                        .map(|m| m.steps.len())
                        .sum::<usize>();
                }
                Some(
                    ServerMessage::Visibility { .. }
                    | ServerMessage::Health { .. }
                    | ServerMessage::Charge { .. }
                    | ServerMessage::Vars { .. }
                    | ServerMessage::GroundItems { .. },
                ) => {}
                other => panic!("while walking got {other:?}"),
            }
        }
    }
}

/// Log in, retrying while the previous session of the same character is still being wound down.
async fn enter_when_free(addr: SocketAddr, name: &str) -> (Client, u32, TileCoord) {
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        let mut c = Client::connect(addr).await;
        match c.login(name).await {
            LoginReply::Accepted { .. } => match c.recv().await {
                Some(ServerMessage::Welcome {
                    player_id,
                    position,
                    ..
                }) => return (c, player_id, position),
                other => panic!("expected Welcome, got {other:?}"),
            },
            LoginReply::Rejected(LoginRejection::AlreadyLoggedIn)
                if tokio::time::Instant::now() < deadline =>
            {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            other => panic!("login failed: {other:?}"),
        }
    }
}

fn db_in(dir: &tempfile::TempDir) -> PathBuf {
    dir.path().join("game.db")
}

/// Edit the one saved character in place: what a hand-edited save looks like.
async fn edit_saved(store: &SqliteStore, edit: impl FnOnce(&mut serde_json::Value)) {
    let (data,): (String,) = sqlx::query_as("SELECT data FROM characters")
        .fetch_one(store.pool())
        .await
        .unwrap();
    let mut saved: serde_json::Value = serde_json::from_str(&data).unwrap();
    edit(&mut saved);
    sqlx::query("UPDATE characters SET data = ?")
        .bind(saved.to_string())
        .execute(store.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn login_then_welcome_at_spawn_for_a_new_character() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&db_in(&dir)).await;
    let mut c = Client::connect(server.addr).await;
    assert_eq!(c.enter("Mara Voss").await, (1, SPAWN));
    server.stop().await;
}

#[tokio::test]
async fn login_before_hello_closes_the_connection() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&db_in(&dir)).await;
    let mut c = Client::connect(server.addr).await;
    c.send(&ClientMessage::Login {
        name: "Bob Smith".into(),
    })
    .await;
    c.expect_closed().await;
    assert_eq!(server.player_count(), 0);
    server.stop().await;
}

#[tokio::test]
async fn walkto_before_login_closes_the_connection() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&db_in(&dir)).await;
    let mut c = Client::connect(server.addr).await;
    c.hello().await;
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
async fn invalid_names_are_rejected_and_the_connection_closes() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&db_in(&dir)).await;
    let long = "x".repeat(17);
    let bad = [
        "",
        "ab",
        long.as_str(),
        "   ",
        "12345",
        "bo\u{0301}b",
        "Bob\n",
        "a'; DROP",
        "Ünï",
        "Bob😀",
    ];
    for name in bad {
        let mut c = Client::connect(server.addr).await;
        assert_eq!(
            c.login(name).await,
            LoginReply::Rejected(LoginRejection::InvalidName),
            "{name:?}"
        );
        c.expect_closed().await;
    }
    assert_eq!(server.player_count(), 0);
    server.stop().await;
}

#[tokio::test]
async fn the_same_character_cannot_be_online_twice() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&db_in(&dir)).await;
    let mut first = Client::connect(server.addr).await;
    first.enter("Bob Smith").await;
    for variant in ["Bob Smith", "bob_smith", "BOB-SMITH"] {
        let mut second = Client::connect(server.addr).await;
        assert_eq!(
            second.login(variant).await,
            LoginReply::Rejected(LoginRejection::AlreadyLoggedIn),
            "{variant}"
        );
        second.expect_closed().await;
    }
    assert_eq!(server.player_count(), 1);
    server.stop().await;
}

#[tokio::test]
async fn two_simultaneous_logins_have_exactly_one_winner() {
    for round in 0..20 {
        let dir = tempfile::tempdir().unwrap();
        let server = start(&db_in(&dir)).await;
        let name = format!("Racer {round}");
        let addr = server.addr;
        let attempt = |name: String| async move {
            let mut c = Client::connect(addr).await;
            let verdict = c.login(&name).await;
            (verdict, c)
        };
        let ((a, _ca), (b, _cb)) = tokio::join!(attempt(name.clone()), attempt(name));
        let accepted = [a.clone(), b.clone()]
            .iter()
            .filter(|v| matches!(v, LoginReply::Accepted { .. }))
            .count();
        assert_eq!(accepted, 1, "round {round}: {a:?} / {b:?}");
        server.stop().await;
    }
}

#[tokio::test]
async fn position_survives_logout_and_immediate_relogin() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&db_in(&dir)).await;
    let mut c = Client::connect(server.addr).await;
    let (id, _) = c.enter("Bob Smith").await;
    c.walk_to(id, 36, 32).await;
    drop(c);
    // Whenever the relogin is accepted, it must see the position the character left at, never a stale one.
    let (mut c, id, position) = enter_when_free(server.addr, "bob smith").await;
    assert_eq!(position, TileCoord::new(36, 32, 0));
    c.walk_to(id, 33, 36).await;
    drop(c);
    let (_c, _, position) = enter_when_free(server.addr, "Bob Smith").await;
    assert_eq!(position, TileCoord::new(33, 32, 0));
    server.stop().await;
}

#[tokio::test]
async fn position_survives_a_graceful_restart() {
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);
    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    let (id, _) = c.enter("Mara Voss").await;
    c.walk_to(id, 35, 32).await;
    // Still connected when the server stops: shutdown saves everyone in the world.
    server.stop().await;
    drop(c);

    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    assert_eq!(c.enter("Mara Voss").await.1, TileCoord::new(35, 32, 0));
    server.stop().await;
}

#[tokio::test]
async fn names_are_visible_to_other_players() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(&db_in(&dir)).await;
    let mut a = Client::connect(server.addr).await;
    a.enter("Alice").await;
    let mut b = Client::connect(server.addr).await;
    b.enter("Bob Smith").await;
    let seen = loop {
        match a.recv().await {
            Some(ServerMessage::Visibility { entered, .. }) if !entered.is_empty() => {
                break entered;
            }
            Some(_) => {}
            None => panic!("closed"),
        }
    };
    assert_eq!(
        seen[0].kind,
        EntityKind::Player {
            name: "Bob Smith".into()
        }
    );
    server.stop().await;
}

#[tokio::test]
async fn corrupt_character_row_refuses_login_and_leaves_the_row_alone() {
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);
    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    c.enter("Bob Smith").await;
    server.stop().await;
    drop(c);

    let store = SqliteStore::open(&db).await.unwrap();
    sqlx::query("UPDATE characters SET data = '{this is not json'")
        .execute(store.pool())
        .await
        .unwrap();
    let before: (String, i64) = sqlx::query_as("SELECT data, updated_at FROM characters")
        .fetch_one(store.pool())
        .await
        .unwrap();
    store.pool().close().await;

    let server = start(&db).await;
    for _ in 0..2 {
        let mut c = Client::connect(server.addr).await;
        assert_eq!(
            c.login("Bob Smith").await,
            LoginReply::Rejected(LoginRejection::DataUnreadable)
        );
        c.expect_closed().await;
    }
    server.stop().await;

    let store = SqliteStore::open(&db).await.unwrap();
    let after: (String, i64) = sqlx::query_as("SELECT data, updated_at FROM characters")
        .fetch_one(store.pool())
        .await
        .unwrap();
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM characters")
        .fetch_one(store.pool())
        .await
        .unwrap();
    assert_eq!(after, before, "the unreadable row was not touched");
    assert_eq!(count, 1, "no replacement character was created");
}

#[tokio::test]
async fn blocked_saved_position_falls_back_to_the_spawn() {
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);
    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    c.enter("Bob Smith").await;
    server.stop().await;
    drop(c);

    let store = SqliteStore::open(&db).await.unwrap();
    // The demo map has a fence on x = 40, y 28..=36.
    edit_saved(&store, |saved| {
        saved["position"] = serde_json::json!({"x": 40, "y": 30, "plane": 0});
    })
    .await;
    store.pool().close().await;

    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    assert_eq!(c.enter("Bob Smith").await.1, SPAWN);
    server.stop().await;
}

#[tokio::test]
async fn worn_items_are_there_at_the_next_login() {
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);
    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    c.enter("Bob Smith").await;
    server.stop().await;
    drop(c);

    let store = SqliteStore::open(&db).await.unwrap();
    edit_saved(&store, |saved| {
        saved["worn"] = serde_json::json!([{"slot": 5, "item": 7, "count": 1}]);
    })
    .await;
    store.pool().close().await;

    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    c.enter("Bob Smith").await;
    let items = loop {
        match c.recv().await {
            Some(ServerMessage::Equipment { items }) => break items,
            Some(_) => {}
            None => panic!("never told what we wear"),
        }
    };
    assert_eq!(
        items.iter().map(|s| (s.slot, s.item)).collect::<Vec<_>>(),
        [(5, 7)]
    );
    server.stop().await;
}

#[tokio::test]
async fn banked_items_survive_a_login_and_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);
    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    c.enter("Bob Smith").await;
    server.stop().await;
    drop(c);

    let store = SqliteStore::open(&db).await.unwrap();
    edit_saved(&store, |saved| {
        saved["bank"] = serde_json::json!([{"slot": 0, "item": 7, "count": 40}]);
    })
    .await;
    store.pool().close().await;

    // In and out again, so that what is read back has been through a save.
    for _ in 0..2 {
        let server = start(&db).await;
        let mut c = Client::connect(server.addr).await;
        c.enter("Bob Smith").await;
        server.stop().await;
    }
    let store = SqliteStore::open(&db).await.unwrap();
    let (data,): (String,) = sqlx::query_as("SELECT data FROM characters")
        .fetch_one(store.pool())
        .await
        .unwrap();
    assert!(
        data.contains(r#""bank":[{"slot":0,"item":7,"count":40}]"#),
        "{data}"
    );
}

#[tokio::test]
async fn unwritable_database_path_fails_startup_clearly() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("missing_dir").join("game.db");
    let err = start_server(config(&db), demo_map())
        .await
        .err()
        .expect("must not start");
    assert!(err.to_string().contains("missing_dir"), "{err}");
}

/// With `arrivals`, a new character rides in on the cart; without, it stands at the spawn.
fn spawn_with(db: &Path, arrivals: bool) -> (std::process::Child, SocketAddr) {
    spawn_server(db, arrivals, false)
}

/// The same, with `dev` for `::` commands.
fn spawn_server(db: &Path, arrivals: bool, dev: bool) -> (std::process::Child, SocketAddr) {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    let mut command = Command::new(env!("CARGO_BIN_EXE_server"));
    if arrivals {
        command.env_remove("SKIP_ARRIVAL");
    } else {
        command.env("SKIP_ARRIVAL", "1");
    }
    let mut child = command
        .args(["--port", "0", "--autosave-ticks", "3"])
        // If an assertion fails, the pipe closes with the test and the server goes too, instead of living on and
        // holding the test run's output open.
        .arg("--exit-on-stdin-close")
        .args(dev.then_some("--dev"))
        .stdin(Stdio::piped())
        .args([
            "--content",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../content"),
        ])
        .arg("--db")
        .arg(db)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn server");
    let mut line = String::new();
    BufReader::new(child.stdout.as_mut().unwrap())
        .read_line(&mut line)
        .unwrap();
    let addr = line
        .trim()
        .strip_prefix("LISTENING ")
        .unwrap_or_else(|| panic!("unexpected first line {line:?}"))
        .parse()
        .unwrap();
    (child, addr)
}

#[tokio::test]
async fn only_the_first_login_comes_in_on_the_cart() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("game.db");
    let junction = shared::anchors::find("junction").unwrap().tile();
    let (mut child, addr) = spawn_with(&db, true);
    let mut c = Client::connect(addr).await;
    let (_, start) = c.enter("Ada Newcomer").await;
    assert!(start.x < junction.x - 40, "{start:?}");
    drop(c);
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let mut c = Client::connect(addr).await;
    let (_, again) = c.enter("Ada Newcomer").await;
    assert!((again.x - junction.x).abs() < 30, "{again:?}");
    child.kill().ok();
    child.wait().ok();
}

#[test]
fn autosave_bounds_loss_when_the_process_is_killed() {
    use std::process::Child;

    fn spawn(db: &Path) -> (Child, SocketAddr) {
        spawn_with(db, false)
    }

    let rt = tokio::runtime::Runtime::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);

    let (mut child, addr) = spawn(&db);
    rt.block_on(async {
        let mut c = Client::connect(addr).await;
        let (id, start) = c.enter("Bob Smith").await;
        c.walk(id, start.x + 3, start.y, 3).await;
        // A few autosave intervals (3 ticks = 0.3 s each), then the process dies without any chance to save.
        tokio::time::sleep(Duration::from_millis(4500)).await;
    });
    child.kill().expect("kill -9 equivalent");
    child.wait().unwrap();

    let (mut child, addr) = spawn(&db);
    let position = rt.block_on(async {
        let mut c = Client::connect(addr).await;
        c.enter("Bob Smith").await.1
    });
    child.kill().unwrap();
    child.wait().unwrap();
    let start = shared::anchors::find("junction").unwrap().tile();
    assert_eq!(position, TileCoord::new(start.x + 3, start.y, 0));

    // The database must still open cleanly after the kill.
    rt.block_on(async {
        let store = SqliteStore::open(&db).await.unwrap();
        let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM characters")
            .fetch_one(store.pool())
            .await
            .unwrap();
        assert_eq!(n, 1);
    });
}

/// The ids of the shipped content (`content/ids.lock`).
const COPPER_WIRE: u32 = 4;
const EXCHANGE_CLERK: u32 = 258;

impl Client {
    async fn say(&mut self, text: &str) {
        self.send(&ClientMessage::Say { text: text.into() }).await;
    }

    /// Read on until `wanted` makes something of a message.
    async fn until<T>(&mut self, wanted: impl Fn(&ServerMessage) -> Option<T>) -> T {
        loop {
            let msg = self.recv().await.expect("the server is still there");
            if let Some(found) = wanted(&msg) {
                return found;
            }
        }
    }

    /// Come in with `things`, go to the Exchange's clerk and open the window: the offers in it.
    async fn at_the_exchange(&mut self, name: &str, things: &str) -> Vec<ExchangeOffer> {
        self.enter(name).await;
        if !things.is_empty() {
            self.say(things).await;
        }
        self.say("::tele 53 34").await;
        let clerk = self
            .until(|m| match m {
                ServerMessage::Visibility { entered, .. } => entered
                    .iter()
                    .find(|e| {
                        e.kind
                            == EntityKind::Npc {
                                npc: EXCHANGE_CLERK,
                            }
                    })
                    .map(|e| e.id),
                _ => None,
            })
            .await;
        self.send(&ClientMessage::InteractNpc {
            entity: clerk,
            option: 0,
            run: false,
        })
        .await;
        self.until(|m| match m {
            ServerMessage::ExchangeOpened { offers, .. } => Some(offers.clone()),
            _ => None,
        })
        .await
    }

    async fn offers_once(
        &mut self,
        ready: impl Fn(&[ExchangeOffer]) -> bool,
    ) -> Vec<ExchangeOffer> {
        self.until(|m| match m {
            ServerMessage::Exchange { offers } if ready(offers) => Some(offers.clone()),
            _ => None,
        })
        .await
    }

    async fn place(&mut self, buying: bool, price: u32) {
        self.send(&ClientMessage::ExchangePlace {
            slot: 0,
            buying,
            item: COPPER_WIRE,
            amount: 1,
            price,
        })
        .await;
    }
}

/// An offer outlives the process, sells to somebody else after it, and what it earned outlives the next one.
#[test]
fn an_offer_at_the_exchange_outlives_two_killed_servers() {
    // Long enough for a queued save to be written; the process gets no chance to do it on the way out.
    const WRITTEN: Duration = Duration::from_millis(1500);
    let rt = tokio::runtime::Runtime::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);
    let kill = |mut child: std::process::Child| {
        child.kill().expect("kill -9 equivalent");
        child.wait().unwrap();
    };

    let (child, addr) = spawn_server(&db, false, true);
    rt.block_on(async {
        let mut seller = Client::connect(addr).await;
        let offers = seller
            .at_the_exchange("Ann Seller", "::item copper_wire")
            .await;
        assert!(offers.is_empty());
        seller.place(false, 100).await;
        assert_eq!(seller.offers_once(|o| !o.is_empty()).await[0].traded, 0);
        tokio::time::sleep(WRITTEN).await;
    });
    kill(child);

    let (child, addr) = spawn_server(&db, false, true);
    rt.block_on(async {
        let mut buyer = Client::connect(addr).await;
        let offers = buyer.at_the_exchange("Bob Buyer", "::item scrip 120").await;
        assert!(offers.is_empty(), "the seller's are the seller's");
        buyer.place(true, 120).await;
        let got = buyer.offers_once(|o| o.iter().any(|o| o.traded == 1)).await[0];
        assert_eq!((got.items, got.scrip), (1, 20), "the wire, and the change");
        tokio::time::sleep(WRITTEN).await;
    });
    kill(child);

    let (child, addr) = spawn_server(&db, false, true);
    rt.block_on(async {
        let mut seller = Client::connect(addr).await;
        let offers = seller.at_the_exchange("Ann Seller", "").await;
        let sold = offers[0];
        assert_eq!(
            (sold.traded, sold.items, sold.scrip),
            (1, 0, 99),
            "less the tax"
        );
        seller
            .send(&ClientMessage::ExchangeCollect { slot: 0 })
            .await;
        assert!(seller.offers_once(|_| true).await.is_empty());
        let mut buyer = Client::connect(addr).await;
        let offers = buyer.at_the_exchange("Bob Buyer", "").await;
        assert_eq!((offers[0].items, offers[0].scrip), (1, 20));
    });
    kill(child);
}

#[tokio::test]
async fn a_restored_backup_brings_back_the_characters_as_they_were() {
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);

    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    let (id, start_at) = c.enter("Ann Old").await;
    c.walk_to(id, start_at.x + 3, start_at.x).await;
    drop(c);
    server.stop().await;
    let made = backup::back_up(&db, 1_798_162_200).await.expect("backup");

    // Ann moves on, and somebody new arrives.
    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    let (id, at) = c.enter("Ann Old").await;
    c.walk_to(id, at.x + 4, at.x).await;
    let mut late = Client::connect(server.addr).await;
    late.enter("Bo Late").await;
    drop((c, late));
    server.stop().await;

    backup::restore(&db, &made, 1_798_162_200)
        .await
        .expect("restore");

    let server = start(&db).await;
    let mut c = Client::connect(server.addr).await;
    let (_, again) = c.enter("Ann Old").await;
    assert_eq!(again.x, start_at.x + 3);
    server.stop().await;
    let store = SqliteStore::open(&db).await.unwrap();
    let (late,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM accounts WHERE username_key = 'bo late'")
            .fetch_one(store.pool())
            .await
            .unwrap();
    assert_eq!(late, 0);
}

/// The binary on `db` with what `more` adds, once it listens.
fn spawn_binary(db: &Path, more: &[&str]) -> std::process::Child {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    let mut child = binary(db)
        .args(["--port", "0", "--exit-on-stdin-close"])
        .args(more)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn server");
    let mut line = String::new();
    BufReader::new(child.stdout.as_mut().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(line.starts_with("LISTENING "), "{line:?}");
    child
}

fn binary(db: &Path) -> std::process::Command {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_server"));
    command
        .args([
            "--content",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../content"),
        ])
        .arg("--db")
        .arg(db)
        .stderr(std::process::Stdio::null());
    command
}

/// Close its stdin, which is how it is told to stop, and wait.
fn stop(mut child: std::process::Child) {
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());
}

fn files(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn an_online_server_backs_up_as_it_stops_and_cannot_be_restored_over() {
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);
    let server = spawn_binary(&db, &["--online"]);
    let restore = |from: &Path| {
        binary(&db)
            .arg("--restore")
            .arg(from)
            .status()
            .unwrap()
            .success()
    };
    stop(server);
    let backups = dir.path().join("backups");
    let made = files(&backups);
    assert_eq!(made.len(), 1, "{made:?}");
    let made = backups.join(&made[0]);

    let server = spawn_binary(&db, &["--online"]);
    assert!(!restore(&made), "restored over a running server");
    // Nor will a second server share the database.
    let second = binary(&db)
        .args(["--online", "--port", "0", "--exit-on-stdin-close"])
        .stdin(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(!second.success());
    assert!(
        !files(dir.path())
            .iter()
            .any(|f| f.contains("before-restore"))
    );
    stop(server);
    assert!(restore(&made));
    assert!(
        files(dir.path())
            .iter()
            .any(|f| f.contains("before-restore"))
    );
}

#[test]
fn a_server_for_one_player_makes_no_backups_and_no_lock() {
    let dir = tempfile::tempdir().unwrap();
    let db = db_in(&dir);
    stop(spawn_binary(&db, &[]));
    let left = files(dir.path());
    let name = db.file_name().unwrap().to_str().unwrap();
    assert!(left.iter().all(|f| f.starts_with(name)), "{left:?}");
    assert!(!left.iter().any(|f| f.ends_with(".lock")), "{left:?}");
}
