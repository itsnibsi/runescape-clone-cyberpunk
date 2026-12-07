//! Wire protocol: messages, handshake and framing. See `docs/tech/protocol.md`.
//!
//! Messages are serialized with postcard 1.x, which encodes enum variants **by index**. Therefore every enum in
//! this module is **append-only**: add new variants at the end, never reorder or remove. A change that cannot
//! follow that rule bumps [`PROTOCOL_VERSION`]. Messages are intents (client to server) and sync data (server to
//! client); they never let the client assert game state.

pub mod codec;
pub mod handshake;

use crate::coords::TileCoord;
use serde::{Deserialize, Serialize};

pub use codec::{CodecError, FrameBuffer, MAX_FRAME_BYTES, decode, encode, encode_frame};
pub use handshake::{Hello, HelloReply, negotiate};

/// Current protocol version. Bump on any incompatible wire change.
pub const PROTOCOL_VERSION: u16 = 3;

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
    /// Second message of a session (after an accepted `Hello`): log into the character with this name, creating it
    /// on first use. The server validates the name; nothing else is accepted until it answers with `LoginReply`.
    Login {
        name: String,
    },
}

/// Messages sent by the server.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerMessage {
    HelloReply(HelloReply),
    Pong {
        nonce: u32,
    },
    Disconnect {
        reason: DisconnectReason,
    },
    /// Sent once after an accepted handshake: the player's id and where it stands on `tick`.
    Welcome {
        player_id: u32,
        tick: u64,
        position: TileCoord,
    },
    /// Per-tick movement delta for the entities this recipient can see. Only sent when something moved.
    Sync {
        tick: u64,
        moves: Vec<EntityMove>,
    },
    /// Entities that entered or left this recipient's view this tick. Sent before the tick's `Sync`, and only when
    /// non-empty. Entered entities are listed at their position after this tick's movement.
    Visibility {
        tick: u64,
        entered: Vec<EntityState>,
        left: Vec<u32>,
    },
    /// Answer to `Login`. On `Accepted`, `Welcome` follows.
    LoginReply(LoginReply),
}

/// Outcome of a `Login`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoginReply {
    /// `fingerprint` is the server's `shared::map::WorldMap::fingerprint`; a client with other maps leaves.
    Accepted {
        fingerprint: u64,
    },
    Rejected(LoginRejection),
}

/// Why a login was refused. The server closes the connection after a rejection; the client reconnects to retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoginRejection {
    /// The name breaks `shared::names` rules.
    InvalidName,
    /// That character is already in the world.
    AlreadyLoggedIn,
    /// The stored character could not be read; it was left untouched.
    DataUnreadable,
    /// The server could not take the login right now; try again.
    ServerBusy,
}

/// An entity as first seen by a client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityState {
    pub id: u32,
    pub position: TileCoord,
    /// Display name shown over the entity.
    pub name: String,
}

/// Tiles an entity stepped through in one tick, in order: one when walking, two when running (one if only a tile
/// remained). The last step is the entity's new position.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityMove {
    pub id: u32,
    pub steps: Vec<TileCoord>,
    pub run: bool,
}

/// Why the server is closing the connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisconnectReason {
    VersionMismatch,
    ProtocolError,
    ServerShutdown,
}
