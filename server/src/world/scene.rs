//! What stands on the map and can be acted on: NPCs and the objects that have options. Built once at startup from
//! the content and the exported maps; the world never reads files.

use shared::content::Content;
use shared::coords::TileCoord;
use shared::map::WorldMap;
use shared::reach::Footprint;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneNpc {
    /// Content id of the definition.
    pub npc: u32,
    pub name: String,
    /// South-west tile.
    pub pos: TileCoord,
    pub size: u8,
    pub options: Vec<String>,
}

impl SceneNpc {
    pub fn footprint(&self) -> Footprint {
        let size = i32::from(self.size);
        Footprint {
            x: self.pos.x,
            y: self.pos.y,
            width: size,
            length: size,
            plane: self.pos.plane,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneObject {
    pub footprint: Footprint,
    /// It does not block, so it can be used while standing on it.
    pub standable: bool,
    pub options: Vec<String>,
}

/// Objects are found by `(content id, anchor x, anchor y)`.
pub type ObjectKey = (u32, i32, i32);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scene {
    pub npcs: Vec<SceneNpc>,
    pub objects: BTreeMap<ObjectKey, SceneObject>,
}

impl Scene {
    /// `map` must have been loaded against `content`, so every key in it is known and has an id.
    pub fn new(content: &Content, map: &WorldMap) -> Scene {
        let npcs = map
            .npcs
            .iter()
            .filter_map(|spawn| {
                let def = content.defs.npcs.get(&spawn.key)?;
                Some(SceneNpc {
                    npc: content.ids.id(&spawn.key)?,
                    name: def.name.clone(),
                    pos: TileCoord::new(spawn.x, spawn.y, 0),
                    size: def.size,
                    options: def.options.clone(),
                })
            })
            .collect();
        let objects = map
            .objects
            .iter()
            .filter_map(|placed| {
                let def = content.defs.objects.get(&placed.key)?;
                if def.options.is_empty() {
                    return None;
                }
                let id = content.ids.id(&placed.key)?;
                let object = SceneObject {
                    footprint: Footprint::of_object(def, placed.x, placed.y, placed.rot),
                    standable: !def.blocks_walk,
                    options: def.options.clone(),
                };
                Some(((id, placed.x, placed.y), object))
            })
            .collect();
        Scene { npcs, objects }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::pathfinding::find_path_to;
    use shared::reach::in_reach;

    /// The shipped content: the junction's people and heaps, all reachable from the player start.
    #[test]
    fn the_junction_has_its_people_and_heaps_all_reachable() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let content = Content::load(&root).unwrap();
        let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
        let scene = Scene::new(&content, &map);

        let mut names: Vec<&str> = scene.npcs.iter().map(|n| n.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "Bel", "Fisher", "Hauler", "Hauler", "Mara", "Medic", "Ostrik", "Watcher"
            ]
        );
        let mara = scene.npcs.iter().find(|n| n.name == "Mara").unwrap();
        assert_eq!(mara.pos, TileCoord::new(30, 34, 0));
        assert_eq!(mara.options, ["Talk to"]);
        assert_eq!(mara.npc, content.ids.id("npc.dockhand_mara").unwrap());
        let heap = content.ids.id("object.slag_heap").unwrap();
        assert_eq!(scene.objects.keys().filter(|k| k.0 == heap).count(), 3);
        assert_eq!(scene.objects.len(), 3, "only things with options");

        assert_eq!(map.spawn, TileCoord::new(32, 32, 0));
        let reachable = |target: Footprint, standable: bool| {
            let nearest = TileCoord::new(target.x, target.y, target.plane);
            find_path_to(&map.collision, map.spawn, nearest, |at| {
                in_reach(&map.collision, at, &target, standable)
            })
            .reached
        };
        for npc in &scene.npcs {
            assert!(
                reachable(npc.footprint(), false),
                "{} at {:?}",
                npc.name,
                npc.pos
            );
        }
        for (key, object) in &scene.objects {
            assert!(
                reachable(object.footprint, object.standable),
                "object at {key:?}"
            );
        }
    }
}
