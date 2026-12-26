use super::proto::RealmMsg;
use super::wire;
use crate::access::{Access, Pace};
use crate::online::{OnlineClaim, OnlineSet, Place, Refused};
use crate::persist::actor::unix_now;
use crate::persist::moderation::Rank;
use crate::persist::snapshot::CharacterSnapshot;
use crate::persist::{LoadedCharacter, PersistHandle};
use crate::world::player::PlayerProfile;
use shared::coords::TileCoord;
use shared::names::{canonical_key, validate_name};
use shared::protocol::{
    Channel, ClientMessage, DisconnectReason, FrameBuffer, HelloReply, LoginRejection, LoginReply,
    ServerMessage, decode, encode_frame, negotiate, password_fits,
};
use shared::regions::RegionMap;
use shared::social::{Command as SocialCommand, parse as parse_command};
use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, mpsc, oneshot};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;

#[derive(Clone)]
pub struct GateConfig {
    pub public_addr: SocketAddr,
    pub region_addrs: Vec<(String, SocketAddr)>,
    pub home_region: String,
    pub regions: RegionMap,
    pub access: Access,
    pub persist: PersistHandle,
    pub spawn: TileCoord,
    pub arrivals: bool,
    pub load_timeout: Duration,
    pub fingerprint: u64,
    pub tls: Option<Arc<rustls::ServerConfig>>,
    /// Shared realm token sent in each region `Hello`; empty means no token (in-process/tests).
    /// A separate region process expects the same token (ADR 0043).
    pub realm_token: String,
    /// Redial a region that drops its link at the same address (separate-process realms, where the
    /// runner respawns the dead process there). Its players are let go either way (see
    /// `drop_region_sessions`); in-process regions are never redialled.
    pub reconnect_regions: bool,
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

#[derive(Clone)]
struct SessionRoute {
    region: String,
    out: mpsc::Sender<Vec<u8>>,
    /// Tell that connection's handler to stop: its character was taken over by a new sign-in.
    gone: mpsc::Sender<()>,
}

#[derive(Default)]
struct Directory {
    regions: Mutex<HashMap<String, mpsc::Sender<RealmMsg>>>,
    sessions: Mutex<HashMap<u64, SessionRoute>>, // session -> current region + client out
    pending_handover: Mutex<HashMap<u64, String>>, // token -> from_region
    name_to_session: Mutex<HashMap<String, u64>>, // canonical -> session
    session_to_name: Mutex<HashMap<u64, (String, String)>>, // session -> (display, canonical)
    party: Mutex<PartyBook>,
    pending_takeover: Mutex<HashMap<u64, oneshot::Sender<bool>>>, // new session -> reply
}

impl Directory {
    async fn region_tx(&self, region: &str) -> Option<mpsc::Sender<RealmMsg>> {
        self.regions.lock().await.get(region).cloned()
    }
    async fn session_region_tx(&self, session: u64) -> Option<mpsc::Sender<RealmMsg>> {
        let region = self.sessions.lock().await.get(&session)?.region.clone();
        self.region_tx(&region).await
    }
    async fn set_session(
        &self,
        session: u64,
        region: String,
        out: mpsc::Sender<Vec<u8>>,
        gone: mpsc::Sender<()>,
    ) {
        self.sessions
            .lock()
            .await
            .insert(session, SessionRoute { region, out, gone });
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
    /// A takeover moved the character to a new session; the claim goes with it, never free in between.
    async fn move_session(&self, old: u64, new: u64) {
        let mut inner = self.inner.lock().await;
        if let Some(claim) = inner.remove(&old) {
            inner.insert(new, claim);
        }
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
            cfg.realm_token.clone(),
            cfg.reconnect_regions,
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
            // Turned away before anything is spent on them.
            let ticket = match cfg.access.gate() {
                None => None,
                Some(gate) => match gate.admit(peer.ip()) {
                    Some(ticket) => Some(ticket),
                    None => {
                        tracing::debug!(%peer, "gate connection refused: too many");
                        continue;
                    }
                },
            };
            let session = next_session;
            next_session += 1;
            let cfg = cfg.clone();
            let online = online.clone();
            let dir = dir.clone();
            let claims = claims.clone();
            let tls = tls.clone();
            tokio::spawn(async move {
                let _ticket = ticket;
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

/// How soon a lost region link is redialled, growing to the cap while it stays down.
const REGION_RETRY_MIN: Duration = Duration::from_millis(250);
const REGION_RETRY_MAX: Duration = Duration::from_secs(2);

async fn connect_region(
    region_id: String,
    addr: SocketAddr,
    persist: PersistHandle,
    claims: Arc<Claims>,
    dir: Arc<Directory>,
    token: String,
    reconnect: bool,
) -> io::Result<()> {
    let (ready_tx, ready_rx) = oneshot::channel::<io::Result<()>>();
    tokio::spawn(region_link(
        region_id, addr, persist, claims, dir, token, reconnect, ready_tx,
    ));
    match ready_rx.await {
        Ok(result) => result,
        Err(_) => Err(io::Error::other("region link task ended before answering")),
    }
}

/// Own one region's link for the gate's whole life: dial, pump, and — for separate-process realms,
/// where the runner respawns a dead region process at the same address — redial when it drops.
/// The first dial answers `ready` (the gate's start fails if that dial fails, as before); a link
/// that ends lets go of that region's players either way (`drop_region_sessions`).
#[allow(clippy::too_many_arguments)]
async fn region_link(
    region_id: String,
    addr: SocketAddr,
    persist: PersistHandle,
    claims: Arc<Claims>,
    dir: Arc<Directory>,
    token: String,
    reconnect: bool,
    ready: oneshot::Sender<io::Result<()>>,
) {
    let mut ready = Some(ready);
    let mut backoff = REGION_RETRY_MIN;
    loop {
        match dial_region(&region_id, addr, &token, &dir).await {
            Ok((read, writer)) => {
                backoff = REGION_RETRY_MIN;
                match ready.take() {
                    Some(ready) => {
                        let _ = ready.send(Ok(()));
                    }
                    None => {
                        tracing::info!(region = %region_id, "realm region reconnected");
                    }
                }
                pump_region(
                    read,
                    region_id.clone(),
                    persist.clone(),
                    claims.clone(),
                    dir.clone(),
                )
                .await;
                writer.abort();
                dir.regions.lock().await.remove(&region_id);
                let stranded = drop_region_sessions(&dir, &claims, &region_id).await;
                tracing::warn!(region = %region_id, stranded, "realm region connection lost");
                if !reconnect {
                    return;
                }
            }
            Err(e) => {
                if let Some(ready) = ready.take() {
                    let _ = ready.send(Err(e));
                    return;
                }
                tracing::warn!(region = %region_id, error = %e, "realm region redial failed; retrying");
            }
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(REGION_RETRY_MAX);
    }
}

/// Dial one region and prove it with the hello handshake (a refused token fails here, before any
/// session can be stranded on it). On failure the directory entry and writer are cleaned up.
async fn dial_region(
    region_id: &str,
    addr: SocketAddr,
    token: &str,
    dir: &Arc<Directory>,
) -> io::Result<(
    tokio::net::tcp::OwnedReadHalf,
    tokio::task::JoinHandle<io::Result<()>>,
)> {
    let stream = timeout(Duration::from_secs(10), TcpStream::connect(addr))
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "realm region connect"))??;
    let (mut read, mut write) = stream.into_split();
    let (tx, mut rx) = mpsc::channel::<RealmMsg>(256);
    dir.regions
        .lock()
        .await
        .insert(region_id.to_string(), tx.clone());

    let writer = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let bytes = wire::encode(&msg)?;
            write.write_all(&bytes).await?;
        }
        io::Result::Ok(())
    });

    let hello_result = tx
        .send(RealmMsg::Hello {
            proto: super::proto::REALM_PROTO,
            region_id: region_id.to_string(),
            squares: Vec::new(),
            token: token.to_string(),
        })
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "realm channel closed"));
    if let Err(e) = hello_result {
        writer.abort();
        dir.regions.lock().await.remove(region_id);
        return Err(e);
    }

    // The region answers the hello before anything else can arrive on this channel (the gate has
    // sent nothing else yet), so a refused token fails the start here instead of stranding sessions.
    {
        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
        let handshake = timeout(Duration::from_secs(10), async {
            loop {
                match wire::decode(&buf) {
                    Ok(Some((RealmMsg::HelloAck { ok, reason }, used))) => {
                        buf.drain(..used);
                        return Ok((ok, reason));
                    }
                    Ok(Some((_, used))) => {
                        buf.drain(..used);
                    }
                    Ok(None) => {}
                    Err(e) => return Err(e),
                }
                match read.read(&mut tmp).await {
                    Ok(0) => {
                        return Err(io::Error::new(
                            io::ErrorKind::UnexpectedEof,
                            "region closed the realm channel during hello",
                        ));
                    }
                    Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    Err(e) => return Err(e),
                }
            }
        })
        .await;
        match handshake {
            Ok(Ok((true, _))) => Ok((read, writer)),
            Ok(Ok((false, reason))) => {
                writer.abort();
                dir.regions.lock().await.remove(region_id);
                Err(io::Error::other(format!(
                    "region {region_id} refused the realm hello{}",
                    reason.map_or(String::new(), |r| format!(": {r}"))
                )))
            }
            Ok(Err(e)) => {
                writer.abort();
                dir.regions.lock().await.remove(region_id);
                Err(e)
            }
            Err(_) => {
                writer.abort();
                dir.regions.lock().await.remove(region_id);
                Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("region {region_id} did not answer the realm hello"),
                ))
            }
        }
    }
}

/// Pump one region link's incoming messages into the gate's books until the region goes away
/// (its process died, or the channel broke). The caller owns what happens next.
async fn pump_region(
    mut read: tokio::net::tcp::OwnedReadHalf,
    region_id_in: String,
    persist: PersistHandle,
    claims: Arc<Claims>,
    dir_in: Arc<Directory>,
) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    'pairs: loop {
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
                Err(_) => break 'pairs,
            };
            match msg {
                RealmMsg::ServerFrame { session, bytes } => {
                    if let Some(out) = dir_in.client_out(session).await {
                        let _ = out.send(bytes).await;
                    }
                }
                RealmMsg::Disconnect { session, .. } => {
                    forget_session(&dir_in, &claims, session, "").await;
                }
                RealmMsg::Save { requests } => {
                    match serde_json::from_slice::<Vec<crate::persist::SaveRequest>>(&requests) {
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
                    forget_session(&dir_in, &claims, session, &key).await;
                }
                RealmMsg::TakeOverReply { session, ok } => {
                    if let Some(reply) = dir_in.pending_takeover.lock().await.remove(&session) {
                        let _ = reply.send(ok);
                    }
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
}

/// A region's link is gone, so its world is gone with it: every character it held is let go —
/// told `Disconnect(ServerShutdown)` (the client reconnects on its own), stopped, and forgotten
/// (party, name mapping, claim) so the sign-in can load the last save the gate received and
/// land in the restarted region. Saves the dead process never forwarded are lost, exactly as
/// with any hard kill; the claim still waits for everything the region did send (ADR 0038),
/// because messages ahead of the break were pumped before this runs. Returns how many were let go.
async fn drop_region_sessions(dir: &Directory, claims: &Claims, region_id: &str) -> usize {
    dir.pending_handover
        .lock()
        .await
        .retain(|_, from| from != region_id);
    let stranded: Vec<(u64, SessionRoute)> = {
        let sessions = dir.sessions.lock().await;
        sessions
            .iter()
            .filter(|(_, route)| route.region == region_id)
            .map(|(session, route)| (*session, route.clone()))
            .collect()
    };
    let count = stranded.len();
    for (session, route) in stranded {
        if let Ok(bytes) = encode_frame(&ServerMessage::Disconnect {
            reason: DisconnectReason::ServerShutdown,
        }) {
            let _ = route.out.send(bytes).await;
        }
        // Stop its handler next (as a takeover does): it leaves without touching the books, which
        // `forget_session` is about to clean. The client got its Disconnect ahead of this.
        let _ = route.gone.send(()).await;
        forget_session(dir, claims, session, "").await;
    }
    count
}

async fn handle_client<S>(
    stream: S,
    peer: SocketAddr,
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
    let (name, secret) = match msg {
        ClientMessage::SignIn {
            name,
            password,
            create,
        } => (name, Some((password, create))),
        ClientMessage::Login { name } => (name, None),
        _ => return Ok(()),
    };
    let name = name.trim().to_string();
    let key = canonical_key(&name);
    if let Err(msg) = validate_name(&name) {
        let _ =
            write_login_refused(&mut write, LoginRejection::InvalidName, &msg.to_string()).await;
        return Ok(());
    }
    let mut rank = Rank::Player;
    let mut mute_ticks = None;
    // Proven ownership of the name (a checked password), and how crowded the realm may be for them.
    let mut owner = false;
    let mut most = usize::MAX;
    match (cfg.access.gate(), secret) {
        (None, None) => {}
        (Some(_), None) => {
            let _ = write_login_refused(
                &mut write,
                LoginRejection::PasswordNeeded,
                "password needed",
            )
            .await;
            return Ok(());
        }
        (None, Some((password, create))) => {
            let _ = password;
            if create {
                let _ = cfg
                    .persist
                    .create_account(name.clone(), String::new())
                    .await
                    .map_err(io::Error::other)?;
            }
        }
        (Some(gate), Some((password, create))) => {
            owner = true;
            if !password_fits(&password.0) {
                let _ =
                    write_login_refused(&mut write, LoginRejection::WeakPassword, "bad password")
                        .await;
                return Ok(());
            }
            if !gate.may_try(peer.ip(), create, Instant::now()) {
                tracing::warn!(peer = %peer.ip(), create, "too many sign-in attempts");
                let _ = write_login_refused(
                    &mut write,
                    LoginRejection::TooManyAttempts,
                    "too many attempts",
                )
                .await;
                return Ok(());
            }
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
                    let _ =
                        write_login_refused(&mut write, LoginRejection::ServerBusy, "hash failed")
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
                let _ = write_login_refused(
                    &mut write,
                    LoginRejection::BadCredentials,
                    "wrong password",
                )
                .await;
                return Ok(());
            }
            gate.forgive(peer.ip());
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
            // A full realm is when its moderators are needed most.
            most = match rank {
                Rank::Player => gate.limits().players,
                Rank::Moderator | Rank::Operator => usize::MAX,
            };
        }
    }

    // Claim the name, queue for a place, or take over the character that has it (as in `net::enter`).
    let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(256);
    let (gone_tx, mut gone_rx) = mpsc::channel::<()>(1);
    let mut waited = false;
    let until = Instant::now() + cfg.load_timeout;
    let fresh_claim: Option<OnlineClaim> = loop {
        match online.claim_one_of(&key, most) {
            Ok(claim) => break Some(claim),
            Err(Refused::Full) => {
                waited = true;
                let place = online.wait(&key);
                match wait_in_line(&mut read, &mut write, &mut fb, place, most).await {
                    Some(Ok(claim)) => break Some(claim),
                    // In the world after all: somebody else with the password got in while this one waited.
                    Some(Err(_)) => {}
                    None => return Ok(()),
                }
            }
            // A name is all it takes on a player's own realm, and no proof of anything.
            Err(Refused::Already) if !owner => {
                let _ = write_login_refused(
                    &mut write,
                    LoginRejection::AlreadyLoggedIn,
                    "already logged in",
                )
                .await;
                return Ok(());
            }
            Err(Refused::Already) => {
                let took = try_takeover(
                    &dir,
                    &claims,
                    session,
                    &key,
                    &name,
                    rank,
                    mute_ticks,
                    &out_tx,
                    &gone_tx,
                    cfg.load_timeout,
                )
                .await;
                if took {
                    break None;
                }
                // Not in the world: just leaving it, lingering past its welcome, or not there yet.
                if Instant::now() >= until {
                    let _ = write_login_refused(
                        &mut write,
                        LoginRejection::AlreadyLoggedIn,
                        "already logged in",
                    )
                    .await;
                    return Ok(());
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    };
    // The wait may have been long: a ban or a mute given during it holds.
    if waited && owner && fresh_claim.is_some() {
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
    }

    let home = cfg.home_region.clone();
    if let Some(claim) = fresh_claim {
        let loaded = load_profile(&name, &cfg).await.map_err(io::Error::other)?;
        let profile = profile_of(loaded, cfg.arrivals);
        // Route to the region that owns the saved position (a returning player comes back where
        // they were). Fall back to home when the position is outside every region.
        let (sx, sy) = profile.position.map_square();
        let target = cfg
            .regions
            .region_of(sx, sy)
            .map(str::to_owned)
            .unwrap_or_else(|| home.clone());
        let profile_bytes = serde_json::to_vec(&profile).map_err(io::Error::other)?;
        let Some(target_tx) = dir.region_tx(&target).await else {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                format!("target region missing: {target}"),
            ));
        };
        dir.set_session(session, target.clone(), out_tx.clone(), gone_tx.clone())
            .await;
        dir.name_to_session
            .lock()
            .await
            .insert(key.clone(), session);
        dir.session_to_name
            .lock()
            .await
            .insert(session, (name.clone(), key.clone()));
        claims.insert(session, key.clone(), claim).await;
        target_tx
            .send(RealmMsg::Admit {
                session,
                key: key.clone(),
                profile: profile_bytes,
                rank: rank as u8,
                mute_ticks,
            })
            .await
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "region down"))?;
    }
    // Resumed by takeover: the region already holds the character under this session; the mappings,
    // claim and party were moved over in `try_takeover`.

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

    let mut pace = cfg
        .access
        .gate()
        .map(|gate| Pace::new(gate.limits(), Instant::now()));
    let mut goodbye = false;
    let mut taken_over = false;
    loop {
        tokio::select! {
            _ = client_done_rx.recv() => break,
            _ = gone_rx.recv() => {
                // A new sign-in took this character over; the mappings already moved. Give the
                // writer a moment to deliver the Disconnect(TakenOver) that went ahead of this.
                taken_over = true;
                tokio::time::sleep(Duration::from_millis(10)).await;
                break;
            }
            r = read.read(&mut tmp) => {
                let n = match r { Ok(0) | Err(_) => break, Ok(n) => n };
                fb.push(&tmp[..n]);
                while let Some(frame) = fb.next_frame().map_err(io::Error::other)? {
                    if let Some(pace) = &mut pace {
                        let wait = pace.take(Instant::now());
                        if !wait.is_zero() {
                            tokio::time::sleep(wait).await;
                        }
                    }
                    match decode::<ClientMessage>(&frame) {
                        Ok(ClientMessage::Ping { nonce }) => {
                            let _ = out_tx.try_send(
                                encode_frame(&ServerMessage::Pong { nonce })
                                    .map_err(io::Error::other)?,
                            );
                            continue;
                        }
                        Ok(ClientMessage::Goodbye) => {
                            goodbye = true;
                            break;
                        }
                        Ok(ClientMessage::Say { text }) => {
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
                        _ => {}
                    }
                    let Some(region_tx) = dir.session_region_tx(session).await else { break; };
                    if region_tx.send(RealmMsg::ClientFrame { session, bytes: frame.clone() }).await.is_err() { break; }
                }
                if goodbye {
                    break;
                }
            }
        }
    }

    if taken_over {
        writer.abort();
        return Ok(());
    }
    let region_tx = dir
        .session_region_tx(session)
        .await
        .or(dir.region_tx(&home).await);
    if let Some(region_tx) = region_tx {
        let _ = region_tx
            .send(RealmMsg::Disconnect {
                session,
                reason: if goodbye { "leave" } else { "disconnect" }.into(),
            })
            .await;
    }
    // Nothing else is forgotten here: the name mapping, the claim and any party stay until the region
    // says the character has left the world (`ClaimRelease`, see `forget_session`), so a reconnect in
    // between can take the character over where it stands instead of loading a stale save beside it.
    writer.abort();
    Ok(())
}

/// How often somebody waiting for a place looks whether there is one.
const QUEUE_LOOK: Duration = Duration::from_millis(500);

/// Wait in line until there is room, telling them their place as it changes and answering pings.
/// `None` if they left.
async fn wait_in_line<R, W>(
    read: &mut R,
    write: &mut W,
    fb: &mut FrameBuffer,
    place: Place,
    most: usize,
) -> Option<Result<OnlineClaim, Refused>>
where
    R: AsyncReadExt + Unpin,
    W: AsyncWriteExt + Unpin,
{
    let mut tmp = [0u8; 1024];
    let mut told = None;
    loop {
        match place.claim(most) {
            Err(Refused::Full) => {}
            done => return Some(done),
        }
        let number = place.number()?;
        if told != Some(number) {
            told = Some(number);
            let place = u32::try_from(number).unwrap_or(u32::MAX);
            let _ = write
                .write_all(&encode_frame(&ServerMessage::Queued { place }).ok()?)
                .await;
        }
        match timeout(QUEUE_LOOK, read_msg::<ClientMessage>(read, fb, &mut tmp)).await {
            Err(_) => {}
            Ok(Ok(ClientMessage::Ping { nonce })) => {
                let _ = write
                    .write_all(&encode_frame(&ServerMessage::Pong { nonce }).ok()?)
                    .await;
            }
            Ok(Ok(ClientMessage::Goodbye)) => return None,
            Ok(Ok(_)) => return None,
            Ok(Err(_)) => return None,
        }
    }
}

/// Ask the region holding `key`'s character to give it to this sign-in (`session`), replacing the old
/// connection there. On success everything the gate keys by session — route, name mapping, claim,
/// party — moves to the new session, and the old client is told it was taken over.
#[allow(clippy::too_many_arguments)]
async fn try_takeover(
    dir: &Directory,
    claims: &Claims,
    session: u64,
    key: &str,
    display: &str,
    rank: Rank,
    mute_ticks: Option<u64>,
    out: &mpsc::Sender<Vec<u8>>,
    gone: &mpsc::Sender<()>,
    reply_timeout: Duration,
) -> bool {
    let Some(old) = dir.name_to_session.lock().await.get(key).copied() else {
        return false;
    };
    if old == session {
        return false;
    }
    let Some(old_route) = dir.sessions.lock().await.get(&old).cloned() else {
        return false;
    };
    let Some(region_tx) = dir.region_tx(&old_route.region).await else {
        return false;
    };
    // The new session's route goes in before the ask: the region's welcome for it can arrive
    // before its reply does, and must find somewhere to go (it buffers in the out channel).
    dir.set_session(session, old_route.region.clone(), out.clone(), gone.clone())
        .await;
    let (reply_tx, reply_rx) = oneshot::channel();
    dir.pending_takeover.lock().await.insert(session, reply_tx);
    if region_tx
        .send(RealmMsg::TakeOver {
            session,
            old_session: old,
            key: key.to_string(),
            rank: rank as u8,
            mute_ticks,
        })
        .await
        .is_err()
    {
        dir.pending_takeover.lock().await.remove(&session);
        dir.remove_session(session).await;
        return false;
    }
    let reply = timeout(reply_timeout, reply_rx).await;
    dir.pending_takeover.lock().await.remove(&session);
    if !matches!(reply, Ok(Ok(true))) {
        dir.remove_session(session).await;
        return false;
    }
    // The region gave the character to `session`; move the gate's books from `old` to it.
    let Some(old_route) = dir.sessions.lock().await.remove(&old) else {
        return false;
    };
    dir.sessions.lock().await.insert(
        session,
        SessionRoute {
            region: old_route.region.clone(),
            out: out.clone(),
            gone: gone.clone(),
        },
    );
    dir.name_to_session
        .lock()
        .await
        .insert(key.to_string(), session);
    let names = dir.session_to_name.lock().await.remove(&old);
    let (display_name, canon) = names.unwrap_or_else(|| (display.to_string(), key.to_string()));
    dir.session_to_name
        .lock()
        .await
        .insert(session, (display_name, canon));
    claims.move_session(old, session).await;
    dir.party.lock().await.remap(old, session);
    // Tell the old client, then stop its handler (it leaves without touching the moved books).
    if let Ok(bytes) = encode_frame(&ServerMessage::Disconnect {
        reason: DisconnectReason::TakenOver,
    }) {
        let _ = old_route.out.send(bytes).await;
    }
    let _ = old_route.gone.send(()).await;
    true
}

/// The character behind `session` has left the world (its final save went ahead of the note that
/// brought us here): leave its party, drop its name mapping and release its claim.
async fn forget_session(dir: &Directory, claims: &Claims, session: u64, key: &str) {
    let _ = handle_leave(session, dir).await;
    {
        let mut party = dir.party.lock().await;
        party.invites.remove(&session);
        party.invites.retain(|_, (from, _)| *from != session);
    }
    dir.remove_session(session).await;
    if let Some((_, canon)) = dir.session_to_name.lock().await.remove(&session) {
        let mut names = dir.name_to_session.lock().await;
        if names.get(&canon) == Some(&session) {
            names.remove(&canon);
        }
    }
    claims.release(session, key).await;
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
    invites: HashMap<u64, (u64, Instant)>, // to -> (from, expires)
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

    /// A takeover moved the character to a new session; its party and invitations go with it.
    fn remap(&mut self, old: u64, new: u64) {
        if let Some(number) = self.party_of.remove(&old) {
            self.party_of.insert(new, number);
            if let Some(members) = self.parties.get_mut(&number) {
                for member in members.iter_mut() {
                    if *member == old {
                        *member = new;
                    }
                }
            }
        }
        if let Some(invite) = self.invites.remove(&old) {
            self.invites.insert(new, invite);
        }
        for invite in self.invites.values_mut() {
            if invite.0 == old {
                invite.0 = new;
            }
        }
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
            (session, Instant::now() + Duration::from_secs(60)),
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
        if Instant::now() > expires {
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
