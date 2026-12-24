//! Keeping order on a server others can join, over real sockets: bans, mutes, reports, and a ban that arrives between a
//! sign-in and its joining the world.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use server::access::{Access, Limits};
use server::net::{RunningServer, ServerConfig, start_server};
use server::online::OnlineSet;
use server::persist::moderation::Rank;
use server::tick::{NetEvent, Seat, TickBudget, TickRunner};
use server::world::demo::demo_map;
use server::world::orders::Order;
use server::world::player::{ConnId, PlayerProfile};
use server::world::{World, WorldConfig};
use shared::coords::TileCoord;
use shared::protocol::{
    ClientMessage, DisconnectReason, FrameBuffer, Hello, LoginReply, PROTOCOL_VERSION, Password,
    ServerMessage, decode, encode_frame,
};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(10);
const PASSWORD: &str = "a long enough password";

struct Realm {
    server: RunningServer,
    db: PathBuf,
    _dir: tempfile::TempDir,
}

async fn realm(players: usize) -> Realm {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("realm.db");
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
        db_path: db.clone(),
        ..ServerConfig::default()
    };
    let server = start_server(cfg, demo_map()).await.expect("server starts");
    Realm {
        server,
        db,
        _dir: dir,
    }
}

impl Realm {
    /// Make the account, give it the rank the way an operator does, and sign in.
    async fn staff(&self, name: &str, rank: Rank) -> Client {
        self.account(name).await;
        server::ranks::grant(&self.db, name, rank).await.unwrap();
        Client::enter(self.server.addr, name, false).await
    }

    /// Make an account and leave again.
    async fn account(&self, name: &str) {
        let before = self.server.player_count();
        let mut c = Client::enter(self.server.addr, name, true).await;
        c.send(&ClientMessage::Goodbye).await;
        eventually("they have left", || self.server.player_count() == before).await;
    }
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

    async fn ask(addr: SocketAddr, name: &str, create: bool) -> Client {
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
            password: Password(PASSWORD.into()),
            create,
        })
        .await;
        c
    }

    async fn enter(addr: SocketAddr, name: &str, create: bool) -> Client {
        let mut c = Client::ask(addr, name, create).await;
        let answer = c.recv().await;
        assert!(
            matches!(
                answer,
                Some(ServerMessage::LoginReply(LoginReply::Accepted { .. }))
            ),
            "{answer:?}"
        );
        assert!(matches!(
            c.recv().await,
            Some(ServerMessage::Welcome { .. })
        ));
        c
    }

    /// Why a sign-in is refused as banned.
    async fn banned(addr: SocketAddr, name: &str) -> String {
        match Client::ask(addr, name, false).await.recv().await {
            Some(ServerMessage::LoginReply(LoginReply::Banned { why, .. })) => why,
            other => panic!("expected to be refused as banned, got {other:?}"),
        }
    }

    /// Read until the game says something with `part` in it.
    async fn hears(&mut self, part: &str) -> String {
        loop {
            match self.recv().await {
                Some(ServerMessage::GameMessage { text, .. }) if text.contains(part) => {
                    return text;
                }
                Some(_) => {}
                None => panic!("the line closed while waiting for {part:?}"),
            }
        }
    }

    /// Type a line. A moment first, for the pace limit.
    async fn say(&mut self, text: &str) {
        tokio::time::sleep(Duration::from_millis(60)).await;
        self.send(&ClientMessage::Say { text: text.into() }).await;
    }

    /// The words of being put off, after which the line closes for that reason.
    async fn put_off(&mut self) -> String {
        let (mut words, mut reason) = (None, None);
        while let Some(msg) = self.recv().await {
            match msg {
                ServerMessage::PutOff { text } => words = Some(text),
                ServerMessage::Disconnect { reason: why } => reason = Some(why),
                _ => {}
            }
        }
        assert_eq!(reason, Some(DisconnectReason::PutOff));
        words.expect("told why")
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
async fn a_ban_cuts_the_line_keeps_them_out_and_can_be_lifted() {
    let realm = realm(10).await;
    let mut op = realm.staff("Opal", Rank::Operator).await;
    let mut ann = Client::enter(realm.server.addr, "Ann", true).await;
    op.say("/ban Ann 1d taking what is not theirs").await;
    op.hears("Ann is banned for 24 hours.").await;
    let words = ann.put_off().await;
    assert!(words.ends_with("taking what is not theirs"), "{words}");
    eventually("Ann is out", || realm.server.player_count() == 1).await;
    let why = Client::banned(realm.server.addr, "Ann").await;
    assert_eq!(why, "taking what is not theirs");
    op.say("/unban Ann").await;
    op.hears("The ban on Ann is lifted.").await;
    Client::enter(realm.server.addr, "Ann", false).await;
    realm.server.stop().await;
}

#[tokio::test]
async fn somebody_offline_can_be_banned_and_is_told_at_their_next_sign_in() {
    let realm = realm(10).await;
    let mut op = realm.staff("Opal", Rank::Operator).await;
    realm.account("Mara Voss").await;
    op.say("/ban \"Mara Voss\" forever spam").await;
    op.hears("Mara Voss is banned for good.").await;
    assert_eq!(Client::banned(realm.server.addr, "Mara Voss").await, "spam");
    realm.server.stop().await;
}

#[tokio::test]
async fn a_ban_given_while_they_wait_in_the_queue_holds() {
    let realm = realm(2).await;
    let mut op = realm.staff("Opal", Rank::Operator).await;
    realm.account("Bob").await;
    let mut ann = Client::enter(realm.server.addr, "Ann", true).await;
    let mut bo = Client::ask(realm.server.addr, "Bob", false).await;
    assert_eq!(bo.recv().await, Some(ServerMessage::Queued { place: 1 }));
    op.say("/ban Bob 1h queue jumping").await;
    op.hears("Bob is banned").await;
    ann.send(&ClientMessage::Goodbye).await;
    match bo.recv().await {
        Some(ServerMessage::LoginReply(LoginReply::Banned { why, .. })) => {
            assert_eq!(why, "queue jumping");
        }
        other => panic!("expected to be refused as banned, got {other:?}"),
    }
    assert_eq!(realm.server.player_count(), 1);
    realm.server.stop().await;
}

#[tokio::test]
async fn a_moderator_cannot_ban_or_touch_an_operator_and_a_mute_outlasts_a_sign_in() {
    let realm = realm(10).await;
    let mut op = realm.staff("Opal", Rank::Operator).await;
    let mut may = realm.staff("May", Rank::Moderator).await;
    let mut ann = Client::enter(realm.server.addr, "Ann", true).await;
    may.say("/ban Ann 1d x").await;
    may.hears("You may not do that.").await;
    may.say("/mute Opal 1d x").await;
    may.hears("Opal is an operator: that is not yours to do.")
        .await;
    op.say("hello").await;
    may.say("/mute Ann 1h shouting").await;
    may.hears("Ann is muted for 60 minutes.").await;
    ann.hears("You are muted for about 60 minutes: shouting")
        .await;
    ann.send(&ClientMessage::Goodbye).await;
    eventually("Ann has left", || realm.server.player_count() == 2).await;
    let mut ann = Client::enter(realm.server.addr, "Ann", false).await;
    ann.say("let me speak").await;
    ann.hears("You are muted for about").await;
    may.say("/eject Ann again").await;
    assert!(ann.put_off().await.ends_with("again"));
    // Ejected is not banned.
    let mut ann = Client::enter(realm.server.addr, "Ann", false).await;
    ann.say("/w Opal psst").await;
    ann.hears("You are muted for about").await;
    realm.server.stop().await;
}

#[tokio::test]
async fn a_report_holds_what_was_said_to_all_or_to_the_reporter_and_nothing_else() {
    let realm = realm(10).await;
    let mut ann = Client::enter(realm.server.addr, "Ann", true).await;
    let mut bo = Client::enter(realm.server.addr, "Bob", true).await;
    let _cyd = Client::enter(realm.server.addr, "Cyd", true).await;
    bo.say("said aloud").await;
    bo.say("/w Cyd between us").await;
    bo.say("/w Ann for Ann only").await;
    // Once he has heard the last answered, the lines are in.
    bo.say("/who").await;
    bo.hears("online").await;
    ann.say("/report Bob being a nuisance").await;
    ann.hears("Your report is kept.").await;
    let mut op = realm.staff("Opal", Rank::Operator).await;
    op.hears("1 report is waiting.").await;
    op.say("/reports").await;
    op.hears("Ann about Bob: being a nuisance").await;
    let mut lines = Vec::new();
    loop {
        let line = op.hears("").await;
        if line.contains("open in all") {
            break;
        }
        lines.push(line.trim().to_string());
    }
    assert_eq!(lines, ["[say] said aloud", "[whisper] for Ann only"]);
    realm.server.stop().await;
}

fn guest(name: &str) -> PlayerProfile {
    let mut profile = PlayerProfile::guest(ConnId(1), TileCoord::new(32, 32, 0));
    profile.name = name.into();
    profile
}

/// The sign-in read its standing before the ban was written, and arrives after it.
#[tokio::test]
async fn a_sign_in_overtaken_by_a_ban_is_refused_at_the_door_of_the_world() {
    let (events, rx) = mpsc::channel(16);
    let world = World::new(WorldConfig::default().online(), demo_map());
    let handle = TickRunner::spawn(
        world,
        rx,
        Duration::from_millis(5),
        TickBudget::default(),
        None,
    );
    let online = OnlineSet::default();
    let claim = online.claim("ann").unwrap();
    events
        .send(NetEvent::Order(Order::Ban {
            whom: "ann".into(),
            seconds: None,
            why: "too late".into(),
        }))
        .await
        .unwrap();
    let (outbound, mut told) = mpsc::channel(16);
    let joined = NetEvent::Connected {
        conn: ConnId(1),
        outbound,
        profile: guest("Ann"),
        claim: Some(claim),
        seat: Seat::default(),
    };
    events.send(joined).await.unwrap();
    let parcel = timeout(WAIT, told.recv()).await.unwrap().unwrap();
    assert!(matches!(&parcel[0], ServerMessage::PutOff { text } if text.ends_with("too late")));
    assert_eq!(
        parcel[1],
        ServerMessage::Disconnect {
            reason: DisconnectReason::PutOff
        }
    );
    // Nothing more, the queue is let go, and so is the name.
    assert_eq!(timeout(WAIT, told.recv()).await.unwrap(), None);
    assert!(online.claim("ann").is_some());
    assert_eq!(handle.player_count(), 0);

    // The same for taking over a character that was standing there.
    let (outbound, mut told) = mpsc::channel(16);
    let (reply, answer) = oneshot::channel();
    let asked = NetEvent::TakeOver {
        conn: ConnId(2),
        key: "ann".into(),
        outbound,
        reply,
        seat: Seat::default(),
    };
    events.send(asked).await.unwrap();
    assert!(timeout(WAIT, answer).await.unwrap().unwrap());
    let parcel = timeout(WAIT, told.recv()).await.unwrap().unwrap();
    assert!(matches!(parcel[0], ServerMessage::PutOff { .. }));
    handle.shutdown();
}
