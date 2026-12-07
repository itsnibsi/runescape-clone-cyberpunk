//! Acting on things in the world: NPC visibility and "walk up to it, then do it".

#[cfg(test)]
mod tests {
    use crate::harness::TestWorld;
    use crate::world::demo::open_map;
    use crate::world::player::ConnId;
    use crate::world::scene::{Scene, SceneNpc};
    use crate::world::{Outbound, WorldConfig};
    use shared::coords::TileCoord;
    use shared::protocol::{EntityKind, EntityState, ServerMessage};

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
        let (entered, _) = views(&w.step_one(), c);
        assert_eq!(
            entered,
            vec![EntityState {
                id: MARA,
                position: t(30, 34),
                kind: EntityKind::Npc { npc: 7 },
            }]
        );
        assert_eq!(w.world.player_for(c).unwrap().0, 2);
        assert_eq!(views(&w.step(3), c), (vec![], vec![]));
    }

    #[test]
    fn an_npc_out_of_range_appears_on_approach_and_leaves_behind() {
        let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), mara_at(32, 55));
        let c = w.join();
        assert_eq!(views(&w.step_one(), c).0, vec![]);
        w.walk(c, 32, 45, false);
        assert_eq!(views(&w.step(14), c).0.len(), 1);
        w.walk(c, 32, 32, false);
        assert_eq!(views(&w.step(14), c).1, vec![MARA]);
    }
}
