use serde::{Deserialize, Serialize};

/// Version of the internal realm channel.
pub const REALM_PROTO: u16 = 2;

/// A message on the internal gate <-> region channel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RealmMsg {
    /// Region identifies itself to the gate.
    Hello {
        proto: u16,
        region_id: String,
        /// Map squares owned by this region.
        squares: Vec<(i32, i32)>,
        /// Shared realm token for this start; empty when no token is set (in-process/tests).
        #[serde(default)]
        token: String,
    },
    HelloAck {
        ok: bool,
        reason: Option<String>,
    },
    /// Gate tells a region an authenticated player is arriving.
    Admit {
        session: u64,
        key: String,
        /// JSON-encoded `PlayerProfile`.
        profile: Vec<u8>,
        /// Account rank (see `ranks`).
        rank: u8,
        /// Remaining mute in ticks, `u64::MAX` for ever.
        mute_ticks: Option<u64>,
    },
    AdmitOk {
        session: u64,
    },
    AdmitRefused {
        session: u64,
        reason: String,
    },
    /// Raw client protocol frame forwarded gate -> region.
    ClientFrame {
        session: u64,
        bytes: Vec<u8>,
    },
    /// Raw server protocol frame forwarded region -> gate.
    ServerFrame {
        session: u64,
        bytes: Vec<u8>,
    },
    /// Either side drops a session.
    Disconnect {
        session: u64,
        reason: String,
    },
    /// Gate asks a region to release a name claim (logout/handover complete).
    Release {
        session: u64,
        key: String,
    },
    /// Region forwards saves to the gate, which owns persistence (ADR 0043).
    /// `requests` is JSON-encoded `Vec<SaveRequest>`.
    Save {
        requests: Vec<u8>,
    },
    /// Region forwards audit/log lines to the gate.
    /// `audit` is JSON-encoded `Vec<AuditEntry>`.
    Record {
        audit: Vec<u8>,
    },
    /// Region tells the gate the player's final save was forwarded and the claim may be released.
    ClaimRelease {
        session: u64,
        key: String,
    },
    /// Source region asks the gate to hand a live session to another region.
    /// `profile` is JSON-encoded `PlayerProfile` (already saved state at the border).
    HandoverOffer {
        token: u64,
        to_region: String,
        session: u64,
        key: String,
        rank: u8,
        mute_ticks: Option<u64>,
        profile: Vec<u8>,
    },
    /// Gate delivers a handover to the target region.
    HandoverDeliver {
        token: u64,
        from_region: String,
        session: u64,
        key: String,
        rank: u8,
        mute_ticks: Option<u64>,
        profile: Vec<u8>,
    },
    /// Target region accepted the handover and spawned the player.
    HandoverAccept {
        token: u64,
        session: u64,
    },
    /// Target region refused the handover.
    HandoverRefuse {
        token: u64,
        session: u64,
        reason: String,
    },
    /// Gate tells source region the handover committed; drop player without releasing claim.
    HandoverCommit {
        token: u64,
        session: u64,
    },
    /// Gate tells source region the handover failed; unfreeze the player.
    HandoverAbort {
        token: u64,
        session: u64,
        reason: String,
    },
    /// Gate tells a region the player's realm-global party membership (session ids on this region only).
    /// Replaces the player's local party view; empty members means no party.
    PartySync {
        session: u64,
        /// Member session ids in party order (leader first), only those on this region.
        members: Vec<u64>,
    },
    /// Gate asks a region to hand the character `key` over to a new connection (`session`), replacing
    /// `old_session`'s connection in the same world (reconnect after a dropped line, or a second sign-in).
    TakeOver {
        session: u64,
        old_session: u64,
        key: String,
        /// Account rank (see `ranks`).
        rank: u8,
        /// Remaining mute in ticks, `u64::MAX` for ever.
        mute_ticks: Option<u64>,
    },
    /// Region answers a [`RealmMsg::TakeOver`]: whether the character was there to take over.
    TakeOverReply {
        session: u64,
        ok: bool,
    },
}
