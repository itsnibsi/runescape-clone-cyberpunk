//! What the market's layout promises, checked against the shipped collision: a way through it from west to east, both
//! quays of the canal walkable, two footbridges that join them, and water that is only crossed on a bridge.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use shared::collision::CollisionFlags;
use shared::content::Content;
use shared::coords::TileCoord;
use shared::map::WorldMap;
use shared::pathfinding::find_path;
use std::path::PathBuf;

fn map() -> WorldMap {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    shared::map::load_maps(&root, &content.defs).unwrap()
}

fn walks(map: &WorldMap, from: (i32, i32), to: (i32, i32)) -> bool {
    let tile = |(x, y)| TileCoord::new(x, y, 0);
    find_path(&map.collision, tile(from), tile(to)).reached
}

#[test]
fn the_market_can_be_walked_from_end_to_end() {
    let map = map();
    assert!(walks(&map, (110, 32), (156, 21)), "west road to the square");
    assert!(
        walks(&map, (156, 21), (196, 32)),
        "the square to the east road"
    );
    assert!(walks(&map, (133, 32), (178, 32)), "along the bazaar lane");
}

#[test]
fn both_quays_and_both_bridges_can_be_walked() {
    let map = map();
    assert!(walks(&map, (133, 12), (185, 12)), "north quay");
    assert!(walks(&map, (133, 5), (185, 5)), "south quay");
    for x in [156, 182] {
        assert!(walks(&map, (x, 12), (x, 5)), "the bridge at x {x}");
        for y in 6..=10 {
            let deck = map.collision.get(TileCoord::new(x, y, 0));
            assert!(!deck.contains(CollisionFlags::BLOCKED), "deck {x}, {y}");
        }
    }
    let water = map.collision.get(TileCoord::new(137, 8, 0));
    assert!(
        water.contains(CollisionFlags::BLOCKED),
        "the canal is water"
    );
}
