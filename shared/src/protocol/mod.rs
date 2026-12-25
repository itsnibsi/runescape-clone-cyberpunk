//! Wire protocol: messages, handshake and framing. See `docs/tech/protocol.md`.
//!
//! Messages are serialized with postcard 1.x, which encodes enum variants **by index**. Therefore every enum in
//! this module is **append-only**: add new variants at the end, never reorder or remove. A change that cannot
//! follow that rule bumps [`PROTOCOL_VERSION`]. Messages are intents (client to server) and sync data (server to
//! client); they never let the client assert game state.

pub mod codec;
pub mod handshake;

use crate::constants::{CHASE_STEP_TICKS, SPRINT_STEP_TICKS, SPRINT_TILES, TICK_MS, step_ticks};
use crate::coords::TileCoord;
use crate::inventory::ItemStack;
use crate::inventory::SlotItem;
use crate::steer::Spot;
use serde::{Deserialize, Serialize};

pub use codec::{CodecError, FrameBuffer, MAX_FRAME_BYTES, decode, encode, encode_frame};
pub use handshake::{Hello, HelloReply, negotiate};

/// Current protocol version. Bump on any incompatible wire change.
pub const PROTOCOL_VERSION: u16 = 47;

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
    /// Intent: walk up to an NPC and use its `option`th option (index into the definition's `options`).
    InteractNpc {
        entity: u32,
        option: u8,
        run: bool,
    },
    /// Intent: the same for the object with content id `object` anchored at `(x, y)` on the player's plane.
    InteractObject {
        object: u32,
        x: i32,
        y: i32,
        option: u8,
        run: bool,
    },
    /// Intent: switch between walking and running without changing where the player is headed.
    SetRun {
        run: bool,
    },
    /// Keep this interface layout with the character. The server never reads it; one longer than
    /// `constants::MAX_LAYOUT_BYTES` is ignored.
    SetLayout {
        layout: String,
    },
    /// Intent: say something to those nearby. See `chat` for what is accepted.
    Say {
        text: String,
    },
    /// Intent: move a carried item to another slot, swapping with what is there.
    MoveItem {
        from: u8,
        to: u8,
    },
    /// Intent: drop what is in this slot, the whole stack.
    DropItem {
        slot: u8,
    },
    /// Intent: walk to a ground item and pick it up.
    PickUp {
        ground: u32,
        run: bool,
    },
    /// Intent: use the item in `slot` on something, walking there first if it is in the world.
    UseItem {
        slot: u8,
        on: UseTarget,
        run: bool,
    },
    /// Intent: wear what is in this inventory slot, swapping with what is already worn there.
    Equip {
        slot: u8,
    },
    /// Intent: take off what is in this gear slot (slot number in `container.equipment`).
    Unequip {
        slot: u8,
    },
    /// Intent: bank `amount` of what is in this inventory slot, taking more of the same from other slots if it does not
    /// stack. `u32::MAX` is all of it. This and the five below do nothing unless the bank is open.
    Deposit {
        slot: u8,
        amount: u32,
    },
    /// Intent: bank what is in this gear slot.
    DepositWorn {
        slot: u8,
    },
    /// Intent: bank everything carried, or everything worn.
    DepositAll {
        worn: bool,
    },
    /// Intent: take `amount` from a bank slot. `item` is what the client saw there: the bank closes up, so a slot alone
    /// can be stale.
    Withdraw {
        slot: u8,
        item: u32,
        amount: u32,
    },
    /// Intent: move a banked item onto another, swapping, or onto empty space, which puts it last.
    BankMove {
        from: u8,
        to: u8,
        item: u32,
    },
    /// The client has closed the bank.
    BankClose,
    /// Intent: put on one of what is in a bank slot; what was worn there goes to the bank. `item` as in `Withdraw`.
    BankEquip {
        slot: u8,
        item: u32,
    },
    /// Intent: buy `amount` from a shelf slot; `u32::MAX` is as many as possible. `item` is what the client saw there:
    /// the shelf changes under people. This and the two below do nothing unless a shop is open.
    Buy {
        slot: u8,
        item: u32,
        amount: u32,
    },
    /// Intent: sell `amount` of what is in this inventory slot, taking more of the same from other slots if it does not
    /// stack. `item` is what the client saw there.
    Sell {
        slot: u8,
        item: u32,
        amount: u32,
    },
    /// The client has closed the shop.
    ShopClose,
    /// Intent: read on past the line numbered `seq`.
    DialogueContinue {
        seq: u16,
    },
    /// Intent: pick option `option`, from 0, of the choices numbered `seq`.
    DialogueChoose {
        seq: u16,
        option: u8,
    },
    /// The client has closed the conversation.
    DialogueClose,
    /// Intent: make `amount` of a recipe (content id) at the open station; `u32::MAX` is as many as possible.
    Make {
        recipe: u32,
        amount: u32,
    },
    /// The client has closed the make window.
    MakeClose,
    /// Intent: eat the food in this inventory slot.
    Eat {
        slot: u8,
    },
    /// Intent: train this skill with the hits that follow; an index into `combat::STYLES`, kept with the character.
    SetCombatStyle {
        style: u8,
    },
    /// Intent: walk to your recovery cache and take what fits.
    RecoverCache {
        run: bool,
    },
    /// Intent: use the ability with this content id, at once or as soon as it can be.
    UseAbility {
        ability: u32,
    },
    /// Intent: use up the charge cell in this inventory slot.
    UseCell {
        slot: u8,
    },
    /// Intent: ride the Line tram to the stop whose departures board has this content id, from the board you stand by.
    Ride {
        stop: u32,
    },
    /// Intent: use these abilities, by content id and in this order of preference, whenever nothing pressed is ready.
    SetAutoAbilities {
        abilities: Vec<u32>,
    },
    /// Intent: skip the shots a new character's ride in opens with, straight to the ride into town. Nothing otherwise.
    SkipArrival,
    /// In place of `Login` on a server with accounts: enter with a password, or with `create` claim the name first.
    SignIn {
        name: String,
        password: Password,
        create: bool,
    },
    /// Where someone steering themself has got to and which way they face (256ths of a turn from north, clockwise), told
    /// each tick while either changes. `seq` counts up and is answered by `Steered`. `turn` counts the `Teleported` and
    /// `PutBack` received: a step made before the client heard of one is ignored.
    Steer {
        seq: u32,
        turn: u32,
        to: Spot,
        facing: u8,
    },
    /// Intent: spend a charge on a dodge, going further than running would for a moment. Where to is steered as ever.
    Dodge,
    /// Intent: turn whatever blow lands in the next moment.
    Parry,
    /// Intent: ask the player with this entity id to trade, or accept their request.
    TradeRequest {
        entity: u32,
    },
    /// Intent: offer up to `amount` more of `item`, from inventory slot `slot` and then the others that hold it
    /// (`u32::MAX` is all). `item` is what the client saw there. The things stay where they are until the swap.
    TradeOffer {
        slot: u8,
        item: u32,
        amount: u32,
    },
    /// Intent: take back up to `amount` of `item` from the offer, the same way.
    TradeWithdraw {
        slot: u8,
        item: u32,
        amount: u32,
    },
    /// Intent: accept the screen shown with this `revision`. A stale one is ignored, so nobody accepts what they have
    /// not seen.
    TradeAccept {
        revision: u32,
    },
    /// Intent: call off the trade, or turn down a request.
    TradeDecline,
    /// Intent: make an offer at the Exchange in offer slot `slot`: buy or sell `amount` of `item` at `price` each. What
    /// it takes (the goods, or the Scrip for all of it at that price) leaves the pack at once. This and the three below
    /// do nothing unless the Exchange is open.
    ExchangePlace {
        slot: u8,
        buying: bool,
        item: u32,
        amount: u32,
        price: u32,
    },
    /// Intent: call off the offer in this offer slot.
    ExchangeCancel {
        slot: u8,
    },
    /// Intent: take what has come of the offer in this offer slot, as much as fits in the pack.
    ExchangeCollect {
        slot: u8,
    },
    /// Intent: ask what an item has been going for.
    ExchangeAsk {
        item: u32,
    },
    /// The client has closed the Exchange.
    ExchangeClose,
    /// The player means to go: outside a fight the character leaves at once, instead of waiting for them to come back.
    Goodbye,
    /// Intent: strike back when struck while doing nothing else, or not; kept with the character.
    SetAutoRetaliate {
        on: bool,
    },
}

/// One of the recipient's offers at the Exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExchangeOffer {
    pub slot: u8,
    pub buying: bool,
    pub item: u32,
    /// Asked or bid for one.
    pub price: u32,
    pub quantity: u32,
    pub traded: u32,
    /// Goods waiting to be collected.
    pub items: u32,
    /// Scrip waiting to be collected.
    pub scrip: u64,
    /// Called off: nothing more trades.
    pub off: bool,
}

/// A password on its way to the server. It never shows in a log: `Debug` prints dots.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Password(pub String);

impl std::fmt::Debug for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Password(...)")
    }
}

/// Fewest characters in a new password.
pub const PASSWORD_MIN_CHARS: usize = 10;
/// Most bytes in a password, so that nobody can make the server hash a novel.
pub const PASSWORD_MAX_BYTES: usize = 128;

/// Whether `text` may be a new password.
pub fn password_fits(text: &str) -> bool {
    text.chars().count() >= PASSWORD_MIN_CHARS && text.len() <= PASSWORD_MAX_BYTES
}

/// Where a line that is not spoken aloud was said. Append-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Channel {
    /// Everyone online.
    World,
    /// The recipient's party.
    Party,
    /// To the recipient alone.
    WhisperFrom,
    /// The recipient's own whisper; `name` is who it went to.
    WhisperTo,
}

/// Something lasting on a creature. Append-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Bleeding,
    Stunned,
    Guarding,
    /// Ready to turn a blow.
    Parrying,
    /// Reeling from a good answer: it does not act, and every blow on it lands and does more.
    Open,
}

/// What an item is used on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UseTarget {
    Slot(u8),
    Npc(u32),
    Object { object: u32, x: i32, y: i32 },
    Ground(u32),
}

/// An item lying in the world, as one recipient sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroundItem {
    /// Its own id space, apart from entities.
    pub id: u32,
    pub position: TileCoord,
    pub item: u32,
    pub count: u32,
}

/// What a knocked-out player was carrying, waiting where they fell. Only its owner knows of it.
/// Some of one item that nobody came back for: the cutters have it, and will sell it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LostStack {
    pub item: u32,
    pub count: u32,
    /// Ticks of its owner's play left before it is sold to somebody else.
    pub ticks_left: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryCache {
    pub position: TileCoord,
    /// Not slots: how much of each thing.
    pub items: Vec<ItemStack>,
    /// Ticks of its owner's time in the world until the contents are lost.
    pub ticks_left: u32,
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
    /// A line for the message box. `speaker` is the entity it came from, so the client can turn it to face you.
    GameMessage {
        text: String,
        speaker: Option<u32>,
    },
    /// Not sent since protocol 41, when running became free. It keeps its place so that what follows keeps its number.
    RunEnergy {
        energy: u16,
    },
    /// The recipient's saved interface layout, after `Welcome`. Not sent when there is none.
    Layout {
        layout: String,
    },
    /// What a player said, sent to them and to everyone who can see them.
    Chat {
        speaker: u32,
        name: String,
        text: String,
    },
    /// The recipient's whole inventory (filled slots only), after joining and whenever it changes.
    Inventory {
        items: Vec<SlotItem>,
    },
    /// Ground items that appeared or changed, and those gone, among what this recipient can see.
    GroundItems {
        added: Vec<GroundItem>,
        removed: Vec<u32>,
    },
    /// What the recipient wears (filled slots only, by slot number in `container.equipment`), after joining and whenever it changes.
    Equipment {
        items: Vec<SlotItem>,
    },
    /// What shows on a player the recipient can see: item ids. Sent after they come into view wearing something, and
    /// whenever it changes.
    Appearance {
        entity: u32,
        worn: Vec<u32>,
    },
    /// The recipient has reached a bank: what is in theirs (filled slots, no gaps).
    BankOpened {
        items: Vec<SlotItem>,
    },
    /// The bank's contents after a change, while it is open.
    Bank {
        items: Vec<SlotItem>,
    },
    /// The server closed the bank.
    BankClosed,
    /// The recipient has reached shop `shop`: what is on its shelf. A line it keeps but has none of is listed with a
    /// count of 0.
    ShopOpened {
        shop: u32,
        items: Vec<SlotItem>,
    },
    /// The shelf after a change, while the shop is open.
    Shop {
        items: Vec<SlotItem>,
    },
    /// The server closed the shop.
    ShopClosed,
    /// How long recent ticks took, in microseconds, once a second. Only a server started with `--dev` sends it.
    DevStats {
        tick_avg_us: u32,
        tick_max_us: u32,
    },
    /// The NPC `speaker` says something. `seq` numbers it, for `DialogueContinue`.
    DialogueSay {
        speaker: u32,
        seq: u16,
        text: String,
    },
    /// Choices in a conversation with `speaker`.
    DialogueOptions {
        speaker: u32,
        seq: u16,
        options: Vec<String>,
    },
    /// The conversation is over.
    DialogueClosed,
    /// The recipient's XP in every stat, by stat number (`stats::StatId::index`): after joining and whenever it changes.
    Stats {
        xp: Vec<u32>,
    },
    /// The recipient has just gained XP.
    XpGained {
        skill: u8,
        amount: u32,
    },
    /// A player the recipient can see (or the recipient) is working at the thing on tile `at`, or has stopped.
    Working {
        entity: u32,
        at: Option<TileCoord>,
    },
    /// The recipient has reached a station (object content id) and may choose what to make.
    MakeOpened {
        station: u32,
    },
    /// The server closed the make window.
    MakeClosed,
    /// Someone the recipient can see (or the recipient) has turned to face the thing on tile `at`.
    Facing {
        entity: u32,
        at: TileCoord,
    },
    /// The recipient was moved straight to `at` (the `::tele` dev command): stand there at once, no walking.
    Teleported {
        at: TileCoord,
    },
    /// The health of a creature the recipient can see (or of the recipient), after it changes.
    Health {
        entity: u32,
        current: u32,
        max: u32,
    },
    /// A swing by `attacker` at `target` landed with `damage` (0 is a miss), seen by those who see either.
    Hit {
        attacker: u32,
        target: u32,
        damage: u32,
    },
    /// The recipient's synced script variables, `(content id, value)`: all of them after joining, then each as it
    /// changes.
    Vars {
        values: Vec<(u32, i32)>,
    },
    /// The recipient's recovery cache: after joining if there is one, and whenever its contents change; `None` once it
    /// is gone. The client counts `ticks_left` down itself.
    RecoveryCache {
        cache: Option<RecoveryCache>,
    },
    /// The recipient's adrenaline, 0 to 100, whenever it changes; it is 0 on joining.
    Adrenaline {
        percent: u8,
    },
    /// The recipient's waits, as ticks left, when one starts: the global one, and `(ability, ticks)` for those abilities
    /// still waiting on their own. The client counts down itself.
    Cooldowns {
        global: u32,
        abilities: Vec<(u32, u32)>,
    },
    /// What is waiting to be used, when that changes: `next` goes as soon as it can; `armed` is waiting for adrenaline
    /// or its own cooldown, and goes first once it has them.
    AbilityQueued {
        next: Option<u32>,
        armed: Option<u32>,
    },
    /// A press that did nothing, and why.
    AbilityRefused {
        ability: u32,
        why: String,
    },
    /// `effect` is on a creature the recipient can see (or on the recipient) for `ticks` more.
    Effect {
        entity: u32,
        effect: Effect,
        ticks: u32,
    },
    /// The recipient's fitted implants, by implant slot, when they change.
    Implants {
        items: Vec<SlotItem>,
    },
    /// The recipient's implant charge, 0 to 100: on joining and whenever it changes.
    Charge {
        percent: u8,
    },
    /// `attacker` has shot at `target`; the `Hit` that follows says what it did.
    Shot {
        attacker: u32,
        target: u32,
    },
    /// `entity` has set off on a Line tram (`on`) or arrived: sent to them and to everyone who sees them, and
    /// about those who are riding when they come into view.
    Riding {
        entity: u32,
        on: bool,
    },
    /// The recipient has opened the departures board of the stop `name` at `(x, y)`: every stop the Line reaches from here.
    Departures {
        name: String,
        x: i32,
        y: i32,
        stops: Vec<Stop>,
    },
    /// `entity` has called a tram to the stop at `at` (its first step is towards `ahead`) and will ride `steps` tiles to
    /// the stop called `to`: sent to them and to everyone who sees them, just before their `Riding { on: true }`. The
    /// tram pulls in for `RIDE_BOARD_TICKS` before the first step.
    RideStarted {
        entity: u32,
        at: TileCoord,
        ahead: TileCoord,
        to: String,
        steps: u16,
    },
    /// Like `Hit`, and what the server sends instead of it: says what sort of blow it was.
    HitKinded {
        attacker: u32,
        target: u32,
        damage: u32,
        kind: HitKind,
    },
    /// Like `DialogueOptions`, and what the server sends instead of it: an option may be locked.
    DialogueChoices {
        speaker: u32,
        seq: u16,
        options: Vec<DialogueOption>,
    },
    /// The recipient will be moved to `to` in `ticks` ticks (a jump such as the clinic return or a metro; `::jump` on a
    /// dev server): time to build the place and play a departure. `Teleported` follows when it happens. `ticks == 0`
    /// calls the jump off (`to` is then where they stand).
    Departing {
        to: TileCoord,
        ticks: u32,
    },
    /// Like `RideStarted`, for the slow open cart a new character arrives on: `entity` is already aboard at `at`, the
    /// end of the track, and sets off after `CART_WAIT_TICKS`, each tile taking `cart_step_ticks`. The ride in can open
    /// with shots of the line elsewhere: `shot` counts them from 1, and 0 is the ride into town itself. A shot does not
    /// brake: its `steps` are `CART_BRAKE_TILES` more than its tiles.
    CartStarted {
        entity: u32,
        at: TileCoord,
        ahead: TileCoord,
        to: String,
        steps: u16,
        shot: u8,
    },
    /// Placed objects, `(content id, anchor tile)`, that have been picked clean for now, and those that have something
    /// in them again. After joining, all that are; then each as it changes. Sent to everyone, near or far.
    Exhausted {
        added: Vec<(u32, TileCoord)>,
        removed: Vec<(u32, TileCoord)>,
    },
    /// `entity`, in view, stands still and winds up a heavy blow at the tile `at`: it lands in `ticks`. 0 calls it off.
    WindUp {
        entity: u32,
        at: TileCoord,
        ticks: u32,
    },
    /// A line on a channel, heard wherever the recipient is.
    ChannelChat {
        channel: Channel,
        name: String,
        text: String,
    },
    /// The recipient's `Steer` messages up to `seq` have been heard: a step in a later `Sync` is not older than them.
    Steered {
        seq: u32,
    },
    /// The recipient cannot be where they said: they are here.
    PutBack {
        to: Spot,
    },
    /// Where others in view who steer themselves have got to, this tick.
    Strides {
        tick: u64,
        strides: Vec<Stride>,
    },
    /// Like `WindUp`, for a blow that takes in every tile within `reach` of `at` and cannot be parried. A `WindUp` of 0
    /// ticks calls it off.
    WindUpWide {
        entity: u32,
        at: TileCoord,
        ticks: u32,
        reach: u8,
    },
    /// Ticks before the recipient can parry again.
    ParryWait {
        ticks: u32,
    },
    /// The recipient's trade with `with`, when it opens and after every change. Offers name inventory slots of their
    /// owner. `marked` are slots of the other's offer that were taken back or changed after an acceptance.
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
    /// The recipient has reached an Exchange clerk: they have `slots` offer slots, and these offers in them.
    ExchangeOpened {
        slots: u8,
        offers: Vec<ExchangeOffer>,
    },
    /// Their offers after a change, while the Exchange is open.
    Exchange {
        offers: Vec<ExchangeOffer>,
    },
    /// The server closed the Exchange.
    ExchangeClosed,
    /// The answer to `ExchangeAsk`: the average of the last trades of `item` (its value until there are any), the last
    /// price, how many changed hands in those trades, the recipient's buying limit and how much of it is used.
    ExchangePrices {
        item: u32,
        guide: u32,
        last: Option<u32>,
        volume: u64,
        limit: u32,
        bought: u32,
    },
    /// Before the answer to `SignIn`: the server is full, and this many are to be let in up to and including the
    /// recipient. Sent again as it changes; the client only has to stay connected.
    Queued {
        place: u32,
    },
    /// An operator is putting the recipient off the server, in words to show them. `Disconnect(PutOff)` follows.
    PutOff {
        text: String,
    },
}

/// Which screen of a trade is shown. Append-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TradeStage {
    /// Things are offered and taken back.
    Offer,
    /// The offers stand: a last look before they change hands.
    Confirm,
}

/// Where someone steering themself is, and which way they face (as in `Steer`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stride {
    pub id: u32,
    pub to: Spot,
    pub facing: u8,
}

/// What sort of blow a hit was, for how it is drawn. Append-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HitKind {
    /// An ordinary blow that landed.
    Hit,
    /// The swing missed (`damage` is 0).
    Miss,
    /// A guard took part of it off.
    Guarded,
    /// An ability's sure hit.
    Sure,
    /// Poison, bleeding and the like: damage that arrives without a swing.
    OverTime,
    /// Turned aside by a parry (`damage` is 0).
    Parried,
}

/// One choice in a conversation. A locked one is shown but cannot be chosen; `locked` says why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueOption {
    pub text: String,
    pub locked: Option<String>,
}

/// A place the Line goes to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stop {
    /// Content id of its departures board, to ride to it.
    pub object: u32,
    pub name: String,
    /// Tiles of track from here.
    pub distance: u16,
    /// Where its board stands, for drawing the map.
    pub x: i32,
    pub y: i32,
    /// The character has walked to it, so a tram will go there. Unfound stops are drawn but cannot be ridden to.
    pub known: bool,
}

/// Outcome of a `Login`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoginReply {
    /// `fingerprint` is the server's `shared::map::WorldMap::fingerprint`; a client with other maps leaves.
    Accepted {
        fingerprint: u64,
    },
    Rejected(LoginRejection),
    /// The account is banned. Said only to whoever gave its password. `seconds_left` is `None` for ever.
    Banned {
        seconds_left: Option<u64>,
        why: String,
    },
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
    /// This server has accounts: `SignIn` is needed, not `Login`.
    PasswordNeeded,
    /// This server has no accounts: `Login` is needed, not `SignIn`.
    NoAccounts,
    /// No account of that name, or the wrong password for it.
    BadCredentials,
    /// `create`, but the name is somebody's.
    NameTaken,
    /// `create`, with a password `password_fits` refuses.
    WeakPassword,
    /// Too many tries from this address; wait some minutes.
    TooManyAttempts,
    /// As many people are in the world as it takes.
    ServerFull,
}

/// An entity as first seen by a client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityState {
    pub id: u32,
    pub position: TileCoord,
    pub kind: EntityKind,
}

/// What an entity is. Players and NPCs share one id space.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityKind {
    /// `name` is shown over the entity.
    Player { name: String },
    /// `npc` is the content id (`ids.lock`) of its definition.
    Npc { npc: u32 },
}

/// Tiles an entity stepped through in one tick, in order: one, or two for a creature that sprints. The last step is the entity's new position.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityMove {
    pub id: u32,
    pub steps: Vec<TileCoord>,
    pub pace: Pace,
}

/// How fast a tile is gone through, for drawing it. The first two are where a `bool` for running was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pace {
    Walk,
    Run,
    /// A creature on someone's heels: as fast as people steer.
    Chase,
    /// A creature that has fallen behind: faster than anyone runs.
    Sprint,
}

impl Pace {
    pub const fn of_run(run: bool) -> Self {
        if run { Self::Run } else { Self::Walk }
    }

    /// Milliseconds one tile takes.
    pub const fn tile_ms(self) -> u64 {
        match self {
            Self::Walk => step_ticks(false) * TICK_MS,
            Self::Run => step_ticks(true) * TICK_MS,
            Self::Chase => CHASE_STEP_TICKS * TICK_MS,
            Self::Sprint => SPRINT_STEP_TICKS * TICK_MS / SPRINT_TILES,
        }
    }
}

/// Why the server is closing the connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisconnectReason {
    VersionMismatch,
    ProtocolError,
    ServerShutdown,
    /// Somebody signed in as the same account and goes on with the character.
    TakenOver,
    /// An operator put them off; `ServerMessage::PutOff` has said why.
    PutOff,
}
