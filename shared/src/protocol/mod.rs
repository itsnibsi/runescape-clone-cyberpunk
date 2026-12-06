//! Wire protocol: messages, handshake and framing. See `docs/tech/protocol.md`.
//!
//! Messages are serialized with postcard 1.x, which encodes enum variants **by index**. Therefore every enum in
//! this module is **append-only**: add new variants at the end, never reorder or remove. A change that cannot
//! follow that rule bumps [`PROTOCOL_VERSION`]. Messages are intents (client to server) and sync data (server to
//! client); they never let the client assert game state.

pub mod codec;
pub mod handshake;

use serde::{Deserialize, Serialize};

pub use codec::{CodecError, FrameBuffer, MAX_FRAME_BYTES, decode, encode, encode_frame};
pub use handshake::{Hello, HelloReply, negotiate};

/// Current protocol version. Bump on any incompatible wire change.
pub const PROTOCOL_VERSION: u16 = 1;

/// Messages sent by the client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientMessage {
    Hello(Hello),
    Ping {
        nonce: u32,
    },
    /// Intent: walk (or run) to a tile on the player's current plane.
    WalkTo {
        x: i32,
        y: i32,
        run: bool,
    },
}

/// Messages sent by the server.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerMessage {
    HelloReply(HelloReply),
    Pong { nonce: u32 },
    Disconnect { reason: DisconnectReason },
}

/// Why the server is closing the connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisconnectReason {
    VersionMismatch,
    ProtocolError,
    ServerShutdown,
}
