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
        Self::enter_id(addr, name, true).await.0
    }

    /// Sign in and return the client with the player id its Welcome carried, so a test can tell a
    /// character taken over where it stands from one loaded fresh.
    async fn enter_id(addr: SocketAddr, name: &str, create: bool) -> (Self, u32) {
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
            create,
        })
        .await;
        assert!(matches!(
            c.recv().await,
            Some(ServerMessage::LoginReply(LoginReply::Accepted { .. }))
        ));
        match c.recv().await {
            Some(ServerMessage::Welcome { player_id, .. }) => (c, player_id),
            other => panic!("expected Welcome, got {other:?}"),
        }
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
    let (bridge, region_persist) = region::listen("127.0.0.1:0".parse().unwrap(), events_tx)
        .await
        .unwrap();
    let _tick = TickRunner::spawn_full(
        world,
        events_rx,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(region_persist),
        None,
        None,
    );

    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![("west".into(), bridge.addr)],
        home_region: "west".into(),
        regions: shared::regions::parse(
            "[[region]]\nid = \"west\"\nmin = [-200, -200]\nmax = [200, 200]\n",
        )
        .unwrap(),
        access: Access::Local,
        persist,
        spawn: shared::coords::TileCoord::new(10, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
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
    drop(c);
    // Give the server a moment to process goodbye.
    tokio::time::sleep(Duration::from_millis(100)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn logout_saves_through_gate_and_releases_claim() {
    let map = demo_map();
    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());
    let (events_tx, events_rx) = mpsc::channel(256);
    let world =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    let (bridge, region_persist) = region::listen("127.0.0.1:0".parse().unwrap(), events_tx)
        .await
        .unwrap();
    let _tick = TickRunner::spawn_full(
        world,
        events_rx,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(region_persist),
        None,
        None,
    );

    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![("west".into(), bridge.addr)],
        home_region: "west".into(),
        regions: shared::regions::parse(
            "[[region]]\nid = \"west\"\nmin = [-200, -200]\nmax = [200, 200]\n",
        )
        .unwrap(),
        access: Access::Local,
        persist: persist.clone(),
        spawn: shared::coords::TileCoord::new(10, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
    })
    .await
    .unwrap();

    let mut c = Client::enter(gate.addr, "Bryn").await;
    c.send(&ClientMessage::WalkTo {
        x: 12,
        y: 10,
        run: false,
    })
    .await;
    // let movement be processed and saved on tick
    tokio::time::sleep(Duration::from_millis(200)).await;
    c.send(&ClientMessage::Goodbye).await;
    drop(c);
    // wait for disconnect -> tick save -> forward -> gate persist -> claim release
    tokio::time::sleep(Duration::from_millis(800)).await;

    // The save was routed through the gate's persist actor.
    let loaded = persist
        .load(
            "Bryn".to_owned(),
            server::persist::snapshot::CharacterSnapshot {
                inventory: Vec::new(),
                worn: Vec::new(),
                bank: Vec::new(),
                implants: Vec::new(),
                known_stops: Some(Vec::new()),
                lost: Vec::new(),
                ignored: Vec::new(),
                vars: Vec::new(),
                skills: Vec::new(),
                pools: Vec::new(),
                cache: None,
                position: shared::coords::TileCoord::new(10, 10, 0),
                layout: String::new(),
            },
        )
        .await
        .unwrap();
    assert!(
        !loaded.is_new,
        "character should have been saved through gate"
    );

    // Claim was released after the save, so login works again.
    let mut c2 = Client::enter(gate.addr, "Bryn").await;
    c2.send(&ClientMessage::Goodbye).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn region_kill_after_logout_does_not_lose_save() {
    let map = demo_map();
    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());
    let (events_tx, events_rx) = mpsc::channel(256);
    let world =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    let (bridge, region_persist) = region::listen("127.0.0.1:0".parse().unwrap(), events_tx)
        .await
        .unwrap();
    let _tick = TickRunner::spawn_full(
        world,
        events_rx,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(region_persist),
        None,
        None,
    );

    let _gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![("west".into(), bridge.addr)],
        home_region: "west".into(),
        regions: shared::regions::parse(
            "[[region]]\nid = \"west\"\nmin = [-200, -200]\nmax = [200, 200]\n",
        )
        .unwrap(),
        access: Access::Local,
        persist: persist.clone(),
        spawn: shared::coords::TileCoord::new(10, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
    })
    .await
    .unwrap();

    let mut c = Client::enter(_gate.addr, "Cara").await;
    c.send(&ClientMessage::Goodbye).await;
    drop(c);
    // Let the tick produce and forward the final save, but kill before the delayed claim release.
    tokio::time::sleep(Duration::from_millis(120)).await;
    bridge.stop().await;

    let loaded = persist
        .load(
            "Cara".to_owned(),
            server::persist::snapshot::CharacterSnapshot {
                inventory: Vec::new(),
                worn: Vec::new(),
                bank: Vec::new(),
                implants: Vec::new(),
                known_stops: Some(Vec::new()),
                lost: Vec::new(),
                ignored: Vec::new(),
                vars: Vec::new(),
                skills: Vec::new(),
                pools: Vec::new(),
                cache: None,
                position: shared::coords::TileCoord::new(10, 10, 0),
                layout: String::new(),
            },
        )
        .await
        .unwrap();
    assert!(
        !loaded.is_new,
        "save must not be lost when region dies after forwarding it"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cross_border_handover_preserves_state() {
    // Flat map spanning the west/mid border (sx 2 -> 3, tile x 191 -> 192).
    let mut map = shared::collision::CollisionMap::new();
    for sx in 0..=4 {
        for sy in 0..=1 {
            map.load_square(sx, sy, 0);
        }
    }
    let regions = shared::regions::RegionMap::new(vec![
        shared::regions::Region {
            id: "west".into(),
            min: [-99, -99],
            max: [2, 99],
        },
        shared::regions::Region {
            id: "mid".into(),
            min: [3, -99],
            max: [12, 99],
        },
    ])
    .unwrap();

    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());

    let (events_w, events_rx_w) = mpsc::channel(256);
    let mut world_w =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_w.set_region("west".into(), regions.clone());
    let (bridge_w, persist_w, handover_w) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "west".into(), events_w)
            .await
            .unwrap();
    world_w.set_handover_tx(handover_w);
    let _tick_w = TickRunner::spawn_full(
        world_w,
        events_rx_w,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_w),
        None,
        None,
    );

    let (events_m, events_rx_m) = mpsc::channel(256);
    let mut world_m =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_m.set_region("mid".into(), regions.clone());
    let (bridge_m, persist_m, handover_m) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "mid".into(), events_m)
            .await
            .unwrap();
    world_m.set_handover_tx(handover_m);
    let _tick_m = TickRunner::spawn_full(
        world_m,
        events_rx_m,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_m),
        None,
        None,
    );

    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![
            ("west".into(), bridge_w.addr),
            ("mid".into(), bridge_m.addr),
        ],
        home_region: "west".into(),
        regions: regions.clone(),
        access: Access::Local,
        persist: persist.clone(),
        spawn: shared::coords::TileCoord::new(190, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
    })
    .await
    .unwrap();

    let mut c = Client::enter(gate.addr, "Bryn").await;
    // Walk east across the west->mid border (191->192 crosses square 2->3).
    c.send(&ClientMessage::WalkTo {
        x: 195,
        y: 10,
        run: true,
    })
    .await;
    // Drain while giving the world time to cross and hand over.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), c.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }
    // Walk on target region to prove it's live.
    c.send(&ClientMessage::WalkTo {
        x: 200,
        y: 10,
        run: true,
    })
    .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(1);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), c.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }
    c.send(&ClientMessage::Goodbye).await;
    drop(c);
    tokio::time::sleep(Duration::from_millis(800)).await;

    let loaded = persist
        .load(
            "Bryn".to_owned(),
            server::persist::snapshot::CharacterSnapshot {
                inventory: Vec::new(),
                worn: Vec::new(),
                bank: Vec::new(),
                implants: Vec::new(),
                known_stops: Some(Vec::new()),
                lost: Vec::new(),
                ignored: Vec::new(),
                vars: Vec::new(),
                skills: Vec::new(),
                pools: Vec::new(),
                cache: None,
                position: shared::coords::TileCoord::new(190, 10, 0),
                layout: String::new(),
            },
        )
        .await
        .unwrap();
    assert!(
        !loaded.is_new,
        "character should be saved after cross-region logout"
    );
    assert!(
        loaded.snapshot.position.x >= 192,
        "saved position should be in mid region, got {}",
        loaded.snapshot.position.x
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crash_during_handover_keeps_save() {
    // Flat map spanning the west/mid border (sx 2 -> 3, tile x 191 -> 192).
    let mut map = shared::collision::CollisionMap::new();
    for sx in 0..=4 {
        for sy in 0..=1 {
            map.load_square(sx, sy, 0);
        }
    }
    let regions = shared::regions::RegionMap::new(vec![
        shared::regions::Region {
            id: "west".into(),
            min: [-99, -99],
            max: [2, 99],
        },
        shared::regions::Region {
            id: "mid".into(),
            min: [3, -99],
            max: [12, 99],
        },
    ])
    .unwrap();

    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());

    let (events_w, events_rx_w) = mpsc::channel(256);
    let mut world_w =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_w.set_region("west".into(), regions.clone());
    let (bridge_w, persist_w, handover_w) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "west".into(), events_w)
            .await
            .unwrap();
    world_w.set_handover_tx(handover_w);
    let _tick_w = TickRunner::spawn_full(
        world_w,
        events_rx_w,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_w),
        None,
        None,
    );

    let (events_m, events_rx_m) = mpsc::channel(256);
    let mut world_m =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_m.set_region("mid".into(), regions.clone());
    let (bridge_m, persist_m, handover_m) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "mid".into(), events_m)
            .await
            .unwrap();
    world_m.set_handover_tx(handover_m);
    let _tick_m = TickRunner::spawn_full(
        world_m,
        events_rx_m,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_m),
        None,
        None,
    );

    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![
            ("west".into(), bridge_w.addr),
            ("mid".into(), bridge_m.addr),
        ],
        home_region: "west".into(),
        regions: regions.clone(),
        access: Access::Local,
        persist: persist.clone(),
        spawn: shared::coords::TileCoord::new(190, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
    })
    .await
    .unwrap();

    let mut c = Client::enter(gate.addr, "Cara").await;
    c.send(&ClientMessage::WalkTo {
        x: 195,
        y: 10,
        run: true,
    })
    .await;
    // Give it just enough time to start crossing, then kill source.
    tokio::time::sleep(Duration::from_millis(250)).await;
    bridge_w.stop().await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(1);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), c.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }
    drop(c);
    tokio::time::sleep(Duration::from_millis(800)).await;

    let loaded = persist
        .load(
            "Cara".to_owned(),
            server::persist::snapshot::CharacterSnapshot {
                inventory: Vec::new(),
                worn: Vec::new(),
                bank: Vec::new(),
                implants: Vec::new(),
                known_stops: Some(Vec::new()),
                lost: Vec::new(),
                ignored: Vec::new(),
                vars: Vec::new(),
                skills: Vec::new(),
                pools: Vec::new(),
                cache: None,
                position: shared::coords::TileCoord::new(190, 10, 0),
                layout: String::new(),
            },
        )
        .await
        .unwrap();
    assert!(
        !loaded.is_new,
        "save must not be lost during handover crash"
    );
    assert!(
        loaded.snapshot.position.x >= 190,
        "position must not regress behind spawn"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cross_region_whisper_routes_through_gate() {
    let mut map = shared::collision::CollisionMap::new();
    for sx in 0..=4 {
        for sy in 0..=1 {
            map.load_square(sx, sy, 0);
        }
    }
    let regions = shared::regions::RegionMap::new(vec![
        shared::regions::Region {
            id: "west".into(),
            min: [-99, -99],
            max: [2, 99],
        },
        shared::regions::Region {
            id: "mid".into(),
            min: [3, -99],
            max: [12, 99],
        },
    ])
    .unwrap();
    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());

    let (events_w, events_rx_w) = mpsc::channel(256);
    let mut world_w =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_w.set_region("west".into(), regions.clone());
    let (bridge_w, persist_w, handover_w) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "west".into(), events_w)
            .await
            .unwrap();
    world_w.set_handover_tx(handover_w);
    let _tick_w = TickRunner::spawn_full(
        world_w,
        events_rx_w,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_w),
        None,
        None,
    );

    let (events_m, events_rx_m) = mpsc::channel(256);
    let mut world_m =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_m.set_region("mid".into(), regions.clone());
    let (bridge_m, persist_m, handover_m) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "mid".into(), events_m)
            .await
            .unwrap();
    world_m.set_handover_tx(handover_m);
    let _tick_m = TickRunner::spawn_full(
        world_m,
        events_rx_m,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_m),
        None,
        None,
    );

    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![
            ("west".into(), bridge_w.addr),
            ("mid".into(), bridge_m.addr),
        ],
        home_region: "west".into(),
        regions: regions.clone(),
        access: Access::Local,
        persist: persist.clone(),
        spawn: shared::coords::TileCoord::new(190, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
    })
    .await
    .unwrap();

    // Bryn logs in (west) and crosses to mid.
    let mut bryn = Client::enter(gate.addr, "Bryn").await;
    bryn.send(&ClientMessage::WalkTo {
        x: 195,
        y: 10,
        run: true,
    })
    .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), bryn.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }

    // Cara logs in (west) and whispers Bryn (now on mid).
    let mut cara = Client::enter(gate.addr, "Cara").await;
    // drain welcome
    let deadline = tokio::time::Instant::now() + Duration::from_millis(300);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(100), cara.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }
    cara.send(&ClientMessage::Say {
        text: "/tell Bryn hello across".into(),
    })
    .await;

    let mut cara_saw = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), cara.recv()).await {
            Ok(Some(ServerMessage::ChannelChat {
                channel,
                name,
                text,
            })) => {
                if matches!(channel, shared::protocol::Channel::WhisperTo)
                    && name == "Bryn"
                    && text == "hello across"
                {
                    cara_saw = true;
                    break;
                }
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    let mut bryn_saw = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), bryn.recv()).await {
            Ok(Some(ServerMessage::ChannelChat {
                channel,
                name,
                text,
            })) => {
                if matches!(channel, shared::protocol::Channel::WhisperFrom)
                    && name == "Cara"
                    && text == "hello across"
                {
                    bryn_saw = true;
                    break;
                }
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(cara_saw, "sender should see whisper-to confirmation");
    assert!(bryn_saw, "target on other region should receive whisper");
}

#[tokio::test]
async fn cross_region_party_invite_and_chat_routes_through_gate() {
    let mut map = shared::collision::CollisionMap::new();
    for sx in 0..=4 {
        for sy in 0..=1 {
            map.load_square(sx, sy, 0);
        }
    }
    let regions = shared::regions::RegionMap::new(vec![
        shared::regions::Region {
            id: "west".into(),
            min: [-99, -99],
            max: [2, 99],
        },
        shared::regions::Region {
            id: "mid".into(),
            min: [3, -99],
            max: [12, 99],
        },
    ])
    .unwrap();
    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());

    let (events_w, events_rx_w) = mpsc::channel(256);
    let mut world_w =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_w.set_region("west".into(), regions.clone());
    let (bridge_w, persist_w, handover_w) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "west".into(), events_w)
            .await
            .unwrap();
    world_w.set_handover_tx(handover_w);
    let _tick_w = TickRunner::spawn_full(
        world_w,
        events_rx_w,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_w),
        None,
        None,
    );

    let (events_m, events_rx_m) = mpsc::channel(256);
    let mut world_m =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_m.set_region("mid".into(), regions.clone());
    let (bridge_m, persist_m, handover_m) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "mid".into(), events_m)
            .await
            .unwrap();
    world_m.set_handover_tx(handover_m);
    let _tick_m = TickRunner::spawn_full(
        world_m,
        events_rx_m,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_m),
        None,
        None,
    );

    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![
            ("west".into(), bridge_w.addr),
            ("mid".into(), bridge_m.addr),
        ],
        home_region: "west".into(),
        regions: regions.clone(),
        access: Access::Local,
        persist: persist.clone(),
        spawn: shared::coords::TileCoord::new(190, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
    })
    .await
    .unwrap();

    // Bryn logs in (west) and crosses to mid.
    let mut bryn = Client::enter(gate.addr, "Bryn").await;
    bryn.send(&ClientMessage::WalkTo {
        x: 195,
        y: 10,
        run: true,
    })
    .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), bryn.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }

    // Cara logs in (west) and invites Bryn (now on mid).
    let mut cara = Client::enter(gate.addr, "Cara").await;
    // drain welcome
    let deadline = tokio::time::Instant::now() + Duration::from_millis(300);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(100), cara.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }

    cara.send(&ClientMessage::Say {
        text: "/invite Bryn".into(),
    })
    .await;

    let mut bryn_invited = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), bryn.recv()).await {
            Ok(Some(ServerMessage::GameMessage { text, .. })) => {
                if text.contains("invited you to a party") {
                    bryn_invited = true;
                    break;
                }
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(
        bryn_invited,
        "target on other region should receive party invite"
    );

    bryn.send(&ClientMessage::Say {
        text: "/accept".into(),
    })
    .await;

    // both should see join messages
    let mut cara_saw_join = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), cara.recv()).await {
            Ok(Some(ServerMessage::GameMessage { text, .. })) => {
                if text.contains("joined") {
                    cara_saw_join = true;
                    break;
                }
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(cara_saw_join, "inviter should see join confirmation");

    // party chat across regions
    cara.send(&ClientMessage::Say {
        text: "/p hi party".into(),
    })
    .await;
    let mut bryn_saw_chat = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), bryn.recv()).await {
            Ok(Some(ServerMessage::ChannelChat {
                channel,
                name,
                text,
            })) => {
                if matches!(channel, shared::protocol::Channel::Party)
                    && name == "Cara"
                    && text == "hi party"
                {
                    bryn_saw_chat = true;
                    break;
                }
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(
        bryn_saw_chat,
        "party chat should reach member on other region"
    );
}

#[tokio::test]
async fn party_survives_border_crossing() {
    let mut map = shared::collision::CollisionMap::new();
    for sx in 0..=4 {
        for sy in 0..=1 {
            map.load_square(sx, sy, 0);
        }
    }
    let regions = shared::regions::RegionMap::new(vec![
        shared::regions::Region {
            id: "west".into(),
            min: [-99, -99],
            max: [2, 99],
        },
        shared::regions::Region {
            id: "mid".into(),
            min: [3, -99],
            max: [12, 99],
        },
    ])
    .unwrap();
    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());

    let (events_w, events_rx_w) = mpsc::channel(256);
    let mut world_w =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_w.set_region("west".into(), regions.clone());
    let (bridge_w, persist_w, handover_w) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "west".into(), events_w)
            .await
            .unwrap();
    world_w.set_handover_tx(handover_w);
    let _tick_w = TickRunner::spawn_full(
        world_w,
        events_rx_w,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_w),
        None,
        None,
    );

    let (events_m, events_rx_m) = mpsc::channel(256);
    let mut world_m =
        server::world::World::with_scene(WorldConfig::default(), map.clone(), Scene::default());
    world_m.set_region("mid".into(), regions.clone());
    let (bridge_m, persist_m, handover_m) =
        region::listen_named("127.0.0.1:0".parse().unwrap(), "mid".into(), events_m)
            .await
            .unwrap();
    world_m.set_handover_tx(handover_m);
    let _tick_m = TickRunner::spawn_full(
        world_m,
        events_rx_m,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(persist_m),
        None,
        None,
    );

    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![
            ("west".into(), bridge_w.addr),
            ("mid".into(), bridge_m.addr),
        ],
        home_region: "west".into(),
        regions: regions.clone(),
        access: Access::Local,
        persist: persist.clone(),
        spawn: shared::coords::TileCoord::new(190, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
    })
    .await
    .unwrap();

    let mut bryn = Client::enter(gate.addr, "Bryn").await;
    bryn.send(&ClientMessage::WalkTo {
        x: 195,
        y: 10,
        run: true,
    })
    .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), bryn.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }

    let mut cara = Client::enter(gate.addr, "Cara").await;
    let deadline = tokio::time::Instant::now() + Duration::from_millis(300);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(100), cara.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }
    cara.send(&ClientMessage::Say {
        text: "/invite Bryn".into(),
    })
    .await;
    let mut invited = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), bryn.recv()).await {
            Ok(Some(ServerMessage::GameMessage { text, .. }))
                if text.contains("invited you to a party") =>
            {
                invited = true;
                break;
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(invited, "Bryn should receive invite");
    bryn.send(&ClientMessage::Say {
        text: "/accept".into(),
    })
    .await;
    let mut joined = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), cara.recv()).await {
            Ok(Some(ServerMessage::GameMessage { text, .. })) if text.contains("joined") => {
                joined = true;
                break;
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(joined, "party should form");

    // Cara crosses border after party is formed.
    cara.send(&ClientMessage::WalkTo {
        x: 195,
        y: 10,
        run: true,
    })
    .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), cara.recv()).await {
            Ok(Some(_)) => {}
            _ => break,
        }
    }

    cara.send(&ClientMessage::Say {
        text: "/p after cross".into(),
    })
    .await;
    let mut bryn_saw = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), bryn.recv()).await {
            Ok(Some(ServerMessage::ChannelChat {
                channel,
                name,
                text,
            })) => {
                if matches!(channel, shared::protocol::Channel::Party)
                    && name == "Cara"
                    && text == "after cross"
                {
                    bryn_saw = true;
                    break;
                }
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(
        bryn_saw,
        "party chat should still work after leader crosses border"
    );

    bryn.send(&ClientMessage::Say {
        text: "/p reply".into(),
    })
    .await;
    let mut cara_saw = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), cara.recv()).await {
            Ok(Some(ServerMessage::ChannelChat {
                channel,
                name,
                text,
            })) => {
                if matches!(channel, shared::protocol::Channel::Party)
                    && name == "Bryn"
                    && text == "reply"
                {
                    cara_saw = true;
                    break;
                }
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(
        cara_saw,
        "party chat should reach member after crossing border"
    );
}

/// One region behind a gate, for the parity tests below. Handles to keep alive are returned.
async fn one_region_gate(
    access: Access,
    world_cfg: WorldConfig,
) -> (
    gate::RunningGate,
    server::persist::PersistHandle,
    server::tick::TickHandle,
    region::RegionBridge,
) {
    let map = demo_map();
    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());
    let (events_tx, events_rx) = mpsc::channel(256);
    let world = server::world::World::with_scene(world_cfg, map, Scene::default());
    let (bridge, region_persist) = region::listen("127.0.0.1:0".parse().unwrap(), events_tx)
        .await
        .unwrap();
    let tick = TickRunner::spawn_full(
        world,
        events_rx,
        Duration::from_millis(10),
        TickBudget::default(),
        Some(region_persist),
        None,
        None,
    );
    let gate = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![("west".into(), bridge.addr)],
        home_region: "west".into(),
        regions: shared::regions::parse(
            "[[region]]\nid = \"west\"\nmin = [-200, -200]\nmax = [200, 200]\n",
        )
        .unwrap(),
        access,
        persist: persist.clone(),
        spawn: shared::coords::TileCoord::new(10, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: String::new(),
        reconnect_regions: false,
    })
    .await
    .unwrap();
    (gate, persist, tick, bridge)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn second_sign_in_takes_over_live_connection() {
    let access = Access::accounts(server::access::Limits::default());
    let (gate, _persist, _tick, _bridge) =
        one_region_gate(access, WorldConfig::default().online()).await;

    let (mut first, first_id) = Client::enter_id(gate.addr, "Ada", true).await;
    // The same account signs in again while the first connection is still open.
    let (mut second, second_id) = Client::enter_id(gate.addr, "Ada", false).await;
    assert_eq!(
        first_id, second_id,
        "second sign-in should take over the same character, not load a fresh one"
    );

    // The first client is told it was taken over.
    let mut told = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), first.recv()).await {
            Ok(Some(ServerMessage::Disconnect {
                reason: shared::protocol::DisconnectReason::TakenOver,
            })) => {
                told = true;
                break;
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(told, "first client should be told it was taken over");

    // The new connection is the one at the keys now.
    second
        .send(&ClientMessage::WalkTo {
            x: 12,
            y: 10,
            run: false,
        })
        .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    let mut walked = false;
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), second.recv()).await {
            Ok(Some(ServerMessage::Sync { .. } | ServerMessage::Visibility { .. })) => {
                walked = true;
                break;
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(
        walked,
        "second client should be playing the taken-over character"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reconnect_during_linger_resumes_where_it_stood() {
    let access = Access::accounts(server::access::Limits::default());
    let (gate, _persist, _tick, _bridge) =
        one_region_gate(access, WorldConfig::default().online()).await;

    let (mut first, first_id) = Client::enter_id(gate.addr, "Ada", true).await;
    first
        .send(&ClientMessage::WalkTo {
            x: 14,
            y: 10,
            run: true,
        })
        .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    // The line drops without a goodbye: on an online world the character lingers.
    drop(first);
    tokio::time::sleep(Duration::from_millis(500)).await;

    let (mut second, second_id) = Client::enter_id(gate.addr, "Ada", false).await;
    assert_eq!(
        first_id, second_id,
        "reconnect during linger should resume the same character"
    );
    second
        .send(&ClientMessage::WalkTo {
            x: 16,
            y: 10,
            run: false,
        })
        .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    let mut walked = false;
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(200), second.recv()).await {
            Ok(Some(ServerMessage::Sync { .. } | ServerMessage::Visibility { .. })) => {
                walked = true;
                break;
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(walked, "resumed character should walk from where it stood");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn full_realm_queues_the_next_sign_in() {
    let access = Access::accounts(server::access::Limits {
        players: 1,
        ..server::access::Limits::default()
    });
    let (gate, _persist, _tick, _bridge) = one_region_gate(access, WorldConfig::default()).await;

    let mut ada = Client::enter(gate.addr, "Ada").await;

    // Ben signs in to a full realm and is put in line.
    let mut ben = Client::connect(gate.addr).await;
    ben.send(&ClientMessage::Hello(Hello {
        protocol_version: PROTOCOL_VERSION,
        client_name: "test".into(),
    }))
    .await;
    assert!(matches!(
        ben.recv().await,
        Some(ServerMessage::HelloReply(_))
    ));
    ben.send(&ClientMessage::SignIn {
        name: "Ben".into(),
        password: Password(PASSWORD.into()),
        create: true,
    })
    .await;
    let mut queued = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    while tokio::time::Instant::now() < deadline && !queued {
        match timeout(Duration::from_millis(200), ben.recv()).await {
            Ok(Some(ServerMessage::Queued { place: 1 })) => queued = true,
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(queued, "Ben should be told his place in line");

    // Ada leaves properly; Ben gets the place and comes in.
    ada.send(&ClientMessage::Goodbye).await;
    drop(ada);
    let mut accepted = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while tokio::time::Instant::now() < deadline {
        match timeout(Duration::from_millis(300), ben.recv()).await {
            Ok(Some(ServerMessage::LoginReply(LoginReply::Accepted { .. }))) => {
                accepted = true;
                break;
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(accepted, "Ben should be let in once Ada has left");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_with_the_wrong_token_is_refused_at_start() {
    // A region process expecting a token refuses a gate that sends another, and the gate's start
    // fails instead of coming up with nowhere to route anybody.
    let (events_tx, _events_rx) = mpsc::channel(256);
    let (bridge, _persist, _handover) = region::listen_named_token(
        "127.0.0.1:0".parse().unwrap(),
        "west".into(),
        events_tx,
        Some("the right token".into()),
    )
    .await
    .unwrap();
    let store = SqliteStore::open(std::path::Path::new(":memory:"))
        .await
        .unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());
    let started = gate::start(gate::GateConfig {
        public_addr: "127.0.0.1:0".parse().unwrap(),
        region_addrs: vec![("west".into(), bridge.addr)],
        home_region: "west".into(),
        regions: shared::regions::parse(
            "[[region]]\nid = \"west\"\nmin = [-200, -200]\nmax = [200, 200]\n",
        )
        .unwrap(),
        access: Access::Local,
        persist,
        spawn: shared::coords::TileCoord::new(10, 10, 0),
        arrivals: false,
        load_timeout: Duration::from_secs(5),
        fingerprint: 0,
        tls: None,
        realm_token: "the wrong token".into(),
        reconnect_regions: false,
    })
    .await;
    assert!(
        started.is_err(),
        "gate must not start against a refusing region"
    );
    bridge.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn separate_process_region_serves_and_saves_through_the_gate() {
    // The stage-5 shape `server --realm` runs: the gate here, the region ticking in a real
    // `region` child process (built beside this test as CARGO_BIN_EXE_region), saves forwarded
    // back over the channel into the gate's database file.
    use server::realm::runner::{RealmConfig, start_realm};
    let content =
        std::fs::canonicalize(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content"))
            .unwrap();
    let regions = shared::regions::RegionMap::new(vec![shared::regions::Region {
        id: "west".into(),
        min: [-99, -99],
        max: [99, 99],
    }])
    .unwrap();
    let spawn = shared::anchors::all()
        .iter()
        .find(|a| a.level == 0 && !a.isolated)
        .unwrap()
        .tile();
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("realm.db");
    let realm = start_realm(RealmConfig {
        content,
        regions,
        spawn,
        tick: Duration::from_millis(10),
        seed: 1,
        online: false,
        dev: false,
        db_path: Some(db_path.clone()),
        bind: "127.0.0.1:0".parse().unwrap(),
        access: Access::Local,
        tls: None,
        separate_processes: true,
        region_exe: Some(env!("CARGO_BIN_EXE_region").into()),
    })
    .await
    .unwrap();
    assert_eq!(realm.regions.len(), 1);
    let child_pid = realm.regions[0]
        .child_pid
        .expect("a separate-process region");
    assert_ne!(
        child_pid,
        std::process::id(),
        "the region must tick in its own process, not this one"
    );

    let mut c = Client::enter(realm.gate_addr, "Proc").await;
    c.send(&ClientMessage::WalkTo {
        x: spawn.x + 3,
        y: spawn.y,
        run: false,
    })
    .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let mut walked = false;
    while tokio::time::Instant::now() < deadline && !walked {
        match timeout(Duration::from_millis(200), c.recv()).await {
            Ok(Some(ServerMessage::Sync { .. } | ServerMessage::Visibility { .. })) => {
                walked = true;
            }
            Ok(Some(_)) => {}
            _ => {}
        }
    }
    assert!(walked, "the child region should answer through the gate");
    c.send(&ClientMessage::Goodbye).await;
    drop(c);
    tokio::time::sleep(Duration::from_millis(800)).await;
    realm.stop().await;

    // The save crossed back into the gate's store: reopening the file finds the character.
    let store = SqliteStore::open(&db_path).await.unwrap();
    let (persist, _persistence) = Persistence::start_with(store, PersistConfig::default());
    let loaded = persist
        .load(
            "Proc".to_owned(),
            server::persist::snapshot::CharacterSnapshot {
                inventory: Vec::new(),
                worn: Vec::new(),
                bank: Vec::new(),
                implants: Vec::new(),
                known_stops: Some(Vec::new()),
                lost: Vec::new(),
                ignored: Vec::new(),
                vars: Vec::new(),
                skills: Vec::new(),
                pools: Vec::new(),
                cache: None,
                position: spawn,
                layout: String::new(),
            },
        )
        .await
        .unwrap();
    assert!(
        !loaded.is_new,
        "character ticked by the child process should have been saved through the gate"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dead_region_process_is_restarted_and_accepts_players_again() {
    // A crashed region process is respawned by the runner on the same address; the gate drops the
    // dead region's sessions and redials, so a fresh sign-in reaches the new process.
    use server::realm::runner::{RealmConfig, start_realm};
    let content =
        std::fs::canonicalize(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content"))
            .unwrap();
    let regions = shared::regions::RegionMap::new(vec![shared::regions::Region {
        id: "west".into(),
        min: [-99, -99],
        max: [99, 99],
    }])
    .unwrap();
    let spawn = shared::anchors::all()
        .iter()
        .find(|a| a.level == 0 && !a.isolated)
        .unwrap()
        .tile();
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("realm.db");
    let realm = start_realm(RealmConfig {
        content,
        regions,
        spawn,
        tick: Duration::from_millis(10),
        seed: 1,
        online: false,
        dev: false,
        db_path: Some(db_path.clone()),
        bind: "127.0.0.1:0".parse().unwrap(),
        access: Access::Local,
        tls: None,
        separate_processes: true,
        region_exe: Some(env!("CARGO_BIN_EXE_region").into()),
    })
    .await
    .unwrap();
    let pid = realm.regions[0].child_pid.expect("child pid");

    let mut c = Client::enter(realm.gate_addr, "Ada").await;
    // Kill the region hard. The runner should restart it; the gate should drop Ada and redial.
    kill_process(pid);
    // Ada's connection is dropped when the gate loses the region.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let mut saw_disconnect = false;
    while tokio::time::Instant::now() < deadline && !saw_disconnect {
        match timeout(Duration::from_millis(200), c.recv()).await {
            Ok(Some(ServerMessage::Disconnect { .. }) | None) => saw_disconnect = true,
            Ok(Some(_)) => {}
            Err(_) => {}
        }
    }
    assert!(
        saw_disconnect,
        "player should be disconnected when their region dies"
    );

    // Wait for the runner to respawn the region and the gate to redial it.
    // (world load + gate redial backoff; generous for debug builds.)
    let deadline = tokio::time::Instant::now() + Duration::from_secs(45);
    let mut admitted = false;
    while tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let Ok(stream) = TcpStream::connect(realm.gate_addr).await else {
            continue;
        };
        let mut probe = Client {
            stream,
            fb: FrameBuffer::new(),
        };
        probe
            .send(&ClientMessage::Hello(Hello {
                protocol_version: PROTOCOL_VERSION,
                client_name: "test".into(),
            }))
            .await;
        let Some(ServerMessage::HelloReply(_)) = probe.recv().await else {
            continue;
        };
        probe
            .send(&ClientMessage::SignIn {
                name: "Ben".into(),
                password: Password(PASSWORD.into()),
                create: true,
            })
            .await;
        let reply = probe.recv().await;
        if !matches!(
            reply,
            Some(ServerMessage::LoginReply(LoginReply::Accepted { .. }))
        ) {
            continue;
        }
        if matches!(probe.recv().await, Some(ServerMessage::Welcome { .. })) {
            probe.send(&ClientMessage::Goodbye).await;
            admitted = true;
            break;
        }
    }
    assert!(admitted, "fresh sign-in should work after region restart");
    realm.stop().await;
}

fn kill_process(pid: u32) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("kill")
            .args(["-9", &pid.to_string()])
            .status();
    }
}
