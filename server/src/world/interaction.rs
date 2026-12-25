//! Acting on things in the world: "walk up to it, then do it".
//!
//! An intent becomes an [`Order`] once it has been checked; the server then owns the walk and the pending [`Action`].
//! The action fires on the first tick with the player in reach (`shared::reach`) and no step still under way.

use super::npc::LINGER_BEATS;
use super::player::{Player, PlayerId};
use super::scene::ObjectKey;
use super::{Outbound, World};
use shared::collision::CollisionMap;
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::pathfinding::{find_path, find_path_to};
use shared::protocol::{ClientMessage, ServerMessage, UseTarget};
use shared::reach::{Footprint, across_counter, in_reach, line_of_fire};
use std::collections::VecDeque;

const CANNOT_REACH: &str = "I can't reach that.";
const NOTHING: &str = "Nothing interesting happens.";

/// How a pending action comes out.
enum Outcome {
    Tell(ServerMessage),
    PickUp(u32),
    /// Take what fits out of their recovery cache.
    Recover,
    /// Set to work on it, with this option.
    Work(Target, String),
    /// Choose what to make at this station.
    OpenMake(ObjectKey),
    /// The item in this slot has been used on a station that takes it.
    UseOnStation(u8, ObjectKey),
    /// A script has this option of this NPC (entity id).
    Script(u32, String),
    /// A script has this option of this placed object.
    ObjectScript(ObjectKey, String),
    /// Start fighting this NPC (entity id).
    Attack(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Npc(u32),
    Object(ObjectKey),
    /// A ground item, by ground id.
    Ground(u32),
    /// A player's own recovery cache.
    Cache(PlayerId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub target: Target,
    pub option: u8,
    /// Using the item in this slot on it, instead of one of its options.
    pub using: Option<u8>,
}

/// What a player asked for this tick; the last valid one wins.
#[derive(Clone, Copy, Debug)]
pub(super) enum Order {
    Walk { x: i32, y: i32, run: bool },
    Act { action: Action, run: bool },
}

impl Order {
    pub(super) fn set_run(&mut self, value: bool) {
        match self {
            Order::Walk { run, .. } | Order::Act { run, .. } => *run = value,
        }
    }
}

/// What the world knows about a target.
struct Found<'a> {
    footprint: Footprint,
    standable: bool,
    /// Only from its own tile, not from beside it.
    on_top: bool,
    options: &'a [String],
    /// The NPC's entity id and name.
    speaker: Option<(u32, &'a str)>,
    /// The options that set to work on it.
    work: &'a [String],
    /// It can be fought.
    fights: bool,
}

/// Placeholder answers for options nothing handles yet. An NPC with lines of its own says one of those instead.
fn reply(option: &str, speaker: Option<&str>) -> String {
    match (option, speaker) {
        ("Talk to", Some(name)) => format!("{name} has nothing to say."),
        _ => NOTHING.into(),
    }
}

impl World {
    /// What a target is to this player.
    fn find(&self, id: PlayerId, target: Target) -> Option<Found<'_>> {
        match target {
            Target::Npc(npc_id) => self.npcs.get(&npc_id).map(|npc| Found {
                footprint: npc.footprint(),
                standable: false,
                on_top: false,
                options: &npc.scene.options,
                speaker: Some((npc_id, &npc.scene.name)),
                work: npc.scene.life.work.as_ref().map_or(&[], |w| &w.options),
                fights: npc.scene.life.fight.is_some(),
            }),
            Target::Object(key) => self.object_for(id, key).map(|object| Found {
                // As it stands in the copy they are in.
                footprint: Footprint {
                    plane: self.players.get(&id).map_or(key.3, |p| p.pos.plane),
                    ..object.footprint
                },
                standable: object.standable,
                on_top: false,
                options: &object.options,
                speaker: None,
                work: object.work.as_ref().map_or(&[], |w| &w.options),
                fights: false,
            }),
            Target::Ground(id) => self.ground.get(&id).map(|lying| Found {
                footprint: Footprint {
                    x: lying.position.x,
                    y: lying.position.y,
                    width: 1,
                    length: 1,
                    plane: lying.position.plane,
                },
                standable: true,
                on_top: true,
                options: &[],
                speaker: None,
                work: &[],
                fights: false,
            }),
            Target::Cache(owner) => {
                let at = self.players.get(&owner)?.cache.as_ref()?.position;
                Some(Found {
                    footprint: Footprint {
                        x: at.x,
                        y: at.y,
                        width: 1,
                        length: 1,
                        plane: at.plane,
                    },
                    standable: true,
                    on_top: false,
                    options: &[],
                    speaker: None,
                    work: &[],
                    fights: false,
                })
            }
        }
    }

    /// Whether the player stands where they can put their hands on the target.
    pub(super) fn at_hand(&self, id: PlayerId, target: Target) -> bool {
        self.players
            .get(&id)
            .zip(self.find(id, target))
            .is_some_and(|(player, found)| self.touches(player, &found))
    }

    /// Whether they reach it from where they stand. Someone steering themself has only to be close by, for whatever does
    /// not fill its tile.
    fn touches(&self, player: &Player, found: &Found<'_>) -> bool {
        let map = self.map_of(player);
        let open = found.standable || found.speaker.is_some();
        self.reaches(map, player.pos, found)
            || (player.steering.free && open && Self::close_by(map, player.pos, &found.footprint))
    }

    fn reaches(&self, map: &CollisionMap, tile: TileCoord, found: &Found<'_>) -> bool {
        let fp = &found.footprint;
        if found.on_top {
            tile.plane == fp.plane && fp.contains(tile.x, tile.y)
        } else {
            // Only people are spoken to over a counter; a thing behind one is not.
            in_reach(map, tile, fp, found.standable)
                || (found.speaker.is_some() && across_counter(map, &self.counters, tile, fp))
        }
    }

    /// How far off `action` can be carried out by shooting; 0 for anything that has to be walked up to.
    fn shooting_range(&self, id: PlayerId, action: Action) -> u8 {
        let attack = action.using.is_none() && self.attacked_by(action).is_some();
        if attack { self.range_of(id.0) } else { 0 }
    }

    /// Whether the action can be carried out from `tile`. No shot is taken from safe ground, so someone shooting
    /// steps off it first; at a target that is itself on it, the shot is lined up anyway and refused with the reason.
    fn within(&self, map: &CollisionMap, tile: TileCoord, found: &Found<'_>, range: u8) -> bool {
        if range == 0 {
            return self.reaches(map, tile, found);
        }
        let fp = &found.footprint;
        let safe = |at| shared::zones::is_safe(&self.cfg.zones, at);
        line_of_fire(map, tile, fp, range)
            && (!safe(tile) || safe(TileCoord::new(fp.x, fp.y, fp.plane)))
    }

    /// The tile of any target nearest to the player.
    pub(super) fn nearest_tile_of(&self, id: PlayerId, target: Target) -> Option<TileCoord> {
        self.nearest_of(id, self.find(id, target)?.footprint)
    }

    pub(super) fn nearest_of(&self, id: PlayerId, fp: Footprint) -> Option<TileCoord> {
        let player = self.players.get(&id)?;
        Some(TileCoord::new(
            player.pos.x.clamp(fp.x, fp.x + fp.width - 1),
            player.pos.y.clamp(fp.y, fp.y + fp.length - 1),
            fp.plane,
        ))
    }

    /// NPCs and ground items are only there for those who can see them.
    fn may_target(&self, player: &Player, target: Target) -> bool {
        match target {
            Target::Npc(id) => player.known.contains(&id),
            Target::Object(_) => true,
            Target::Ground(id) => self
                .ground
                .get(&id)
                .is_some_and(|l| l.visible_to(player, self.tick)),
            Target::Cache(owner) => owner == player.id && player.cache.is_some(),
        }
    }

    /// Using one carried item on another.
    pub(super) fn use_on_slot(&self, id: PlayerId, slot: u8, other: u8, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let held = |s: u8| player.inventory.get(usize::from(s)).is_some();
        if slot != other && held(slot) && held(other) {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text: NOTHING.into(),
                    speaker: None,
                },
            });
        }
    }

    /// Check an intent against what is really there. `None` means it is ignored.
    pub(super) fn order_for(&self, id: PlayerId, msg: &ClientMessage) -> Option<Order> {
        let player = self.players.get(&id)?;
        let act = |target, option| Action {
            target,
            option,
            using: None,
        };
        let (action, run) = match *msg {
            ClientMessage::WalkTo { x, y, run } => return Some(Order::Walk { x, y, run }),
            ClientMessage::InteractNpc {
                entity,
                option,
                run,
            } => (act(Target::Npc(entity), option), run),
            // Objects are fixed public map data and are drawn from far off, so distance does not matter here.
            ClientMessage::InteractObject {
                object,
                x,
                y,
                option,
                run,
            } => (
                act(
                    Target::Object((object, x, y, player.pos.real().plane)),
                    option,
                ),
                run,
            ),
            ClientMessage::PickUp { ground, run } => (act(Target::Ground(ground), 0), run),
            ClientMessage::RecoverCache { run } => (act(Target::Cache(id), 0), run),
            ClientMessage::UseItem { slot, on, run } => {
                player.inventory.get(usize::from(slot))?;
                let target = match on {
                    UseTarget::Npc(entity) => Target::Npc(entity),
                    UseTarget::Object { object, x, y } => {
                        Target::Object((object, x, y, player.pos.real().plane))
                    }
                    UseTarget::Ground(id) => Target::Ground(id),
                    UseTarget::Slot(_) => return None,
                };
                let action = Action {
                    target,
                    option: 0,
                    using: Some(slot),
                };
                (action, run)
            }
            _ => return None,
        };
        if !self.may_target(player, action.target) {
            return None;
        }
        let found = self.find(id, action.target)?;
        // A ground item has no list of options, and using an item needs none.
        let chosen = action.using.is_some()
            || matches!(action.target, Target::Ground(_) | Target::Cache(_))
            || usize::from(action.option) < found.options.len();
        let valid = found.footprint.plane == player.pos.plane && chosen;
        valid.then_some(Order::Act { action, run })
    }

    /// Which of the target's options this is.
    pub(super) fn option_at(&self, id: PlayerId, target: Target, option: &str) -> Option<u8> {
        let options = self.find(id, target)?.options;
        u8::try_from(options.iter().position(|o| o == option)?).ok()
    }

    /// Replace whatever the player was doing with `order`. Exactly one pathfind.
    pub(super) fn obey(&mut self, id: PlayerId, order: Order, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let from = player.pos;
        // On the move they are not walked anywhere: an attack is made as soon as the target is in reach.
        if player.steering.moved == self.tick
            && let Order::Act { action, .. } = order
            && let Some(npc) = self.attacked_by(action)
        {
            self.end_work(id, "started");
            return self.start_fight(id, npc, out);
        }
        // Asking again for what is already being done changes nothing, so clicking cannot restart or hurry it.
        if let Order::Act { action, .. } = order
            && action.using.is_none()
            // At a station, asking again is how to choose something else.
            && self.gathering_so(id, action)
        {
            return;
        }
        let (path, run, pending) = match order {
            Order::Walk { x, y, run } => {
                // The plane always comes from the server's idea of the player, never from the client.
                let target = TileCoord::new(x, y, from.plane);
                (find_path(self.map_of(player), from, target), run, None)
            }
            Order::Act { action, run } => {
                let Some(found) = self.find(id, action.target) else {
                    return;
                };
                let near = TileCoord::new(found.footprint.x, found.footprint.y, from.plane);
                let range = self.shooting_range(id, action);
                let map = self.map_of(player);
                let there = range == 0 && self.touches(player, &found);
                let path = find_path_to(map, from, near, |tile| {
                    (there && tile == from) || self.within(map, tile, &found, range)
                });
                (path, run, Some(action))
            }
        };
        self.pathfinds_last_tick += 1;
        // Setting off to something is "started"; just going somewhere is "moved".
        let reason = if pending.is_some() {
            "started"
        } else {
            "moved"
        };
        self.end_talk(id, reason);
        self.end_work(id, reason);
        let chasing = match pending {
            Some(Action {
                target: Target::Npc(npc),
                ..
            }) => self.npcs.get(&npc).map(|n| n.pos),
            _ => None,
        };
        // Stepping away in a fight goes on with it, from there; doing anything else ends it.
        let kept = (self.players.get(&id))
            .and_then(|p| p.creature.target)
            .filter(|_| pending.is_none());
        let holds_until = kept.map_or(0, |foe| self.holds_until(id, foe));
        // An ability meant for a target is dropped by setting off to do anything but fight.
        let fighting = kept.is_some() || pending.is_some_and(|a| self.attacked_by(a).is_some());
        if !fighting {
            self.drop_targeted_ability(id);
        }
        if let Some(player) = self.players.get_mut(&id) {
            player.chasing = chasing;
            if player.path.is_empty() {
                player.steering.set_off = player.spot();
            }
            player.path = VecDeque::from(path.steps);
            player.run = run;
            player.pending = pending;
            player.creature.target = kept;
            player.steering.holds_until = holds_until;
            // Setting off to do something else leaves the bank and the shop.
            player.bank_open = false;
            player.shop = None;
            player.exchange_open = false;
            player.station = None;
        }
    }

    /// Stage 2: act for every player who starts the tick in reach of their target, and give up for those who have
    /// walked as far as they can.
    pub(super) fn stage_actions(&mut self, out: &mut Vec<Outbound>) {
        self.follow_movers(out);
        let done: Vec<(PlayerId, Outcome)> = self
            .players
            .values()
            .filter_map(|player| Some((player.id, self.resolve(player)?)))
            .collect();
        for (id, outcome) in done {
            let action = self.players.get(&id).and_then(|p| p.pending);
            if let Some(player) = self.players.get_mut(&id) {
                player.pending = None;
                player.path.clear();
            }
            if !matches!(&outcome, Outcome::Tell(ServerMessage::GameMessage { text, .. }) if text == CANNOT_REACH)
                && let Some(action) = action
            {
                self.turn_towards(id, action.target, out);
            }
            let mut msg = match outcome {
                // One at a time, so that of two reaching for the same thing only the first gets it.
                Outcome::PickUp(ground) => {
                    self.pick_up(id, ground, out);
                    continue;
                }
                Outcome::Recover => {
                    self.recover_cache(id, out);
                    continue;
                }
                Outcome::Work(target, option) => {
                    self.raise_work(id, target, &option);
                    continue;
                }
                Outcome::OpenMake(station) => {
                    self.open_make(id, station);
                    continue;
                }
                Outcome::UseOnStation(slot, station) => {
                    self.use_on_station(id, slot, station);
                    continue;
                }
                Outcome::Script(npc, option) => {
                    self.start_talk(id, npc, &option, out);
                    continue;
                }
                Outcome::ObjectScript(object, option) => {
                    self.start_object_script(id, object, &option, out);
                    continue;
                }
                Outcome::Attack(npc) => {
                    self.start_fight(id, npc, out);
                    continue;
                }
                Outcome::Tell(msg) => msg,
            };
            // Whoever is spoken to says their next line and stays a while.
            if let ServerMessage::GameMessage {
                text,
                speaker: Some(speaker),
            } = &mut msg
                && let Some(npc) = self.npcs.get_mut(speaker)
            {
                npc.linger = LINGER_BEATS * TICKS_PER_BEAT;
                let option = action.and_then(|a| npc.scene.options.get(usize::from(a.option)));
                if option.is_some_and(|o| o == "Talk to")
                    && let Some(line) = npc.speak()
                {
                    *text = line;
                }
            }
            if let Some(player) = self.players.get(&id) {
                out.push(Outbound {
                    conn: player.conn,
                    msg,
                });
            }
        }
    }

    /// The player turns to the target, and an NPC target turns to the player; everyone who sees either is told.
    fn turn_towards(&self, id: PlayerId, target: Target, out: &mut Vec<Outbound>) {
        let (Some(player), Some(found)) = (self.players.get(&id), self.find(id, target)) else {
            return;
        };
        // The nearest tile of what is faced, so a long object is not faced at its corner.
        let fp = found.footprint;
        let nearest = TileCoord::new(
            player.pos.x.clamp(fp.x, fp.x + fp.width - 1),
            player.pos.y.clamp(fp.y, fp.y + fp.length - 1),
            fp.plane,
        );
        let mut turns = vec![(id.0, nearest)];
        if let Target::Npc(npc) = target {
            turns.push((npc, player.pos));
        }
        for (entity, at) in turns {
            for watcher in self.players.values() {
                if watcher.id == id || watcher.known.contains(&entity) {
                    out.push(Outbound {
                        conn: watcher.conn,
                        msg: ServerMessage::Facing { entity, at },
                    });
                }
            }
        }
    }

    /// Find a new way for everyone whose NPC has walked off since they set out.
    fn follow_movers(&mut self, out: &mut Vec<Outbound>) {
        let moved: Vec<(PlayerId, Action, bool)> = self
            .players
            .values()
            .filter_map(|p| {
                let action = p.pending?;
                let Target::Npc(npc) = action.target else {
                    return None;
                };
                let now = self.npcs.get(&npc)?.pos;
                (p.chasing != Some(now)).then_some((p.id, action, p.run))
            })
            .collect();
        for (id, action, run) in moved {
            self.obey(id, Order::Act { action, run }, out);
        }
    }

    /// How the player's pending action comes out, if this tick settles it.
    fn resolve(&self, player: &Player) -> Option<Outcome> {
        let action = player.pending?;
        // Nothing happens while the last step is still being walked.
        if player.busy > 0 {
            return None;
        }
        let tell = |text: String, speaker| {
            Some(Outcome::Tell(ServerMessage::GameMessage { text, speaker }))
        };
        let Some(found) = self.find(player.id, action.target) else {
            // Only ground items can vanish from under someone on the way to them.
            return match action.target {
                Target::Ground(id) => Some(Outcome::PickUp(id)),
                _ => None,
            };
        };
        let range = self.shooting_range(player.id, action);
        if self.within(self.map_of(player), player.pos, &found, range)
            || (range == 0 && self.touches(player, &found))
        {
            if let Some(slot) = action.using {
                return match action.target {
                    Target::Object(key) if self.is_ingredient(player.id, slot, key.0) => {
                        Some(Outcome::UseOnStation(slot, key))
                    }
                    _ => tell(NOTHING.into(), None),
                };
            }
            if let Target::Ground(id) = action.target {
                return Some(Outcome::PickUp(id));
            }
            if let Target::Cache(_) = action.target {
                return Some(Outcome::Recover);
            }
            let option = found.options.get(usize::from(action.option))?;
            if found.work.contains(option) {
                return Some(Outcome::Work(action.target, option.clone()));
            }
            if option == "Attack"
                && found.fights
                && let Some((npc, _)) = found.speaker
            {
                return Some(Outcome::Attack(npc));
            }
            if let Target::Object(key) = action.target
                && self.makes(key.0, option)
            {
                return Some(Outcome::OpenMake(key));
            }
            if let Some((npc, _)) = found.speaker
                && self.scripted(npc, option)
            {
                return Some(Outcome::Script(npc, option.clone()));
            }
            if let Target::Object(key) = action.target
                && self
                    .scripts
                    .as_ref()
                    .is_some_and(|s| s.handles_object(key.0, option))
            {
                return Some(Outcome::ObjectScript(key, option.clone()));
            }
            tell(
                reply(option, found.speaker.map(|s| s.1)),
                found.speaker.map(|s| s.0),
            )
        } else if player.path.is_empty() {
            tell(CANNOT_REACH.into(), None)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::harness::TestWorld;
    use crate::world::demo::open_map;
    use crate::world::player::ConnId;
    use crate::world::scene::{NpcLife, Scene, SceneNpc, SceneObject};
    use crate::world::{Outbound, WorldConfig};
    use shared::collision::CollisionFlags;
    use shared::coords::TileCoord;
    use shared::protocol::{ClientMessage, EntityKind, EntityState, ServerMessage};
    use shared::reach::Footprint;

    fn t(x: i32, y: i32) -> TileCoord {
        TileCoord::new(x, y, 0)
    }

    const MARA: u32 = 1;

    fn mara_at(x: i32, y: i32) -> Scene {
        Scene {
            npcs: vec![SceneNpc {
                when: None,
                npc: 7,
                name: "Mara".into(),
                pos: t(x, y),
                size: 1,
                options: vec!["Talk to".into()],
                life: NpcLife {
                    says: vec!["Mara is busy counting.".into()],
                    ..NpcLife::default()
                },
            }],
            ..Scene::default()
        }
    }

    /// `(entered, left)` told to `conn`.
    fn views(out: &[Outbound], conn: ConnId) -> (Vec<EntityState>, Vec<u32>) {
        let mut seen = (Vec::new(), Vec::new());
        for o in out.iter().filter(|o| o.conn == conn) {
            if let ServerMessage::Visibility { entered, left, .. } = &o.msg {
                seen.0.extend(entered.clone());
                seen.1.extend(left.clone());
            }
        }
        seen
    }

    #[test]
    fn an_npc_in_range_is_announced_once_and_players_get_later_ids() {
        let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), mara_at(30, 34));
        let c = w.join();
        let (entered, _) = views(&w.beat(), c);
        assert_eq!(
            entered,
            vec![EntityState {
                id: MARA,
                position: t(30, 34),
                kind: EntityKind::Npc { npc: 7 },
            }]
        );
        assert_eq!(w.world.player_for(c).unwrap().0, 2);
        assert_eq!(views(&w.beats(3), c), (vec![], vec![]));
    }

    #[test]
    fn an_npc_out_of_range_appears_on_approach_and_leaves_behind() {
        let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), mara_at(32, 80));
        let c = w.join();
        assert_eq!(views(&w.beat(), c).0, vec![]);
        w.walk(c, 32, 45, false);
        assert_eq!(views(&w.beats(14), c).0.len(), 1);
        w.walk(c, 32, 32, false);
        assert_eq!(views(&w.beats(14), c).1, vec![MARA]);
    }

    fn talk(entity: u32, run: bool) -> ClientMessage {
        ClientMessage::InteractNpc {
            entity,
            option: 0,
            run,
        }
    }

    /// `(text, speaker)` of every game message to `conn`.
    fn said(out: &[Outbound], conn: ConnId) -> Vec<(String, Option<u32>)> {
        out.iter()
            .filter(|o| o.conn == conn)
            .filter_map(|o| match &o.msg {
                ServerMessage::GameMessage { text, speaker } => Some((text.clone(), *speaker)),
                _ => None,
            })
            .collect()
    }

    fn answer() -> Vec<(String, Option<u32>)> {
        vec![("Mara is busy counting.".into(), Some(MARA))]
    }

    /// A player already in the world at the default spawn, (32, 32), with Mara at `(x, y)`.
    fn beside_mara(x: i32, y: i32) -> (TestWorld, ConnId) {
        let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), mara_at(x, y));
        let c = w.join();
        w.beats(1);
        (w, c)
    }

    #[test]
    fn someone_with_no_lines_says_so() {
        let mut scene = mara_at(33, 32);
        scene.npcs[0].name = "Ostrik".into();
        scene.npcs[0].life.says.clear();
        let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), scene);
        let c = w.join();
        w.beats(1);
        w.send(c, talk(MARA, false));
        assert_eq!(
            said(&w.beat(), c),
            vec![("Ostrik has nothing to say.".into(), Some(MARA))]
        );
    }

    #[test]
    fn switching_to_running_on_the_way_keeps_the_pending_action() {
        let (mut w, c) = beside_mara(40, 32);
        w.send(c, talk(MARA, false));
        w.beats(1);
        w.send(c, ClientMessage::SetRun { run: true });
        w.beats(1);
        assert_eq!(w.pos(c), t(35, 32));
        assert_eq!(said(&w.beats(4), c), answer());
    }

    #[test]
    fn talking_walks_over_and_answers_once_the_last_step_is_done() {
        let (mut w, c) = beside_mara(36, 32);
        w.send(c, talk(MARA, false));
        for x in 33..=35 {
            assert_eq!(said(&w.beat(), c), vec![]);
            assert_eq!(w.pos(c), t(x, 32));
        }
        assert_eq!(said(&w.beat(), c), answer());
        assert_eq!(said(&w.beats(3), c), vec![], "only once");
    }

    #[test]
    fn already_beside_the_target_answers_at_once_without_moving() {
        let (mut w, c) = beside_mara(33, 32);
        w.send(c, talk(MARA, false));
        assert_eq!(said(&w.beat(), c), answer());
        assert_eq!(w.pos(c), t(32, 32));
    }

    #[test]
    fn a_diagonal_neighbour_or_the_same_tile_is_not_close_enough() {
        for (x, y) in [(33, 33), (32, 32)] {
            let (mut w, c) = beside_mara(x, y);
            w.send(c, talk(MARA, false));
            assert_eq!(said(&w.beat(), c), vec![]);
            let p = w.pos(c);
            assert_eq!((p.x - x).abs() + (p.y - y).abs(), 1, "{p:?}");
            assert_eq!(said(&w.beat(), c), answer());
        }
    }

    #[test]
    fn a_new_walk_drops_the_action() {
        let (mut w, c) = beside_mara(36, 32);
        w.send(c, talk(MARA, false));
        w.beat();
        w.walk(c, 32, 38, false);
        assert_eq!(said(&w.beats(12), c), vec![]);
        assert_eq!(w.pos(c), t(32, 38));
    }

    #[test]
    fn choosing_an_action_while_running_elsewhere_redirects_at_once() {
        let (mut w, c) = beside_mara(36, 32);
        w.walk(c, 20, 32, true);
        w.beat();
        assert_eq!(w.pos(c), t(30, 32));
        w.send(c, talk(MARA, true));
        w.beat();
        assert_eq!(w.pos(c), t(32, 32));
        assert_eq!(said(&w.beats(4), c), answer());
        assert_eq!(w.pos(c), t(35, 32));
    }

    #[test]
    fn nonsense_actions_are_ignored_and_leave_the_current_one_alone() {
        let (mut w, c) = beside_mara(36, 32);
        w.send(c, talk(MARA, false));
        w.beat();
        for bad in [
            talk(999, false),
            talk(w.world.player_for(c).unwrap().0, false),
            ClientMessage::InteractNpc {
                entity: MARA,
                option: 1,
                run: false,
            },
            ClientMessage::InteractObject {
                object: 1,
                x: i32::MIN,
                y: i32::MAX,
                option: 0,
                run: false,
            },
        ] {
            w.send(c, bad);
        }
        assert_eq!(said(&w.beats(6), c), answer());
    }

    #[test]
    fn an_npc_you_cannot_see_cannot_be_talked_to() {
        let (mut w, c) = beside_mara(32, 80);
        w.send(c, talk(MARA, false));
        assert_eq!(said(&w.beats(40), c), vec![]);
        assert_eq!(w.pos(c), t(32, 32));
    }

    #[test]
    fn a_walled_in_target_is_approached_and_then_refused() {
        let mut map = open_map();
        for (x, y) in [(35, 32), (37, 32), (36, 31), (36, 33)] {
            map.add(t(x, y), CollisionFlags::BLOCKED);
        }
        let mut w = TestWorld::with_scene(WorldConfig::default(), map, mara_at(36, 32));
        let c = w.join();
        w.beats(1);
        w.send(c, talk(MARA, false));
        assert_eq!(
            said(&w.beats(10), c),
            vec![("I can't reach that.".into(), None)]
        );
        assert_ne!(w.pos(c), t(32, 32), "walked as near as possible");
    }

    #[test]
    fn spamming_actions_costs_one_pathfind() {
        let (mut w, c) = beside_mara(36, 32);
        for _ in 0..8 {
            w.send(c, talk(MARA, false));
        }
        w.step_one();
        assert_eq!(w.world.pathfinds_last_tick(), 1);
    }

    #[test]
    fn salvaging_a_heap_walks_to_its_side() {
        let mut map = open_map();
        for (x, y) in [(36, 32), (37, 32), (36, 33), (37, 33)] {
            map.add(t(x, y), CollisionFlags::BLOCKED);
        }
        let heap = SceneObject {
            when: None,
            also: Vec::new(),
            work: None,
            footprint: Footprint {
                x: 36,
                y: 32,
                width: 2,
                length: 2,
                plane: 0,
            },
            rot: 0,
            standable: false,
            options: vec!["Salvage".into()],
        };
        let scene = Scene {
            objects: [((3, 36, 32, 0), heap)].into(),
            ..Scene::default()
        };
        let mut w = TestWorld::with_scene(WorldConfig::default(), map, scene);
        let c = w.join();
        w.beats(1);
        w.send(
            c,
            ClientMessage::InteractObject {
                object: 3,
                x: 36,
                y: 32,
                option: 0,
                run: false,
            },
        );
        assert_eq!(
            said(&w.beats(5), c),
            vec![("Nothing interesting happens.".into(), None)]
        );
        assert_eq!(w.pos(c), t(35, 32));
    }
}
