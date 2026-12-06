//! Player entity: identity, position and the queued walking path.

use shared::coords::TileCoord;
use std::collections::{BTreeSet, VecDeque};

/// In-world player identity. Allocated by the world from a counter and never reused during a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(pub u32);

/// Identity of one network connection, allocated by the network layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnId(pub u64);

#[derive(Clone, Debug)]
pub struct Player {
    pub id: PlayerId,
    pub conn: ConnId,
    pub pos: TileCoord,
    /// Tiles still to walk, nearest first, excluding `pos`.
    pub path: VecDeque<TileCoord>,
    pub run: bool,
    /// Other players this player currently sees (never itself).
    pub known: BTreeSet<PlayerId>,
}
