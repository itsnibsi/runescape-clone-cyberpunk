//! Acting on things in the world: "walk up to it, then do it".
//!
//! An intent becomes an [`Order`] once it has been checked; the server then owns the walk and the pending [`Action`].
//! The action fires on the first tick with the player in reach (`shared::reach`) and no step still under way.

use super::npc::LINGER_BEATS;
use super::player::{Player, PlayerId};
use super::scene::ObjectKey;
use super::{Outbound, World};
use shared::constants::TICKS_PER_BEAT;
use shared::coords::TileCoord;
use shared::pathfinding::{find_path, find_path_to};
use shared::protocol::{ClientMessage, ServerMessage};
use shared::reach::{Footprint, in_reach};
use std::collections::VecDeque;

const CANNOT_REACH: &str = "I can't reach that.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Npc(u32),
    Object(ObjectKey),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub target: Target,
    pub option: u8,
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
    options: &'a [String],
    /// The NPC's entity id and name.
    speaker: Option<(u32, &'a str)>,
}

/// Placeholder answers until dialogue scripts and skills exist. An NPC with lines of its own says one of those instead.
fn reply(option: &str, speaker: Option<&str>) -> String {
    match (option, speaker) {
        ("Talk to", Some(name)) => format!("{name} has nothing to say."),
        ("Salvage", _) => "You have nothing to salvage with yet.".into(),
        _ => "Nothing interesting happens.".into(),
    }
}

impl World {
    fn find(&self, target: Target) -> Option<Found<'_>> {
        match target {
            Target::Npc(id) => self.npcs.get(&id).map(|npc| Found {
                footprint: npc.footprint(),
                standable: false,
                options: &npc.scene.options,
                speaker: Some((id, &npc.scene.name)),
            }),
            Target::Object(key) => self.objects.get(&key).map(|object| Found {
                footprint: object.footprint,
                standable: object.standable,
                options: &object.options,
                speaker: None,
            }),
        }
    }

    /// Check an intent against what is really there. `None` means it is ignored.
    pub(super) fn order_for(&self, id: PlayerId, msg: &ClientMessage) -> Option<Order> {
        let player = self.players.get(&id)?;
        let (action, run) = match *msg {
            ClientMessage::WalkTo { x, y, run } => return Some(Order::Walk { x, y, run }),
            ClientMessage::InteractNpc {
                entity,
                option,
                run,
            } => {
                if !player.known.contains(&entity) {
                    return None;
                }
                let target = Target::Npc(entity);
                (Action { target, option }, run)
            }
            // Objects are fixed public map data and are drawn from far off, so distance does not matter here.
            ClientMessage::InteractObject {
                object,
                x,
                y,
                option,
                run,
            } => {
                let target = Target::Object((object, x, y));
                (Action { target, option }, run)
            }
            _ => return None,
        };
        let found = self.find(action.target)?;
        let valid = found.footprint.plane == player.pos.plane
            && usize::from(action.option) < found.options.len();
        valid.then_some(Order::Act { action, run })
    }

    /// Replace whatever the player was doing with `order`. Exactly one pathfind.
    pub(super) fn obey(&mut self, id: PlayerId, order: Order) {
        let Some(from) = self.players.get(&id).map(|p| p.pos) else {
            return;
        };
        let (path, run, pending) = match order {
            Order::Walk { x, y, run } => {
                // The plane always comes from the server's idea of the player, never from the client.
                let target = TileCoord::new(x, y, from.plane);
                (find_path(&self.collision, from, target), run, None)
            }
            Order::Act { action, run } => {
                let Some(found) = self.find(action.target) else {
                    return;
                };
                let (fp, standable) = (found.footprint, found.standable);
                let near = TileCoord::new(fp.x, fp.y, from.plane);
                let path = find_path_to(&self.collision, from, near, |tile| {
                    in_reach(&self.collision, tile, &fp, standable)
                });
                (path, run, Some(action))
            }
        };
        self.pathfinds_last_tick += 1;
        let chasing = match pending {
            Some(Action {
                target: Target::Npc(npc),
                ..
            }) => self.npcs.get(&npc).map(|n| n.pos),
            _ => None,
        };
        if let Some(player) = self.players.get_mut(&id) {
            player.chasing = chasing;
            player.path = VecDeque::from(path.steps);
            player.run = run;
            player.pending = pending;
        }
    }

    /// Stage 2: act for every player who starts the tick in reach of their target, and give up for those who have
    /// walked as far as they can.
    pub(super) fn stage_actions(&mut self, out: &mut Vec<Outbound>) {
        self.follow_movers();
        let done: Vec<(PlayerId, ServerMessage)> = self
            .players
            .values()
            .filter_map(|player| Some((player.id, self.resolve(player)?)))
            .collect();
        for (id, msg) in done {
            // Whoever is spoken to says their next line and stays a while.
            let mut msg = msg;
            if let ServerMessage::GameMessage {
                text,
                speaker: Some(speaker),
            } = &mut msg
                && let Some(npc) = self.npcs.get_mut(speaker)
            {
                npc.linger = LINGER_BEATS * TICKS_PER_BEAT;
                let talking = self.players.get(&id).and_then(|p| p.pending);
                let option = talking.and_then(|a| npc.scene.options.get(usize::from(a.option)));
                if option.is_some_and(|o| o == "Talk to")
                    && let Some(line) = npc.speak()
                {
                    *text = line;
                }
            }
            if let Some(player) = self.players.get_mut(&id) {
                player.pending = None;
                player.path.clear();
                out.push(Outbound {
                    conn: player.conn,
                    msg,
                });
            }
        }
    }

    /// Find a new way for everyone whose NPC has walked off since they set out.
    fn follow_movers(&mut self) {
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
            self.obey(id, Order::Act { action, run });
        }
    }

    /// The answer to the player's pending action, if this tick settles it.
    fn resolve(&self, player: &Player) -> Option<ServerMessage> {
        let action = player.pending?;
        // Nothing happens while the last step is still being walked.
        if player.busy > 0 {
            return None;
        }
        let found = self.find(action.target)?;
        if in_reach(
            &self.collision,
            player.pos,
            &found.footprint,
            found.standable,
        ) {
            let option = found.options.get(usize::from(action.option))?;
            Some(ServerMessage::GameMessage {
                text: reply(option, found.speaker.map(|s| s.1)),
                speaker: found.speaker.map(|s| s.0),
            })
        } else if player.path.is_empty() {
            Some(ServerMessage::GameMessage {
                text: CANNOT_REACH.into(),
                speaker: None,
            })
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
        let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), mara_at(32, 55));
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
        let (mut w, c) = beside_mara(32, 60);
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
            footprint: Footprint {
                x: 36,
                y: 32,
                width: 2,
                length: 2,
                plane: 0,
            },
            standable: false,
            options: vec!["Salvage".into()],
        };
        let scene = Scene {
            objects: [((3, 36, 32), heap)].into(),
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
            vec![("You have nothing to salvage with yet.".into(), None)]
        );
        assert_eq!(w.pos(c), t(35, 32));
    }
}
