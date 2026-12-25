//! The client against a server with accounts: a dropped line and the way back, leaving on purpose, and the line at a
//! full server.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use client_ext::session::reconnect::{Retry, Step, worth_retrying};
use client_ext::session::signin::{Progress, SigningIn};
use client_ext::session::{
    Account, ClientEvent, ConnectOptions, DisconnectCause, Session, SessionError,
};
use server::access::{Access, Limits};
use server::net::{RunningServer, ServerConfig, start_server};
use server::world::WorldConfig;
use server::world::demo::demo_map;
use shared::protocol::{
    ClientMessage, DisconnectReason, FrameBuffer, HelloReply, PROTOCOL_VERSION, Password,
    ServerMessage, decode, encode_frame,
};
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;

const WAIT: Duration = Duration::from_secs(10);

/// A server with accounts on this machine that takes `players` at a time.
struct Realm {
    _rt: Runtime,
    server: RunningServer,
}

impl Realm {
    fn start(players: usize) -> Realm {
        Realm::start_on(players, 0, ":memory:".into())
    }

    /// On a port and a database file of the caller's choosing, so that it can be started again.
    fn start_on(players: usize, port: u16, db_path: PathBuf) -> Realm {
        let limits = Limits {
            players,
            connections_per_address: 100,
            sign_ups: 100,
            failures: 100,
            ..Limits::default()
        };
        let cfg = ServerConfig {
            tick_interval: Duration::from_millis(5),
            access: Access::accounts(limits),
            world: WorldConfig::default().online(),
            port,
            db_path,
            ..ServerConfig::default()
        };
        let rt = Runtime::new().unwrap();
        let server = rt.block_on(start_server(cfg, demo_map())).unwrap();
        Realm { _rt: rt, server }
    }

    fn port(&self) -> u16 {
        self.server.addr.port()
    }
}

fn account(name: &str, create: bool) -> Account {
    Account {
        host: "127.0.0.1".into(),
        name: name.into(),
        password: Password("a long enough password".into()),
        create,
        extra_authority: None,
    }
}

fn enter(realm: &Realm, name: &str) -> Session {
    Session::sign_in(
        &[realm.server.addr],
        &account(name, true),
        ConnectOptions::default(),
    )
    .expect("signed up")
}

/// Poll until `found` picks something from what has arrived.
fn hear<T>(session: &mut Session, what: &str, found: impl Fn(&ClientEvent) -> Option<T>) -> T {
    let mut got = None;
    until(what, || {
        got = session.poll().iter().find_map(&found);
        got.is_some()
    });
    got.unwrap()
}

fn welcome(session: &mut Session) -> u32 {
    hear(session, "welcome", |e| match e {
        ClientEvent::Welcome { player_id, .. } => Some(*player_id),
        _ => None,
    })
}

fn until(what: &str, mut cond: impl FnMut() -> bool) {
    let deadline = Instant::now() + WAIT;
    while !cond() {
        assert!(Instant::now() < deadline, "timed out waiting for: {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Carries bytes between a client and the server until it is told to cut: a line that drops without either end having
/// meant it.
struct Relay {
    port: u16,
    open: Arc<Mutex<Vec<TcpStream>>>,
}

impl Relay {
    fn to(server: SocketAddr) -> Relay {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let open = Arc::new(Mutex::new(Vec::new()));
        let held = open.clone();
        std::thread::spawn(move || {
            for client in listener.incoming() {
                let client = client.unwrap();
                let upstream = TcpStream::connect(server).unwrap();
                let ends = [
                    (client.try_clone().unwrap(), upstream.try_clone().unwrap()),
                    (upstream.try_clone().unwrap(), client.try_clone().unwrap()),
                ];
                held.lock().unwrap().extend([client, upstream]);
                for (mut from, mut to) in ends {
                    std::thread::spawn(move || {
                        let _ = std::io::copy(&mut from, &mut to);
                        let _ = to.shutdown(Shutdown::Write);
                    });
                }
            }
        });
        Relay { port, open }
    }

    fn cut(&self) {
        for end in self.open.lock().unwrap().drain(..) {
            let _ = end.shutdown(Shutdown::Both);
        }
    }
}

fn back(retry: &mut Retry) -> Session {
    let mut got = None;
    until("getting back in", || match retry.poll(Instant::now()) {
        Step::Back(session) => {
            got = Some(*session);
            true
        }
        Step::Over(why) => panic!("gave up: {why}"),
        Step::Trying { .. } | Step::InLine { .. } => false,
    });
    got.unwrap()
}

fn ended(session: &mut Session) -> DisconnectCause {
    hear(session, "the end", |e| match e {
        ClientEvent::Disconnected(cause) => Some(cause.clone()),
        _ => None,
    })
}

#[test]
fn a_cut_line_is_got_back_as_the_same_character() {
    let realm = Realm::start(10);
    let relay = Relay::to(realm.server.addr);
    let mut first = Session::sign_in(
        &[SocketAddr::from(([127, 0, 0, 1], relay.port))],
        &account("Ann", true),
        ConnectOptions::default(),
    )
    .unwrap();
    let id = welcome(&mut first);
    relay.cut();
    assert!(worth_retrying(&ended(&mut first)));
    drop(first);
    // `create` was true for the sign-up: trying again must not ask for the account to be made.
    let mut retry = Retry::new(
        relay.port,
        account("Ann", true),
        ConnectOptions::default(),
        Instant::now(),
    );
    let mut again = back(&mut retry);
    assert_eq!(welcome(&mut again), id);
    assert_eq!(realm.server.player_count(), 1);
}

#[test]
fn a_server_that_restarts_is_come_back_to() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("realm.db");
    let realm = Realm::start_on(10, 0, db.clone());
    let port = realm.port();
    let mut first = enter(&realm, "Ann");
    welcome(&mut first);
    let Realm { _rt: rt, server } = realm;
    rt.block_on(server.stop());
    drop(rt);
    let cause = ended(&mut first);
    assert!(matches!(
        cause,
        DisconnectCause::Server(DisconnectReason::ServerShutdown)
    ));
    assert!(worth_retrying(&cause));
    drop(first);
    let mut retry = Retry::new(
        port,
        account("Ann", true),
        ConnectOptions::default(),
        Instant::now(),
    );
    // Nobody answers yet: it goes on trying.
    let still_down = Instant::now() + Duration::from_millis(500);
    while Instant::now() < still_down {
        assert!(matches!(retry.poll(Instant::now()), Step::Trying { .. }));
        std::thread::sleep(Duration::from_millis(5));
    }
    let again = Realm::start_on(10, port, db);
    let mut session = back(&mut retry);
    welcome(&mut session);
    // Counted once the tick that let her in is over, which may be after she hears of it.
    until("Ann back", || again.server.player_count() == 1);
}

#[test]
fn leaving_on_purpose_is_at_once_and_dropping_the_line_is_not() {
    let realm = Realm::start(10);
    let mut ann = enter(&realm, "Ann");
    welcome(&mut ann);
    let mut bo = enter(&realm, "Bo B");
    welcome(&mut bo);
    drop(bo);
    ann.leave();
    until("Ann gone", || realm.server.player_count() == 1);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(realm.server.player_count(), 1, "Bo is waited for");
}

#[test]
fn a_character_taken_over_is_not_fought_for() {
    let realm = Realm::start(10);
    let mut first = enter(&realm, "Ann");
    welcome(&mut first);
    let mut second = Session::sign_in(
        &[realm.server.addr],
        &account("Ann", false),
        ConnectOptions::default(),
    )
    .unwrap();
    welcome(&mut second);
    let cause = ended(&mut first);
    assert_eq!(cause, DisconnectCause::Server(DisconnectReason::TakenOver));
    assert!(!worth_retrying(&cause));
}

fn place_of(signing: &mut SigningIn, wanted: u32) {
    until("the place in line", || match signing.poll() {
        Progress::InLine(place) => place == wanted,
        Progress::Connecting => false,
        Progress::In(_) => panic!("let in"),
        Progress::Failed(why) => panic!("{why}"),
    });
}

#[test]
fn in_line_at_a_full_server_and_then_in() {
    let realm = Realm::start(1);
    let mut ann = enter(&realm, "Ann");
    welcome(&mut ann);
    let options = ConnectOptions {
        queue_ping: Duration::from_millis(20),
        queue_silence: Duration::from_millis(400),
        ..ConnectOptions::default()
    };
    let mut bo = SigningIn::start(realm.port(), account("Bo B", true), options);
    place_of(&mut bo, 1);
    let mut cy = SigningIn::start(realm.port(), account("Cy C", true), options);
    place_of(&mut cy, 2);
    // Longer than the silence allowed: the pings are answered, so the wait goes on.
    std::thread::sleep(Duration::from_millis(900));
    assert!(matches!(bo.poll(), Progress::InLine(1)));

    // Calling off gives the place to the next.
    drop(bo);
    place_of(&mut cy, 1);

    ann.leave();
    let mut in_at_last = None;
    until("being let in", || match cy.poll() {
        Progress::In(session) => {
            in_at_last = Some(*session);
            true
        }
        Progress::Failed(why) => panic!("{why}"),
        _ => false,
    });
    welcome(&mut in_at_last.unwrap());
    assert_eq!(realm.server.player_count(), 1);
}

#[test]
fn a_line_that_goes_silent_in_the_queue_is_given_up() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut fb = FrameBuffer::new();
        let mut buf = [0u8; 512];
        let mut heard = Vec::new();
        loop {
            match stream.read(&mut buf) {
                Ok(0) | Err(_) => return heard,
                Ok(n) => fb.push(&buf[..n]),
            }
            while let Some(frame) = fb.next_frame().unwrap() {
                let msg: ClientMessage = decode(&frame).unwrap();
                let answer = match msg {
                    ClientMessage::Hello(_) => {
                        Some(ServerMessage::HelloReply(HelloReply::Accepted {
                            server_version: PROTOCOL_VERSION,
                        }))
                    }
                    ClientMessage::SignIn { .. } => Some(ServerMessage::Queued { place: 7 }),
                    _ => None,
                };
                if let Some(answer) = answer {
                    stream.write_all(&encode_frame(&answer).unwrap()).unwrap();
                }
                heard.push(msg);
            }
        }
    });
    let options = ConnectOptions {
        queue_ping: Duration::from_millis(50),
        queue_silence: Duration::from_millis(250),
        ..ConnectOptions::default()
    };
    let began = Instant::now();
    let outcome = Session::sign_in(
        &[SocketAddr::from(([127, 0, 0, 1], port))],
        &account("Ann", false),
        options,
    );
    assert!(matches!(outcome, Err(SessionError::Timeout)));
    assert!(began.elapsed() >= Duration::from_millis(250));
    let pings = server
        .join()
        .unwrap()
        .iter()
        .filter(|m| matches!(m, ClientMessage::Ping { .. }))
        .count();
    assert!(pings >= 2, "pinged {pings} times");
}
