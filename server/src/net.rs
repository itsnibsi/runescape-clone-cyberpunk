//! TCP listener, per-connection tasks and the handoff to the tick thread. See `docs/tech/decisions/0004-*.md`.
//!
//! Each connection: handshake (`Hello` within a timeout, `negotiate`), then a writer task fed by a bounded queue
//! and a reader loop that turns frames into [`NetEvent`]s. Only the tick thread holds the queue's strong sender,
//! so when it drops a connection (queue full, or a `Leave`) the writer ends and the socket closes.

use crate::access::{Access, Gate, Pace};
use crate::numbers::NUMBERS;
use crate::online::{OnlineClaim, OnlineSet, Place, Refused};
use crate::persist::actor::unix_now;
use crate::persist::moderation::{InForce, Rank, Standing};
use crate::persist::snapshot::CharacterSnapshot;
use crate::persist::{
    ExchangeRepo, LoadedCharacter, PersistConfig, PersistError, PersistHandle, Persistence,
    SqliteStore,
};
use crate::script::{Reloader, ScriptHost};
use crate::tick::{Entry, NetEvent, Reloading, Seat, TickBudget, TickHandle, TickRunner};
use crate::world::player::{ConnId, PlayerProfile};
use crate::world::scene::Scene;
use crate::world::{World, WorldConfig};
use serde::de::DeserializeOwned;
use shared::collision::CollisionMap;
use shared::names::{canonical_key, validate_name};
use shared::protocol::{
    ClientMessage, CodecError, DisconnectReason, FrameBuffer, HelloReply, LoginRejection,
    LoginReply, PASSWORD_MAX_BYTES, Password, ServerMessage, decode, encode_frame, negotiate,
    password_fits,
};
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;

/// Capacity of the shared inbound event queue (connection tasks await when it is full).
pub const EVENT_QUEUE: usize = 4096;

#[derive(Clone, Copy, Debug)]
pub struct NetConfig {
    /// Characters logging in for the first time ride in on the cart.
    pub arrivals: bool,
    /// How long a new connection has to deliver a valid `Hello`.
    pub handshake_timeout: Duration,
    /// A single write that makes no progress for this long closes the connection.
    pub write_timeout: Duration,
    /// Per-connection outbound queue length; a full queue drops the connection.
    pub outbound_capacity: usize,
    /// How long the persistence actor may take to load a character during login.
    pub load_timeout: Duration,
}

impl Default for NetConfig {
    fn default() -> Self {
        Self {
            handshake_timeout: Duration::from_secs(5),
            write_timeout: Duration::from_secs(10),
            outbound_capacity: 256,
            load_timeout: Duration::from_secs(10),
            arrivals: false,
        }
    }
}

pub struct ServerConfig {
    /// The address to listen on. Only `127.0.0.1` keeps others out.
    pub bind: IpAddr,
    /// TCP port; 0 picks a free one.
    pub port: u16,
    /// Whether a name is enough to come in.
    pub access: Access,
    /// Set to speak TLS only.
    pub tls: Option<Arc<rustls::ServerConfig>>,
    pub tick_interval: Duration,
    pub budget: TickBudget,
    pub net: NetConfig,
    pub world: WorldConfig,
    /// SQLite database file (created if missing). `:memory:` gives a private throwaway database.
    pub db_path: PathBuf,
    pub persist: PersistConfig,
    /// Fingerprint of the maps the world was built from, sent to clients at login.
    pub fingerprint: u64,
    /// NPCs and usable objects on those maps.
    pub scene: Scene,
    /// Loaded server scripts.
    pub scripts: Option<ScriptHost>,
    /// Set on a dev server, to pick up edited scripts and maps.
    pub reload: Option<Reloader>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind: Ipv4Addr::LOCALHOST.into(),
            port: 0,
            access: Access::Local,
            tls: None,
            tick_interval: Duration::from_millis(shared::constants::TICK_MS),
            budget: TickBudget::default(),
            net: NetConfig::default(),
            world: WorldConfig::default(),
            // Throwaway by default so tests never touch the working directory; `main` passes the real path.
            db_path: PathBuf::from(":memory:"),
            persist: PersistConfig::default(),
            fingerprint: 0,
            scene: Scene::default(),
            scripts: None,
            reload: None,
        }
    }
}

/// What a connection task needs to log a player in.
#[derive(Clone)]
pub struct LoginContext {
    pub entry: watch::Receiver<Entry>,
    pub persist: PersistHandle,
    pub online: OnlineSet,
    pub access: Access,
    /// Where the connection comes from.
    pub peer: IpAddr,
}

/// A listener plus a tick thread.
pub struct RunningServer {
    pub addr: SocketAddr,
    handle: TickHandle,
    shutdown: watch::Sender<bool>,
    persistence: Persistence,
    desk: Option<tokio::task::JoinHandle<()>>,
}

impl RunningServer {
    pub fn player_count(&self) -> usize {
        self.handle.player_count()
    }

    pub fn ticks_completed(&self) -> u64 {
        self.handle.ticks_completed()
    }

    /// Stop accepting, stop the tick thread (connections get `Disconnect(ServerShutdown)`) and give the writer
    /// tasks a moment to flush it.
    pub async fn stop(self) {
        let _ = self.shutdown.send(true);
        let handle = self.handle;
        // The tick thread queues a final save for everyone still online, then the actor writes them all.
        let _ = tokio::task::spawn_blocking(move || handle.shutdown()).await;
        // With the tick thread gone the desk finishes what it holds; it needs the database for that.
        if let Some(desk) = self.desk {
            let _ = desk.await;
        }
        self.persistence.shutdown().await;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Listen, start the tick thread and the accept loop.
pub async fn start_server(cfg: ServerConfig, collision: CollisionMap) -> io::Result<RunningServer> {
    // Open the database first: a bad path should fail startup before anything listens.
    let store = SqliteStore::open(&cfg.db_path)
        .await
        .map_err(io::Error::other)?;
    // Everyone's offers, before anyone is let in. Read even while the Exchange is shut, so that opening it by a reload
    // cannot write over what somebody had there.
    let kept = cfg.world.exchange.as_ref().map_or(0, |r| r.price_trades);
    let exchange = store.load_exchange(kept).await.map_err(io::Error::other)?;
    let (persist, persistence) = Persistence::start_with(store, cfg.persist);
    let listener = TcpListener::bind((cfg.bind, cfg.port)).await?;
    let addr = listener.local_addr()?;
    let (events_tx, events_rx) = mpsc::channel(EVENT_QUEUE);
    let (entry, entry_rx) = watch::channel(Entry {
        fingerprint: cfg.fingerprint,
        spawn: cfg.world.spawn,
    });
    let login = LoginContext {
        entry: entry_rx,
        persist: persist.clone(),
        online: OnlineSet::default(),
        access: cfg.access,
        peer: cfg.bind,
    };
    let desk = (cfg.world.orders).then(|| crate::desk::start(persist.clone(), events_tx.clone()));
    let (acts, desk) = desk.unzip();
    let mut world = World::with_scene(cfg.world, collision, cfg.scene);
    if let Some(scripts) = cfg.scripts {
        world.set_scripts(scripts);
    }
    world.load_exchange(&exchange);
    let handle = TickRunner::spawn_full(
        world,
        events_rx,
        cfg.tick_interval,
        cfg.budget,
        Some(persist),
        cfg.reload.map(|reloader| Reloading { reloader, entry }),
        acts,
    );
    let (shutdown, shutdown_rx) = watch::channel(false);
    tokio::spawn(accept_loop(
        listener,
        events_tx,
        shutdown_rx,
        cfg.net,
        login,
        cfg.tls.map(TlsAcceptor::from),
    ));
    Ok(RunningServer {
        addr,
        handle,
        shutdown,
        persistence,
        desk,
    })
}

async fn accept_loop(
    listener: TcpListener,
    events: mpsc::Sender<NetEvent>,
    mut shutdown: watch::Receiver<bool>,
    cfg: NetConfig,
    login: LoginContext,
    tls: Option<TlsAcceptor>,
) {
    let mut next_conn = 1u64;
    loop {
        tokio::select! {
            _ = shutdown.changed() => break,
            accepted = listener.accept() => match accepted {
                Ok((stream, peer)) => {
                    // Turned away before anything is spent on them.
                    let ticket = match login.access.gate() {
                        None => None,
                        Some(gate) => match gate.admit(peer.ip()) {
                            Some(ticket) => Some(ticket),
                            None => {
                                tracing::debug!(%peer, "connection refused: too many");
                                continue;
                            }
                        },
                    };
                    let _ = stream.set_nodelay(true);
                    let conn = ConnId(next_conn);
                    next_conn += 1;
                    tracing::debug!(?conn, %peer, "connection accepted");
                    let mut login = login.clone();
                    login.peer = peer.ip();
                    let (events, tls) = (events.clone(), tls.clone());
                    tokio::spawn(async move {
                        let _ticket = ticket;
                        let Some(tls) = tls else {
                            return handle_connection(stream, conn, events, cfg, login).await;
                        };
                        match timeout(cfg.handshake_timeout, tls.accept(stream)).await {
                            Ok(Ok(stream)) => {
                                handle_connection(stream, conn, events, cfg, login).await;
                            }
                            Ok(Err(e)) => tracing::debug!(%peer, error = %e, "TLS refused"),
                            Err(_) => tracing::debug!(%peer, "TLS handshake timed out"),
                        }
                    });
                }
                Err(e) => {
                    tracing::warn!(error = %e, "accept failed");
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            }
        }
    }
}

fn invalid(e: CodecError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e)
}

/// Next decoded message; `Ok(None)` on a clean end of stream. Codec problems (including an oversize length
/// prefix, rejected before anything is allocated) are `InvalidData` errors.
async fn read_message<R: AsyncRead + Unpin, T: DeserializeOwned>(
    rd: &mut R,
    fb: &mut FrameBuffer,
) -> io::Result<Option<T>> {
    loop {
        if let Some(frame) = fb.next_frame().map_err(invalid)? {
            return decode(&frame).map(Some).map_err(invalid);
        }
        let mut buf = [0u8; 4096];
        let n = rd.read(&mut buf).await?;
        if n == 0 {
            return Ok(None);
        }
        NUMBERS.received(n);
        fb.push(&buf[..n]);
    }
}

async fn write_message<W: AsyncWrite + Unpin>(
    wr: &mut W,
    msg: &ServerMessage,
    write_timeout: Duration,
) -> io::Result<()> {
    write_parcel(wr, std::slice::from_ref(msg), write_timeout).await
}

/// Write everything one tick said in one go.
async fn write_parcel<W: AsyncWrite + Unpin>(
    wr: &mut W,
    parcel: &[ServerMessage],
    write_timeout: Duration,
) -> io::Result<()> {
    let mut frames = Vec::new();
    for msg in parcel {
        frames.extend(encode_frame(msg).map_err(invalid)?);
    }
    match timeout(write_timeout, wr.write_all(&frames)).await {
        Ok(result) => result?,
        Err(_) => return Err(io::ErrorKind::TimedOut.into()),
    }
    // TLS keeps what the socket had no room for until it is flushed.
    match timeout(write_timeout, wr.flush()).await {
        Ok(result) => result?,
        Err(_) => return Err(io::ErrorKind::TimedOut.into()),
    }
    NUMBERS.sent(frames.len());
    Ok(())
}

/// Best effort: tell the peer why we are hanging up.
async fn refuse<W: AsyncWrite + Unpin>(wr: &mut W, reason: DisconnectReason, cfg: &NetConfig) {
    let _ = write_message(wr, &ServerMessage::Disconnect { reason }, cfg.write_timeout).await;
    let _ = wr.shutdown().await;
}

/// How somebody asks to be let in.
struct Entrant {
    name: String,
    /// The password, and whether to make the account.
    secret: Option<(Password, bool)>,
}

/// Read until the client's `Login` or `SignIn`, answering pings on the way. `Ok(None)` on a clean end of stream.
async fn wait_for_login<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    rd: &mut R,
    wr: &mut W,
    fb: &mut FrameBuffer,
    cfg: &NetConfig,
) -> io::Result<Option<Entrant>> {
    loop {
        match read_message::<_, ClientMessage>(rd, fb).await? {
            Some(ClientMessage::Login { name }) => {
                return Ok(Some(Entrant { name, secret: None }));
            }
            Some(ClientMessage::SignIn {
                name,
                password,
                create,
            }) => {
                let secret = Some((password, create));
                return Ok(Some(Entrant { name, secret }));
            }
            Some(ClientMessage::Ping { nonce }) => {
                write_message(wr, &ServerMessage::Pong { nonce }, cfg.write_timeout).await?;
            }
            Some(_) => return Err(io::ErrorKind::InvalidData.into()),
            None => return Ok(None),
        }
    }
}

/// Why somebody is not let in.
enum Refusal {
    Rejected(LoginRejection),
    /// Told only after the password.
    Banned(InForce),
}

impl From<LoginRejection> for Refusal {
    fn from(why: LoginRejection) -> Self {
        Refusal::Rejected(why)
    }
}

impl Refusal {
    fn reply(self) -> LoginReply {
        match self {
            Refusal::Rejected(why) => LoginReply::Rejected(why),
            Refusal::Banned(ban) => LoginReply::Banned {
                seconds_left: ban.left(unix_now()),
                why: ban.why,
            },
        }
    }
}

/// Check the password for `name` (already validated), or make the account. Returns how the account stands.
async fn check_secret(
    name: &str,
    (password, create): (Password, bool),
    gate: &Gate,
    login: &LoginContext,
) -> Result<Standing, Refusal> {
    if create && !password_fits(&password.0) {
        return Err(LoginRejection::WeakPassword.into());
    }
    if password.0.len() > PASSWORD_MAX_BYTES {
        return Err(LoginRejection::BadCredentials.into());
    }
    if !gate.may_try(login.peer, create, Instant::now()) {
        tracing::warn!(peer = %login.peer, create, "too many sign-in attempts");
        return Err(LoginRejection::TooManyAttempts.into());
    }
    let busy = |e: PersistError| {
        tracing::error!(%name, error = %e, "sign-in failed");
        LoginRejection::ServerBusy
    };
    if create {
        let hash = gate.hash(password.0).await;
        let hash = hash.ok_or(LoginRejection::ServerBusy)?;
        let made = login.persist.create_account(name.to_string(), hash).await;
        return made
            .map_err(busy)?
            .then_some(())
            .ok_or(LoginRejection::NameTaken)
            .map(|()| Standing::default())
            .map_err(Refusal::from);
    }
    let stored = login.persist.password_hash(name).await.map_err(busy)?;
    // Names are no secret here (everyone online sees them), so an unknown one may answer sooner.
    let stored = stored.ok_or(LoginRejection::BadCredentials)?;
    if !gate.matches(password.0, stored).await {
        return Err(LoginRejection::BadCredentials.into());
    }
    gate.forgive(login.peer);
    let standing = login.persist.standing(name).await.map_err(busy)?;
    match standing.ban {
        Some(ban) => Err(Refusal::Banned(ban)),
        None => Ok(standing),
    }
}

/// Somebody who may come in: their name is right and so is their password, where there are any.
struct Admitted {
    name: String,
    /// Most people in the world for them to be let in.
    most: usize,
    /// They have shown that they own the name, so a character already in the world is theirs to go on with.
    owner: bool,
    standing: Standing,
}

/// Validate the name and check the password.
async fn admit(entrant: Entrant, login: &LoginContext) -> Result<Admitted, Refusal> {
    let name = validate_name(&entrant.name).map_err(|_| LoginRejection::InvalidName)?;
    match (login.access.gate(), entrant.secret) {
        (None, None) => Ok(Admitted {
            name,
            most: usize::MAX,
            owner: false,
            standing: Standing::default(),
        }),
        (None, Some(_)) => Err(LoginRejection::NoAccounts.into()),
        (Some(_), None) => Err(LoginRejection::PasswordNeeded.into()),
        (Some(gate), Some(secret)) => {
            let standing = check_secret(&name, secret, gate, login).await?;
            // A full server is when its moderators are needed most.
            let most = match standing.rank {
                Rank::Player => gate.limits().players,
                Rank::Moderator | Rank::Operator => usize::MAX,
            };
            Ok(Admitted {
                name,
                most,
                owner: true,
                standing,
            })
        }
    }
}

/// How often somebody waiting for a place looks whether there is one.
const QUEUE_LOOK: Duration = Duration::from_millis(500);

/// Wait in line until there is room, telling them their place as it changes and answering pings. `Ok(None)` if they
/// left, or somebody signed in as the same account later and has the place now.
async fn wait_in_line<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    (rd, wr): (&mut R, &mut W),
    fb: &mut FrameBuffer,
    cfg: &NetConfig,
    place: Place,
    most: usize,
) -> io::Result<Option<Result<OnlineClaim, Refused>>> {
    let mut told = None;
    loop {
        match place.claim(most) {
            Err(Refused::Full) => {}
            done => return Ok(Some(done)),
        }
        let Some(number) = place.number() else {
            return Ok(None);
        };
        if told != Some(number) {
            told = Some(number);
            let place = u32::try_from(number).unwrap_or(u32::MAX);
            write_message(wr, &ServerMessage::Queued { place }, cfg.write_timeout).await?;
        }
        // `read_message` keeps what it has read of a frame in `fb`, so giving up on it loses nothing.
        match timeout(QUEUE_LOOK, read_message::<_, ClientMessage>(rd, fb)).await {
            Err(_) => {}
            Ok(Ok(Some(ClientMessage::Ping { nonce }))) => {
                write_message(wr, &ServerMessage::Pong { nonce }, cfg.write_timeout).await?;
            }
            Ok(Ok(Some(ClientMessage::Goodbye) | None)) => return Ok(None),
            Ok(Ok(Some(_))) => return Err(io::ErrorKind::InvalidData.into()),
            Ok(Err(e)) => return Err(e),
        }
    }
}

/// Load the character of somebody whose name is claimed.
async fn load_character(
    name: String,
    login: &LoginContext,
    cfg: &NetConfig,
) -> Result<LoadedCharacter, Refusal> {
    let spawn = CharacterSnapshot {
        inventory: Vec::new(),
        worn: Vec::new(),
        bank: Vec::new(),
        implants: Vec::new(),
        charge: shared::implant::CHARGE_MAX,
        known_stops: Some(Vec::new()),
        lost: Vec::new(),
        ignored: Vec::new(),
        vars: Vec::new(),
        skills: Vec::new(),
        pools: Vec::new(),
        cache: None,
        position: login.entry.borrow().spawn,
        layout: String::new(),
    };
    match timeout(cfg.load_timeout, login.persist.load(name.clone(), spawn)).await {
        Ok(Ok(loaded)) => Ok(loaded),
        Ok(Err(PersistError::Unreadable(reason))) => {
            tracing::error!(%name, %reason, "refusing login: saved character is unreadable");
            Err(LoginRejection::DataUnreadable.into())
        }
        Ok(Err(e)) => {
            tracing::error!(%name, error = %e, "login failed");
            Err(LoginRejection::ServerBusy.into())
        }
        Err(_) => {
            tracing::error!(%name, "login timed out waiting for the database");
            Err(LoginRejection::ServerBusy.into())
        }
    }
}

enum End {
    /// They said they were going.
    Goodbye,
    /// Peer closed cleanly, which a killed program does too.
    Eof,
    /// Bad frame, undecodable message, or a message that is illegal in this state.
    Protocol,
    /// The tick thread is gone.
    ServerGone,
    /// The writer finished first (the tick thread dropped us, or a write failed or timed out).
    WriterDone,
}

/// Ask the tick thread for a character that is in the world already. The new connection's queue, if it was given.
async fn take_over(
    conn: ConnId,
    name: &str,
    seat: Seat,
    events: &mpsc::Sender<NetEvent>,
    cfg: &NetConfig,
) -> Option<(
    mpsc::Sender<Vec<ServerMessage>>,
    mpsc::Receiver<Vec<ServerMessage>>,
)> {
    let (tx, rx) = mpsc::channel(cfg.outbound_capacity);
    let (reply, answer) = oneshot::channel();
    let asked = NetEvent::TakeOver {
        conn,
        key: canonical_key(name),
        outbound: tx.clone(),
        reply,
        seat,
    };
    events.send(asked).await.ok()?;
    answer.await.ok()?.then_some((tx, rx))
}

/// How somebody comes into the world.
enum Entrance {
    /// Loaded from the database.
    Fresh(OnlineClaim, Box<LoadedCharacter>, Seat),
    /// Theirs again, where it stood.
    Resumed(
        mpsc::Sender<Vec<ServerMessage>>,
        mpsc::Receiver<Vec<ServerMessage>>,
    ),
}

/// Between two tries at a character that is on its way into the world or out of it.
const ENTER_AGAIN: Duration = Duration::from_millis(100);

/// The part of an account's standing the world is told. Seconds become ticks of game time.
fn seat_of(standing: &Standing) -> Seat {
    let now = unix_now();
    Seat {
        rank: standing.rank,
        mute_ticks: (standing.mute.as_ref())
            .map(|mute| crate::world::orders::until_tick(0, mute.left(now))),
    }
}

/// Claim the name, or take over the character that has it, or wait for a place. `Ok(None)` if they went away.
async fn enter<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(
    (rd, wr): (&mut R, &mut W),
    fb: &mut FrameBuffer,
    who: Admitted,
    conn: ConnId,
    events: &mpsc::Sender<NetEvent>,
    login: &LoginContext,
    cfg: &NetConfig,
) -> Result<Option<Entrance>, Refusal> {
    let key = canonical_key(&who.name);
    let mut seat = seat_of(&who.standing);
    let mut waited = false;
    let until = Instant::now() + cfg.load_timeout;
    let claim = loop {
        match login.online.claim_one_of(&key, who.most) {
            Ok(claim) => break claim,
            Err(Refused::Full) => {
                waited = true;
                let place = login.online.wait(&key);
                match wait_in_line((&mut *rd, &mut *wr), fb, cfg, place, who.most).await {
                    Ok(Some(Ok(claim))) => break claim,
                    // In the world after all: somebody else with the password got in while this one waited.
                    Ok(Some(Err(_))) => {}
                    Ok(None) | Err(_) => return Ok(None),
                }
            }
            // A name is all it takes on a player's own server, and no proof of anything.
            Err(Refused::Already) if !who.owner => {
                return Err(LoginRejection::AlreadyLoggedIn.into());
            }
            Err(Refused::Already) => {
                if let Some((tx, rx)) = take_over(conn, &who.name, seat, events, cfg).await {
                    return Ok(Some(Entrance::Resumed(tx, rx)));
                }
                // Not in the world: just leaving it, or not there yet.
                if Instant::now() >= until {
                    return Err(LoginRejection::AlreadyLoggedIn.into());
                }
                tokio::time::sleep(ENTER_AGAIN).await;
            }
        }
    };
    // The wait may have been long: a ban or a mute given during it holds. A player's own server has neither.
    if waited && who.owner {
        let standing = login.persist.standing(&who.name).await.map_err(|e| {
            tracing::error!(name = %who.name, error = %e, "sign-in failed after the queue");
            LoginRejection::ServerBusy
        })?;
        if let Some(ban) = standing.ban {
            return Err(Refusal::Banned(ban));
        }
        seat = seat_of(&standing);
    }
    let loaded = load_character(who.name, login, cfg).await?;
    Ok(Some(Entrance::Fresh(claim, Box::new(loaded), seat)))
}

/// What the world has to know of a character that was loaded.
fn profile_of(loaded: LoadedCharacter, cfg: &NetConfig) -> PlayerProfile {
    let saved = loaded.snapshot;
    PlayerProfile {
        inventory: saved.inventory,
        worn: saved.worn,
        bank: saved.bank,
        implants: saved.implants,
        charge: saved.charge,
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
        arrive: loaded.is_new && cfg.arrivals,
        // The tick runner fills these in from the sign-in's seat.
        rank: Rank::Player,
        muted_until: None,
    }
}

/// Drive one connection to completion. Generic over the stream so tests can use in-memory pipes.
pub async fn handle_connection<S>(
    stream: S,
    conn: ConnId,
    events: mpsc::Sender<NetEvent>,
    cfg: NetConfig,
    login: LoginContext,
) where
    S: AsyncRead + AsyncWrite + Send + 'static,
{
    let (mut rd, mut wr) = tokio::io::split(stream);
    let mut fb = FrameBuffer::new();

    // Handshake: the first message must be a valid Hello, and it must arrive in time.
    let hello = match timeout(
        cfg.handshake_timeout,
        read_message::<_, ClientMessage>(&mut rd, &mut fb),
    )
    .await
    {
        Ok(Ok(Some(ClientMessage::Hello(h)))) => h,
        Ok(Ok(Some(_)) | Err(_)) => {
            refuse(&mut wr, DisconnectReason::ProtocolError, &cfg).await;
            return;
        }
        Ok(Ok(None)) | Err(_) => return,
    };
    let reply = negotiate(&hello);
    let accepted = matches!(reply, HelloReply::Accepted { .. });
    if write_message(
        &mut wr,
        &ServerMessage::HelloReply(reply),
        cfg.write_timeout,
    )
    .await
    .is_err()
    {
        return;
    }
    if !accepted {
        refuse(&mut wr, DisconnectReason::VersionMismatch, &cfg).await;
        return;
    }

    // Login: pings are answered, `Login` ends the phase, anything else is a protocol error.
    let entrant = match timeout(
        cfg.handshake_timeout,
        wait_for_login(&mut rd, &mut wr, &mut fb, &cfg),
    )
    .await
    {
        Ok(Ok(Some(entrant))) => entrant,
        Ok(Ok(None)) | Err(_) => return,
        Ok(Err(_)) => {
            refuse(&mut wr, DisconnectReason::ProtocolError, &cfg).await;
            return;
        }
    };
    let entered = match admit(entrant, &login).await {
        Ok(who) => {
            enter(
                (&mut rd, &mut wr),
                &mut fb,
                who,
                conn,
                &events,
                &login,
                &cfg,
            )
            .await
        }
        Err(refusal) => Err(refusal),
    };
    let entrance = match entered {
        Ok(Some(entrance)) => entrance,
        Ok(None) => return,
        Err(refusal) => {
            let reply = ServerMessage::LoginReply(refusal.reply());
            let _ = write_message(&mut wr, &reply, cfg.write_timeout).await;
            let _ = wr.shutdown().await;
            return;
        }
    };
    let accepted = ServerMessage::LoginReply(LoginReply::Accepted {
        fingerprint: login.entry.borrow().fingerprint,
    });
    let told = write_message(&mut wr, &accepted, cfg.write_timeout).await;
    let (tx, mut rx) = match entrance {
        // Theirs already, so from here the tick thread has to hear of it if the line drops.
        Entrance::Resumed(tx, rx) => (tx, rx),
        Entrance::Fresh(claim, loaded, seat) => {
            if told.is_err() {
                return;
            }
            let (tx, rx) = mpsc::channel::<Vec<ServerMessage>>(cfg.outbound_capacity);
            let joined = NetEvent::Connected {
                conn,
                outbound: tx.clone(),
                profile: profile_of(*loaded, &cfg),
                claim: Some(claim),
                seat,
            };
            if events.send(joined).await.is_err() {
                return;
            }
            (tx, rx)
        }
    };
    // The reader answers pings through a weak handle so that only the tick thread keeps the queue alive.
    let weak = tx.downgrade();
    drop(tx);

    let mut writer = tokio::spawn(async move {
        while let Some(parcel) = rx.recv().await {
            if write_parcel(&mut wr, &parcel, cfg.write_timeout)
                .await
                .is_err()
            {
                return;
            }
        }
        let _ = wr.shutdown().await;
    });

    let mut pace = login
        .access
        .gate()
        .map(|gate| Pace::new(gate.limits(), Instant::now()));
    let reader = async {
        loop {
            let read = read_message::<_, ClientMessage>(&mut rd, &mut fb).await;
            if let Some(pace) = &mut pace {
                let wait = pace.take(Instant::now());
                if !wait.is_zero() {
                    tokio::time::sleep(wait).await;
                }
            }
            match read {
                Ok(Some(ClientMessage::Ping { nonce })) => {
                    if let Some(tx) = weak.upgrade() {
                        let _ = tx.try_send(vec![ServerMessage::Pong { nonce }]);
                    }
                }
                Ok(Some(ClientMessage::Goodbye)) => break End::Goodbye,
                Ok(Some(
                    ClientMessage::Hello(_)
                    | ClientMessage::Login { .. }
                    | ClientMessage::SignIn { .. },
                ))
                | Err(_) => {
                    break End::Protocol;
                }
                Ok(Some(msg)) => {
                    if events.send(NetEvent::Message { conn, msg }).await.is_err() {
                        break End::ServerGone;
                    }
                }
                Ok(None) => break End::Eof,
            }
        }
    };
    let end = tokio::select! {
        end = reader => end,
        _ = &mut writer => End::WriterDone,
    };

    if matches!(end, End::Protocol)
        && let Some(tx) = weak.upgrade()
    {
        let _ = tx.try_send(vec![ServerMessage::Disconnect {
            reason: DisconnectReason::ProtocolError,
        }]);
    }
    let _ = events
        .send(NetEvent::Disconnected {
            conn,
            on_purpose: matches!(end, End::Goodbye),
        })
        .await;
    // Once the tick thread drops its sender the writer drains the queue (including the Disconnect above) and
    // closes the socket. Do not wait forever for it.
    if !matches!(end, End::WriterDone)
        && timeout(Duration::from_secs(2), &mut writer).await.is_err()
    {
        writer.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::demo::open_map;
    use shared::protocol::{Hello, PROTOCOL_VERSION};
    use tokio::io::{DuplexStream, duplex};

    const WAIT: Duration = Duration::from_secs(5);

    struct Stack {
        events: mpsc::Sender<NetEvent>,
        handle: TickHandle,
        login: LoginContext,
    }

    async fn stack(cfg_world: WorldConfig) -> Stack {
        let (tx, rx) = mpsc::channel(EVENT_QUEUE);
        let store = SqliteStore::open(std::path::Path::new(":memory:"))
            .await
            .unwrap();
        let (persist, _persistence) = Persistence::start(store);
        let login = LoginContext {
            entry: watch::channel(Entry {
                fingerprint: 0,
                spawn: cfg_world.spawn,
            })
            .1,
            persist: persist.clone(),
            online: OnlineSet::default(),
            access: Access::Local,
            peer: Ipv4Addr::LOCALHOST.into(),
        };
        let world = World::new(cfg_world, open_map());
        let handle = TickRunner::spawn(
            world,
            rx,
            Duration::from_millis(5),
            TickBudget::default(),
            Some(persist),
        );
        Stack {
            events: tx,
            handle,
            login,
        }
    }

    /// Client end of an in-memory pipe whose server end runs `handle_connection`.
    struct Pipe {
        stream: DuplexStream,
        fb: FrameBuffer,
    }

    impl Pipe {
        fn open(buffer: usize, conn: u64, stack: &Stack, cfg: NetConfig) -> Pipe {
            let (client, server) = duplex(buffer);
            tokio::spawn(handle_connection(
                server,
                ConnId(conn),
                stack.events.clone(),
                cfg,
                stack.login.clone(),
            ));
            Pipe {
                stream: client,
                fb: FrameBuffer::new(),
            }
        }

        async fn send(&mut self, msg: &ClientMessage) {
            self.stream
                .write_all(&encode_frame(msg).unwrap())
                .await
                .unwrap();
        }

        async fn hello(&mut self) {
            self.send(&ClientMessage::Hello(Hello {
                protocol_version: PROTOCOL_VERSION,
                client_name: "pipe".into(),
            }))
            .await;
        }

        async fn login(&mut self, name: &str) {
            self.send(&ClientMessage::Login { name: name.into() }).await;
        }

        async fn recv(&mut self) -> Option<ServerMessage> {
            timeout(WAIT, async {
                loop {
                    if let Some(f) = self.fb.next_frame().unwrap() {
                        return Some(decode(&f).unwrap());
                    }
                    let mut buf = [0u8; 256];
                    match self.stream.read(&mut buf).await {
                        Ok(0) | Err(_) => return None,
                        Ok(n) => self.fb.push(&buf[..n]),
                    }
                }
            })
            .await
            .expect("timed out")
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
    async fn slow_reader_is_dropped_while_others_keep_ticking() {
        let stack = stack(WorldConfig::default()).await;
        let small_queue = NetConfig {
            // Room for what joining says, and no more than a few ticks of walking.
            outbound_capacity: 5,
            ..NetConfig::default()
        };
        // A: a 64-byte pipe it never reads from, so its writer blocks and its queue fills.
        let mut slow = Pipe::open(64, 1, &stack, small_queue);
        slow.hello().await;
        assert!(matches!(
            slow.recv().await,
            Some(ServerMessage::HelloReply(_))
        ));
        slow.login("Slowpoke").await;
        assert_eq!(
            slow.recv().await,
            Some(ServerMessage::LoginReply(LoginReply::Accepted {
                fingerprint: 0
            }))
        );
        // B: a roomy pipe that is read promptly.
        let mut fast = Pipe::open(1 << 16, 2, &stack, NetConfig::default());
        fast.hello().await;
        assert!(matches!(
            fast.recv().await,
            Some(ServerMessage::HelloReply(_))
        ));
        fast.login("Speedy").await;
        assert_eq!(
            fast.recv().await,
            Some(ServerMessage::LoginReply(LoginReply::Accepted {
                fingerprint: 0
            }))
        );
        assert!(matches!(
            fast.recv().await,
            Some(ServerMessage::Welcome { .. })
        ));
        eventually("both joined", || stack.handle.player_count() == 2).await;
        // Only now does A start walking, so its pipe cannot fill (and A be dropped) before B has joined.
        slow.send(&ClientMessage::WalkTo {
            x: 100,
            y: 32,
            run: false,
        })
        .await;
        fast.send(&ClientMessage::WalkTo {
            x: 62,
            y: 32,
            run: false,
        })
        .await;

        eventually("slow player dropped", || stack.handle.player_count() == 1).await;
        // B still gets all 30 steps of its walk, one per beat.
        let mut steps = 0;
        while steps < 30 {
            match fast.recv().await {
                Some(ServerMessage::Sync { moves, .. }) => {
                    steps += moves
                        .iter()
                        .filter(|m| m.id == 2)
                        .map(|m| m.steps.len())
                        .sum::<usize>();
                }
                Some(
                    ServerMessage::Visibility { .. }
                    | ServerMessage::Health { .. }
                    | ServerMessage::Charge { .. },
                ) => {}
                other => panic!("fast client got {other:?}"),
            }
        }
        // Reading the slow end now drains what was buffered and then sees the socket closed.
        while slow.recv().await.is_some() {}
        stack.handle.shutdown();
    }

    #[tokio::test]
    async fn stalled_write_times_out_and_removes_player() {
        let stack = stack(WorldConfig::default()).await;
        let cfg = NetConfig {
            write_timeout: Duration::from_millis(100),
            ..NetConfig::default()
        };
        // The 14-byte pipe holds the 7-byte HelloReply and the 7-byte LoginReply, then blocks the Welcome for good.
        let mut pipe = Pipe::open(14, 1, &stack, cfg);
        pipe.hello().await;
        pipe.login("Stalled").await;
        eventually("player joined", || stack.handle.player_count() == 1).await;
        eventually("player removed after the write timed out", || {
            stack.handle.player_count() == 0
        })
        .await;
        stack.handle.shutdown();
    }

    #[tokio::test]
    async fn dropping_the_tick_thread_closes_connections() {
        let stack = stack(WorldConfig::default()).await;
        let mut pipe = Pipe::open(1 << 16, 1, &stack, NetConfig::default());
        pipe.hello().await;
        pipe.login("Doomed").await;
        eventually("player joined", || stack.handle.player_count() == 1).await;
        stack.handle.shutdown();
        let mut last = None;
        while let Some(m) = pipe.recv().await {
            last = Some(m);
        }
        assert_eq!(
            last,
            Some(ServerMessage::Disconnect {
                reason: DisconnectReason::ServerShutdown
            })
        );
    }
}
