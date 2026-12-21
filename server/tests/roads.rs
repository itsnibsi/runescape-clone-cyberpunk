//! Roads in the shipped maps are crossed at their zebra crossings and nowhere else (the City's arcade street today;
//! add each road with crossings here, whatever region it is in).
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use shared::content::Content;
use shared::coords::TileCoord;
use shared::pathfinding::find_path;
use std::path::PathBuf;

#[test]
fn the_arcade_street_is_crossed_only_at_its_zebras() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).unwrap();
    // The street behind the north arcade is y 91 to 97; its crossings are round x 978 and 1076.
    let zebra = |x: i32| (975..=981).contains(&x) || (1073..=1079).contains(&x);
    let road = |t: &TileCoord| (91..=97).contains(&t.y);
    for x in [990, 1060] {
        let path = find_path(
            &map.collision,
            TileCoord::new(x, 86, 0),
            TileCoord::new(x, 102, 0),
        );
        assert!(path.reached, "no way across from x {x}");
        for tile in path.steps.iter().filter(|t| road(t)) {
            assert!(zebra(tile.x), "crossed away from a zebra at {tile:?}");
        }
    }
}
