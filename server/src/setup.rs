//! Building a world from a content folder, the same way for a live server and for a replay.

use crate::script::{ScriptHost, read_sources};
use crate::world::scene::Scene;
use crate::world::{World, WorldConfig};
use shared::content::Content;
use shared::coords::TileCoord;
use shared::map::WorldMap;
use std::path::Path;

/// The world's settings from the content: where players start, where a knocked-out one wakes, and the zones.
pub fn world_config(
    root: &Path,
    content: &Content,
    map: &WorldMap,
    dev: bool,
) -> Result<WorldConfig, String> {
    // A clinic is wherever a placed NPC marked `clinic` stands; a knocked-out player wakes at the nearest.
    let clinics = map
        .npcs
        .iter()
        .filter(|n| content.defs.npcs.get(&n.key).is_some_and(|d| d.clinic))
        .map(|n| TileCoord::new(n.x, n.y, n.plane))
        .collect();
    Ok(WorldConfig {
        spawn: map.spawn,
        clinics,
        zones: shared::zones::load(root)?,
        instances: shared::instances::load(root)?,
        exchange: shared::exchange::load(root)?,
        dev,
        ..WorldConfig::default()
    })
}

/// A whole world over the content under `root`, with its scripts, ready to tick.
pub fn build_world(root: &Path, seed: u64, dev: bool) -> Result<World, String> {
    build_world_with(root, seed, dev, false)
}

/// [`build_world`], or with `online` the way a server for many runs it.
pub fn build_world_with(root: &Path, seed: u64, dev: bool, online: bool) -> Result<World, String> {
    let content = Content::load(root).map_err(|e| format!("content: {e:?}"))?;
    let map = shared::map::load_maps(root, &content.defs).map_err(|e| format!("maps: {e:?}"))?;
    let scene = Scene::new(&content, &map);
    let cfg = WorldConfig {
        seed,
        autosave_ticks: 0,
        ..world_config(root, &content, &map, dev)?
    };
    let cfg = if online { cfg.online() } else { cfg };
    let scripts = ScriptHost::load(
        &read_sources(root).map_err(|e| format!("scripts: {e:?}"))?,
        &content,
    )
    .map_err(|e| format!("scripts: {e:?}"))?;
    let mut world = World::with_scene(cfg, map.collision, scene);
    world.set_scripts(scripts);
    Ok(world)
}
