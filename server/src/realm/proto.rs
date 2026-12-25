use serde::{Deserialize, Serialize};

/// Version of the internal realm channel.
pub const REALM_PROTO: u16 = 1;

/// A message on the internal gate <-> region channel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RealmMsg {
    /// Region identifies itself to the gate.
    Hello {
        proto: u16,
        region_id: String,
        /// Map squares owned by this region.
        squares: Vec<(i32, i32)>,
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
}
