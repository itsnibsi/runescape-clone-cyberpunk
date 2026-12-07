# 0004 Tick thread and channel handoff

Status: accepted (2026-12-06)

## Decision
- The world (`server::world::World`) is a pure, synchronous state machine. It runs on a **dedicated `std::thread`**
  (`server::tick::TickRunner`), not a tokio task, so async work can never delay a tick.
- tokio owns sockets only: an accept loop and one task per connection (`server::net`).
- **In:** one bounded `tokio::sync::mpsc` (`NetEvent`, 4096) shared by all connection tasks. Reader tasks `await` the
  send, so backpressure lands on the one noisy socket. The tick thread drains it with `try_recv` (at most 8192 events
  per tick); that list is the tick's input queue.
- **Out:** one bounded queue per connection (256; 64 before ADR 0010 made ticks six times as frequent). The tick thread sends with `try_send`; a full or closed queue drops
  that connection. Only the tick thread holds the strong `Sender` (the reader answers `Ping` through a weak handle), so
  dropping it makes the writer task drain, shut the socket down and end.
- A single write that stalls for 10 s also closes the connection (`NetConfig::write_timeout`).
- The handshake runs in the connection task, before the world hears about the connection: a valid `Hello` must arrive
  within 5 s, and nothing else is accepted first. `Ping` is answered in the connection task; it is not game state.
- The server binds `127.0.0.1` only. `--port <n>` (default 0 = OS-assigned) sets the port, and the single stdout line
  `LISTENING <addr>` tells the parent process (the Godot client) where to connect. Logs go to stderr.
- `--exit-on-stdin-close`: a thread blocks on stdin and, at EOF, triggers the same graceful shutdown as ctrl-c. The client
  spawns the server with a piped stdin and never writes to it, so the server exits whenever the client process ends, for any
  reason, on every OS, without job objects or process groups.

## Why
Determinism and testability (tests step the world with no sleeping), a tick that cannot be blocked by IO, and bounded
memory per connection. Dropping slow clients is cheaper than buffering for them; they reconnect.

## Consequences
- Connection handling is generic over `AsyncRead + AsyncWrite`, so stalls are tested with tiny in-memory pipes
  (`tokio::io::duplex`). A real-socket "slow reader" test is impractical: kernel buffers swallow megabytes of tiny
  `Sync` messages first.
- No connection cap or per-IP limit yet (backlog); a flood of idle sockets is bounded only by the 5 s handshake
  timeout.
