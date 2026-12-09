//! The shipped maps hang together: the places in them can be walked to from where a character starts.

use shared::content::Content;
use shared::coords::TileCoord;
use shared::map::load_maps;
use shared::pathfinding::find_path;
use std::path::PathBuf;

#[test]
fn the_places_east_of_the_junction_can_be_walked_to() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let map = load_maps(&root, &content.defs).ok().unwrap();
    // Legs short enough for one path search each, along the road, then through the estate's gate.
    let stops = [
        (70, 32),
        (110, 32),
        (150, 32),
        (190, 32),
        (230, 32),
        (280, 32),
        (285, 53), // the cokeworks
        (285, 32),
        (330, 32),
        (380, 32),
        (417, 20), // the empty streets
        (440, 32),
        (479, 32),
        (479, 16), // Pleasant Acres, inside the gate
        (485, 20), // the teller's counter
        (479, 32),
        (540, 32), // the end of the road
    ];
    let mut from = map.spawn;
    for (x, y) in stops {
        let to = TileCoord::new(x, y, 0);
        let path = find_path(&map.collision, from, to);
        assert!(path.reached, "no way from {from:?} to {x}, {y}");
        from = to;
    }
}
