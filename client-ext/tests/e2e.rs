//! The client session against the real server (in-process, real TCP), and the local server launcher.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use client_ext::session::launcher::{LaunchError, LocalServer, StopOutcome};
use client_ext::session::{ClientEvent, ConnectOptions, DisconnectCause, Session, SessionError};
use server::net::{RunningServer, ServerConfig, start_server};
use server::script::{ScriptHost, read_sources};
use server::world::demo::demo_map;
use server::world::scene::{ItemInfo, Scene, SceneNpc};
use shared::content::Content;
use shared::coords::TileCoord;
use shared::inventory::SlotItem;
use shared::protocol::{
    DisconnectReason, EntityKind, LoginRejection, PROTOCOL_VERSION, TradeStage,
};
use std::net::{SocketAddr, TcpListener};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;

const WAIT: Duration = Duration::from_secs(5);

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

/// The real server on its own tokio runtime, so the tests themselves can use plain blocking code.
struct TestServer {
    rt: Runtime,
    server: Option<RunningServer>,
}

impl TestServer {
    fn start() -> Self {
        Self::start_with(ServerConfig {
            tick_interval: Duration::from_millis(5),
            ..ServerConfig::default()
        })
    }

    fn start_with(cfg: ServerConfig) -> Self {
        let rt = Runtime::new().unwrap();
        let server = rt.block_on(start_server(cfg, demo_map())).unwrap();
        TestServer {
            rt,
            server: Some(server),
        }
    }

    fn addr(&self) -> SocketAddr {
        self.server.as_ref().unwrap().addr
    }

    fn stop(&mut self) {
        if let Some(s) = self.server.take() {
            self.rt.block_on(s.stop());
        }
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// A session plus everything it has reported so far.
struct Client {
    session: Session,
    log: Vec<ClientEvent>,
}

impl Client {
    /// Log in as a fresh, unique character.
    fn connect(addr: SocketAddr) -> Client {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let name = format!("Tester {}", NEXT.fetch_add(1, Ordering::Relaxed));
        Self::connect_as(addr, &name)
    }

    fn connect_as(addr: SocketAddr, name: &str) -> Client {
        Client {
            session: Session::connect(addr, name).expect("connect"),
            log: Vec::new(),
        }
    }

    /// Poll until `cond` holds over the whole log; panics after 5 s.
    fn wait(&mut self, what: &str, cond: impl Fn(&[ClientEvent]) -> bool) {
        let deadline = Instant::now() + WAIT;
        loop {
            self.log.extend(self.session.poll());
            if cond(&self.log) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for: {what}\nlog: {:#?}",
                self.log
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn welcomed(&mut self) -> u32 {
        self.wait("welcome", |l| {
            l.iter().any(|e| matches!(e, ClientEvent::Welcome { .. }))
        });
        self.log
            .iter()
            .find_map(|e| match e {
                ClientEvent::Welcome { player_id, .. } => Some(*player_id),
                _ => None,
            })
            .unwrap()
    }
}

/// Tiles reported for `id` across all `Moved` events, in order.
fn tiles_of(log: &[ClientEvent], id: u32) -> Vec<TileCoord> {
    log.iter()
        .filter_map(|e| match e {
            ClientEvent::Moved { moves, .. } => Some(moves),
            _ => None,
        })
        .flatten()
        .filter(|m| m.id == id)
        .flat_map(|m| m.steps.iter().copied())
        .collect()
}

fn entered_ids(log: &[ClientEvent]) -> Vec<u32> {
    log.iter()
        .filter_map(|e| match e {
            ClientEvent::Entered { entities, .. } => Some(entities.iter().map(|s| s.id)),
            _ => None,
        })
        .flatten()
        .collect()
}

fn left_ids(log: &[ClientEvent]) -> Vec<u32> {
    log.iter()
        .filter_map(|e| match e {
            ClientEvent::Left { ids, .. } => Some(ids.iter().copied()),
            _ => None,
        })
        .flatten()
        .collect()
}

fn disconnects(log: &[ClientEvent]) -> Vec<&DisconnectCause> {
    log.iter()
        .filter_map(|e| match e {
            ClientEvent::Disconnected(c) => Some(c),
            _ => None,
        })
        .collect()
}

// ---- session ----

#[test]
fn connect_receives_welcome() {
    let server = TestServer::start();
    let mut c = Client::connect(server.addr());
    let id = c.welcomed();
    assert_eq!(id, 1);
    assert!(matches!(
        c.log[0],
        ClientEvent::Welcome { player_id: 1, position, .. } if position == t(32, 32)
    ));
}

#[test]
fn what_one_client_says_both_receive_with_the_name() {
    let server = TestServer::start();
    let mut a = Client::connect_as(server.addr(), "Talker");
    let a_id = a.welcomed();
    let mut b = Client::connect_as(server.addr(), "Listener");
    let b_id = b.welcomed();
    a.wait("seeing each other", |l| entered_ids(l).contains(&b_id));
    a.session.say("anyone selling scrap?");
    let wanted = ClientEvent::Chat {
        speaker: a_id,
        name: "Talker".into(),
        text: "anyone selling scrap?".into(),
    };
    a.wait("own line", |l| l.contains(&wanted));
    b.wait("their line", |l| l.contains(&wanted));
}

#[test]
fn an_item_is_given_dropped_and_picked_up_again() {
    let mut cfg = ServerConfig {
        tick_interval: Duration::from_millis(5),
        ..ServerConfig::default()
    };
    cfg.world.dev = true;
    cfg.scene.items.insert(
        3,
        ItemInfo {
            name: "scrap_steel".into(),
            stackable: false,
            weight_g: 900,
            wear: None,
            value: 0,
            tradeable: true,
            gear: None,
            heal: 0,
            implant: None,
            charge: 0,
        },
    );
    let server = TestServer::start_with(cfg);
    let mut c = Client::connect(server.addr());
    c.welcomed();
    c.session.say("::item scrap_steel");
    let carried = |l: &[ClientEvent]| {
        l.iter().rev().find_map(|e| match e {
            ClientEvent::Inventory(items) => Some(items.len()),
            _ => None,
        })
    };
    c.wait("the item", |l| carried(l) == Some(1));
    c.session.move_item(0, 5);
    c.wait("the move", |l| {
        l.iter()
            .any(|e| matches!(e, ClientEvent::Inventory(i) if i[0].slot == 5))
    });
    c.session.drop_item(5);
    let lying = |l: &[ClientEvent]| {
        l.iter().find_map(|e| match e {
            ClientEvent::Ground { added, .. } => added.first().copied(),
            _ => None,
        })
    };
    c.wait("it on the ground", |l| lying(l).is_some());
    let item = lying(&c.log).unwrap();
    c.session.pick_up(item.id, false);
    c.wait("it back", |l| {
        carried(l) == Some(1)
            && l.iter().any(
                |e| matches!(e, ClientEvent::Ground { removed, .. } if removed.contains(&item.id)),
            )
    });
}

#[test]
fn carried_items_survive_a_server_restart() {
    let db = std::env::temp_dir().join(format!("items-restart-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db);
    let config = || {
        let mut cfg = ServerConfig {
            tick_interval: Duration::from_millis(5),
            db_path: db.clone(),
            ..ServerConfig::default()
        };
        cfg.world.dev = true;
        let info = ItemInfo {
            name: "scrip".into(),
            stackable: true,
            weight_g: 0,
            wear: None,
            value: 0,
            tradeable: true,
            gear: None,
            heal: 0,
            implant: None,
            charge: 0,
        };
        cfg.scene.items.insert(4, info);
        cfg
    };
    let carried = |l: &[ClientEvent]| {
        l.iter().find_map(|e| match e {
            ClientEvent::Inventory(items) => Some(items.clone()),
            _ => None,
        })
    };
    {
        let server = TestServer::start_with(config());
        let mut c = Client::connect_as(server.addr(), "Keeper");
        c.welcomed();
        c.session.say("::item scrip 7");
        c.wait("the scrip", |l| carried(l).is_some());
    }
    {
        let server = TestServer::start_with(config());
        let mut c = Client::connect_as(server.addr(), "Keeper");
        c.wait("the scrip again", |l| carried(l).is_some());
        let items = carried(&c.log).unwrap();
        assert_eq!((items[0].item, items[0].count), (4, 7));
    }
    let _ = std::fs::remove_file(&db);
}

#[test]
fn gear_is_seen_by_others_and_survives_a_server_restart() {
    let db = std::env::temp_dir().join(format!("gear-restart-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db);
    let config = || {
        let mut cfg = ServerConfig {
            tick_interval: Duration::from_millis(5),
            db_path: db.clone(),
            ..ServerConfig::default()
        };
        cfg.world.dev = true;
        let info = ItemInfo {
            name: "hard_hat".into(),
            stackable: false,
            weight_g: 400,
            wear: Some(
                shared::containers::Layout::shipped()
                    .gear_slot("head")
                    .unwrap(),
            ),
            value: 0,
            tradeable: true,
            gear: None,
            heal: 0,
            implant: None,
            charge: 0,
        };
        cfg.scene.items.insert(6, info);
        cfg
    };
    let worn = |l: &[ClientEvent]| {
        l.iter().rev().find_map(|e| match e {
            ClientEvent::Equipment(items) => Some(items.clone()),
            _ => None,
        })
    };
    {
        let server = TestServer::start_with(config());
        let mut c = Client::connect_as(server.addr(), "Wearer");
        c.welcomed();
        c.session.say("::item hard_hat");
        c.wait("the hat", |l| {
            l.iter().any(|e| matches!(e, ClientEvent::Inventory(_)))
        });
        c.session.equip(0);
        c.wait("it worn", |l| worn(l).is_some_and(|w| w.len() == 1));
        let mut other = Client::connect_as(server.addr(), "Onlooker");
        other.wait("their hat", |l| {
            l.iter()
                .any(|e| matches!(e, ClientEvent::Appearance { worn, .. } if worn == &[6]))
        });
        c.session.unequip(0);
        other.wait("it gone", |l| {
            l.iter()
                .any(|e| matches!(e, ClientEvent::Appearance { worn, .. } if worn.is_empty()))
        });
        // Until the wearer has heard it too, the last thing they heard is still "worn", and the wait below would pass
        // before the server has put the hat back on.
        c.wait("it off", |l| worn(l).is_some_and(|w| w.is_empty()));
        c.session.equip(0);
        c.wait("it worn again", |l| worn(l).is_some_and(|w| w.len() == 1));
    }
    {
        let server = TestServer::start_with(config());
        let mut c = Client::connect_as(server.addr(), "Wearer");
        c.wait("still dressed", |l| worn(l).is_some());
        assert_eq!(worn(&c.log).unwrap()[0].item, 6);
    }
    let _ = std::fs::remove_file(&db);
}

#[test]
fn walk_to_produces_moved_events_ending_at_the_target() {
    let server = TestServer::start();
    let mut c = Client::connect(server.addr());
    let id = c.welcomed();
    c.session.walk_to(t(37, 32), false);
    c.wait("5 steps", |l| tiles_of(l, id).len() >= 5);
    assert_eq!(
        tiles_of(&c.log, id),
        (33..=37).map(|x| t(x, 32)).collect::<Vec<_>>()
    );
}

#[test]
fn running_reports_each_tile_as_it_is_taken() {
    let server = TestServer::start();
    let mut c = Client::connect(server.addr());
    let id = c.welcomed();
    c.session.walk_to(t(36, 32), true);
    c.wait("4 steps", |l| tiles_of(l, id).len() >= 4);
    let per_event: Vec<usize> = c
        .log
        .iter()
        .filter_map(|e| match e {
            ClientEvent::Moved { moves, .. } => {
                moves.iter().find(|m| m.id == id).map(|m| m.steps.len())
            }
            _ => None,
        })
        .collect();
    assert_eq!(per_event, vec![1, 1, 1, 1]);
}

#[test]
fn two_sessions_see_each_other_enter_and_move() {
    let server = TestServer::start();
    let mut a = Client::connect(server.addr());
    let ida = a.welcomed();
    let mut b = Client::connect(server.addr());
    let idb = b.welcomed();
    a.wait("A sees B enter", |l| entered_ids(l) == vec![idb]);
    b.wait("B sees A enter", |l| entered_ids(l) == vec![ida]);
    a.session.walk_to(t(35, 32), false);
    b.wait("B sees A move", |l| tiles_of(l, ida).len() >= 3);
    assert_eq!(tiles_of(&b.log, ida), vec![t(33, 32), t(34, 32), t(35, 32)]);
    assert!(tiles_of(&b.log, idb).is_empty(), "B never moved");
}

#[test]
fn far_apart_sessions_are_dropped_from_view() {
    let server = TestServer::start();
    let mut a = Client::connect(server.addr());
    let ida = a.welcomed();
    let mut b = Client::connect(server.addr());
    let idb = b.welcomed();
    a.wait("A sees B", |l| entered_ids(l) == vec![idb]);
    a.session.walk_to(t(8, 32), true);
    b.session.walk_to(t(60, 32), true); // ending 52 tiles apart, past the interest radius
    a.wait("A loses B", |l| left_ids(l) == vec![idb]);
    b.wait("B loses A", |l| left_ids(l) == vec![ida]);
    // After the Left, A hears nothing more about B.
    let seen_before = tiles_of(&a.log, idb).len();
    b.wait("B arrives", |l| tiles_of(l, idb).len() >= 28);
    std::thread::sleep(Duration::from_millis(100));
    a.log.extend(a.session.poll());
    assert_eq!(tiles_of(&a.log, idb).len(), seen_before);
}

#[test]
fn server_stop_yields_exactly_one_disconnected_event() {
    let mut server = TestServer::start();
    let mut c = Client::connect(server.addr());
    c.welcomed();
    server.stop();
    c.wait("disconnected", |l| !disconnects(l).is_empty());
    std::thread::sleep(Duration::from_millis(200));
    c.log.extend(c.session.poll());
    assert_eq!(
        disconnects(&c.log),
        vec![&DisconnectCause::Server(DisconnectReason::ServerShutdown)]
    );
}

#[test]
fn walk_to_after_disconnect_is_harmless() {
    let mut server = TestServer::start();
    let mut c = Client::connect(server.addr());
    c.welcomed();
    server.stop();
    c.wait("disconnected", |l| !disconnects(l).is_empty());
    c.session.walk_to(t(40, 32), false);
    c.session.walk_to(t(41, 32), true);
    std::thread::sleep(Duration::from_millis(50));
    c.log.extend(c.session.poll());
    assert_eq!(disconnects(&c.log).len(), 1);
}

#[test]
fn connect_to_dead_port_errors_cleanly() {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let err = Session::connect(SocketAddr::from(([127, 0, 0, 1], port)), "test").err();
    assert!(matches!(err, Some(SessionError::Io(_))), "{err:?}");
}

#[test]
fn silent_server_times_out_the_handshake() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap(); // accepts in the kernel, never answers
    let opts = ConnectOptions {
        handshake_timeout: Duration::from_millis(200),
        ..ConnectOptions::default()
    };
    let started = Instant::now();
    let err = Session::connect_with(listener.local_addr().unwrap(), "test", opts).err();
    assert!(matches!(err, Some(SessionError::Timeout)), "{err:?}");
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[test]
fn version_mismatch_is_reported() {
    let server = TestServer::start();
    let opts = ConnectOptions {
        protocol_version: PROTOCOL_VERSION + 1,
        ..ConnectOptions::default()
    };
    let err = Session::connect_with(server.addr(), "test", opts).err();
    assert!(
        matches!(err, Some(SessionError::VersionMismatch { server_version }) if server_version == PROTOCOL_VERSION),
        "{err:?}"
    );
}

#[test]
fn poll_never_blocks() {
    let server = TestServer::start();
    let mut c = Client::connect(server.addr());
    let started = Instant::now();
    for _ in 0..5000 {
        c.log.extend(c.session.poll());
    }
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "{:?}",
        started.elapsed()
    );
}

// ---- local server launcher ----
//
// These re-run this test binary as a fake server (see `fake_server`), so they need neither the real server binary nor
// a dependency on it. The real binary's behaviour is covered by the server crate's tests and the Godot net smoke test.

/// Not a real test: when `LAST_NEON_FAKE_SERVER` is set, this process acts as a server stand-in.
#[test]
fn fake_server() {
    use std::io::{Read, Write};
    let Ok(mode) = std::env::var("LAST_NEON_FAKE_SERVER") else {
        return;
    };
    let announce = |line: &str| {
        // libtest has just printed "test fake_server ... " without a newline; start the line cleanly like a real server.
        println!(
            "
{line}"
        );
        std::io::stdout().flush().unwrap();
    };
    match mode.as_str() {
        "listen" => {
            announce("LISTENING 127.0.0.1:12345");
            let mut sink = [0u8; 64];
            while matches!(std::io::stdin().read(&mut sink), Ok(n) if n > 0) {}
            std::process::exit(0);
        }
        "ignore_stdin" => {
            announce("LISTENING 127.0.0.1:12345");
            std::thread::sleep(Duration::from_secs(60));
        }
        "silent" => std::thread::sleep(Duration::from_secs(60)),
        "exit_early" => std::process::exit(3),
        "bad_address" => {
            announce("LISTENING not-an-address");
            std::thread::sleep(Duration::from_secs(60));
        }
        other => panic!("unknown fake server mode {other}"),
    }
}

fn fake_command(mode: &str) -> Command {
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", "fake_server", "--nocapture", "--test-threads=1"])
        .env("LAST_NEON_FAKE_SERVER", mode);
    cmd
}

#[test]
fn launcher_reads_listening_line_and_stops_gracefully() {
    let server = LocalServer::start_command(fake_command("listen"), WAIT).unwrap();
    assert_eq!(server.addr(), SocketAddr::from(([127, 0, 0, 1], 12345)));
    assert_eq!(server.stop(WAIT), StopOutcome::Exited);
}

#[test]
fn launcher_kills_a_child_that_ignores_stdin() {
    let server = LocalServer::start_command(fake_command("ignore_stdin"), WAIT).unwrap();
    let started = Instant::now();
    assert_eq!(server.stop(Duration::from_millis(200)), StopOutcome::Killed);
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[test]
fn dropping_the_launcher_ends_the_child() {
    let server = LocalServer::start_command(fake_command("listen"), WAIT).unwrap();
    let started = Instant::now();
    drop(server); // closes stdin; the fake exits by itself, so no kill grace period is needed
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn launcher_times_out_when_nothing_is_printed() {
    let started = Instant::now();
    let err = LocalServer::start_command(fake_command("silent"), Duration::from_millis(500)).err();
    assert!(matches!(err, Some(LaunchError::Timeout)), "{err:?}");
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn launcher_reports_missing_binary() {
    let err = LocalServer::start(
        std::path::Path::new("definitely/not/here/server"),
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content"),
        std::path::Path::new(":memory:"),
        false,
        WAIT,
    )
    .err();
    assert!(matches!(err, Some(LaunchError::NotFound(_))), "{err:?}");
}

#[test]
fn launcher_names_a_missing_content_folder() {
    let err = LocalServer::start(
        std::path::Path::new("definitely/not/here/server"),
        std::path::Path::new("definitely/not/here/content"),
        std::path::Path::new(":memory:"),
        false,
        WAIT,
    )
    .err();
    assert!(
        matches!(err, Some(LaunchError::ContentNotFound(_))),
        "{err:?}"
    );
    let text = err.unwrap().to_string();
    assert!(text.contains("content"), "{text}");
}

#[test]
fn launcher_reports_child_exiting_early() {
    let err = LocalServer::start_command(fake_command("exit_early"), WAIT).err();
    assert!(
        matches!(err, Some(LaunchError::ExitedEarly(Some(3)))),
        "{err:?}"
    );
}

#[test]
fn launcher_rejects_a_garbage_address() {
    let err = LocalServer::start_command(fake_command("bad_address"), WAIT).err();
    assert!(matches!(err, Some(LaunchError::BadOutput(_))), "{err:?}");
}

#[test]
fn invalid_name_is_rejected_with_a_readable_message() {
    let server = TestServer::start();
    let err = Session::connect(server.addr(), "ab").err();
    assert!(
        matches!(
            err,
            Some(SessionError::LoginRejected(LoginRejection::InvalidName))
        ),
        "{err:?}"
    );
    let text = err.unwrap().to_string();
    assert!(text.contains("3-16"), "{text}");
}

#[test]
fn a_character_cannot_log_in_twice() {
    let server = TestServer::start();
    let mut first = Client::connect_as(server.addr(), "Bob Smith");
    first.welcomed();
    let err = Session::connect(server.addr(), "bob_smith").err();
    assert!(
        matches!(
            err,
            Some(SessionError::LoginRejected(LoginRejection::AlreadyLoggedIn))
        ),
        "{err:?}"
    );
}

#[test]
fn other_players_arrive_with_their_names() {
    let server = TestServer::start();
    let mut a = Client::connect_as(server.addr(), "Alice");
    a.welcomed();
    let mut b = Client::connect_as(server.addr(), "Bob Smith");
    b.welcomed();
    a.wait("Bob announced by name", |l| {
        l.iter().any(|e| {
            matches!(e, ClientEvent::Entered { entities, .. } if entities.iter().any(|x| x.kind == EntityKind::Player { name: "Bob Smith".into() }))
        })
    });
}

#[test]
fn a_client_with_other_maps_is_turned_away_with_a_clear_reason() {
    let server = TestServer::start();
    let with = |fingerprint| ConnectOptions {
        fingerprint,
        ..ConnectOptions::default()
    };
    // The test server's fingerprint is 0 (the default).
    let refused = Session::connect_with(server.addr(), "Mapless", with(Some(7)));
    let Err(error @ SessionError::MapsDiffer) = refused else {
        panic!("expected MapsDiffer");
    };
    assert!(error.to_string().contains("maps differ"), "{error}");
    assert!(Session::connect_with(server.addr(), "Same Maps", with(Some(0))).is_ok());
    assert!(Session::connect_with(server.addr(), "Not Checking", with(None)).is_ok());
}

#[test]
fn talking_to_an_npc_and_running_are_reported_to_the_client() {
    let rt = Runtime::new().unwrap();
    let scene = Scene {
        npcs: vec![SceneNpc {
            when: None,
            npc: 1,
            name: "Mara".into(),
            pos: t(35, 32),
            size: 1,
            options: vec!["Talk to".into()],
            life: server::world::scene::NpcLife {
                says: vec!["Mara is busy counting.".into()],
                ..Default::default()
            },
        }],
        ..Scene::default()
    };
    let cfg = ServerConfig {
        tick_interval: Duration::from_millis(5),
        scene,
        ..ServerConfig::default()
    };
    let server = rt.block_on(start_server(cfg, demo_map())).unwrap();
    let mut c = Client::connect(server.addr);
    c.welcomed();
    c.wait("Mara", |l| !entered_ids(l).is_empty());
    let mara = entered_ids(&c.log)[0];
    c.session.interact_npc(mara, 0, true);
    c.wait("an answer", |l| {
        l.contains(&ClientEvent::Message {
            text: "Mara is busy counting.".into(),
            speaker: Some(mara),
        })
    });
    rt.block_on(server.stop());
}

/// The shipped `item.scrip`: the shop script names the money by key.
const SCRIP: u32 = 3;

/// The scripts a server loads, which are what a shop answers with.
fn shipped_scripts() -> ScriptHost {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    ScriptHost::load(&read_sources(&root).unwrap(), &content).unwrap()
}

#[test]
fn buying_and_selling_at_a_shop() {
    let rt = Runtime::new().unwrap();
    let item = |name: &str, stackable, value| ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 0,
        wear: None,
        value,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    let scene = Scene {
        npcs: vec![SceneNpc {
            when: None,
            npc: 1,
            name: "Bel".into(),
            pos: t(35, 32),
            size: 1,
            options: vec!["Trade".into()],
            life: server::world::scene::NpcLife {
                shop: Some(9),
                ..Default::default()
            },
        }],
        items: [(SCRIP, item("scrip", true, 1)), (6, item("hat", false, 14))].into(),
        shops: [(9, vec![(6, 3)])].into(),
        currency: SCRIP,
        ..Scene::default()
    };
    let mut cfg = ServerConfig {
        tick_interval: Duration::from_millis(5),
        scene,
        scripts: Some(shipped_scripts()),
        ..ServerConfig::default()
    };
    cfg.world.dev = true;
    let server = rt.block_on(start_server(cfg, demo_map())).unwrap();
    let mut c = Client::connect(server.addr);
    c.welcomed();
    c.wait("Bel", |l| !entered_ids(l).is_empty());
    let bel = entered_ids(&c.log)[0];
    c.session.say("::item scrip 20");
    c.session.interact_npc(bel, 0, false);
    c.wait("the shop", |l| {
        l.iter()
            .any(|e| matches!(e, ClientEvent::ShopOpened { shop: 9, items } if items[0].count == 3))
    });
    c.session.buy(0, 6, 1);
    c.wait("one hat fewer", |l| {
        l.iter()
            .any(|e| matches!(e, ClientEvent::Shop(items) if items[0].count == 2))
    });
    let holds = |l: &[ClientEvent], item: u32, count: u32| {
        l.iter().rev().find_map(|e| match e {
            ClientEvent::Inventory(items) => {
                Some(items.iter().any(|s| s.item == item && s.count == count))
            }
            _ => None,
        }) == Some(true)
    };
    c.wait("the hat paid for", |l| holds(l, SCRIP, 6) && holds(l, 6, 1));
    c.session.sell(1, 6, 1);
    c.wait("the hat sold back", |l| holds(l, SCRIP, 13));
    // Walking off closes it.
    c.session.walk_to(t(30, 32), false);
    c.wait("it closed", |l| l.contains(&ClientEvent::ShopClosed));
    rt.block_on(server.stop());
}

/// The dev view's numbers: a ping comes back, bytes are counted both ways, and a dev server reports its tick time.
#[test]
fn two_clients_trade() {
    let item = |name: &str, stackable| ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 0,
        wear: None,
        value: 1,
        tradeable: true,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    let scene = Scene {
        items: [(SCRIP, item("scrip", true)), (6, item("hat", false))].into(),
        currency: SCRIP,
        ..Scene::default()
    };
    let mut cfg = ServerConfig {
        tick_interval: Duration::from_millis(5),
        scene,
        ..ServerConfig::default()
    };
    cfg.world.dev = true;
    let server = TestServer::start_with(cfg);
    let mut ann = Client::connect_as(server.addr(), "Ann Trader");
    let ann_id = ann.welcomed();
    let mut bo = Client::connect_as(server.addr(), "Bo Trader");
    let bo_id = bo.welcomed();
    let holds = |l: &[ClientEvent], item: u32, count: u32| {
        l.iter().rev().find_map(|e| match e {
            ClientEvent::Inventory(items) => {
                Some(items.iter().any(|s| s.item == item && s.count == count))
            }
            _ => None,
        }) == Some(true)
    };
    ann.session.say("::item scrip 20");
    ann.wait("scrip", |l| holds(l, SCRIP, 20));
    bo.session.say("::item hat");
    bo.wait("a hat", |l| holds(l, 6, 1));

    // Asked again if the pace of talking refused it, as a person would.
    let deadline = Instant::now() + WAIT;
    loop {
        let before = ann.log.len();
        ann.session.trade_request(bo_id);
        ann.wait("word of the request", |l| {
            l[before..]
                .iter()
                .any(|e| matches!(e, ClientEvent::Message { .. }))
        });
        if ann.log[before..]
            .iter()
            .any(|e| matches!(e, ClientEvent::Message { text, .. } if text.contains("You ask")))
        {
            break;
        }
        assert!(Instant::now() < deadline, "never asked: {:#?}", ann.log);
    }
    bo.wait("the request", |l| {
        l.iter().any(
            |e| matches!(e, ClientEvent::Message { text, .. } if text.contains("trade with you")),
        )
    });
    bo.session.trade_request(ann_id);

    // The last screen number shown, once it shows what is wanted.
    let shown =
        |c: &mut Client, what: &str, want: fn(&[SlotItem], &[SlotItem], TradeStage) -> bool| {
            let last = move |l: &[ClientEvent]| {
                l.iter().rev().find_map(|e| match e {
                    ClientEvent::Trade {
                        revision,
                        stage,
                        mine,
                        theirs,
                        ..
                    } => want(mine, theirs, *stage).then_some(*revision),
                    _ => None,
                })
            };
            c.wait(what, move |l| last(l).is_some());
            last(&c.log).unwrap()
        };
    shown(&mut ann, "the window", |_, _, _| true);
    ann.session.trade_offer(0, SCRIP, 15);
    shown(&mut bo, "the scrip on offer", |_, theirs, _| {
        theirs.iter().any(|s| s.count == 15)
    });
    bo.session.trade_offer(0, 6, 1);
    let both = |mine: &[SlotItem], theirs: &[SlotItem], stage: TradeStage| {
        mine.len() == 1 && theirs.len() == 1 && stage == TradeStage::Offer
    };
    let seen = shown(&mut ann, "both offers", both);
    ann.session.trade_accept(seen);
    let seen = shown(&mut bo, "both offers", both);
    bo.session.trade_accept(seen);
    let last_look =
        |_: &[SlotItem], _: &[SlotItem], stage: TradeStage| stage == TradeStage::Confirm;
    let seen = shown(&mut ann, "the last look", last_look);
    ann.session.trade_accept(seen);
    let seen = shown(&mut bo, "the last look", last_look);
    bo.session.trade_accept(seen);

    let done = |l: &[ClientEvent]| l.contains(&ClientEvent::TradeClosed { done: true });
    ann.wait("done", done);
    bo.wait("done", done);
    ann.wait("the hat for the scrip", |l| {
        holds(l, 6, 1) && holds(l, SCRIP, 5)
    });
    bo.wait("the scrip for the hat", |l| {
        holds(l, SCRIP, 15) && !holds(l, 6, 1)
    });
}

#[test]
fn ping_traffic_and_tick_stats_reach_the_client() {
    let server = TestServer::start_with(ServerConfig {
        tick_interval: Duration::from_millis(5),
        world: server::world::WorldConfig {
            dev: true,
            ..Default::default()
        },
        ..ServerConfig::default()
    });
    let mut client = Client::connect(server.addr());
    let (sent_before, _) = client.session.traffic();
    client.session.ping(41);
    assert!(client.session.traffic().0 > sent_before);

    let deadline = Instant::now() + WAIT;
    let (mut pong, mut stats) = (false, false);
    while !(pong && stats) && Instant::now() < deadline {
        for event in client.session.poll() {
            pong |= matches!(event, ClientEvent::Pong { nonce: 41, .. });
            stats |= matches!(event, ClientEvent::TickStats { .. });
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(pong && stats, "pong {pong}, stats {stats}");
    assert!(client.session.traffic().1 > 0);
}

mod accounts {
    use super::*;
    use client_ext::session::signin::{Progress, SigningIn};
    use client_ext::session::{Account, ConnectOptions};
    use server::access::{Access, Limits};
    use server::persist::SqliteStore;
    use server::persist::moderation::{ModerationRepo, Sanction, SanctionKind};
    use shared::protocol::{Channel, LoginRejection, Password};
    use std::path::{Path, PathBuf};

    const GOOD: &str = "a long enough password";

    /// An online server with a certificate of its own making for `localhost`, and that certificate's file.
    fn online(limits: Limits, dir: &Path) -> (TestServer, PathBuf) {
        online_with(limits, dir, Path::new(":memory:"))
    }

    fn online_with(limits: Limits, dir: &Path, db: &Path) -> (TestServer, PathBuf) {
        let made = rcgen::generate_simple_self_signed(["localhost".to_string()]).unwrap();
        let (cert, key) = (dir.join("cert.pem"), dir.join("key.pem"));
        std::fs::write(&cert, made.cert.pem()).unwrap();
        std::fs::write(&key, made.signing_key.serialize_pem()).unwrap();
        let server = TestServer::start_with(ServerConfig {
            tick_interval: Duration::from_millis(5),
            access: Access::accounts(limits),
            tls: Some(server::tls::load(&cert, &key).unwrap()),
            db_path: db.to_path_buf(),
            ..ServerConfig::default()
        });
        (server, cert)
    }

    fn who(name: &str, password: &str, create: bool, cert: &Path) -> Account {
        Account {
            host: "localhost".into(),
            name: name.into(),
            password: Password(password.into()),
            create,
            extra_authority: Some(cert.into()),
        }
    }

    fn enter(server: &TestServer, account: &Account) -> Result<Client, SessionError> {
        Session::sign_in(&[server.addr()], account, ConnectOptions::default()).map(|session| {
            Client {
                session,
                log: Vec::new(),
            }
        })
    }

    #[test]
    fn a_name_with_a_dead_address_first_is_still_reached() {
        let dir = tempfile::tempdir().unwrap();
        let (server, cert) = online(Limits::default(), dir.path());
        let closed = TcpListener::bind("127.0.0.1:0").unwrap();
        let dead = closed.local_addr().unwrap();
        drop(closed);
        let mara = who("Mara", GOOD, true, &cert);
        let addrs = [dead, server.addr()];
        assert!(Session::sign_in(&addrs, &mara, ConnectOptions::default()).is_ok());
    }

    fn refusal(server: &TestServer, account: &Account) -> LoginRejection {
        match enter(server, account).err() {
            Some(SessionError::LoginRejected(why)) => why,
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    #[test]
    fn an_account_is_made_once_and_opened_only_by_its_password() {
        let dir = tempfile::tempdir().unwrap();
        let (server, cert) = online(Limits::default(), dir.path());
        assert_eq!(
            refusal(&server, &who("Mara", GOOD, false, &cert)),
            LoginRejection::BadCredentials
        );
        assert_eq!(
            refusal(&server, &who("Mara", "short", true, &cert)),
            LoginRejection::WeakPassword
        );
        let mut mara = enter(&server, &who("Mara", GOOD, true, &cert)).expect("signed up");
        let id = mara.welcomed();
        assert_eq!(
            refusal(&server, &who("MARA", GOOD, true, &cert)),
            LoginRejection::NameTaken
        );
        assert_eq!(
            refusal(&server, &who("Mara", "another password", false, &cert)),
            LoginRejection::BadCredentials
        );
        // Signing in once more goes on with the character, and the older connection is told why it ends.
        let mut again = enter(&server, &who("mara", GOOD, false, &cert)).expect("taken over");
        assert_eq!(again.welcomed(), id);
        mara.wait("being taken over", |l| {
            disconnects(l) == [&DisconnectCause::Server(DisconnectReason::TakenOver)]
        });
        // Something goes each way at once, for a while.
        again.session.walk_to(t(40, 32), false);
        again.wait("steps over TLS", |l| {
            l.iter()
                .filter(|e| matches!(e, ClientEvent::Moved { .. }))
                .count()
                >= 5
        });
    }

    /// Sanctions are written to the database as a moderator's would be.
    fn with_store<T>(db: &Path, work: impl AsyncFnOnce(SqliteStore) -> T) -> T {
        Runtime::new()
            .unwrap()
            .block_on(async { work(SqliteStore::open(db).await.unwrap()).await })
    }

    #[test]
    fn a_banned_account_is_told_until_when_and_why_only_after_its_password() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("realm.db");
        let (server, cert) = online_with(Limits::default(), dir.path(), &db);
        drop(enter(&server, &who("Jon", GOOD, true, &cert)).expect("signed up"));
        let ban = |kind, until: Option<i64>| {
            with_store(&db, async |store| {
                let jon = store.person("jon").await.unwrap().unwrap();
                let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
                let now = i64::try_from(now).unwrap();
                let line = Sanction {
                    kind,
                    by_name: "Mara".into(),
                    at: now,
                    until: until.map(|seconds| now + seconds),
                    why: "spam".into(),
                };
                store.sanction(&jon, &line).await.unwrap();
            });
        };
        ban(SanctionKind::Ban, Some(3 * 86_400));
        assert_eq!(
            refusal(
                &server,
                &who("Jon", "not the password at all", false, &cert)
            ),
            LoginRejection::BadCredentials,
            "nothing is given away without the password"
        );
        let told = enter(&server, &who("Jon", GOOD, false, &cert))
            .err()
            .unwrap();
        let SessionError::Banned { seconds_left, why } = &told else {
            panic!("expected a ban, got {told:?}");
        };
        assert_eq!(why, "spam");
        assert!(seconds_left.is_some_and(|left| left > 3 * 86_400 - 60));
        assert_eq!(
            told.to_string(),
            "This account is banned for another 3 days: spam"
        );
        ban(SanctionKind::Unban, None);
        enter(&server, &who("Jon", GOOD, false, &cert))
            .expect("lifted")
            .welcomed();
    }

    #[test]
    fn a_certificate_nobody_vouches_for_is_refused_before_the_password_is_sent() {
        let dir = tempfile::tempdir().unwrap();
        let (server, _) = online(Limits::default(), dir.path());
        let other = tempfile::tempdir().unwrap();
        let (_second, wrong) = online(Limits::default(), other.path());
        let err = enter(&server, &who("Mara", GOOD, true, &wrong)).err();
        assert!(matches!(err, Some(SessionError::Io(_))), "{err:?}");
        let mut named = who("Mara", GOOD, true, &wrong);
        named.host = "example.org".into();
        assert!(enter(&_second, &named).is_err(), "another server's name");
    }

    #[test]
    fn a_name_alone_does_not_open_an_online_server_nor_a_password_a_local_one() {
        let online = TestServer::start_with(ServerConfig {
            access: Access::accounts(Limits::default()),
            ..ServerConfig::default()
        });
        let err = Session::connect(online.addr(), "Mara").err();
        assert!(matches!(
            err,
            Some(SessionError::LoginRejected(LoginRejection::PasswordNeeded))
        ));
        let local = TestServer::start();
        let mut account = who("Mara", GOOD, true, Path::new(""));
        account.extra_authority = None;
        assert_eq!(refusal(&local, &account), LoginRejection::NoAccounts);
    }

    #[test]
    fn guessing_stops_and_a_full_server_has_a_line() {
        let dir = tempfile::tempdir().unwrap();
        let limits = Limits {
            players: 1,
            failures: 2,
            ..Limits::default()
        };
        let (server, cert) = online(limits, dir.path());
        let mut mara = enter(&server, &who("Mara", GOOD, true, &cert)).expect("signed up");
        mara.welcomed();
        let al = who("Al B", GOOD, true, &cert);
        let mut al = SigningIn::start(server.addr().port(), al, ConnectOptions::default());
        let deadline = Instant::now() + WAIT;
        while !matches!(al.poll(), Progress::InLine(1)) {
            assert!(Instant::now() < deadline, "never put in line");
            std::thread::sleep(Duration::from_millis(5));
        }
        drop(al);
        for _ in 0..2 {
            assert_eq!(
                refusal(&server, &who("Mara", "wrong wrong wrong", false, &cert)),
                LoginRejection::BadCredentials
            );
        }
        assert_eq!(
            refusal(&server, &who("Mara", GOOD, false, &cert)),
            LoginRejection::TooManyAttempts
        );
    }

    #[test]
    fn two_people_meet_whisper_and_party() {
        let dir = tempfile::tempdir().unwrap();
        let (server, cert) = online(Limits::default(), dir.path());
        let mut mara = enter(&server, &who("Mara Voss", GOOD, true, &cert)).expect("Mara");
        let mut al = enter(&server, &who("Al B", GOOD, true, &cert)).expect("Al");
        mara.welcomed();
        al.welcomed();
        let heard = |channel: Channel, name: &'static str, text: &'static str| {
            move |l: &[ClientEvent]| {
                l.contains(&ClientEvent::ChannelChat {
                    channel,
                    name: name.into(),
                    text: text.into(),
                })
            }
        };
        al.session.say("/w mara voss hello there");
        mara.wait(
            "whisper",
            heard(Channel::WhisperFrom, "Al B", "hello there"),
        );
        mara.session.say("/r hi yourself");
        al.wait(
            "answer",
            heard(Channel::WhisperFrom, "Mara Voss", "hi yourself"),
        );
        // Typed right after the answer, so the pace of talking may refuse it: then it is typed again, as a person would.
        let deadline = Instant::now() + WAIT;
        loop {
            let before = mara.log.len();
            mara.session.say("/invite Al B");
            mara.wait("word of the invitation", |l| {
                l[before..]
                    .iter()
                    .any(|e| matches!(e, ClientEvent::Message { .. }))
            });
            let sent = mara.log[before..].iter().any(
                |e| matches!(e, ClientEvent::Message { text, .. } if text.contains("You invite")),
            );
            if sent {
                break;
            }
            assert!(Instant::now() < deadline, "never invited: {:#?}", mara.log);
        }
        al.wait("invitation", |l| {
            l.iter()
                .any(|e| matches!(e, ClientEvent::Message { text, .. } if text.contains("/accept")))
        });
        al.session.say("/accept");
        mara.wait("joined", |l| {
            l.iter()
                .any(|e| matches!(e, ClientEvent::Message { text, .. } if text.contains("joined")))
        });
        mara.session.say("/p this way");
        al.wait("party line", heard(Channel::Party, "Mara Voss", "this way"));
    }
}
