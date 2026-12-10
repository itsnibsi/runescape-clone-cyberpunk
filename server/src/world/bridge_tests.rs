//! The canal bridges, checked against the shipped map.

use shared::content::Content;
use shared::coords::TileCoord;
use shared::pathfinding::find_path;
use std::path::PathBuf;

/// The west column of each crossing; a deck is three tiles wide.
const BRIDGES: [i32; 5] = [-32, 37, 128, 226, 300];

#[test]
fn every_bridge_takes_you_straight_over_the_canal() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
    for west in BRIDGES {
        let north = TileCoord::new(west + 1, 13, 0);
        let south = TileCoord::new(west + 1, 3, 0);
        let path = find_path(&map.collision, north, south);
        assert!(path.reached, "no way over at x {west}");
        // Straight over, not the long way round by another crossing.
        assert!(
            path.steps.len() <= 12,
            "x {west}: {} tiles",
            path.steps.len()
        );
    }
}
