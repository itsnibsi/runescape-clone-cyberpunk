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
    Channel, ClientMessage, FrameBuffer, HelloReply, LoginRejection, LoginReply, ServerMessage,
    decode, encode_frame, negotiate, password_fits,
};
use shared::social::{Command as SocialCommand, parse as parse_command};
use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, mpsc};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;

#[derive(Clone)]
pub struct GateConfig {
    pub public_addr: SocketAddr,
    pub region_addrs: Vec<(String, SocketAddr)>,
    pub home_region: String,
    pub access: Access,
    pub persist: PersistHandle,
    pub spawn: TileCoord,
    pub arrivals: bool,
    pub load_timeout: Duration,
    pub fingerprint: u64,
    pub tls: Option<Arc<rustls::ServerConfig>>,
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

struct SessionRoute {
    region: String,
    out: mpsc::Sender<Vec<u8>>,
}

#[derive(Default)]
struct Directory {
    regions: Mutex<HashMap<String, mpsc::Sender<RealmMsg>>>,
    sessions: Mutex<HashMap<u64, SessionRoute>>, // session -> current region + client out
    pending_handover: Mutex<HashMap<u64, String>>, // token -> from_region
    name_to_session: Mutex<HashMap<String, u64>>, // canonical -> session
    session_to_name: Mutex<HashMap<u64, (String, String)>>, // session -> (display, canonical)
    party: Mutex<PartyBook>,
}

impl Directory {
    async fn region_tx(&self, region: &str) -> Option<mpsc::Sender<RealmMsg>> {
        self.regions.lock().await.get(region).cloned()
    }
    async fn session_region_tx(&self, session: u64) -> Option<mpsc::Sender<RealmMsg>> {
        let region = self.sessions.lock().await.get(&session)?.region.clone();
        self.region_tx(&region).await
    }
    async fn set_session(&self, session: u64, region: String, out: mpsc::Sender<Vec<u8>>) {
        self.sessions
            .lock()
            .await
            .insert(session, SessionRoute { region, out });
    }
    async fn retarget(&self, session: u64, region: String) {
        if let Some(s) = self.sessions.lock().await.get_mut(&session) {
            s.region = region;
        }
    }
    async fn remove_session(&self, session: u64) {
        self.sessions.lock().await.remove(&session);
    }
    async fn client_out(&self, session: u64) -> Option<mpsc::Sender<Vec<u8>>> {
        self.sessions
            .lock()
            .await
            .get(&session)
            .map(|s| s.out.clone())
    }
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
            inner.remove(&session);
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
    let dir = Arc::new(Directory::default());
    for (id, region_addr) in &cfg.region_addrs {
        connect_region(
            id.clone(),
            *region_addr,
            cfg.persist.clone(),
            claims.clone(),
            dir.clone(),
        )
        .await?;
    }
    let tls = cfg.tls.clone().map(TlsAcceptor::from);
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
            let dir = dir.clone();
            let claims = claims.clone();
            let tls = tls.clone();
            tokio::spawn(async move {
                let result = if let Some(tls) = tls {
                    match timeout(Duration::from_secs(10), tls.accept(stream)).await {
                        Ok(Ok(stream)) => {
                            handle_client(stream, peer, session, cfg, online, dir, claims).await
                        }
                        Ok(Err(e)) => Err(io::Error::other(e)),
                        Err(_) => Err(io::Error::new(io::ErrorKind::TimedOut, "tls handshake")),
                    }
                } else {
                    handle_client(stream, peer, session, cfg, online, dir, claims).await
                };
                if let Err(e) = result {
                    tracing::debug!(session, peer = %peer, error = %e, "gate client ended");
                }
            });
        }
    });
    Ok(RunningGate { addr, task })
}

async fn connect_region(
    region_id: String,
    addr: SocketAddr,
    persist: PersistHandle,
    claims: Arc<Claims>,
    dir: Arc<Directory>,
) -> io::Result<()> {
    let stream = TcpStream::connect(addr).await?;
    let (mut read, mut write) = stream.into_split();
    let (tx, mut rx) = mpsc::channel::<RealmMsg>(256);
    dir.regions
        .lock()
        .await
        .insert(region_id.clone(), tx.clone());

    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let bytes = wire::encode(&msg)?;
            write.write_all(&bytes).await?;
        }
        io::Result::Ok(())
    });

    tx.send(RealmMsg::Hello {
        proto: super::proto::REALM_PROTO,
        region_id: region_id.clone(),
        squares: Vec::new(),
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "realm channel closed"))?;

    let dir_in = dir.clone();
    let region_id_in = region_id.clone();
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
                        if let Some(out) = dir_in.client_out(session).await {
                            let _ = out.send(bytes).await;
                        }
                    }
                    RealmMsg::Disconnect { session, .. } => {
                        dir_in.remove_session(session).await;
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
                    RealmMsg::HandoverOffer {
                        token,
                        to_region,
                        session,
                        key,
                        rank,
                        mute_ticks,
                        profile,
                    } => {
                        dir_in
                            .pending_handover
                            .lock()
                            .await
                            .insert(token, region_id_in.clone());
                        if let Some(target_tx) = dir_in.region_tx(&to_region).await {
                            let _ = target_tx
                                .send(RealmMsg::HandoverDeliver {
                                    token,
                                    from_region: region_id_in.clone(),
                                    session,
                                    key,
                                    rank,
                                    mute_ticks,
                                    profile,
                                })
                                .await;
                        } else if let Some(source_tx) = dir_in.region_tx(&region_id_in).await {
                            let _ = source_tx
                                .send(RealmMsg::HandoverAbort {
                                    token,
                                    session,
                                    reason: "unknown region".into(),
                                })
                                .await;
                        }
                    }
                    RealmMsg::HandoverAccept { token, session } => {
                        let from = dir_in.pending_handover.lock().await.remove(&token);
                        if let Some(from_region) = from {
                            // Accept comes from the target region (this handler is running on that region's channel).
                            dir_in.retarget(session, region_id_in.clone()).await;
                            if let Some(source_tx) = dir_in.region_tx(&from_region).await {
                                let _ = source_tx
                                    .send(RealmMsg::HandoverCommit { token, session })
                                    .await;
                            }
                            // Moved session changed region; refresh party mirrors on both sides.
                            resync_party_for(&dir_in, session).await;
                        }
                    }
                    RealmMsg::HandoverRefuse {
                        token,
                        session,
                        reason,
                    } => {
                        let from = dir_in.pending_handover.lock().await.remove(&token);
                        if let Some(from_region) = from
                            && let Some(source_tx) = dir_in.region_tx(&from_region).await
                        {
                            let _ = source_tx
                                .send(RealmMsg::HandoverAbort {
                                    token,
                                    session,
                                    reason,
                                })
                                .await;
                        }
                    }
                    _ => {}
                }
            }
        }
    });
    Ok(())
}

async fn handle_client<S>(
    stream: S,
    _peer: SocketAddr,
    session: u64,
    cfg: Arc<GateConfig>,
    online: OnlineSet,
    dir: Arc<Directory>,
    claims: Arc<Claims>,
) -> io::Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (mut read, mut write) = tokio::io::split(stream);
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
    let home = cfg.home_region.clone();
    let Some(home_tx) = dir.region_tx(&home).await else {
        return Err(io::Error::new(
            io::ErrorKind::NotConnected,
            "home region missing",
        ));
    };
    dir.set_session(session, home.clone(), out_tx).await;
    dir.name_to_session
        .lock()
        .await
        .insert(key.clone(), session);
    dir.session_to_name
        .lock()
        .await
        .insert(session, (name.clone(), key.clone()));
    claims.insert(session, key.clone(), claim).await;
    home_tx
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
                    if let Ok(ClientMessage::Say { text }) = decode::<ClientMessage>(&frame) {
                        if let Some((target, body)) = parse_whisper(&text)
                            && try_cross_region_whisper(session, &dir, &target, &body).await
                        {
                            continue;
                        }
                        if is_world_chat(&text) {
                            let regions = dir.regions.lock().await;
                            for tx in regions.values() {
                                let _ = tx
                                    .send(RealmMsg::ClientFrame {
                                        session,
                                        bytes: frame.clone(),
                                    })
                                    .await;
                            }
                            continue;
                        }
                        if try_handle_party_command(session, &dir, &text).await {
                            continue;
                        }
                    }
                    let Some(region_tx) = dir.session_region_tx(session).await else { break; };
                    if region_tx.send(RealmMsg::ClientFrame { session, bytes: frame.clone() }).await.is_err() { break; }
                    // Goodbye handled by region.
                }
            }
        }
    }

    let region_tx = dir
        .session_region_tx(session)
        .await
        .or(dir.region_tx(&home).await);
    // Leave realm-global party before removing name mapping.
    let _ = handle_leave(session, &dir).await;
    {
        let mut party = dir.party.lock().await;
        party.invites.remove(&session);
        party.invites.retain(|_, (from, _)| *from != session);
    }
    dir.remove_session(session).await;
    if let Some((_, canon)) = dir.session_to_name.lock().await.remove(&session) {
        dir.name_to_session.lock().await.remove(&canon);
    }
    if let Some(region_tx) = region_tx {
        let _ = region_tx
            .send(RealmMsg::Disconnect {
                session,
                reason: "disconnect".into(),
            })
            .await;
    }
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

#[derive(Default)]
struct PartyBook {
    parties: HashMap<u32, Vec<u64>>, // leader first
    party_of: HashMap<u64, u32>,
    invites: HashMap<u64, (u64, std::time::Instant)>, // to -> (from, expires)
    next_party: u32,
}

impl PartyBook {
    fn leave_members(&mut self, session: u64) -> Option<Vec<u64>> {
        let number = self.party_of.remove(&session)?;
        let members = self.parties.get_mut(&number)?;
        members.retain(|&m| m != session);
        let left = members.clone();
        if left.len() < 2 {
            self.parties.remove(&number);
            for m in &left {
                self.party_of.remove(m);
            }
            return Some(Vec::new());
        }
        Some(left)
    }

    fn party_members(&self, session: u64) -> Vec<u64> {
        let Some(n) = self.party_of.get(&session) else {
            return Vec::new();
        };
        self.parties.get(n).cloned().unwrap_or_default()
    }
}

fn is_world_chat(text: &str) -> bool {
    let lower = text.trim_start();
    lower.starts_with("/world")
        || lower.starts_with("/g ")
        || lower == "/g"
        || lower.starts_with('!')
}

fn parse_whisper(text: &str) -> Option<(String, String)> {
    let rest = text
        .strip_prefix("/tell ")
        .or_else(|| text.strip_prefix("/w "))?;
    let mut parts = rest.splitn(2, ' ');
    let target = parts.next()?.trim();
    let body = parts.next()?.trim();
    if target.is_empty() || body.is_empty() {
        return None;
    }
    Some((target.to_string(), body.to_string()))
}

async fn try_cross_region_whisper(session: u64, dir: &Directory, target: &str, body: &str) -> bool {
    let target_key = canonical_key(target);
    let Some(target_session) = dir.name_to_session.lock().await.get(&target_key).copied() else {
        return false;
    };
    if target_session == session {
        return false;
    }
    let (sender_region, sender_name) = {
        let sessions = dir.sessions.lock().await;
        let names = dir.session_to_name.lock().await;
        let Some(sr) = sessions.get(&session) else {
            return false;
        };
        let Some((n, _)) = names.get(&session) else {
            return false;
        };
        (sr.region.clone(), n.clone())
    };
    let (target_region, target_name, target_out) = {
        let sessions = dir.sessions.lock().await;
        let names = dir.session_to_name.lock().await;
        let Some(tr) = sessions.get(&target_session) else {
            return false;
        };
        let Some((n, _)) = names.get(&target_session) else {
            return false;
        };
        (tr.region.clone(), n.clone(), tr.out.clone())
    };
    if sender_region == target_region {
        return false;
    }
    let Some(sender_out) = dir.client_out(session).await else {
        return false;
    };
    let to_sender = ServerMessage::ChannelChat {
        channel: Channel::WhisperTo,
        name: target_name,
        text: body.to_string(),
    };
    let to_target = ServerMessage::ChannelChat {
        channel: Channel::WhisperFrom,
        name: sender_name,
        text: body.to_string(),
    };
    let Ok(a) = encode_frame(&to_sender) else {
        return false;
    };
    let Ok(b) = encode_frame(&to_target) else {
        return false;
    };
    let _ = sender_out.send(a).await;
    let _ = target_out.send(b).await;
    true
}
async fn send_direct(dir: &Directory, session: u64, msg: ServerMessage) {
    if let Some(out) = dir.client_out(session).await
        && let Ok(bytes) = encode_frame(&msg)
    {
        let _ = out.send(bytes).await;
    }
}

async fn send_party_sync(dir: &Directory, session: u64, members: Vec<u64>) {
    let Some(region) = dir
        .sessions
        .lock()
        .await
        .get(&session)
        .map(|s| s.region.clone())
    else {
        return;
    };
    let Some(tx) = dir.region_tx(&region).await else {
        return;
    };
    // only include members that are on this same region (local party view for loot/credit)
    let local_members: Vec<u64> = {
        let sessions = dir.sessions.lock().await;
        members
            .into_iter()
            .filter(|m| sessions.get(m).is_some_and(|s| s.region == region))
            .collect()
    };
    let _ = tx
        .send(RealmMsg::PartySync {
            session,
            members: local_members,
        })
        .await;
}

async fn resync_party_for(dir: &Directory, session: u64) {
    let members = dir.party.lock().await.party_members(session);
    if members.is_empty() {
        return;
    }
    for &m in &members {
        send_party_sync(dir, m, members.clone()).await;
    }
}

fn game_msg(text: impl Into<String>) -> ServerMessage {
    ServerMessage::GameMessage {
        speaker: None,
        text: text.into(),
    }
}

async fn try_handle_party_command(session: u64, dir: &Directory, text: &str) -> bool {
    let Some(cmd) = parse_command(text) else {
        return false;
    };
    match cmd {
        SocialCommand::Invite(name) => handle_invite(session, dir, name).await,
        SocialCommand::Accept => handle_accept(session, dir).await,
        SocialCommand::Decline => handle_decline(session, dir).await,
        SocialCommand::Leave => handle_leave(session, dir).await,
        SocialCommand::Kick(name) => handle_kick(session, dir, name).await,
        SocialCommand::Party => handle_party_list(session, dir).await,
        SocialCommand::PartySay(body) => handle_party_say(session, dir, body).await,
        _ => false,
    }
}

async fn session_name(dir: &Directory, session: u64) -> Option<String> {
    dir.session_to_name
        .lock()
        .await
        .get(&session)
        .map(|(n, _)| n.clone())
}

async fn session_region(dir: &Directory, session: u64) -> Option<String> {
    dir.sessions
        .lock()
        .await
        .get(&session)
        .map(|s| s.region.clone())
}

async fn handle_invite(session: u64, dir: &Directory, name: &str) -> bool {
    let target_key = canonical_key(name);
    let Some(target_session) = dir.name_to_session.lock().await.get(&target_key).copied() else {
        // might be local to region; let region handle
        return false;
    };
    if target_session == session {
        send_direct(dir, session, game_msg("You cannot invite yourself.")).await;
        return true;
    }
    let sender_region = session_region(dir, session).await;
    let target_region = session_region(dir, target_session).await;
    let sender_in_gate_party = !dir.party.lock().await.party_members(session).is_empty();
    let target_in_gate_party = !dir
        .party
        .lock()
        .await
        .party_members(target_session)
        .is_empty();
    let cross = sender_region != target_region;
    if !cross && !sender_in_gate_party && !target_in_gate_party {
        return false; // let local world handle
    }
    let sender_name = session_name(dir, session)
        .await
        .unwrap_or_else(|| "Someone".into());
    let target_name = session_name(dir, target_session)
        .await
        .unwrap_or_else(|| name.to_string());
    {
        let mut party = dir.party.lock().await;
        if party.party_members(target_session).len() > 1 {
            drop(party);
            send_direct(
                dir,
                session,
                game_msg(format!("{target_name} is in a party already.")),
            )
            .await;
            return true;
        }
        let members = party.party_members(session);
        if !members.is_empty() && members.first().copied() != Some(session) {
            send_direct(dir, session, game_msg("Only a party's leader can do that.")).await;
            return true;
        }
        if members.len() >= shared::social::PARTY_MAX {
            send_direct(
                dir,
                session,
                game_msg("That party has no room for one more."),
            )
            .await;
            return true;
        }
        party.invites.insert(
            target_session,
            (session, std::time::Instant::now() + Duration::from_secs(60)),
        );
    }
    send_direct(
        dir,
        session,
        game_msg(format!("You invite {target_name} to your party.")),
    )
    .await;
    send_direct(
        dir,
        target_session,
        game_msg(format!(
            "{sender_name} has invited you to a party. /accept or /decline."
        )),
    )
    .await;
    true
}
async fn handle_accept(session: u64, dir: &Directory) -> bool {
    let invite = {
        let mut party = dir.party.lock().await;
        let Some((from, expires)) = party.invites.get(&session).copied() else {
            return false; // no gate invite; let region handle (trade etc.)
        };
        if std::time::Instant::now() > expires {
            party.invites.remove(&session);
            drop(party);
            send_direct(dir, session, game_msg("That invitation has lapsed.")).await;
            return true;
        }
        party.invites.remove(&session);
        from
    };
    let Some(inviter_name) = session_name(dir, invite).await else {
        send_direct(dir, session, game_msg("Nobody has invited you.")).await;
        return true;
    };
    let joiner_name = session_name(dir, session)
        .await
        .unwrap_or_else(|| "Someone".into());
    let (members, newly_formed) = {
        let mut party = dir.party.lock().await;
        if !party.party_members(session).is_empty() {
            send_direct(dir, session, game_msg("You are in a party already.")).await;
            return true;
        }
        let mut members = party.party_members(invite);
        if members.is_empty() {
            // form new party
            let id = party.next_party.max(1);
            party.next_party = id.wrapping_add(1);
            members = vec![invite, session];
            party.parties.insert(id, members.clone());
            party.party_of.insert(invite, id);
            party.party_of.insert(session, id);
            (members, true)
        } else {
            if members.first().copied() != Some(invite) {
                // inviter is not leader anymore
                (Vec::new(), false)
            } else if members.len() >= shared::social::PARTY_MAX {
                send_direct(
                    dir,
                    session,
                    game_msg("That party has no room for one more."),
                )
                .await;
                return true;
            } else {
                let Some(&id) = party.party_of.get(&invite) else {
                    send_direct(dir, session, game_msg("That invitation no longer stands.")).await;
                    return true;
                };
                members.push(session);
                party.parties.insert(id, members.clone());
                party.party_of.insert(session, id);
                (members, false)
            }
        }
    };
    if members.is_empty() {
        send_direct(dir, session, game_msg("That invitation no longer stands.")).await;
        return true;
    }
    let _ = newly_formed;
    for &m in &members {
        send_direct(
            dir,
            m,
            game_msg(format!("{joiner_name} has joined the party.")),
        )
        .await;
        send_party_sync(dir, m, members.clone()).await;
    }
    send_direct(
        dir,
        invite,
        game_msg(format!("{joiner_name} has joined your party.")),
    )
    .await;
    let _ = inviter_name;
    true
}

async fn handle_decline(session: u64, dir: &Directory) -> bool {
    let invite = {
        let mut party = dir.party.lock().await;
        party.invites.remove(&session)
    };
    let Some((from, _)) = invite else {
        return false; // let region handle (trade decline)
    };
    let name = session_name(dir, session)
        .await
        .unwrap_or_else(|| "Someone".into());
    send_direct(dir, from, game_msg(format!("{name} would rather not."))).await;
    send_direct(dir, session, game_msg("You decline.")).await;
    true
}

async fn handle_leave(session: u64, dir: &Directory) -> bool {
    let (old_members, remaining) = {
        let mut party = dir.party.lock().await;
        let members = party.party_members(session);
        if members.is_empty() {
            return false;
        }
        let remaining = party.leave_members(session).unwrap_or_default();
        (members, remaining)
    };
    let name = session_name(dir, session)
        .await
        .unwrap_or_else(|| "Someone".into());
    send_direct(dir, session, game_msg("You leave the party.")).await;
    // sync leaver (no party)
    send_party_sync(dir, session, Vec::new()).await;
    for &m in &old_members {
        if m == session {
            continue;
        }
        if remaining.is_empty() {
            // party disbanded
            send_direct(
                dir,
                m,
                game_msg(format!("{name} has left the party. The party is over.")),
            )
            .await;
            send_party_sync(dir, m, Vec::new()).await;
        } else {
            send_direct(dir, m, game_msg(format!("{name} has left the party."))).await;
            send_party_sync(dir, m, remaining.clone()).await;
        }
    }
    true
}

async fn handle_kick(session: u64, dir: &Directory, name: &str) -> bool {
    let target_key = canonical_key(name);
    let target_session = dir.name_to_session.lock().await.get(&target_key).copied();
    let (members, target, remaining) = {
        let mut party = dir.party.lock().await;
        let members = party.party_members(session);
        if members.is_empty() {
            return false;
        }
        if members.first().copied() != Some(session) {
            drop(party);
            send_direct(dir, session, game_msg("Only a party's leader can do that.")).await;
            return true;
        }
        let Some(target) = target_session.filter(|t| members.contains(t) && *t != session) else {
            drop(party);
            send_direct(
                dir,
                session,
                game_msg("Nobody of that name is in your party."),
            )
            .await;
            return true;
        };
        let remaining = party.leave_members(target).unwrap_or_default();
        (members, target, remaining)
    };
    let target_name = session_name(dir, target)
        .await
        .unwrap_or_else(|| name.to_string());
    send_direct(dir, target, game_msg("You were put out of the party.")).await;
    send_party_sync(dir, target, Vec::new()).await;
    for &m in &members {
        if m == target {
            continue;
        }
        if remaining.is_empty() {
            send_direct(
                dir,
                m,
                game_msg(format!(
                    "{target_name} was put out of the party. The party is over."
                )),
            )
            .await;
            send_party_sync(dir, m, Vec::new()).await;
        } else {
            send_direct(
                dir,
                m,
                game_msg(format!("{target_name} was put out of the party.")),
            )
            .await;
            send_party_sync(dir, m, remaining.clone()).await;
        }
    }
    true
}

async fn handle_party_list(session: u64, dir: &Directory) -> bool {
    let members = dir.party.lock().await.party_members(session);
    if members.is_empty() {
        return false; // let region answer (may have local-only party)
    }
    let mut names = Vec::new();
    for m in &members {
        names.push(
            session_name(dir, *m)
                .await
                .unwrap_or_else(|| "Someone".into()),
        );
    }
    let text = match names.split_first() {
        None => "You are not in a party.".to_string(),
        Some((leader, [])) => format!("Party: {leader} (leader)."),
        Some((leader, others)) => format!("Party: {leader} (leader), {}.", others.join(", ")),
    };
    send_direct(dir, session, game_msg(text)).await;
    true
}

async fn handle_party_say(session: u64, dir: &Directory, body: &str) -> bool {
    let members = dir.party.lock().await.party_members(session);
    if members.is_empty() {
        return false;
    }
    let body = body.trim();
    if body.is_empty() {
        return true;
    }
    let name = session_name(dir, session)
        .await
        .unwrap_or_else(|| "Someone".into());
    for &m in &members {
        let msg = ServerMessage::ChannelChat {
            channel: Channel::Party,
            name: name.clone(),
            text: body.to_string(),
        };
        send_direct(dir, m, msg).await;
    }
    true
}
