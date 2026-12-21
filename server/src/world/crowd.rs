//! Read-only views and one population helper for load tests (`server::loadtest`, `bench_tick`). Nothing here is
//! reachable from a client.

use super::World;
use super::interest::chebyshev;
use super::npc::Npc;
use super::scene::SceneNpc;
use shared::collision::CollisionFlags;
use shared::coords::TileCoord;

/// A gatherable object near someone: `(content id, x, y)`, as `InteractObject` wants it.
pub type GatherSpot = (u32, i32, i32);

impl World {
    /// Whether a tile can be stood on as far as the collision map goes.
    pub fn is_open(&self, tile: TileCoord) -> bool {
        !self.collision.get(tile).contains(CollisionFlags::BLOCKED)
    }

    /// Number of creatures in the world.
    pub fn npc_count(&self) -> usize {
        self.npcs.len()
    }

    /// Keys of the creatures that can be placed with [`World::add_npc`], in key order.
    pub fn bestiary_keys(&self) -> Vec<String> {
        self.bestiary.keys().cloned().collect()
    }

    /// Entity ids of creatures within `radius` tiles of `at` (Chebyshev), in id order, at most `limit`.
    pub fn npcs_near(&self, at: TileCoord, radius: i64, limit: usize) -> Vec<u32> {
        self.npcs
            .iter()
            .filter(|(_, n)| n.pos.plane == at.plane && chebyshev(n.pos, at) <= radius)
            .map(|(&id, _)| id)
            .take(limit)
            .collect()
    }

    /// Gatherable objects within `radius` tiles of `at`, in key order, at most `limit`.
    pub fn gather_spots_near(&self, at: TileCoord, radius: i64, limit: usize) -> Vec<GatherSpot> {
        self.objects
            .iter()
            .filter(|&(&(_, x, y, level), o)| {
                o.gather.is_some()
                    && level == at.plane
                    && chebyshev(TileCoord::new(x, y, at.plane), at) <= radius
            })
            .map(|(&(object, x, y, _), _)| (object, x, y))
            .take(limit)
            .collect()
    }

    /// Put one more creature of the bestiary entry `key` at `pos`, if the entry exists and the tile is open.
    pub fn add_npc(&mut self, key: &str, pos: TileCoord) -> bool {
        let Some(template) = self.bestiary.get(key).cloned() else {
            return false;
        };
        if !self.is_open(pos) {
            return false;
        }
        let npc = Npc::new(SceneNpc { pos, ..template }, &mut self.rng);
        self.npcs.insert(self.next_player, npc);
        self.next_player += 1;
        true
    }
}
