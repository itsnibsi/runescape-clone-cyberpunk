//! Scenarios may start at an anchor instead of a tile.

use crate::scenario::parse;
use shared::coords::TileCoord;

fn start_of(at: &str) -> Result<TileCoord, String> {
    parse(&format!("name = \"t\"\n[start]\nat = {at}\n"))?
        .start
        .at
        .tile()
}

#[test]
fn a_start_is_a_tile_or_an_anchor_name() {
    assert_eq!(start_of("[23, 31, 0]"), Ok(TileCoord::new(23, 31, 0)));
    let junction = shared::anchors::find("junction").unwrap().tile();
    assert_eq!(start_of("\"junction\""), Ok(junction));
    assert_eq!(start_of("\"junction.start\""), Ok(junction));
    assert!(start_of("\"nowhere\"").unwrap_err().contains("no anchor"));
}
