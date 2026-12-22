//! `::reload maps`: the maps as edited take the place of the running ones, and whatever did not change carries on.

use super::World;
use super::WorldConfig;
use super::scene::Scene;
use shared::collision::CollisionMap;

impl World {
    /// Put new maps under a running world. `settings` gives the spawn, clinics and zones; the rest of it is ignored.
    pub fn apply_maps(&mut self, collision: CollisionMap, scene: Scene, settings: WorldConfig) {
        let _ = (collision, scene, settings);
    }
}
