//! `::spawn`: creatures made to order on a dev server. They live like any other, but do not come back when killed
//! and are never saved.

use super::items::tell;
use super::npc::Npc;
use super::player::PlayerId;
use super::scene::SceneNpc;
use super::{Outbound, World};
use shared::collision::CollisionFlags;
use shared::coords::TileCoord;
use shared::pathfinding::find_path;

/// Most made by one command.
const MOST_AT_ONCE: u32 = 10;
/// How far from you, in tiles, a place for one is looked for.
const REACH: i32 = 5;

impl World {
    /// `::spawn <npc> [count]` and `::spawn clear`.
    pub(super) fn spawn_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let usage = "Usage: ::spawn <npc> [count], or ::spawn clear";
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let name = words.next();
        if name == Some("clear") {
            return self.clear_spawned();
        }
        let count = match words.next().map(str::parse::<u32>) {
            None => 1,
            Some(Ok(n)) if n > 0 => n.min(MOST_AT_ONCE),
            Some(_) => return tell(player, usage, out),
        };
        let Some(name) = name else {
            return tell(player, usage, out);
        };
        let Some(template) = self.bestiary.get(name).cloned() else {
            return tell(player, format!("No such creature: {name}"), out);
        };
        let at = player.pos;
        for _ in 0..count {
            let Some(pos) = self.room_for(&template, at) else {
                if let Some(player) = self.players.get(&id) {
                    tell(player, "There is no room for more here.", out);
                }
                return;
            };
            let npc = Npc::new(
                SceneNpc {
                    pos,
                    ..template.clone()
                },
                &mut self.rng,
            );
            self.npcs.insert(self.next_player, npc);
            self.spawned.insert(self.next_player);
            self.next_player += 1;
        }
    }

    /// The nearest tile to `from`, other than itself, where all of `npc` fits and nothing stands.
    pub(super) fn room_for(&self, npc: &SceneNpc, from: TileCoord) -> Option<TileCoord> {
        let size = i32::from(npc.size);
        let free = |at: TileCoord| {
            (0..size)
                .flat_map(|dx| (0..size).map(move |dy| (at.x + dx, at.y + dy)))
                .all(|(x, y)| {
                    let tile = TileCoord::new(x, y, at.plane);
                    tile != from
                        && !self.collision.get(tile).contains(CollisionFlags::BLOCKED)
                        && !self.npcs.values().any(|n| {
                            let f = n.footprint();
                            f.plane == tile.plane
                                && (f.x..f.x + f.width).contains(&x)
                                && (f.y..f.y + f.length).contains(&y)
                        })
                })
        };
        (1..=REACH)
            .flat_map(|ring| {
                (-ring..=ring)
                    .flat_map(move |dx| (-ring..=ring).map(move |dy| (dx, dy)))
                    .filter(move |&(dx, dy)| dx.abs().max(dy.abs()) == ring)
            })
            .map(|(dx, dy)| TileCoord::new(from.x + dx, from.y + dy, from.plane))
            // Not on the far side of a wall.
            .find(|&at| free(at) && find_path(&self.collision, from, at).reached)
    }

    fn clear_spawned(&mut self) {
        let spawned = std::mem::take(&mut self.spawned);
        self.npcs.retain(|id, _| !spawned.contains(id));
        self.timers.retain(|(id, _), _| !spawned.contains(id));
    }
}
