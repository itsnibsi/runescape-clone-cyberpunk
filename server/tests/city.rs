//! The City district's streets, as the shipped maps have them: the guard rails let you cross its main roads at the
//! zebra crossings and nowhere else.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use shared::content::Content;
use shared::coords::TileCoord;
use shared::pathfinding::find_path;
use std::path::PathBuf;

#[test]
fn founders_road_is_crossed_only_at_its_zebras() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).unwrap();
    // Founders Road is y 39 to 52; its crossings are at x 952..=954 and 964..=966.
    let zebra = |x: i32| (952..=954).contains(&x) || (964..=966).contains(&x);
    let road = |t: &TileCoord| (39..=52).contains(&t.y);
    for x in [940, 980] {
        let path = find_path(
            &map.collision,
            TileCoord::new(x, 54, 0),
            TileCoord::new(x, 37, 0),
        );
        assert!(path.reached, "no way across from x {x}");
        for tile in path.steps.iter().filter(|t| road(t)) {
            // Cistern Street (x 956..=962) is a road of its own, railed at its sides.
            assert!(zebra(tile.x), "crossed away from a zebra at {tile:?}");
        }
    }
}
