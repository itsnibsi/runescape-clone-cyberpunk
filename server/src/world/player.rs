//! Player entity: identity, position and the queued walking path.

use super::combat::Creature;
use super::interaction::Action;
use super::interest::IdSet;
use super::scene::ObjectKey;
use super::stages::Stage;
use crate::persist::moderation::Rank;
use serde::{Deserialize, Serialize};
use shared::coords::TileCoord;
use shared::inventory::{Container, SlotItem};
use shared::protocol::RecoveryCache;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// In-world player identity. Allocated by the world from a counter and never reused during a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(pub u32);

/// Identity of one network connection, allocated by the network layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ConnId(pub u64);

/// Who is joining: loaded from storage by the login flow before the world ever sees the player.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerProfile {
    /// Database id of the character (saves are keyed by it).
    pub character_id: i64,
    pub name: String,
    /// Where the character was saved. The world falls back to its spawn if this tile is unusable.
    pub position: TileCoord,
    /// Saved interface layout, empty for the default.
    pub layout: String,
    pub inventory: Vec<SlotItem>,
    /// By gear slot.
    pub worn: Vec<SlotItem>,
    pub bank: Vec<SlotItem>,
    /// By implant slot.
    pub implants: Vec<SlotItem>,
    pub charge: u8,
    /// Line stops walked to, by board id; `None` knows them all (an old save, a guest).
    pub known_stops: Option<Vec<u32>>,
    /// What the cutters are holding for them.
    pub lost: Vec<shared::protocol::LostStack>,
    /// `(var, value)` for those not at their default.
    pub vars: Vec<(u32, i32)>,
    /// `(stat number, xp)`.
    pub skills: Vec<(u8, u32)>,
    /// Health points; `None` is full.
    pub pools: Vec<(u8, u32)>,
    pub cache: Option<RecoveryCache>,
    /// Canonical names this character does not want to hear.
    #[serde(default)]
    pub ignored: Vec<String>,
    /// A character entering the world for the first time: they ride in on the cart, where there is one.
    #[serde(default)]
    pub arrive: bool,
    /// What the account may do to others, as this sign-in found it. Not saved with the character.
    #[serde(default)]
    pub rank: Rank,
    /// The tick a mute ends on, `u64::MAX` for ever. Not saved with the character.
    #[serde(default)]
    pub muted_until: Option<u64>,
}

impl PlayerProfile {
    /// A throwaway identity for connections that did not log in (negative ids never reach the database).
    pub fn guest(conn: ConnId, position: TileCoord) -> Self {
        Self {
            character_id: -shared::numeric::sat_i64(conn.0),
            name: format!("Player {}", conn.0),
            position,
            layout: String::new(),
            inventory: Vec::new(),
            worn: Vec::new(),
            bank: Vec::new(),
            implants: Vec::new(),
            charge: shared::implant::CHARGE_MAX,
            known_stops: None,
            lost: Vec::new(),
            vars: Vec::new(),
            skills: Vec::new(),
            pools: Vec::new(),
            cache: None,
            ignored: Vec::new(),
            arrive: false,
            rank: Rank::Player,
            muted_until: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Player {
    pub id: PlayerId,
    pub conn: ConnId,
    pub character_id: i64,
    pub name: String,
    pub pos: TileCoord,
    /// Tiles still to walk, nearest first, excluding `pos`.
    pub path: VecDeque<TileCoord>,
    pub run: bool,
    /// The client's interface layout, kept only to be saved.
    pub layout: String,
    /// Entity ids (players and NPCs) this player currently sees, never itself.
    pub known: IdSet,
    /// How far they see other players: less in a crowd (`WorldConfig::crowd`).
    pub crowd_radius: i32,
    /// What to do once in reach; any new order replaces it.
    pub pending: Option<Action>,
    /// Where the pending NPC stood when the path to it was found; if it has moved, find another.
    pub chasing: Option<TileCoord>,
    /// Where they steer themself, off the paths.
    pub steering: super::steering::Steering,
    /// Ticks until the step under way is finished.
    pub busy: u64,
    /// `::snap`: a click puts you on the tile at once, no walking. Not saved.
    pub instant_move: bool,
    /// `::god`: blows and bleeding take nothing off. Not saved.
    pub god: bool,
    /// Ticks in the world towards the next minute of `var.playtime`.
    pub played: u64,
    /// The first tick on which this player may speak again.
    pub chat_ready: u64,
    pub inventory: Container,
    /// The client has not been told of the latest change.
    pub inventory_dirty: bool,
    /// Ground items the client knows of, with the count it was told.
    pub ground_known: BTreeMap<u32, u32>,
    /// One slot per name in `container.equipment`.
    pub worn: Container,
    /// The client has not been told of the latest change.
    pub worn_dirty: bool,
    /// What onlookers were last told shows on this player.
    pub looks_sent: Vec<u32>,
    pub bank: Container,
    /// They are at a bank and may move things in and out.
    /// The Exchange window is open, and whether they have been told.
    pub exchange_open: bool,
    pub exchange_told: bool,
    pub bank_open: bool,
    /// Whether the client believes it is open.
    pub bank_told_open: bool,
    /// The contents changed and the client has not been told.
    pub bank_dirty: bool,
    /// The shop being traded at.
    pub shop: Option<u32>,
    /// The shop whose shelf the client has been sent.
    pub shop_told: Option<u32>,
    /// The station whose make window is open.
    pub station: Option<ObjectKey>,
    /// What the client was last told of it.
    pub station_told: Option<ObjectKey>,
    /// Script variables that differ from their default, by content id.
    pub vars: BTreeMap<u32, i32>,
    /// XP by stat number (`StatId::index`).
    pub skills: Vec<u32>,
    /// The client has not been told of the latest change.
    pub skills_dirty: bool,
    /// Synced vars the client has yet to be told about.
    pub vars_dirty: BTreeSet<u32>,
    /// What onlookers were last told they are working at.
    pub work_sent: Option<TileCoord>,
    /// The tile a script has them shown working at (`animate`), until its run ends.
    pub animating: Option<TileCoord>,
    /// Health, and whom they are fighting.
    pub creature: Creature,
    /// 0 to 100, built by fighting and spent by abilities. Not saved.
    pub adrenaline: u8,
    /// The last tick on which an ability was used: adrenaline holds for a while after it, as after a blow.
    pub last_ability: u64,
    /// What the client was last told.
    pub adrenaline_sent: Option<u8>,
    /// The ability to use as soon as it can be.
    pub queued: Option<u32>,
    /// One pressed before it had its adrenaline or its cooldown. Only while fighting.
    pub armed: Option<u32>,
    /// Abilities to use when nothing pressed is ready, best first. The client's choice, told again each session.
    pub auto: Vec<u32>,
    /// What the client was last told of those two; `None` to tell it again.
    pub queued_sent: Option<(Option<u32>, Option<u32>)>,
    /// By ability: the first tick on which it may be used again.
    pub cooldowns: BTreeMap<u32, u64>,
    /// A wait has started that the client has not been told of.
    pub waits_dirty: bool,
    pub implants: Container,
    /// Implant charge, 0 to 100.
    pub charge: u8,
    /// When they may next speak to the whole world.
    pub world_ready: u64,
    /// Who whispered to them last, by canonical name.
    pub whispered_by: Option<String>,
    /// Canonical names they do not want to hear.
    pub ignored: BTreeSet<String>,
    /// Line stops this character has walked to, by board id.
    pub known_stops: BTreeSet<u32>,
    /// What was never fetched from where they fell, for sale back to them.
    pub lost: Vec<shared::protocol::LostStack>,
    /// What they were last shown of it at a buy-back counter.
    pub lost_told: Vec<SlotItem>,
    /// The client has not been told of the latest change.
    pub implants_dirty: bool,
    /// What the client was last told.
    pub charge_sent: Option<u8>,
    pub cache: Option<RecoveryCache>,
    /// The client has not been told of the latest change.
    pub cache_dirty: bool,
    /// On a Line drone: three times running speed along the rail, taking no orders. Never saved:
    /// a save made on the way is made at the station they are going to.
    pub riding: bool,
    /// The ride is the cart a new character arrives on.
    pub cart: bool,
    /// Where a ride lets its rider out onto the platform (also where a save made on the way puts them).
    pub ride_to: Option<TileCoord>,
    /// Tiles of the ride taken and in all, for the pulling away and the braking.
    pub ride_taken: u32,
    pub ride_total: u32,
    /// Ticks the doors have been open at the end of the ride.
    pub ride_exit: u64,
    /// The rail tile it began at, the stop's name and the tiles to go: told to everyone who sees them, once.
    pub ride_announce: Option<(TileCoord, TileCoord, String, u16)>,
    /// Which shot of the ride in this leg is, from 1; 0 for the ride into town, and for a tram.
    pub ride_shot: u8,
    /// The legs of the ride in still to come after this one, the ride into town last.
    pub ride_legs: VecDeque<Vec<TileCoord>>,
    /// What onlookers were last told.
    pub ride_sent: bool,
    /// A jump announced to the client and not yet made. Not saved.
    pub jump: Option<Jump>,
    /// Nobody is playing them just now (`away.rs`). Not saved.
    pub away: Option<super::away::Away>,
    /// What they may do to others, and the tick their mute ends on (`orders.rs`). Not saved.
    pub rank: Rank,
    pub muted_until: Option<u64>,
    /// Which conditional things are there for them. Worked out from their vars, never saved.
    pub stage: Stage,
}

/// A move to `to` that the client has been told of, made on tick `due`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jump {
    pub to: TileCoord,
    pub due: u64,
}
