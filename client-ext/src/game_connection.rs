//! Godot-facing wrapper around the pure client session. Thin on purpose: all logic lives in `session`.
//!
//! GDScript drives it explicitly: call [`GameConnection::poll_events`] every frame and handle the returned
//! dictionaries, then ask [`GameConnection::entity_position`] where to draw things. There are no signals: a signal
//! handler that called back into this node (say `walk_to` from a `welcomed` handler) would hit gdext's borrow check.
//!
//! Positions are tile indices; the renderer adds 0.5 to centre on the tile.

use crate::content_library::map_fingerprint;
use crate::numeric::{bytes_f64, id_i32, sat_i64, usize_i64};
use crate::session::entities::{EntityTable, Motion};
use crate::session::launcher::{LocalServer, beside_library};
use crate::session::meter::Meter;
use crate::session::{ClientEvent, ConnectOptions, DisconnectCause, Session};
use godot::prelude::*;
use shared::constants::{RUN_ENERGY_MAX, TICK_MS};
use shared::coords::TileCoord;
use shared::inventory::SlotItem;
use shared::protocol::Effect;
use shared::protocol::{EntityKind, HitKind, UseTarget};
use shared::stats::StatTable;
use shared::xp::{MAX_LEVEL, level_for_xp, xp_for_level};
use std::net::{SocketAddr, ToSocketAddrs};
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

/// How long to wait for a freshly started local server to report its port.
const SERVER_START_TIMEOUT: Duration = Duration::from_secs(10);

fn seconds_of(ticks: u32) -> f64 {
    Duration::from_millis(u64::from(ticks) * TICK_MS).as_secs_f64()
}

#[derive(GodotClass)]
#[class(base = Node)]
pub struct GameConnection {
    base: Base<Node>,
    server: Option<LocalServer>,
    session: Option<Session>,
    addr: Option<SocketAddr>,
    table: EntityTable,
    last_error: String,
    welcomed: bool,
    disconnected: bool,
    /// Of our own maps; `None` (a plain `connect_to`) does not compare.
    fingerprint: Option<u64>,
    /// Start the local server with `::` commands allowed.
    dev: bool,
    /// The ping in flight: its number and when it left.
    ping: Option<(u32, Instant)>,
    pings_sent: u32,
    /// The last round trip, and the server's last tick times, in milliseconds.
    ping_ms: Option<f64>,
    tick_ms: Option<(f64, f64)>,
    meter: Option<Meter>,
}

#[godot_api]
impl INode for GameConnection {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            server: None,
            session: None,
            addr: None,
            table: EntityTable::new(),
            last_error: String::new(),
            welcomed: false,
            disconnected: false,
            fingerprint: None,
            dev: false,
            ping: None,
            pings_sent: 0,
            ping_ms: None,
            tick_ms: None,
            meter: None,
        }
    }

    fn exit_tree(&mut self) {
        self.shutdown_inner();
    }
}

#[godot_api]
impl GameConnection {
    /// Start the server binary at `server_path` as a child process (with the content folder `content_path` and the
    /// SQLite file `db_path`, created if missing), connect to it and log in as `name`. Returns `false` and sets
    /// `last_error()` on failure; a refused login leaves no server process behind.
    #[func]
    fn start_local(
        &mut self,
        server_path: GString,
        content_path: GString,
        db_path: GString,
        name: GString,
    ) -> bool {
        if self.session.is_some() || self.server.is_some() {
            godot_warn!("GameConnection.start_local: already started");
            return false;
        }
        let path = server_path.to_string();
        let content = content_path.to_string();
        let db = db_path.to_string();
        // A folder that cannot be read is reported by the server launch below.
        self.fingerprint = match map_fingerprint(Path::new(&content)) {
            Ok(fingerprint) => Some(fingerprint),
            Err(e) if Path::new(&content).is_dir() => {
                self.last_error = format!("the content is not usable: {e}");
                return false;
            }
            Err(_) => None,
        };
        match LocalServer::start(
            Path::new(&path),
            Path::new(&content),
            Path::new(&db),
            self.dev,
            SERVER_START_TIMEOUT,
        ) {
            Ok(server) => {
                let addr = server.addr();
                self.server = Some(server);
                if self.open_session(addr, &name.to_string()) {
                    true
                } else {
                    self.server = None; // stops the child we just started
                    false
                }
            }
            Err(e) => {
                self.last_error = format!("could not start the server: {e}");
                false
            }
        }
    }

    /// The server an Android package carries beside this library, or nothing where there is none.
    #[func]
    fn packaged_server(&self) -> GString {
        std::fs::read_to_string("/proc/self/maps")
            .ok()
            .and_then(|maps| beside_library(&maps, "libclient_ext.so", "libserver.so"))
            .map_or_else(GString::new, |path| {
                GString::from(path.to_string_lossy().as_ref())
            })
    }

    /// Time a round trip to the server; `dev_stats` has the answer once it is back.
    #[func]
    fn ping(&mut self) {
        // Quietly nothing until we are in: the dev view asks from the start.
        if !self.welcomed || self.disconnected {
            return;
        }
        self.pings_sent = self.pings_sent.wrapping_add(1);
        let nonce = self.pings_sent;
        if let Some(session) = self.session.as_mut() {
            session.ping(nonce);
            self.ping = Some((nonce, Instant::now()));
        }
    }

    /// `{ping_ms, tick_avg_ms, tick_max_ms, bytes_sent, bytes_received}` for the dev view. A time not yet known is -1.
    #[func]
    fn dev_stats(&self) -> VarDictionary {
        let (sent, received) = self.session.as_ref().map_or((0, 0), Session::traffic);
        let (avg, max) = self.tick_ms.unwrap_or((-1.0, -1.0));
        vdict! {
            "ping_ms" => self.ping_ms.unwrap_or(-1.0),
            "tick_avg_ms" => avg,
            "tick_max_ms" => max,
            "bytes_sent" => sat_i64(sent),
            "bytes_received" => sat_i64(received),
        }
    }

    /// `{client_cpu, client_mb, server_cpu, server_mb}`: percent of the whole machine since the last call, and memory.
    /// What cannot be read is -1, as is the server's when it is not our child.
    #[func]
    fn process_stats(&mut self) -> VarDictionary {
        let server = self.server.as_ref().and_then(LocalServer::pid);
        let mut pids = vec![std::process::id()];
        pids.extend(server);
        let usage = self.meter.get_or_insert_with(Meter::default).sample(&pids);
        let figures = |index: usize| match usage.get(index).copied().flatten() {
            Some(u) => (
                f64::from(u.cpu_percent),
                bytes_f64(u.memory_bytes) / 1_048_576.0,
            ),
            None => (-1.0, -1.0),
        };
        let ((client_cpu, client_mb), (server_cpu, server_mb)) = (figures(0), figures(1));
        vdict! {
            "client_cpu" => client_cpu,
            "client_mb" => client_mb,
            "server_cpu" => server_cpu,
            "server_mb" => server_mb,
        }
    }

    /// Whether `start_local` allows `::` commands on its server. Set it before starting.
    #[func]
    fn set_dev(&mut self, dev: bool) {
        self.dev = dev;
    }

    /// Connect to an already running server and log in as `name`.
    #[func]
    fn connect_to(&mut self, host: GString, port: i64, name: GString) -> bool {
        if self.session.is_some() {
            godot_warn!("GameConnection.connect_to: already connected");
            return false;
        }
        let Ok(port) = u16::try_from(port) else {
            self.last_error = format!("invalid port {port}");
            return false;
        };
        let host = host.to_string();
        match (host.as_str(), port)
            .to_socket_addrs()
            .map(|mut a| a.next())
        {
            Ok(Some(addr)) => self.open_session(addr, &name.to_string()),
            Ok(None) => {
                self.last_error = format!("no address for {host}");
                false
            }
            Err(e) => {
                self.last_error = format!("cannot resolve {host}: {e}");
                false
            }
        }
    }

    /// Ask the server to walk (or run) to a tile. Ignored, with a warning, until the server has welcomed us.
    #[func]
    fn walk_to(&mut self, x: i64, y: i64, run: bool) {
        let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) else {
            godot_warn!("GameConnection.walk_to: coordinates out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.walk_to(TileCoord::new(x, y, 0), run);
        }
    }

    /// Switch between walking and running, also on the way somewhere.
    #[func]
    fn set_run(&mut self, run: bool) {
        if let Some(session) = self.ready() {
            session.set_run(run);
        }
    }

    /// Train Attack (0), Strength (1) or Defence (2) with the hits that follow.
    #[func]
    fn set_combat_style(&mut self, style: i64) {
        let Ok(style) = u8::try_from(style) else {
            godot_warn!("GameConnection.set_combat_style: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.set_combat_style(style);
        }
    }

    /// Which abilities, by content id and best first, the server is to use when nothing pressed is ready.
    #[func]
    fn set_auto_abilities(&mut self, abilities: PackedInt64Array) {
        let abilities = abilities.as_slice().iter();
        let abilities = abilities.filter_map(|&a| u32::try_from(a).ok()).collect();
        if let Some(session) = self.ready() {
            session.set_auto_abilities(abilities);
        }
    }

    /// Use the ability with this content id.
    #[func]
    fn use_ability(&mut self, ability: i64) {
        let Ok(ability) = u32::try_from(ability) else {
            godot_warn!("GameConnection.use_ability: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.use_ability(ability);
        }
    }

    /// The names `::tele` knows.
    #[func]
    fn places() -> PackedStringArray {
        shared::anchors::names()
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The developer chat commands as `{name, args, does}`.
    #[func]
    fn commands() -> VarArray {
        shared::commands::COMMANDS
            .iter()
            .map(|&(name, args, does)| {
                vdict! { "name" => name, "args" => args, "does" => does }.to_variant()
            })
            .collect()
    }

    /// Move a carried item to another slot.
    #[func]
    fn move_item(&mut self, from: i64, to: i64) {
        let (Ok(from), Ok(to)) = (u8::try_from(from), u8::try_from(to)) else {
            godot_warn!("GameConnection.move_item: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.move_item(from, to);
        }
    }

    /// Wear what is in an inventory slot.
    #[func]
    fn equip(&mut self, slot: i64) {
        let Ok(slot) = u8::try_from(slot) else {
            godot_warn!("GameConnection.equip: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.equip(slot);
        }
    }

    /// Eat the food in an inventory slot.
    #[func]
    fn eat(&mut self, slot: i64) {
        let Ok(slot) = u8::try_from(slot) else {
            godot_warn!("GameConnection.eat: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.eat(slot);
        }
    }

    /// Call a tram to the stop whose board has this content id.
    #[func]
    fn ride(&mut self, stop: i64) {
        let Ok(stop) = u32::try_from(stop) else {
            godot_warn!("GameConnection.ride: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.ride(stop);
        }
    }

    /// Skip the shots a new character's ride in opens with.
    #[func]
    fn skip_arrival(&mut self) {
        if let Some(session) = self.ready() {
            session.skip_arrival();
        }
    }

    /// Use up the charge cell in this inventory slot.
    #[func]
    fn use_cell(&mut self, slot: i64) {
        let Ok(slot) = u8::try_from(slot) else {
            godot_warn!("GameConnection.use_cell: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.use_cell(slot);
        }
    }

    /// Take off what is in a gear slot.
    #[func]
    fn unequip(&mut self, slot: i64) {
        let Ok(slot) = u8::try_from(slot) else {
            godot_warn!("GameConnection.unequip: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.unequip(slot);
        }
    }

    /// Bank `amount` of what is in an inventory slot; 4294967295 is all.
    #[func]
    fn deposit(&mut self, slot: i64, amount: i64) {
        let (Ok(slot), Ok(amount)) = (u8::try_from(slot), u32::try_from(amount)) else {
            godot_warn!("GameConnection.deposit: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.deposit(slot, amount);
        }
    }

    /// Bank what is in a gear slot.
    #[func]
    fn deposit_worn(&mut self, slot: i64) {
        let Ok(slot) = u8::try_from(slot) else {
            godot_warn!("GameConnection.deposit_worn: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.deposit_worn(slot);
        }
    }

    /// Bank everything carried, or everything worn.
    #[func]
    fn deposit_all(&mut self, worn: bool) {
        if let Some(session) = self.ready() {
            session.deposit_all(worn);
        }
    }

    /// Take `amount` of item `item` from a bank slot.
    #[func]
    fn withdraw(&mut self, slot: i64, item: i64, amount: i64) {
        let (Ok(slot), Ok(item), Ok(amount)) = (
            u8::try_from(slot),
            u32::try_from(item),
            u32::try_from(amount),
        ) else {
            godot_warn!("GameConnection.withdraw: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.withdraw(slot, item, amount);
        }
    }

    /// Put on item `item` straight from a bank slot.
    #[func]
    fn bank_equip(&mut self, slot: i64, item: i64) {
        let (Ok(slot), Ok(item)) = (u8::try_from(slot), u32::try_from(item)) else {
            godot_warn!("GameConnection.bank_equip: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.bank_equip(slot, item);
        }
    }

    /// Move the banked item `item` from one slot to another.
    #[func]
    fn bank_move(&mut self, from: i64, to: i64, item: i64) {
        let (Ok(from), Ok(to), Ok(item)) =
            (u8::try_from(from), u8::try_from(to), u32::try_from(item))
        else {
            godot_warn!("GameConnection.bank_move: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.bank_move(from, to, item);
        }
    }

    /// Say that the bank has been closed.
    #[func]
    fn bank_close(&mut self) {
        if let Some(session) = self.ready() {
            session.bank_close();
        }
    }

    /// Buy `amount` of item `item` from a shelf slot; 4294967295 is as many as possible.
    #[func]
    fn buy(&mut self, slot: i64, item: i64, amount: i64) {
        let (Ok(slot), Ok(item), Ok(amount)) = (
            u8::try_from(slot),
            u32::try_from(item),
            u32::try_from(amount),
        ) else {
            godot_warn!("GameConnection.buy: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.buy(slot, item, amount);
        }
    }

    /// Sell `amount` of item `item` from an inventory slot.
    #[func]
    fn sell(&mut self, slot: i64, item: i64, amount: i64) {
        let (Ok(slot), Ok(item), Ok(amount)) = (
            u8::try_from(slot),
            u32::try_from(item),
            u32::try_from(amount),
        ) else {
            godot_warn!("GameConnection.sell: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.sell(slot, item, amount);
        }
    }

    /// Say that the shop has been closed.
    #[func]
    fn shop_close(&mut self) {
        if let Some(session) = self.ready() {
            session.shop_close();
        }
    }

    /// Make `amount` of the recipe with content id `recipe` at the open station.
    #[func]
    fn make(&mut self, recipe: i64, amount: i64) {
        let (Ok(recipe), Ok(amount)) = (u32::try_from(recipe), u32::try_from(amount)) else {
            godot_warn!("GameConnection.make: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.make(recipe, amount);
        }
    }

    /// Say that the make window has been closed.
    #[func]
    fn make_close(&mut self) {
        if let Some(session) = self.ready() {
            session.make_close();
        }
    }

    /// Read on past the dialogue line numbered `seq`.
    #[func]
    fn dialogue_continue(&mut self, seq: i64) {
        let Ok(seq) = u16::try_from(seq) else {
            godot_warn!("GameConnection.dialogue_continue: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.dialogue_continue(seq);
        }
    }

    /// Pick option `option`, from 0, of the choices numbered `seq`.
    #[func]
    fn dialogue_choose(&mut self, seq: i64, option: i64) {
        let (Ok(seq), Ok(option)) = (u16::try_from(seq), u8::try_from(option)) else {
            godot_warn!("GameConnection.dialogue_choose: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.dialogue_choose(seq, option);
        }
    }

    /// Say that the conversation has been closed.
    #[func]
    fn dialogue_close(&mut self) {
        if let Some(session) = self.ready() {
            session.dialogue_close();
        }
    }

    /// Drop what is in a slot.
    #[func]
    fn drop_item(&mut self, slot: i64) {
        let Ok(slot) = u8::try_from(slot) else {
            godot_warn!("GameConnection.drop_item: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.drop_item(slot);
        }
    }

    /// Walk to ground item `ground` and pick it up.
    #[func]
    fn pick_up(&mut self, ground: i64, run: bool) {
        let Ok(ground) = u32::try_from(ground) else {
            godot_warn!("GameConnection.pick_up: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.pick_up(ground, run);
        }
    }

    /// Walk to our recovery cache and take what fits.
    #[func]
    fn recover_cache(&mut self, run: bool) {
        if let Some(session) = self.ready() {
            session.recover_cache(run);
        }
    }

    /// Use the item in `slot` on `kind` "slot" or "npc" or "item" (a ground item) with `id`, or on the "object" with
    /// content id `id` anchored at `(x, y)`.
    #[func]
    fn use_item(&mut self, slot: i64, kind: GString, id: i64, x: i64, y: i64, run: bool) {
        let on = u32::try_from(id).ok().and_then(|id| {
            Some(match kind.to_string().as_str() {
                "slot" => UseTarget::Slot(u8::try_from(id).ok()?),
                "npc" => UseTarget::Npc(id),
                "item" => UseTarget::Ground(id),
                "object" => UseTarget::Object {
                    object: id,
                    x: i32::try_from(x).ok()?,
                    y: i32::try_from(y).ok()?,
                },
                _ => return None,
            })
        });
        let (Ok(slot), Some(on)) = (u8::try_from(slot), on) else {
            godot_warn!("GameConnection.use_item: nothing like that");
            return;
        };
        if let Some(session) = self.ready() {
            session.use_item(slot, on, run);
        }
    }

    /// Say something to those nearby.
    #[func]
    fn say(&mut self, text: GString) {
        if let Some(session) = self.ready() {
            session.say(&text.to_string());
        }
    }

    /// The longest chat message the server accepts, in characters.
    #[func]
    fn max_chat_chars() -> i64 {
        usize_i64(shared::chat::MAX_CHAT_CHARS)
    }

    /// Keep this interface layout with the character.
    #[func]
    fn set_layout(&mut self, layout: GString) {
        if let Some(session) = self.ready() {
            session.set_layout(&layout.to_string());
        }
    }

    /// Ask to walk up to NPC `entity` and use its `option`th option.
    #[func]
    fn interact_npc(&mut self, entity: i64, option: i64, run: bool) {
        let (Ok(entity), Ok(option)) = (u32::try_from(entity), u8::try_from(option)) else {
            godot_warn!("GameConnection.interact_npc: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.interact_npc(entity, option, run);
        }
    }

    /// Ask to walk up to the object with content id `object` anchored at `(x, y)` and use its `option`th option.
    #[func]
    fn interact_object(&mut self, object: i64, x: i64, y: i64, option: i64, run: bool) {
        let (Ok(object), Ok(x), Ok(y), Ok(option)) = (
            u32::try_from(object),
            i32::try_from(x),
            i32::try_from(y),
            u8::try_from(option),
        ) else {
            godot_warn!("GameConnection.interact_object: out of range");
            return;
        };
        if let Some(session) = self.ready() {
            session.interact_object(object, TileCoord::new(x, y, 0), option, run);
        }
    }

    /// Every skill with no XP, as the `skills` event lists them: what to show before the server says otherwise.
    #[func]
    fn untrained_skills() -> Array<VarDictionary> {
        skill_list(&[])
    }

    /// Everything that happened since the last call, in order, as dictionaries with a `type` key:
    /// `welcomed` (`player_id`, `tick`, `x`, `y`, `plane`), `entered` (`id`, `x`, `y`, `name`), `left` (`id`),
    /// `moved` (`id`, `x`, `y` = the tile it ends on this tick, `steps`, `run`), `message` (`text`, `speaker` or -1),
    /// `chat` (`speaker`, `name`, `text`), `inventory` and `equipment` (`items`: `slot`, `item`, `count`),
    /// `appearance` (`id`, `items`: the item ids that show on that player),
    /// `bank_opened` and `bank` (`items`, as `inventory`) and `bank_closed`,
    /// `shop_opened` (`shop`, `items`), `shop` (`items`) and `shop_closed`, `make_opened` (`station`) and `make_closed`,
    /// `dialogue_say` (`speaker`, `seq`, `text`), `dialogue_options` (`speaker`, `seq`, `options`) and `dialogue_closed`,
    /// `ground` (`added`: `id`, `x`, `y`, `item`, `count`; `removed`: ids),
    /// `skills` (`skills`: `name`, `level`, `xp`, `floor` = the XP its level began at, `next` = the XP the next one
    /// needs, 0 at the top), `xp_gained` (`name`, `amount`), `working` (`id`, `active`, `x`, `y`), `riding` (`id`, `on`),
    /// `run_energy` (`percent`), `layout` (`text`, our saved interface layout) and `disconnected` (`reason`). An `entered` entity has `kind` "player" (with `name`)
    /// or "npc" (with `npc`, its content id).
    /// Never blocks.
    #[func]
    fn poll_events(&mut self) -> Array<VarDictionary> {
        let mut out = Array::new();
        let Some(session) = self.session.as_mut() else {
            return out;
        };
        let now = Instant::now();
        for event in session.poll() {
            self.table.apply(&event, now);
            match event {
                ClientEvent::Welcome {
                    player_id,
                    tick,
                    position,
                } => {
                    self.welcomed = true;
                    out.push(&vdict! {
                        "type" => "welcomed",
                        "player_id" => i64::from(player_id),
                        "tick" => sat_i64(tick),
                        "x" => i64::from(position.x),
                        "y" => i64::from(position.y),
                        "plane" => i64::from(position.plane),
                    });
                }
                ClientEvent::Entered { entities, .. } => {
                    for e in entities {
                        let (kind, name, npc) = match &e.kind {
                            EntityKind::Player { name } => ("player", name.as_str(), 0),
                            EntityKind::Npc { npc } => ("npc", "", *npc),
                        };
                        out.push(&vdict! {
                            "type" => "entered",
                            "id" => i64::from(e.id),
                            "x" => i64::from(e.position.x),
                            "y" => i64::from(e.position.y),
                            "kind" => kind,
                            "name" => name,
                            "npc" => i64::from(npc),
                        });
                    }
                }
                ClientEvent::Message { text, speaker } => {
                    out.push(&vdict! {
                        "type" => "message",
                        "text" => text.as_str(),
                        "speaker" => speaker.map_or(-1, i64::from),
                    });
                }
                ClientEvent::Chat {
                    speaker,
                    name,
                    text,
                } => {
                    out.push(&vdict! {
                        "type" => "chat",
                        "speaker" => i64::from(speaker),
                        "name" => name.as_str(),
                        "text" => text.as_str(),
                    });
                }
                ClientEvent::Inventory(items) => {
                    out.push(&vdict! { "type" => "inventory", "items" => &slot_list(items) });
                }
                ClientEvent::Vars(values) => {
                    let mut vars = VarDictionary::new();
                    for (var, value) in values {
                        vars.set(i64::from(var), i64::from(value));
                    }
                    out.push(&vdict! { "type" => "vars", "values" => &vars });
                }
                ClientEvent::Equipment(items) => {
                    out.push(&vdict! { "type" => "equipment", "items" => &slot_list(items) });
                }
                ClientEvent::BankOpened(items) => {
                    out.push(&vdict! { "type" => "bank_opened", "items" => &slot_list(items) });
                }
                ClientEvent::Bank(items) => {
                    out.push(&vdict! { "type" => "bank", "items" => &slot_list(items) });
                }
                ClientEvent::BankClosed => {
                    out.push(&vdict! { "type" => "bank_closed" });
                }
                ClientEvent::ShopOpened { shop, items } => {
                    out.push(&vdict! {
                        "type" => "shop_opened",
                        "shop" => i64::from(shop),
                        "items" => &slot_list(items),
                    });
                }
                ClientEvent::Shop(items) => {
                    out.push(&vdict! { "type" => "shop", "items" => &slot_list(items) });
                }
                ClientEvent::ShopClosed => {
                    out.push(&vdict! { "type" => "shop_closed" });
                }
                ClientEvent::MakeOpened(station) => {
                    out.push(&vdict! { "type" => "make_opened", "station" => i64::from(station) });
                }
                ClientEvent::MakeClosed => {
                    out.push(&vdict! { "type" => "make_closed" });
                }
                ClientEvent::DialogueSay { speaker, seq, text } => {
                    out.push(&vdict! {
                        "type" => "dialogue_say",
                        "speaker" => i64::from(speaker),
                        "seq" => i64::from(seq),
                        "text" => text.as_str(),
                    });
                }
                ClientEvent::DialogueOptions {
                    speaker,
                    seq,
                    options,
                } => {
                    let texts: PackedStringArray = options
                        .iter()
                        .map(|o| GString::from(o.text.as_str()))
                        .collect();
                    // Empty for an open option, else why it is locked.
                    let locked: PackedStringArray = options
                        .iter()
                        .map(|o| GString::from(o.locked.as_deref().unwrap_or("")))
                        .collect();
                    out.push(&vdict! {
                        "type" => "dialogue_options",
                        "speaker" => i64::from(speaker),
                        "seq" => i64::from(seq),
                        "options" => &texts,
                        "locked" => &locked,
                    });
                }
                ClientEvent::DialogueClosed => {
                    out.push(&vdict! { "type" => "dialogue_closed" });
                }
                ClientEvent::Appearance { entity, worn } => {
                    let items: PackedInt64Array = worn.into_iter().map(i64::from).collect();
                    out.push(&vdict! {
                        "type" => "appearance",
                        "id" => i64::from(entity),
                        "items" => &items,
                    });
                }
                ClientEvent::Ground { added, removed } => {
                    let mut appeared: Array<VarDictionary> = Array::new();
                    for i in added {
                        appeared.push(&vdict! {
                            "id" => i64::from(i.id),
                            "x" => i64::from(i.position.x),
                            "y" => i64::from(i.position.y),
                            "item" => i64::from(i.item),
                            "count" => i64::from(i.count),
                        });
                    }
                    let gone: PackedInt64Array = removed.into_iter().map(i64::from).collect();
                    out.push(
                        &vdict! { "type" => "ground", "added" => &appeared, "removed" => &gone },
                    );
                }
                ClientEvent::Stats(xp) => {
                    out.push(&vdict! { "type" => "skills", "skills" => &skill_list(&xp) });
                }
                ClientEvent::Health {
                    entity,
                    current,
                    max,
                } => {
                    out.push(&vdict! {
                        "type" => "health",
                        "id" => i64::from(entity),
                        "current" => i64::from(current),
                        "max" => i64::from(max),
                    });
                }
                ClientEvent::Shot { attacker, target } => {
                    out.push(&vdict! {
                        "type" => "shot",
                        "attacker" => i64::from(attacker),
                        "target" => i64::from(target),
                    });
                }
                ClientEvent::Hit {
                    attacker,
                    target,
                    damage,
                    kind,
                } => {
                    let kind = match kind {
                        HitKind::Hit => "hit",
                        HitKind::Miss => "miss",
                        HitKind::Guarded => "guarded",
                        HitKind::Sure => "sure",
                        HitKind::OverTime => "over_time",
                    };
                    out.push(&vdict! {
                        "type" => "hit",
                        "attacker" => i64::from(attacker),
                        "target" => i64::from(target),
                        "damage" => i64::from(damage),
                        "kind" => kind,
                    });
                }
                ClientEvent::Adrenaline(percent) => {
                    out.push(&vdict! { "type" => "adrenaline", "percent" => i64::from(percent) });
                }
                ClientEvent::Cooldowns { global, abilities } => {
                    let mut waits = VarDictionary::new();
                    for (ability, ticks) in abilities {
                        waits.set(i64::from(ability), seconds_of(ticks));
                    }
                    out.push(&vdict! {
                        "type" => "cooldowns",
                        "global" => seconds_of(global),
                        "abilities" => &waits,
                    });
                }
                ClientEvent::AbilityQueued { next, armed } => {
                    out.push(&vdict! {
                        "type" => "ability_queued",
                        "next" => next.map_or(0, i64::from),
                        "armed" => armed.map_or(0, i64::from),
                    });
                }
                ClientEvent::AbilityRefused { ability, why } => {
                    out.push(&vdict! {
                        "type" => "ability_refused",
                        "ability" => i64::from(ability),
                        "why" => why.as_str(),
                    });
                }
                ClientEvent::Effect {
                    entity,
                    effect,
                    ticks,
                } => {
                    let word = match effect {
                        Effect::Bleeding => "Bleeding",
                        Effect::Stunned => "Hobbled",
                        Effect::Guarding => "Braced",
                    };
                    out.push(&vdict! {
                        "type" => "effect",
                        "id" => i64::from(entity),
                        "word" => word,
                        "seconds" => seconds_of(ticks),
                    });
                }
                ClientEvent::XpGained { skill, amount } => {
                    let stats = &*STATS;
                    if let Some(skill) = stats.ids().find(|s| s.index() == usize::from(skill)) {
                        out.push(&vdict! {
                            "type" => "xp_gained",
                            "name" => stats.name(skill),
                            "amount" => i64::from(amount),
                        });
                    }
                }
                ClientEvent::Working { entity, at } => {
                    let tile = at.unwrap_or(TileCoord::new(0, 0, 0));
                    out.push(&vdict! {
                        "type" => "working",
                        "id" => i64::from(entity),
                        "active" => at.is_some(),
                        "x" => i64::from(tile.x),
                        "y" => i64::from(tile.y),
                    });
                }
                ClientEvent::Riding { entity, on } => {
                    out.push(&vdict! {
                        "type" => "riding",
                        "id" => i64::from(entity),
                        "on" => on,
                    });
                }
                ClientEvent::Departures { name, x, y, stops } => {
                    let stops: VarArray = stops
                        .iter()
                        .map(|s| {
                            vdict! {
                                "object" => i64::from(s.object),
                                "name" => s.name.as_str(),
                                "distance" => i64::from(s.distance),
                                "x" => i64::from(s.x),
                                "y" => i64::from(s.y),
                                "known" => s.known,
                            }
                            .to_variant()
                        })
                        .collect();
                    out.push(&vdict! {
                        "type" => "departures",
                        "name" => name.as_str(),
                        "x" => i64::from(x),
                        "y" => i64::from(y),
                        "stops" => &stops,
                    });
                }
                ClientEvent::RideStarted {
                    entity,
                    at,
                    ahead,
                    to,
                    steps,
                    cart,
                    shot,
                } => {
                    out.push(&vdict! {
                        "type" => "ride_started",
                        "cart" => cart,
                        "shot" => i64::from(shot),
                        "id" => i64::from(entity),
                        "x" => i64::from(at.x),
                        "y" => i64::from(at.y),
                        "ahead_x" => i64::from(ahead.x),
                        "ahead_y" => i64::from(ahead.y),
                        "to" => to.as_str(),
                        "steps" => i64::from(steps),
                    });
                }
                ClientEvent::Cache(cache) => {
                    let mut event = vdict! { "type" => "cache", "present" => cache.is_some() };
                    if let Some(cache) = cache {
                        let items: VarArray = cache
                            .items
                            .iter()
                            .map(|s| {
                                vdict! { "item" => i64::from(s.item), "count" => i64::from(s.count) }
                                    .to_variant()
                            })
                            .collect();
                        let ticks = u64::from(cache.ticks_left);
                        let seconds = Duration::from_millis(ticks * TICK_MS).as_secs_f64();
                        event.set("x", i64::from(cache.position.x));
                        event.set("y", i64::from(cache.position.y));
                        event.set("plane", i64::from(cache.position.plane));
                        event.set("seconds", seconds);
                        event.set("items", &items);
                    }
                    out.push(&event);
                }
                ClientEvent::Teleported { at } => {
                    out.push(&vdict! {
                        "type" => "teleported",
                        "x" => i64::from(at.x),
                        "y" => i64::from(at.y),
                        "plane" => i64::from(at.plane),
                    });
                }
                ClientEvent::Departing { to, ticks } => {
                    out.push(&vdict! {
                        "type" => "departing",
                        "x" => i64::from(to.x),
                        "y" => i64::from(to.y),
                        "plane" => i64::from(to.plane),
                        "ticks" => i64::from(ticks),
                    });
                }
                ClientEvent::Facing { entity, at } => {
                    out.push(&vdict! {
                        "type" => "facing",
                        "id" => i64::from(entity),
                        "x" => i64::from(at.x),
                        "y" => i64::from(at.y),
                    });
                }
                ClientEvent::Exhausted { added, removed } => {
                    // `[content id, x, y, plane]` each.
                    let list = |things: Vec<(u32, TileCoord)>| -> VarArray {
                        things
                            .into_iter()
                            .map(|(id, at)| {
                                Vector4i::new(
                                    i32::try_from(id).unwrap_or(i32::MAX),
                                    at.x,
                                    at.y,
                                    i32::from(at.plane),
                                )
                                .to_variant()
                            })
                            .collect()
                    };
                    out.push(&vdict! {
                        "type" => "exhausted",
                        "added" => &list(added),
                        "removed" => &list(removed),
                    });
                }
                ClientEvent::Implants(items) => {
                    out.push(&vdict! { "type" => "implants", "items" => &slot_list(items) });
                }
                ClientEvent::Charge(percent) => {
                    out.push(&vdict! { "type" => "charge", "percent" => i64::from(percent) });
                }
                ClientEvent::RunEnergy(energy) => {
                    out.push(&vdict! {
                        "type" => "run_energy",
                        "percent" => f64::from(energy) * 100.0 / f64::from(RUN_ENERGY_MAX),
                    });
                }
                ClientEvent::Pong { nonce, at } => {
                    if let Some((_, left)) = self.ping.filter(|&(n, _)| n == nonce) {
                        self.ping_ms = Some(at.duration_since(left).as_secs_f64() * 1000.0);
                        self.ping = None;
                    }
                }
                ClientEvent::TickStats { avg_us, max_us } => {
                    self.tick_ms = Some((f64::from(avg_us) / 1000.0, f64::from(max_us) / 1000.0));
                }
                ClientEvent::Layout(layout) => {
                    out.push(&vdict! { "type" => "layout", "text" => layout.as_str() });
                }
                ClientEvent::Left { ids, .. } => {
                    for id in ids {
                        out.push(&vdict! { "type" => "left", "id" => i64::from(id) });
                    }
                }
                ClientEvent::Moved { moves, .. } => {
                    for m in moves {
                        let Some(last) = m.steps.last() else { continue };
                        out.push(&vdict! {
                            "type" => "moved",
                            "id" => i64::from(m.id),
                            "x" => i64::from(last.x),
                            "y" => i64::from(last.y),
                            "steps" => usize_i64(m.steps.len()),
                            "run" => m.run,
                        });
                    }
                }
                ClientEvent::Disconnected(cause) => {
                    self.disconnected = true;
                    out.push(&vdict! {
                        "type" => "disconnected",
                        "reason" => describe(&cause),
                    });
                }
            }
        }
        out
    }

    /// Where to draw entity `id` right now, in tile indices (interpolated between server ticks).
    /// `Vector2.ZERO` for unknown entities; check `has_entity` first.
    #[func]
    fn entity_position(&self, id: i64) -> Vector2 {
        u32::try_from(id)
            .ok()
            .and_then(|id| self.table.position_at(id, Instant::now()))
            .map_or(Vector2::ZERO, |(x, y)| Vector2::new(x, y))
    }

    /// What entity `id` is visibly doing: 0 standing, 1 walking, 2 running.
    #[func]
    fn entity_motion(&self, id: i64) -> i64 {
        let motion = u32::try_from(id)
            .ok()
            .map(|id| self.table.motion_at(id, Instant::now()));
        match motion {
            Some(Motion::Walking) => 1,
            Some(Motion::Running) => 2,
            _ => 0,
        }
    }

    /// The level entity `id` stands on (0 the ground, below ground negative), or 0 for unknown entities.
    #[func]
    fn entity_plane(&self, id: i64) -> i64 {
        u32::try_from(id)
            .ok()
            .and_then(|id| self.table.tile_of(id))
            .map_or(0, |t| i64::from(t.plane))
    }

    #[func]
    fn has_entity(&self, id: i64) -> bool {
        u32::try_from(id).is_ok_and(|id| self.table.tile_of(id).is_some())
    }

    #[func]
    fn entity_ids(&self) -> PackedInt32Array {
        self.table.ids().into_iter().map(id_i32).collect()
    }

    /// The player's own entity id, or -1 before the server has welcomed us.
    #[func]
    fn own_id(&self) -> i64 {
        self.table.own_id().map_or(-1, i64::from)
    }

    /// Newest server tick seen.
    #[func]
    fn tick(&self) -> i64 {
        sat_i64(self.table.tick())
    }

    #[func]
    fn is_connected_to_server(&self) -> bool {
        self.session.is_some() && !self.disconnected
    }

    /// Port of the server we are connected to (so a second client can join the same server), or -1.
    #[func]
    fn server_port(&self) -> i64 {
        self.addr.map_or(-1, |a| i64::from(a.port()))
    }

    /// Why the last `start_local` / `connect_to` failed, or an empty string.
    #[func]
    fn last_error(&self) -> GString {
        GString::from(self.last_error.as_str())
    }

    /// Disconnect and stop the local server (if we started one). Safe to call repeatedly.
    #[func]
    fn shutdown(&mut self) {
        self.shutdown_inner();
    }
}

impl GameConnection {
    /// The session, once the server has welcomed us.
    fn ready(&mut self) -> Option<&mut Session> {
        if !self.welcomed || self.disconnected {
            godot_warn!("GameConnection: not connected yet");
            return None;
        }
        self.session.as_mut()
    }

    fn open_session(&mut self, addr: SocketAddr, name: &str) -> bool {
        let options = ConnectOptions {
            fingerprint: self.fingerprint,
            ..ConnectOptions::default()
        };
        match Session::connect_with(addr, name, options) {
            Ok(session) => {
                self.session = Some(session);
                self.addr = Some(addr);
                self.table = EntityTable::new();
                self.welcomed = false;
                self.disconnected = false;
                self.last_error.clear();
                true
            }
            Err(e) => {
                self.last_error = e.to_string();
                false
            }
        }
    }

    fn shutdown_inner(&mut self) {
        self.addr = None;
        self.session = None; // closes the socket first, so the server sees a normal disconnect
        self.server = None; // then asks the child to exit (and kills it after the grace period)
        self.welcomed = false;
    }
}

/// Filled slots as `{slot, item, count}`.
fn slot_list(items: Vec<SlotItem>) -> Array<VarDictionary> {
    let mut slots: Array<VarDictionary> = Array::new();
    for s in items {
        slots.push(&vdict! {
            "slot" => i64::from(s.slot),
            "item" => i64::from(s.item),
            "count" => i64::from(s.count),
        });
    }
    slots
}

fn describe(cause: &DisconnectCause) -> String {
    match cause {
        DisconnectCause::Server(reason) => format!("the server closed the connection ({reason:?})"),
        DisconnectCause::Closed => "the connection was closed".to_owned(),
        DisconnectCause::Io(e) => format!("network error: {e}"),
        DisconnectCause::Protocol(e) => format!("protocol error: {e}"),
    }
}

/// The stats the game ships with, read once.
static STATS: LazyLock<StatTable> = LazyLock::new(StatTable::shipped);

/// The skills as GDScript reads them, from XP by stat number.
fn skill_list(xp: &[u32]) -> Array<VarDictionary> {
    let stats = &*STATS;
    let mut out = Array::new();
    for skill in stats
        .ids()
        .filter(|&s| stats.def(s).is_some_and(|d| d.shown))
    {
        let held = xp
            .get(skill.index())
            .copied()
            .unwrap_or_else(|| stats.start_xp(skill));
        let level = level_for_xp(held);
        let next = if level < MAX_LEVEL {
            xp_for_level(level + 1)
        } else {
            0
        };
        out.push(&vdict! {
            "name" => stats.name(skill),
            "level" => i64::from(level),
            "max" => i64::from(MAX_LEVEL),
            "xp" => i64::from(held),
            "floor" => i64::from(xp_for_level(level)),
            "next" => i64::from(next),
        });
    }
    out
}
