//! Client-side connection to the server: pure Rust, no Godot types.
//!
//! [`Session`] does a blocking handshake, then a reader thread turns frames into [`ClientEvent`]s that the game loop
//! drains with [`Session::poll`] (never blocks). The client sends intents only and predicts nothing; how entities are
//! drawn between ticks is [`entities::EntityTable`]'s job.

pub mod entities;
pub mod launcher;
pub mod meter;
pub mod reconnect;
pub mod signin;
mod wire;

use entities::Steer;
use shared::coords::TileCoord;
use shared::inventory::SlotItem;
use shared::protocol::{
    Channel, ClientMessage, DialogueOption, DisconnectReason, Effect, EntityMove, EntityState,
    ExchangeOffer, FrameBuffer, GroundItem, Hello, HelloReply, HitKind, LoginRejection, LoginReply,
    PASSWORD_MIN_CHARS, PROTOCOL_VERSION, Password, RecoveryCache, ServerMessage, Stop, Stride,
    TradeStage, UseTarget, decode, encode_frame,
};
use shared::steer::Spot;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use thiserror::Error;
use wire::Wire;

/// What the server told us, in the order it happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClientEvent {
    Welcome {
        player_id: u32,
        tick: u64,
        position: TileCoord,
    },
    Entered {
        tick: u64,
        entities: Vec<EntityState>,
    },
    Left {
        tick: u64,
        ids: Vec<u32>,
    },
    Moved {
        tick: u64,
        moves: Vec<EntityMove>,
    },
    /// Where people who steer themselves have got to.
    Strides(Vec<Stride>),
    /// Our own steering is heard up to here.
    Steered {
        seq: u32,
    },
    /// We cannot be where we steered: we are here.
    PutBack {
        to: Spot,
    },
    /// A line for the message box; `speaker` is the entity it came from.
    Message {
        text: String,
        speaker: Option<u32>,
    },
    /// What a player said (us included).
    Chat {
        speaker: u32,
        name: String,
        text: String,
    },
    /// A line on a channel, from anywhere.
    ChannelChat {
        channel: Channel,
        name: String,
        text: String,
    },
    /// Everything we carry, after joining and on every change.
    Inventory(Vec<SlotItem>),
    /// What we wear, by gear slot.
    Equipment(Vec<SlotItem>),
    /// The item ids that show on another player.
    Appearance {
        entity: u32,
        worn: Vec<u32>,
    },
    /// We reached a bank: what is in ours.
    BankOpened(Vec<SlotItem>),
    /// The bank's contents after a change.
    Bank(Vec<SlotItem>),
    /// The server closed the bank.
    BankClosed,
    /// We reached a shop: what is on its shelf.
    ShopOpened {
        shop: u32,
        items: Vec<SlotItem>,
    },
    /// The shelf after a change.
    Shop(Vec<SlotItem>),
    /// The server closed the shop.
    ShopClosed,
    /// Our trade with `with`, when it opens and after every change (`ServerMessage::Trade`).
    Trade {
        with: String,
        revision: u32,
        stage: TradeStage,
        mine: Vec<SlotItem>,
        theirs: Vec<SlotItem>,
        marked: Vec<u8>,
        accepted: bool,
        they_accepted: bool,
    },
    /// The trade is over; `done` if the things changed hands.
    TradeClosed {
        done: bool,
    },
    /// We reached an Exchange clerk: how many offer slots there are, and our offers.
    ExchangeOpened {
        slots: u8,
        offers: Vec<ExchangeOffer>,
    },
    /// Our offers after a change.
    Exchange(Vec<ExchangeOffer>),
    /// The server closed the Exchange.
    ExchangeClosed,
    /// What an item has been going for (`ServerMessage::ExchangePrices`).
    ExchangePrices {
        item: u32,
        guide: u32,
        last: Option<u32>,
        volume: u64,
        limit: u32,
        bought: u32,
    },
    /// We reached a station (object content id) and may choose what to make.
    MakeOpened(u32),
    /// The server closed the make window.
    MakeClosed,
    /// An NPC says something; `seq` is what to answer with.
    DialogueSay {
        speaker: u32,
        seq: u16,
        text: String,
    },
    /// Choices to pick from.
    DialogueOptions {
        speaker: u32,
        seq: u16,
        options: Vec<DialogueOption>,
    },
    /// The server ended the conversation.
    DialogueClosed,
    /// Ground items that appeared or changed, and those gone.
    Ground {
        added: Vec<GroundItem>,
        removed: Vec<u32>,
    },
    /// Our fitted implants, by implant slot.
    Implants(Vec<SlotItem>),
    /// Our implant charge, 0 to 100.
    Charge(u8),
    /// Our XP in every stat, by stat number.
    Stats(Vec<u32>),
    /// Synced script variables, `(content id, value)`.
    Vars(Vec<(u32, i32)>),
    /// The health of a creature in view, or of us.
    Health {
        entity: u32,
        current: u32,
        max: u32,
    },
    /// A swing landed (or missed, with 0 damage), and what sort of blow it was.
    Hit {
        attacker: u32,
        target: u32,
        damage: u32,
        kind: HitKind,
    },
    Shot {
        attacker: u32,
        target: u32,
    },
    /// Our adrenaline, 0 to 100.
    Adrenaline(u8),
    /// Waits that have just started, as ticks left: the global one, and `(ability, ticks)`.
    Cooldowns {
        global: u32,
        abilities: Vec<(u32, u32)>,
    },
    /// The abilities waiting to be used.
    AbilityQueued {
        next: Option<u32>,
        armed: Option<u32>,
    },
    AbilityRefused {
        ability: u32,
        why: String,
    },
    /// Something an ability put on a creature in view, or on us.
    Effect {
        entity: u32,
        effect: Effect,
        ticks: u32,
    },
    /// We gained XP.
    XpGained {
        skill: u8,
        amount: u32,
    },
    /// Someone, perhaps us, started working at a tile or stopped.
    Working {
        entity: u32,
        at: Option<TileCoord>,
    },
    /// Someone, perhaps us, set off on a Line tram or arrived.
    Riding {
        entity: u32,
        on: bool,
    },
    /// We opened a departures board.
    Departures {
        name: String,
        x: i32,
        y: i32,
        stops: Vec<Stop>,
    },
    /// Someone called a tram to `at`, to ride `steps` tiles to the stop called `to`.
    RideStarted {
        entity: u32,
        at: TileCoord,
        ahead: TileCoord,
        to: String,
        steps: u16,
        /// The open cart a new character arrives on, not a tram.
        cart: bool,
        /// Which shot of the ride in this is, from 1; 0 for the ride into town and for a tram.
        shot: u8,
    },
    /// Our recovery cache as it now is; `None` once it is gone.
    Cache(Option<RecoveryCache>),
    /// We were moved straight to a tile.
    Teleported {
        at: TileCoord,
    },
    /// We will be moved to a tile in `ticks` ticks; zero calls that off.
    Departing {
        to: TileCoord,
        ticks: u32,
    },
    /// Someone, perhaps us, turned to face a tile.
    Facing {
        entity: u32,
        at: TileCoord,
    },
    /// A creature in view winds up a heavy blow at a tile; 0 ticks calls it off. With `reach` it takes in that many tiles
    /// each way too, and cannot be parried.
    WindUp {
        entity: u32,
        at: TileCoord,
        ticks: u32,
        reach: u8,
    },
    /// Ticks before we can parry again.
    ParryWait {
        ticks: u32,
    },
    /// Placed objects, `(content id, tile)`, picked clean for now, and those full again.
    Exhausted {
        added: Vec<(u32, TileCoord)>,
        removed: Vec<(u32, TileCoord)>,
    },
    /// Our saved interface layout, as we once sent it.
    Layout(String),
    /// The answer to a ping, with when it arrived.
    Pong {
        nonce: u32,
        at: Instant,
    },
    /// How long a dev server's recent ticks took.
    TickStats {
        avg_us: u32,
        max_us: u32,
    },
    /// An operator is putting us off the server, in words for the player.
    PutOff(String),
    /// The connection ended. Always the last event, and sent exactly once.
    Disconnected(DisconnectCause),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DisconnectCause {
    /// The server said why before closing.
    Server(DisconnectReason),
    /// The connection ended without a reason (the server closed it or exited).
    Closed,
    Io(String),
    Protocol(String),
}

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("cannot connect: {0}")]
    Io(String),
    #[error("the server did not answer the handshake in time")]
    Timeout,
    #[error(
        "the server speaks protocol version {server_version}, this client speaks {PROTOCOL_VERSION}"
    )]
    VersionMismatch { server_version: u16 },
    #[error("protocol error during the handshake: {0}")]
    Protocol(String),
    #[error("{}", describe_rejection(.0))]
    LoginRejected(LoginRejection),
    #[error("{}", describe_ban(*.seconds_left, .why))]
    Banned {
        seconds_left: Option<u64>,
        why: String,
    },
    #[error("the maps differ between this client and the server; update both to the same version")]
    MapsDiffer,
    #[error("{}", describe_reason(*.0))]
    Disconnected(DisconnectReason),
    #[error("called off")]
    CalledOff,
    /// An operator would not have us, in words for the player.
    #[error("{0}")]
    PutOff(String),
}

impl SessionError {
    /// The whole sentence a player reads.
    pub fn sentence(&self) -> String {
        match self {
            SessionError::Io(e) => format!("Cannot connect to the server: {e}."),
            SessionError::Timeout => "The server did not answer in time.".into(),
            SessionError::VersionMismatch { .. } => {
                describe_reason(DisconnectReason::VersionMismatch)
            }
            SessionError::Protocol(_) => {
                "The server answered in a way this version of the game does not understand.".into()
            }
            SessionError::MapsDiffer => {
                "The maps differ between this game and the server. Update both to the same version."
                    .into()
            }
            SessionError::CalledOff => "You stopped waiting.".into(),
            SessionError::LoginRejected(_)
            | SessionError::PutOff(_)
            | SessionError::Banned { .. }
            | SessionError::Disconnected(_) => self.to_string(),
        }
    }
}

/// Player-facing text for why the server hung up.
pub fn describe_reason(reason: DisconnectReason) -> String {
    let text = match reason {
        DisconnectReason::TakenOver => "Somebody has signed in as this character somewhere else.",
        DisconnectReason::ServerShutdown => "The server has shut down.",
        DisconnectReason::PutOff => "An operator has put you off the server.",
        DisconnectReason::VersionMismatch => {
            "The server runs another version of the game. Update so that both are the same."
        }
        DisconnectReason::ProtocolError => {
            "The server could not understand this game and closed the connection."
        }
        #[allow(
            unreachable_patterns,
            reason = "a reason added to the protocol still reads as a sentence"
        )]
        _ => "The server closed the connection.",
    };
    text.to_string()
}

/// Player-facing text for a ban: how much longer, in the two largest units, and why.
pub fn describe_ban(seconds_left: Option<u64>, why: &str) -> String {
    let Some(left) = seconds_left else {
        return format!("This account is banned for good: {why}");
    };
    let minutes = left.div_ceil(60);
    let (days, hours, minutes) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
    let part = |n: u64, unit: &str| match n {
        0 => None,
        1 => Some(format!("1 {unit}")),
        _ => Some(format!("{n} {unit}s")),
    };
    let parts: Vec<String> = [
        part(days, "day"),
        part(hours, "hour"),
        part(minutes, "minute"),
    ]
    .into_iter()
    .flatten()
    .take(2)
    .collect();
    format!(
        "This account is banned for another {}: {why}",
        parts.join(" and ")
    )
}

/// Player-facing text for a refused login.
pub fn describe_rejection(r: &LoginRejection) -> String {
    let text = match r {
        LoginRejection::PasswordNeeded => "This server needs a password.",
        LoginRejection::NoAccounts => "This server has no accounts: join it by name alone.",
        LoginRejection::BadCredentials => "No account with that name and password.",
        LoginRejection::NameTaken => "That name is taken.",
        LoginRejection::WeakPassword => {
            return format!(
                "The password is too short: use at least {PASSWORD_MIN_CHARS} characters."
            );
        }
        LoginRejection::TooManyAttempts => "Too many attempts. Wait some minutes and try again.",
        LoginRejection::ServerFull => "The server is full. Try again later.",
        LoginRejection::InvalidName => {
            "That name is not allowed: use 3-16 letters, digits, spaces, _ or -, with at least one letter."
        }
        LoginRejection::AlreadyLoggedIn => "That character is already logged in.",
        LoginRejection::DataUnreadable => {
            "This character's save could not be read, so it was left untouched. Please report this."
        }
        LoginRejection::ServerBusy => "The server could not log you in right now. Try again.",
    };
    text.to_string()
}

/// A server somewhere else, and who to be there.
#[derive(Clone, Debug)]
pub struct Account {
    /// As typed, for checking the server's certificate.
    pub host: String,
    pub name: String,
    pub password: Password,
    /// Make the account first.
    pub create: bool,
    /// Trust this certificate file (PEM) too: for a server with a certificate of its own making.
    pub extra_authority: Option<std::path::PathBuf>,
}

#[derive(Clone, Copy, Debug)]
pub struct ConnectOptions {
    pub connect_timeout: Duration,
    /// Total time allowed for the server's handshake reply.
    pub handshake_timeout: Duration,
    /// What to announce in `Hello`. Only tests change this.
    pub protocol_version: u16,
    /// The fingerprint of this client's maps; the server's must match. `None` skips the check.
    pub fingerprint: Option<u64>,
    /// In line at a full server: how often to ping, and how long to hear nothing at all before giving the line up.
    pub queue_ping: Duration,
    pub queue_silence: Duration,
}

impl Default for ConnectOptions {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(5),
            handshake_timeout: Duration::from_secs(5),
            protocol_version: PROTOCOL_VERSION,
            fingerprint: None,
            queue_ping: PING_EVERY,
            queue_silence: SILENCE,
        }
    }
}

/// How often a waiting or playing client of a server with accounts asks whether the line is still there.
pub const PING_EVERY: Duration = Duration::from_secs(5);
/// Nothing at all heard for this long, pings or not, and the line is dead.
pub const SILENCE: Duration = Duration::from_secs(20);
/// How long saying goodbye may hold the caller while the server hangs up.
const FAREWELL: Duration = Duration::from_millis(500);
/// How often a waiting read looks up, to see whether it has been called off.
const LOOK_UP: Duration = Duration::from_millis(50);

/// What the client calls itself in `Hello` (for server logs).
const CLIENT_NAME: &str = "last-neon-client";

/// Who follows a sign-in as it happens.
pub(crate) struct Watch<'a> {
    /// Set to call the sign-in off.
    pub off: &'a AtomicBool,
    /// Our place in line at a full server, each time it is told.
    pub queued: &'a mut dyn FnMut(u32),
}

/// The next server message, or `None` once `until` has passed. `heard` is moved up whenever any bytes arrive.
fn next_message(
    stream: &mut Wire,
    fb: &mut FrameBuffer,
    until: Instant,
    off: &AtomicBool,
    heard: &mut Instant,
) -> Result<Option<ServerMessage>, SessionError> {
    let io = |e: std::io::Error| SessionError::Io(e.to_string());
    loop {
        if off.load(Ordering::SeqCst) {
            return Err(SessionError::CalledOff);
        }
        if let Some(frame) = fb
            .next_frame()
            .map_err(|e| SessionError::Protocol(e.to_string()))?
        {
            return decode::<ServerMessage>(&frame)
                .map(Some)
                .map_err(|e| SessionError::Protocol(e.to_string()));
        }
        let remaining = until.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(None);
        }
        stream
            .set_read_timeout(Some(remaining.min(LOOK_UP)))
            .map_err(io)?;
        let mut buf = [0u8; 1024];
        match stream.read(&mut buf) {
            Ok(0) => {
                return Err(SessionError::Io(
                    "the connection was closed during the handshake".into(),
                ));
            }
            Ok(n) => {
                *heard = Instant::now();
                fb.push(&buf[..n]);
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(io(e)),
        }
    }
}

fn write_message(stream: &mut Wire, msg: &ClientMessage) -> Result<(), SessionError> {
    let frame = encode_frame(msg).map_err(|e| SessionError::Protocol(e.to_string()))?;
    stream
        .write_all(&frame)
        .map_err(|e| SessionError::Io(e.to_string()))
}

/// Say that we are going on purpose, and give the server a moment to hang up, so that closing cannot lose the word.
fn farewell(stream: &mut Wire) {
    if write_message(stream, &ClientMessage::Goodbye).is_err() {
        return;
    }
    stream.close_writing();
    let until = Instant::now() + FAREWELL;
    let _ = stream.set_read_timeout(Some(LOOK_UP));
    let mut buf = [0u8; 1024];
    while Instant::now() < until {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
    }
    stream.close();
}

/// A single write may block this long before the connection is considered dead.
const WRITE_TIMEOUT: Duration = Duration::from_secs(2);

/// The first of `addrs` that answers, in the order given: a name often has an IPv6 address its server does not listen on.
/// They share the time allowed.
fn reach(
    addrs: &[SocketAddr],
    opts: &ConnectOptions,
) -> Result<(TcpStream, SocketAddr), SessionError> {
    let io = |e: std::io::Error| SessionError::Io(e.to_string());
    let share = opts.connect_timeout / u32::try_from(addrs.len()).unwrap_or(u32::MAX).max(1);
    let mut failed = SessionError::Io("no address to connect to".into());
    let reached = addrs.iter().find_map(|addr| {
        TcpStream::connect_timeout(addr, share)
            .map_err(|e| failed = io(e))
            .ok()
            .map(|tcp| (tcp, *addr))
    });
    let (tcp, addr) = reached.ok_or(failed)?;
    let _ = tcp.set_nodelay(true);
    tcp.set_write_timeout(Some(WRITE_TIMEOUT)).map_err(io)?;
    Ok((tcp, addr))
}

pub struct Session {
    stream: Wire,
    events: Receiver<ClientEvent>,
    /// Bytes since logging in.
    sent: u64,
    received: Arc<AtomicU64>,
}

impl Session {
    /// Connect and log in as `name` (a character name; created on first use).
    pub fn connect(addr: SocketAddr, name: &str) -> Result<Session, SessionError> {
        Self::connect_with(addr, name, ConnectOptions::default())
    }

    pub fn connect_with(
        addr: SocketAddr,
        name: &str,
        opts: ConnectOptions,
    ) -> Result<Session, SessionError> {
        let login = ClientMessage::Login {
            name: name.to_owned(),
        };
        let (tcp, _) = reach(&[addr], &opts)?;
        Self::enter_unwatched(Wire::plain(tcp), &login, &opts)
    }

    /// Connect to a server with accounts, waiting in line for as long as it takes. The password only ever goes over TLS,
    /// or to this very machine. A game on screen uses [`signin::SigningIn`], which does not block.
    pub fn sign_in(
        addrs: &[SocketAddr],
        account: &Account,
        opts: ConnectOptions,
    ) -> Result<Session, SessionError> {
        let off = AtomicBool::new(false);
        let watch = Watch {
            off: &off,
            queued: &mut |_| {},
        };
        Self::sign_in_watched(addrs, account, opts, watch)
    }

    pub(crate) fn sign_in_watched(
        addrs: &[SocketAddr],
        account: &Account,
        opts: ConnectOptions,
        watch: Watch<'_>,
    ) -> Result<Session, SessionError> {
        let (tcp, addr) = reach(addrs, &opts)?;
        let wire = if addr.ip().is_loopback() && account.extra_authority.is_none() {
            Wire::plain(tcp)
        } else {
            Wire::secure(tcp, &account.host, account.extra_authority.as_deref())
                .map_err(SessionError::Io)?
        };
        let login = ClientMessage::SignIn {
            name: account.name.clone(),
            password: account.password.clone(),
            create: account.create,
        };
        Self::enter(wire, &login, &opts, watch)
    }

    fn enter_unwatched(
        stream: Wire,
        login: &ClientMessage,
        opts: &ConnectOptions,
    ) -> Result<Session, SessionError> {
        let off = AtomicBool::new(false);
        let watch = Watch {
            off: &off,
            queued: &mut |_| {},
        };
        Self::enter(stream, login, opts, watch)
    }

    /// Shake hands, log in with `login`, wait in line if the server is full, and start listening.
    fn enter(
        mut stream: Wire,
        login: &ClientMessage,
        opts: &ConnectOptions,
        watch: Watch<'_>,
    ) -> Result<Session, SessionError> {
        let io = |e: std::io::Error| SessionError::Io(e.to_string());
        let mut fb = FrameBuffer::new();
        if let Err(e) = Self::log_in(&mut stream, &mut fb, login, opts, watch) {
            if matches!(e, SessionError::CalledOff) {
                farewell(&mut stream);
            }
            return Err(e);
        }
        stream.set_read_timeout(None).map_err(io)?;
        let reader = stream.clone();
        let (tx, events) = mpsc::channel();
        let received = Arc::new(AtomicU64::new(0));
        let counter = received.clone();
        std::thread::Builder::new()
            .name("client-reader".into())
            .spawn(move || reader_loop(reader, fb, tx, &counter))
            .map_err(io)?;
        Ok(Session {
            stream,
            events,
            sent: 0,
            received,
        })
    }

    /// `Hello` and `login`, up to the server's yes. `Welcome` then arrives through the normal event stream.
    fn log_in(
        stream: &mut Wire,
        fb: &mut FrameBuffer,
        login: &ClientMessage,
        opts: &ConnectOptions,
        watch: Watch<'_>,
    ) -> Result<(), SessionError> {
        let mut heard = Instant::now();
        let deadline = heard + opts.handshake_timeout;
        write_message(
            stream,
            &ClientMessage::Hello(Hello {
                protocol_version: opts.protocol_version,
                client_name: CLIENT_NAME.to_owned(),
            }),
        )?;
        let reply = next_message(stream, fb, deadline, watch.off, &mut heard)?
            .ok_or(SessionError::Timeout)?;
        match reply {
            ServerMessage::HelloReply(HelloReply::Accepted { .. }) => {}
            ServerMessage::HelloReply(HelloReply::VersionMismatch { server_version }) => {
                return Err(SessionError::VersionMismatch { server_version });
            }
            ServerMessage::Disconnect { reason } => {
                return Err(SessionError::Disconnected(reason));
            }
            other => {
                return Err(SessionError::Protocol(format!(
                    "unexpected first message: {other:?}"
                )));
            }
        }

        write_message(stream, login)?;
        let mut in_line = false;
        let mut pinged = Instant::now();
        loop {
            // In line there is no time limit, only a line that has to stay alive.
            let until = if in_line {
                if heard.elapsed() >= opts.queue_silence {
                    return Err(SessionError::Timeout);
                }
                if pinged.elapsed() >= opts.queue_ping {
                    pinged = Instant::now();
                    write_message(stream, &ClientMessage::Ping { nonce: 0 })?;
                }
                (pinged + opts.queue_ping).min(heard + opts.queue_silence)
            } else {
                deadline
            };
            let Some(reply) = next_message(stream, fb, until, watch.off, &mut heard)? else {
                if in_line {
                    continue;
                }
                return Err(SessionError::Timeout);
            };
            match reply {
                ServerMessage::LoginReply(LoginReply::Accepted { fingerprint }) => {
                    if opts.fingerprint.is_some_and(|mine| mine != fingerprint) {
                        return Err(SessionError::MapsDiffer);
                    }
                    return Ok(());
                }
                ServerMessage::LoginReply(LoginReply::Rejected(reason)) => {
                    return Err(SessionError::LoginRejected(reason));
                }
                ServerMessage::LoginReply(LoginReply::Banned { seconds_left, why }) => {
                    return Err(SessionError::Banned { seconds_left, why });
                }
                ServerMessage::Queued { place } => {
                    in_line = true;
                    (watch.queued)(place);
                }
                ServerMessage::Pong { .. } if in_line => {}
                ServerMessage::PutOff { text } => return Err(SessionError::PutOff(text)),
                ServerMessage::Disconnect { reason } => {
                    return Err(SessionError::Disconnected(reason));
                }
                other => {
                    return Err(SessionError::Protocol(format!(
                        "unexpected message while logging in: {other:?}"
                    )));
                }
            }
        }
    }

    /// Leave on purpose: say goodbye and close. A session that is only dropped closes without a word, and a server with
    /// accounts then keeps the character a while for us to come back to.
    pub fn leave(mut self) {
        if write_message(&mut self.stream, &ClientMessage::Goodbye).is_err() {
            return;
        }
        self.stream.close_writing();
        // The reader goes on until the server hangs up, so that nothing unread makes closing reset the line.
        let until = Instant::now() + FAREWELL;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.events.recv_timeout(left) {
                Ok(ClientEvent::Disconnected(_)) | Err(_) => break,
                Ok(_) => {}
            }
        }
    }

    /// Everything that arrived since the last call. Never blocks.
    pub fn poll(&mut self) -> Vec<ClientEvent> {
        self.events.try_iter().collect()
    }

    /// Ask the server to walk (or run) to `target`. An intent only: nothing moves until the server says so.
    pub fn walk_to(&mut self, target: TileCoord, run: bool) {
        self.send(&ClientMessage::WalkTo {
            x: target.x,
            y: target.y,
            run,
        });
    }

    /// Say where we have steered ourselves to.
    pub fn steer(&mut self, step: &Steer) {
        self.send(&ClientMessage::Steer {
            seq: step.seq,
            turn: step.turn,
            to: step.to,
            facing: step.facing,
        });
    }

    /// Turn the blow that lands in the next moment.
    pub fn parry(&mut self) {
        self.send(&ClientMessage::Parry);
    }

    /// Spend a charge on a dodge.
    pub fn dodge(&mut self) {
        self.send(&ClientMessage::Dodge);
    }

    /// Ask the server to answer at once, to time the round trip.
    pub fn ping(&mut self, nonce: u32) {
        self.send(&ClientMessage::Ping { nonce });
    }

    /// Bytes sent and received since logging in.
    pub fn traffic(&self) -> (u64, u64) {
        (self.sent, self.received.load(Ordering::Relaxed))
    }

    /// Switch between walking and running, also on the way somewhere.
    pub fn set_run(&mut self, run: bool) {
        self.send(&ClientMessage::SetRun { run });
    }

    /// Hit back when attacked, or stand there.
    pub fn set_auto_retaliate(&mut self, on: bool) {
        self.send(&ClientMessage::SetAutoRetaliate { on });
    }

    /// Choose the style to fight in, by its number.
    pub fn set_combat_style(&mut self, style: u8) {
        self.send(&ClientMessage::SetCombatStyle { style });
    }

    /// Use the ability with this content id.
    pub fn use_ability(&mut self, ability: u32) {
        self.send(&ClientMessage::UseAbility { ability });
    }

    /// Which abilities to use when nothing pressed is ready, best first.
    pub fn set_auto_abilities(&mut self, abilities: Vec<u32>) {
        self.send(&ClientMessage::SetAutoAbilities { abilities });
    }

    /// Say something to those nearby.
    pub fn say(&mut self, text: &str) {
        self.send(&ClientMessage::Say {
            text: text.to_string(),
        });
    }

    /// Move a carried item to another slot.
    pub fn move_item(&mut self, from: u8, to: u8) {
        self.send(&ClientMessage::MoveItem { from, to });
    }

    /// Wear what is in an inventory slot.
    pub fn equip(&mut self, slot: u8) {
        self.send(&ClientMessage::Equip { slot });
    }

    /// Call a tram to the stop whose board has this content id.
    pub fn ride(&mut self, stop: u32) {
        self.send(&ClientMessage::Ride { stop });
    }

    /// Skip the shots of the ride in.
    pub fn skip_arrival(&mut self) {
        self.send(&ClientMessage::SkipArrival);
    }

    /// Take off what is in a gear slot.
    pub fn unequip(&mut self, slot: u8) {
        self.send(&ClientMessage::Unequip { slot });
    }

    /// Buy `amount` of `item` from a shelf slot; `u32::MAX` is as many as possible.
    pub fn buy(&mut self, slot: u8, item: u32, amount: u32) {
        self.send(&ClientMessage::Buy { slot, item, amount });
    }

    /// Sell `amount` of `item` from an inventory slot.
    pub fn sell(&mut self, slot: u8, item: u32, amount: u32) {
        self.send(&ClientMessage::Sell { slot, item, amount });
    }

    /// Say that the shop has been closed.
    pub fn shop_close(&mut self) {
        self.send(&ClientMessage::ShopClose);
    }

    /// Ask the player with this entity id to trade, or accept their request.
    pub fn trade_request(&mut self, entity: u32) {
        self.send(&ClientMessage::TradeRequest { entity });
    }

    /// Offer up to `amount` more of `item` from an inventory slot; `u32::MAX` is all.
    pub fn trade_offer(&mut self, slot: u8, item: u32, amount: u32) {
        self.send(&ClientMessage::TradeOffer { slot, item, amount });
    }

    /// Take back up to `amount` of `item` from the offer.
    pub fn trade_withdraw(&mut self, slot: u8, item: u32, amount: u32) {
        self.send(&ClientMessage::TradeWithdraw { slot, item, amount });
    }

    /// Accept the trade screen shown with this `revision`.
    pub fn trade_accept(&mut self, revision: u32) {
        self.send(&ClientMessage::TradeAccept { revision });
    }

    /// Call off the trade, or turn down a request.
    pub fn exchange_place(&mut self, slot: u8, buying: bool, item: u32, amount: u32, price: u32) {
        self.send(&ClientMessage::ExchangePlace {
            slot,
            buying,
            item,
            amount,
            price,
        });
    }

    pub fn exchange_cancel(&mut self, slot: u8) {
        self.send(&ClientMessage::ExchangeCancel { slot });
    }

    pub fn exchange_collect(&mut self, slot: u8) {
        self.send(&ClientMessage::ExchangeCollect { slot });
    }

    pub fn exchange_ask(&mut self, item: u32) {
        self.send(&ClientMessage::ExchangeAsk { item });
    }

    pub fn trade_decline(&mut self) {
        self.send(&ClientMessage::TradeDecline);
    }

    /// Make `amount` of a recipe at the open station; `u32::MAX` is as many as possible.
    pub fn make(&mut self, recipe: u32, amount: u32) {
        self.send(&ClientMessage::Make { recipe, amount });
    }

    /// Say that the make window has been closed.
    pub fn make_close(&mut self) {
        self.send(&ClientMessage::MakeClose);
    }

    /// Read on past a dialogue line.
    pub fn dialogue_continue(&mut self, seq: u16) {
        self.send(&ClientMessage::DialogueContinue { seq });
    }

    /// Pick one of the choices in a conversation.
    pub fn dialogue_choose(&mut self, seq: u16, option: u8) {
        self.send(&ClientMessage::DialogueChoose { seq, option });
    }

    /// Say that the conversation has been closed.
    pub fn dialogue_close(&mut self) {
        self.send(&ClientMessage::DialogueClose);
    }

    /// Drop what is in a slot.
    pub fn drop_item(&mut self, slot: u8) {
        self.send(&ClientMessage::DropItem { slot });
    }

    /// Walk to a ground item and pick it up.
    pub fn pick_up(&mut self, ground: u32, run: bool) {
        self.send(&ClientMessage::PickUp { ground, run });
    }

    /// Walk to our recovery cache and take what fits.
    pub fn recover_cache(&mut self, run: bool) {
        self.send(&ClientMessage::RecoverCache { run });
    }

    /// Use a carried item on something.
    pub fn use_item(&mut self, slot: u8, on: UseTarget, run: bool) {
        self.send(&ClientMessage::UseItem { slot, on, run });
    }

    /// Keep this interface layout with the character.
    pub fn set_layout(&mut self, layout: &str) {
        self.send(&ClientMessage::SetLayout {
            layout: layout.to_string(),
        });
    }

    /// Ask to walk up to an NPC and use its `option`th option.
    pub fn interact_npc(&mut self, entity: u32, option: u8, run: bool) {
        self.send(&ClientMessage::InteractNpc {
            entity,
            option,
            run,
        });
    }

    /// The same for the object with content id `object` anchored at `anchor`.
    pub fn interact_object(&mut self, object: u32, anchor: TileCoord, option: u8, run: bool) {
        self.send(&ClientMessage::InteractObject {
            object,
            x: anchor.x,
            y: anchor.y,
            option,
            run,
        });
    }

    /// Send any message as it is.
    pub fn send(&mut self, msg: &ClientMessage) {
        let Ok(frame) = encode_frame(msg) else {
            return;
        };
        self.sent += frame.len() as u64;
        if self.stream.write_all(&frame).is_err() {
            // Closing the socket makes the reader thread report the (single) `Disconnected` event.
            self.stream.close();
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stream.close();
    }
}

/// Map one server message to events; remembers a `Disconnect` reason for the final event.
fn to_events(msg: ServerMessage, reason: &mut Option<DisconnectReason>) -> Vec<ClientEvent> {
    match msg {
        ServerMessage::Welcome {
            player_id,
            tick,
            position,
        } => vec![ClientEvent::Welcome {
            player_id,
            tick,
            position,
        }],
        ServerMessage::Sync { tick, moves } => vec![ClientEvent::Moved { tick, moves }],
        ServerMessage::Visibility {
            tick,
            entered,
            left,
        } => {
            let mut out = Vec::new();
            if !entered.is_empty() {
                out.push(ClientEvent::Entered {
                    tick,
                    entities: entered,
                });
            }
            if !left.is_empty() {
                out.push(ClientEvent::Left { tick, ids: left });
            }
            out
        }
        ServerMessage::GameMessage { text, speaker } => {
            vec![ClientEvent::Message { text, speaker }]
        }
        ServerMessage::Chat {
            speaker,
            name,
            text,
        } => vec![ClientEvent::Chat {
            speaker,
            name,
            text,
        }],
        ServerMessage::ChannelChat {
            channel,
            name,
            text,
        } => vec![ClientEvent::ChannelChat {
            channel,
            name,
            text,
        }],
        ServerMessage::Inventory { items } => vec![ClientEvent::Inventory(items)],
        ServerMessage::Equipment { items } => vec![ClientEvent::Equipment(items)],
        ServerMessage::Appearance { entity, worn } => {
            vec![ClientEvent::Appearance { entity, worn }]
        }
        ServerMessage::BankOpened { items } => vec![ClientEvent::BankOpened(items)],
        ServerMessage::Bank { items } => vec![ClientEvent::Bank(items)],
        ServerMessage::BankClosed => vec![ClientEvent::BankClosed],
        ServerMessage::ShopOpened { shop, items } => {
            vec![ClientEvent::ShopOpened { shop, items }]
        }
        ServerMessage::Shop { items } => vec![ClientEvent::Shop(items)],
        ServerMessage::ShopClosed => vec![ClientEvent::ShopClosed],
        ServerMessage::Trade {
            with,
            revision,
            stage,
            mine,
            theirs,
            marked,
            accepted,
            they_accepted,
        } => vec![ClientEvent::Trade {
            with,
            revision,
            stage,
            mine,
            theirs,
            marked,
            accepted,
            they_accepted,
        }],
        ServerMessage::TradeClosed { done } => vec![ClientEvent::TradeClosed { done }],
        ServerMessage::ExchangeOpened { slots, offers } => {
            vec![ClientEvent::ExchangeOpened { slots, offers }]
        }
        ServerMessage::Exchange { offers } => vec![ClientEvent::Exchange(offers)],
        ServerMessage::ExchangeClosed => vec![ClientEvent::ExchangeClosed],
        ServerMessage::ExchangePrices {
            item,
            guide,
            last,
            volume,
            limit,
            bought,
        } => vec![ClientEvent::ExchangePrices {
            item,
            guide,
            last,
            volume,
            limit,
            bought,
        }],
        ServerMessage::DialogueSay { speaker, seq, text } => {
            vec![ClientEvent::DialogueSay { speaker, seq, text }]
        }
        ServerMessage::DialogueChoices {
            speaker,
            seq,
            options,
        } => vec![ClientEvent::DialogueOptions {
            speaker,
            seq,
            options,
        }],
        // The server no longer sends these; read as the newer ones.
        ServerMessage::DialogueOptions {
            speaker,
            seq,
            options,
        } => vec![ClientEvent::DialogueOptions {
            speaker,
            seq,
            options: options
                .into_iter()
                .map(|text| DialogueOption { text, locked: None })
                .collect(),
        }],
        ServerMessage::DialogueClosed => vec![ClientEvent::DialogueClosed],
        ServerMessage::GroundItems { added, removed } => {
            vec![ClientEvent::Ground { added, removed }]
        }
        ServerMessage::WindUp { entity, at, ticks } => {
            vec![ClientEvent::WindUp {
                entity,
                at,
                ticks,
                reach: 0,
            }]
        }
        ServerMessage::WindUpWide {
            entity,
            at,
            ticks,
            reach,
        } => vec![ClientEvent::WindUp {
            entity,
            at,
            ticks,
            reach,
        }],
        ServerMessage::ParryWait { ticks } => vec![ClientEvent::ParryWait { ticks }],
        ServerMessage::Exhausted { added, removed } => {
            vec![ClientEvent::Exhausted { added, removed }]
        }
        ServerMessage::Implants { items } => vec![ClientEvent::Implants(items)],
        ServerMessage::Charge { percent } => vec![ClientEvent::Charge(percent)],
        ServerMessage::RunEnergy { .. } => Vec::new(),
        ServerMessage::Stats { xp } => vec![ClientEvent::Stats(xp)],
        ServerMessage::Vars { values } => vec![ClientEvent::Vars(values)],
        ServerMessage::Health {
            entity,
            current,
            max,
        } => vec![ClientEvent::Health {
            entity,
            current,
            max,
        }],
        ServerMessage::Shot { attacker, target } => {
            vec![ClientEvent::Shot { attacker, target }]
        }
        ServerMessage::HitKinded {
            attacker,
            target,
            damage,
            kind,
        } => vec![ClientEvent::Hit {
            attacker,
            target,
            damage,
            kind,
        }],
        ServerMessage::Hit {
            attacker,
            target,
            damage,
        } => vec![ClientEvent::Hit {
            attacker,
            target,
            damage,
            kind: if damage == 0 {
                HitKind::Miss
            } else {
                HitKind::Hit
            },
        }],
        ServerMessage::Adrenaline { percent } => vec![ClientEvent::Adrenaline(percent)],
        ServerMessage::Cooldowns { global, abilities } => {
            vec![ClientEvent::Cooldowns { global, abilities }]
        }
        ServerMessage::AbilityQueued { next, armed } => {
            vec![ClientEvent::AbilityQueued { next, armed }]
        }
        ServerMessage::AbilityRefused { ability, why } => {
            vec![ClientEvent::AbilityRefused { ability, why }]
        }
        ServerMessage::Effect {
            entity,
            effect,
            ticks,
        } => vec![ClientEvent::Effect {
            entity,
            effect,
            ticks,
        }],
        ServerMessage::XpGained { skill, amount } => {
            vec![ClientEvent::XpGained { skill, amount }]
        }
        ServerMessage::Working { entity, at } => vec![ClientEvent::Working { entity, at }],
        ServerMessage::Riding { entity, on } => vec![ClientEvent::Riding { entity, on }],
        ServerMessage::Departures { name, x, y, stops } => {
            vec![ClientEvent::Departures { name, x, y, stops }]
        }
        ServerMessage::RideStarted {
            entity,
            at,
            ahead,
            to,
            steps,
        } => vec![ClientEvent::RideStarted {
            entity,
            at,
            ahead,
            to,
            steps,
            cart: false,
            shot: 0,
        }],
        ServerMessage::CartStarted {
            entity,
            at,
            ahead,
            to,
            steps,
            shot,
        } => vec![ClientEvent::RideStarted {
            entity,
            at,
            ahead,
            to,
            steps,
            shot,
            cart: true,
        }],
        ServerMessage::Facing { entity, at } => vec![ClientEvent::Facing { entity, at }],
        ServerMessage::Steered { seq } => vec![ClientEvent::Steered { seq }],
        ServerMessage::PutBack { to } => vec![ClientEvent::PutBack { to }],
        ServerMessage::Strides { strides, .. } => vec![ClientEvent::Strides(strides)],
        ServerMessage::Teleported { at } => vec![ClientEvent::Teleported { at }],
        ServerMessage::Departing { to, ticks } => vec![ClientEvent::Departing { to, ticks }],
        ServerMessage::RecoveryCache { cache } => vec![ClientEvent::Cache(cache)],
        ServerMessage::Layout { layout } => vec![ClientEvent::Layout(layout)],
        ServerMessage::Disconnect { reason: r } => {
            *reason = Some(r);
            Vec::new()
        }
        ServerMessage::PutOff { text } => vec![ClientEvent::PutOff(text)],
        ServerMessage::Pong { nonce } => vec![ClientEvent::Pong {
            nonce,
            at: Instant::now(),
        }],
        ServerMessage::DevStats {
            tick_avg_us,
            tick_max_us,
        } => vec![ClientEvent::TickStats {
            avg_us: tick_avg_us,
            max_us: tick_max_us,
        }],
        ServerMessage::HelloReply(_)
        | ServerMessage::LoginReply(_)
        | ServerMessage::Queued { .. } => Vec::new(),
        ServerMessage::MakeOpened { station } => vec![ClientEvent::MakeOpened(station)],
        ServerMessage::MakeClosed => vec![ClientEvent::MakeClosed],
    }
}

fn reader_loop(
    mut stream: Wire,
    mut fb: FrameBuffer,
    tx: Sender<ClientEvent>,
    received: &AtomicU64,
) {
    let mut reason = None;
    let cause = 'read: loop {
        loop {
            match fb.next_frame() {
                Ok(Some(frame)) => match decode::<ServerMessage>(&frame) {
                    Ok(msg) => {
                        for event in to_events(msg, &mut reason) {
                            if tx.send(event).is_err() {
                                return; // the Session is gone
                            }
                        }
                    }
                    Err(e) => break 'read DisconnectCause::Protocol(e.to_string()),
                },
                Ok(None) => break,
                Err(e) => break 'read DisconnectCause::Protocol(e.to_string()),
            }
        }
        let mut buf = [0u8; 4096];
        match stream.read(&mut buf) {
            Ok(0) => break reason.map_or(DisconnectCause::Closed, DisconnectCause::Server),
            Ok(n) => {
                received.fetch_add(n as u64, Ordering::Relaxed);
                fb.push(&buf[..n]);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => {
                break reason.map_or(DisconnectCause::Io(e.to_string()), DisconnectCause::Server);
            }
        }
    };
    let _ = tx.send(ClientEvent::Disconnected(cause));
}
