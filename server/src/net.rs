//! TCP listener, per-connection tasks and the handoff to the tick thread. See `docs/tech/decisions/0004-*.md`.
//!
//! Each connection: handshake (`Hello` within a timeout, `negotiate`), then a writer task fed by a bounded queue
//! and a reader loop that turns frames into [`NetEvent`]s. Only the tick thread holds the queue's strong sender,
//! so when it drops a connection (queue full, or a `Leave`) the writer ends and the socket closes.

use crate::tick::{NetEvent, TickBudget, TickHandle, TickRunner};
use crate::world::player::ConnId;
use crate::world::{World, WorldConfig};
use serde::de::DeserializeOwned;
use shared::collision::CollisionMap;
use shared::protocol::{
    ClientMessage, CodecError, DisconnectReason, FrameBuffer, HelloReply, ServerMessage, decode,
    encode_frame, negotiate,
};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, watch};
use tokio::time::timeout;

/// Capacity of the shared inbound event queue (connection tasks await when it is full).
pub const EVENT_QUEUE: usize = 4096;

#[derive(Clone, Copy, Debug)]
pub struct NetConfig {
    /// How long a new connection has to deliver a valid `Hello`.
    pub handshake_timeout: Duration,
    /// A single write that makes no progress for this long closes the connection.
    pub write_timeout: Duration,
    /// Per-connection outbound queue length; a full queue drops the connection.
    pub outbound_capacity: usize,
}

impl Default for NetConfig {
    fn default() -> Self {
        Self {
            handshake_timeout: Duration::from_secs(5),
            write_timeout: Duration::from_secs(10),
            outbound_capacity: 64,
        }
    }
}

pub struct ServerConfig {
    /// TCP port on `127.0.0.1`; 0 picks a free one.
    pub port: u16,
    pub tick_interval: Duration,
    pub budget: TickBudget,
    pub net: NetConfig,
    pub world: WorldConfig,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: 0,
            tick_interval: Duration::from_millis(shared::constants::TICK_MS),
            budget: TickBudget::default(),
            net: NetConfig::default(),
            world: WorldConfig::default(),
        }
    }
}

/// A listener plus a tick thread.
pub struct RunningServer {
    pub addr: SocketAddr,
    handle: TickHandle,
    shutdown: watch::Sender<bool>,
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
        let _ = tokio::task::spawn_blocking(move || handle.shutdown()).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Bind `127.0.0.1:<port>`, start the tick thread and the accept loop.
pub async fn start_server(cfg: ServerConfig, collision: CollisionMap) -> io::Result<RunningServer> {
    let listener = TcpListener::bind(("127.0.0.1", cfg.port)).await?;
    let addr = listener.local_addr()?;
    let (events_tx, events_rx) = mpsc::channel(EVENT_QUEUE);
    let world = World::new(cfg.world, collision);
    let handle = TickRunner::spawn(world, events_rx, cfg.tick_interval, cfg.budget);
    let (shutdown, shutdown_rx) = watch::channel(false);
    tokio::spawn(accept_loop(listener, events_tx, shutdown_rx, cfg.net));
    Ok(RunningServer {
        addr,
        handle,
        shutdown,
    })
}

async fn accept_loop(
    listener: TcpListener,
    events: mpsc::Sender<NetEvent>,
    mut shutdown: watch::Receiver<bool>,
    cfg: NetConfig,
) {
    let mut next_conn = 1u64;
    loop {
        tokio::select! {
            _ = shutdown.changed() => break,
            accepted = listener.accept() => match accepted {
                Ok((stream, peer)) => {
                    let _ = stream.set_nodelay(true);
                    let conn = ConnId(next_conn);
                    next_conn += 1;
                    tracing::debug!(?conn, %peer, "connection accepted");
                    tokio::spawn(handle_connection(stream, conn, events.clone(), cfg));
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
        fb.push(&buf[..n]);
    }
}

async fn write_message<W: AsyncWrite + Unpin>(
    wr: &mut W,
    msg: &ServerMessage,
    write_timeout: Duration,
) -> io::Result<()> {
    let frame = encode_frame(msg).map_err(invalid)?;
    match timeout(write_timeout, wr.write_all(&frame)).await {
        Ok(result) => result,
        Err(_) => Err(io::ErrorKind::TimedOut.into()),
    }
}

/// Best effort: tell the peer why we are hanging up.
async fn refuse<W: AsyncWrite + Unpin>(wr: &mut W, reason: DisconnectReason, cfg: &NetConfig) {
    let _ = write_message(wr, &ServerMessage::Disconnect { reason }, cfg.write_timeout).await;
    let _ = wr.shutdown().await;
}

enum End {
    /// Peer closed cleanly.
    Eof,
    /// Bad frame, undecodable message, or a message that is illegal in this state.
    Protocol,
    /// The tick thread is gone.
    ServerGone,
    /// The writer finished first (the tick thread dropped us, or a write failed or timed out).
    WriterDone,
}

/// Drive one connection to completion. Generic over the stream so tests can use in-memory pipes.
pub async fn handle_connection<S>(
    stream: S,
    conn: ConnId,
    events: mpsc::Sender<NetEvent>,
    cfg: NetConfig,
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
        Ok(Ok(Some(_))) | Ok(Err(_)) => {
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

    let (tx, mut rx) = mpsc::channel::<ServerMessage>(cfg.outbound_capacity);
    // The reader answers pings through a weak handle so that only the tick thread keeps the queue alive.
    let weak = tx.downgrade();
    if events
        .send(NetEvent::Connected { conn, outbound: tx })
        .await
        .is_err()
    {
        return;
    }

    let mut writer = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if write_message(&mut wr, &msg, cfg.write_timeout)
                .await
                .is_err()
            {
                return;
            }
        }
        let _ = wr.shutdown().await;
    });

    let reader = async {
        loop {
            match read_message::<_, ClientMessage>(&mut rd, &mut fb).await {
                Ok(Some(ClientMessage::Ping { nonce })) => {
                    if let Some(tx) = weak.upgrade() {
                        let _ = tx.try_send(ServerMessage::Pong { nonce });
                    }
                }
                Ok(Some(ClientMessage::Hello(_))) | Err(_) => break End::Protocol,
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
        let _ = tx.try_send(ServerMessage::Disconnect {
            reason: DisconnectReason::ProtocolError,
        });
    }
    let _ = events.send(NetEvent::Disconnected { conn }).await;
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

    fn stack(cfg_world: WorldConfig) -> (mpsc::Sender<NetEvent>, TickHandle) {
        let (tx, rx) = mpsc::channel(EVENT_QUEUE);
        let world = World::new(cfg_world, open_map());
        let handle = TickRunner::spawn(world, rx, Duration::from_millis(5), TickBudget::default());
        (tx, handle)
    }

    /// Client end of an in-memory pipe whose server end runs `handle_connection`.
    struct Pipe {
        stream: DuplexStream,
        fb: FrameBuffer,
    }

    impl Pipe {
        fn open(buffer: usize, conn: u64, events: &mpsc::Sender<NetEvent>, cfg: NetConfig) -> Pipe {
            let (client, server) = duplex(buffer);
            tokio::spawn(handle_connection(server, ConnId(conn), events.clone(), cfg));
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
        let (events, handle) = stack(WorldConfig::default());
        let small_queue = NetConfig {
            outbound_capacity: 2,
            ..NetConfig::default()
        };
        // A: a 64-byte pipe it never reads from, so its writer blocks and its queue fills.
        let mut slow = Pipe::open(64, 1, &events, small_queue);
        slow.hello().await;
        assert!(matches!(
            slow.recv().await,
            Some(ServerMessage::HelloReply(_))
        ));
        // B: a roomy pipe that is read promptly.
        let mut fast = Pipe::open(1 << 16, 2, &events, NetConfig::default());
        fast.hello().await;
        assert!(matches!(
            fast.recv().await,
            Some(ServerMessage::HelloReply(_))
        ));
        assert!(matches!(
            fast.recv().await,
            Some(ServerMessage::Welcome { .. })
        ));
        eventually("both joined", || handle.player_count() == 2).await;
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

        eventually("slow player dropped", || handle.player_count() == 1).await;
        // B still gets all 30 steps of its walk, one per tick.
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
                Some(ServerMessage::Visibility { .. }) => {}
                other => panic!("fast client got {other:?}"),
            }
        }
        // Reading the slow end now drains what was buffered and then sees the socket closed.
        while slow.recv().await.is_some() {}
        handle.shutdown();
    }

    #[tokio::test]
    async fn stalled_write_times_out_and_removes_player() {
        let (events, handle) = stack(WorldConfig::default());
        let cfg = NetConfig {
            write_timeout: Duration::from_millis(100),
            ..NetConfig::default()
        };
        // The 8-byte pipe holds the 7-byte HelloReply, then blocks the 10-byte Welcome for good.
        let mut pipe = Pipe::open(8, 1, &events, cfg);
        pipe.hello().await;
        eventually("player joined", || handle.player_count() == 1).await;
        eventually("player removed after the write timed out", || {
            handle.player_count() == 0
        })
        .await;
        handle.shutdown();
    }

    #[tokio::test]
    async fn dropping_the_tick_thread_closes_connections() {
        let (events, handle) = stack(WorldConfig::default());
        let mut pipe = Pipe::open(1 << 16, 1, &events, NetConfig::default());
        pipe.hello().await;
        eventually("player joined", || handle.player_count() == 1).await;
        handle.shutdown();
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
