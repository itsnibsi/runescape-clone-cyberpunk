use super::proto::RealmMsg;
use super::wire;
use crate::access::Access;
use crate::online::{OnlineClaim, OnlineSet};
use crate::persist::actor::unix_now;
use crate::persist::moderation::Rank;
use crate::persist::snapshot::CharacterSnapshot;
use crate::persist::{LoadedCharacter, PersistHandle};
use crate::world::player::PlayerProfile;
use shared::coords::TileCoord;
use shared::names::{canonical_key, validate_name};
use shared::protocol::{
    ClientMessage, FrameBuffer, HelloReply, LoginRejection, LoginReply, ServerMessage, decode,
    encode_frame, negotiate, password_fits,
};
use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, mpsc};
use tokio::time::timeout;

#[derive(Clone)]
pub struct GateConfig {
    pub public_addr: SocketAddr,
    pub region_addr: SocketAddr,
    pub access: Access,
    pub persist: PersistHandle,
    pub spawn: TileCoord,
    pub arrivals: bool,
    pub load_timeout: Duration,
    pub fingerprint: u64,
}

pub struct RunningGate {
    pub addr: SocketAddr,
    task: tokio::task::JoinHandle<()>,
}

impl RunningGate {
    pub async fn stop(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

struct RegionLink {
    tx: mpsc::Sender<RealmMsg>,
    routes: Arc<Mutex<HashMap<u64, mpsc::Sender<Vec<u8>>>>>,
}

#[derive(Default)]
struct Claims {
    inner: Mutex<HashMap<u64, (String, OnlineClaim)>>,
}

impl Claims {
    async fn insert(&self, session: u64, key: String, claim: OnlineClaim) {
        self.inner.lock().await.insert(session, (key, claim));
    }

    async fn release(&self, session: u64, key: &str) {
        let mut inner = self.inner.lock().await;
        let matches = inner
            .get(&session)
            .is_some_and(|(k, _)| k == key || key.is_empty());
        if matches {
            inner.remove(&session); // drops the OnlineClaim
        }
    }

    async fn release_session(&self, session: u64) {
        self.inner.lock().await.remove(&session);
    }
}

pub async fn start(cfg: GateConfig) -> io::Result<RunningGate> {
    let listener = TcpListener::bind(cfg.public_addr).await?;
    let addr = listener.local_addr()?;
    let online = OnlineSet::default();
    let claims = Arc::new(Claims::default());
    let region = connect_region(cfg.region_addr, cfg.persist.clone(), claims.clone()).await?;
    let cfg = Arc::new(cfg);
    let task = tokio::spawn(async move {
        let mut next_session = 1u64;
        loop {
            let Ok((stream, peer)) = listener.accept().await else {
                break;
            };
            let session = next_session;
            next_session += 1;
            let cfg = cfg.clone();
            let online = online.clone();
            let region = RegionLink {
                tx: region.tx.clone(),
                routes: region.routes.clone(),
            };
            let claims = claims.clone();
            tokio::spawn(async move {
                let _ = handle_client(stream, peer, session, cfg, online, region, claims).await;
            });
        }
    });
    Ok(RunningGate { addr, task })
}

async fn connect_region(
    addr: SocketAddr,
    persist: PersistHandle,
    claims: Arc<Claims>,
) -> io::Result<RegionLink> {
    let stream = TcpStream::connect(addr).await?;
    let (mut read, mut write) = stream.into_split();
    let (tx, mut rx) = mpsc::channel::<RealmMsg>(256);
    let routes: Arc<Mutex<HashMap<u64, mpsc::Sender<Vec<u8>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let routes_in = routes.clone();

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let bytes = wire::encode(&msg)?;
            write.write_all(&bytes).await?;
        }
        io::Result::Ok(())
    });

    tx.send(RealmMsg::Hello {
        proto: super::proto::REALM_PROTO,
        region_id: "gate".into(),
        squares: Vec::new(),
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "realm channel closed"))?;

    tokio::spawn(async move {
        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
        loop {
            let n = match read.read(&mut tmp).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            buf.extend_from_slice(&tmp[..n]);
            loop {
                let msg = match wire::decode(&buf) {
                    Ok(Some((msg, used))) => {
                        buf.drain(..used);
                        msg
                    }
                    Ok(None) => break,
                    Err(_) => return,
                };
                match msg {
                    RealmMsg::ServerFrame { session, bytes } => {
                        let tx = routes_in.lock().await.get(&session).cloned();
                        if let Some(tx) = tx {
                            let _ = tx.send(bytes).await;
                        }
                    }
                    RealmMsg::Disconnect { session, .. } => {
                        routes_in.lock().await.remove(&session);
                        claims.release_session(session).await;
                    }
                    RealmMsg::Save { requests } => {
                        match serde_json::from_slice::<Vec<crate::persist::SaveRequest>>(&requests)
                        {
                            Ok(saves) => persist.try_save_all(saves),
                            Err(e) => tracing::warn!(error = %e, "bad save payload from region"),
                        }
                    }
                    RealmMsg::Record { audit } => {
                        match serde_json::from_slice::<Vec<crate::persist::AuditEntry>>(&audit) {
                            Ok(lines) => persist.try_record(lines),
                            Err(e) => tracing::warn!(error = %e, "bad audit payload from region"),
                        }
                    }
                    RealmMsg::ClaimRelease { session, key } => {
                        // Save was forwarded on this same ordered channel before this message,
                        // so it is already queued in the persist actor (ADR 0038 invariant).
                        claims.release(session, &key).await;
                    }
                    _ => {}
                }
            }
        }
    });

    Ok(RegionLink { tx, routes })
}

async fn handle_client(
    stream: TcpStream,
    _peer: SocketAddr,
    session: u64,
    cfg: Arc<GateConfig>,
    online: OnlineSet,
    region: RegionLink,
    claims: Arc<Claims>,
) -> io::Result<()> {
    let (mut read, mut write) = stream.into_split();
    let mut fb = FrameBuffer::new();
    let mut tmp = [0u8; 1024];

    let hello = read_msg::<ClientMessage>(&mut read, &mut fb, &mut tmp).await?;
    let ClientMessage::Hello(hello) = hello else {
        return Ok(());
    };
    let reply = negotiate(&hello);
    let accepted = matches!(reply, HelloReply::Accepted { .. });
    write
        .write_all(&encode_frame(&ServerMessage::HelloReply(reply)).map_err(io::Error::other)?)
        .await?;
    if !accepted {
        return Ok(());
    }

    let msg = read_msg::<ClientMessage>(&mut read, &mut fb, &mut tmp).await?;
    let ClientMessage::SignIn {
        name,
        password,
        create,
    } = msg
    else {
        return Ok(());
    };
    let name = name.trim().to_string();
    let key = canonical_key(&name);
    if let Err(msg) = validate_name(&name) {
        let _ =
            write_login_refused(&mut write, LoginRejection::InvalidName, &msg.to_string()).await;
        return Ok(());
    }
    if !password_fits(&password.0) {
        let _ = write_login_refused(&mut write, LoginRejection::WeakPassword, "bad password").await;
        return Ok(());
    }
    let mut rank = Rank::Player;
    let mut mute_ticks = None;
    if let Some(gate) = cfg.access.gate() {
        let stored = cfg
            .persist
            .password_hash(&key)
            .await
            .map_err(io::Error::other)?;
        let stored = if let Some(stored) = stored {
            stored
        } else {
            if !create {
                let _ = write_login_refused(
                    &mut write,
                    LoginRejection::BadCredentials,
                    "wrong password",
                )
                .await;
                return Ok(());
            }
            let Some(hash) = gate.hash(password.0.clone()).await else {
                let _ = write_login_refused(&mut write, LoginRejection::ServerBusy, "hash failed")
                    .await;
                return Ok(());
            };
            let _ = cfg
                .persist
                .create_account(name.clone(), hash)
                .await
                .map_err(io::Error::other)?;
            cfg.persist
                .password_hash(&key)
                .await
                .map_err(io::Error::other)?
                .ok_or_else(|| io::Error::other("account missing after create"))?
        };
        if !gate.matches(password.0.clone(), stored).await {
            let _ =
                write_login_refused(&mut write, LoginRejection::BadCredentials, "wrong password")
                    .await;
            return Ok(());
        }
        let standing = cfg.persist.standing(&key).await.map_err(io::Error::other)?;
        if let Some(ban) = standing.ban {
            let _ = write_login_banned(&mut write, ban.left(unix_now()), &ban.why).await;
            return Ok(());
        }
        rank = standing.rank;
        mute_ticks = standing
            .mute
            .as_ref()
            .map(|m| crate::world::orders::until_tick(0, m.left(unix_now())));
    } else if create {
        let _ = cfg
            .persist
            .create_account(name.clone(), String::new())
            .await
            .map_err(io::Error::other)?;
    }

    let Some(claim) = online.claim(&key) else {
        let _ = write_login_refused(
            &mut write,
            LoginRejection::AlreadyLoggedIn,
            "already logged in",
        )
        .await;
        return Ok(());
    };

    let loaded = load_profile(&name, &cfg).await.map_err(io::Error::other)?;
    let profile = profile_of(loaded, cfg.arrivals);
    let profile_bytes = serde_json::to_vec(&profile).map_err(io::Error::other)?;

    let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(256);
    region.routes.lock().await.insert(session, out_tx);
    claims.insert(session, key.clone(), claim).await;
    region
        .tx
        .send(RealmMsg::Admit {
            session,
            key: key.clone(),
            profile: profile_bytes,
            rank: rank as u8,
            mute_ticks,
        })
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "region down"))?;

    let accepted = ServerMessage::LoginReply(LoginReply::Accepted {
        fingerprint: cfg.fingerprint,
    });
    write
        .write_all(&encode_frame(&accepted).map_err(io::Error::other)?)
        .await?;

    let (client_done_tx, mut client_done_rx) = mpsc::channel::<()>(1);
    let writer = tokio::spawn(async move {
        while let Some(bytes) = out_rx.recv().await {
            if write.write_all(&bytes).await.is_err() {
                break;
            }
        }
        let _ = client_done_tx.send(()).await;
    });

    loop {
        tokio::select! {
            _ = client_done_rx.recv() => break,
            r = read.read(&mut tmp) => {
                let n = match r { Ok(0) | Err(_) => break, Ok(n) => n };
                fb.push(&tmp[..n]);
                while let Some(frame) = fb.next_frame().map_err(io::Error::other)? {
                    if region.tx.send(RealmMsg::ClientFrame { session, bytes: frame.clone() }).await.is_err() { break; }
                    if let Ok(ClientMessage::Goodbye) = decode::<ClientMessage>(&frame) { /* region handles */ }
                }
            }
        }
    }

    region.routes.lock().await.remove(&session);
    let _ = region
        .tx
        .send(RealmMsg::Disconnect {
            session,
            reason: "disconnect".into(),
        })
        .await;
    // Do NOT release the claim here: the region will forward the final save and then send ClaimRelease.
    writer.abort();
    Ok(())
}

async fn load_profile(name: &str, cfg: &GateConfig) -> io::Result<LoadedCharacter> {
    let spawn = CharacterSnapshot {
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
        position: cfg.spawn,
        layout: String::new(),
    };
    match timeout(cfg.load_timeout, cfg.persist.load(name.to_owned(), spawn)).await {
        Ok(Ok(loaded)) => Ok(loaded),
        Ok(Err(e)) => Err(io::Error::other(e.to_string())),
        Err(_) => Err(io::Error::new(io::ErrorKind::TimedOut, "load timeout")),
    }
}

fn profile_of(loaded: LoadedCharacter, arrivals: bool) -> PlayerProfile {
    let saved = loaded.snapshot;
    PlayerProfile {
        inventory: saved.inventory,
        worn: saved.worn,
        bank: saved.bank,
        implants: saved.implants,
        known_stops: saved.known_stops,
        lost: saved.lost,
        ignored: saved.ignored,
        vars: saved.vars,
        skills: saved.skills,
        pools: saved.pools,
        cache: saved.cache,
        character_id: loaded.id,
        name: loaded.name,
        position: saved.position,
        layout: saved.layout,
        arrive: loaded.is_new && arrivals,
        rank: Rank::Player,
        muted_until: None,
    }
}

async fn read_msg<T: serde::de::DeserializeOwned>(
    read: &mut (impl AsyncReadExt + Unpin),
    fb: &mut FrameBuffer,
    tmp: &mut [u8],
) -> io::Result<T> {
    loop {
        if let Some(frame) = fb.next_frame().map_err(io::Error::other)? {
            return decode(&frame).map_err(io::Error::other);
        }
        let n = read.read(tmp).await?;
        if n == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "closed"));
        }
        fb.push(&tmp[..n]);
    }
}

async fn write_login_refused(
    write: &mut (impl AsyncWriteExt + Unpin),
    reason: LoginRejection,
    _message: &str,
) -> io::Result<()> {
    let msg = ServerMessage::LoginReply(LoginReply::Rejected(reason));
    write
        .write_all(&encode_frame(&msg).map_err(io::Error::other)?)
        .await
}

async fn write_login_banned(
    write: &mut (impl AsyncWriteExt + Unpin),
    seconds_left: Option<u64>,
    why: &str,
) -> io::Result<()> {
    let msg = ServerMessage::LoginReply(LoginReply::Banned {
        seconds_left,
        why: why.into(),
    });
    write
        .write_all(&encode_frame(&msg).map_err(io::Error::other)?)
        .await
}
