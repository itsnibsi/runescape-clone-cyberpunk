//! The market's west corner is laid out on its street plan (`docs/world/market-town.md`, Phase B; `docs/plans/
//! 2026-12-21-phase-b-street-corner.md` step 2), checked against the shipped collision: a 6 m carriageway and a
//! footway beside it that stay walkable end to end, houses standing off the street on both sides, a market row on
//! the south edge with a walkable back zone, and a utility compound on the north footway. A change to the area that
//! blocks the street or puts the compound in the road fails here before anyone has to walk it.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use shared::collision::CollisionFlags;
use shared::content::Content;
use shared::coords::TileCoord;
use shared::map::WorldMap;
use std::path::PathBuf;

fn map() -> WorldMap {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    shared::map::load_maps(&root, &content.defs).unwrap()
}

fn blocked(map: &WorldMap, x: i32, y: i32) -> bool {
    map.collision
        .get(TileCoord::new(x, y, 0))
        .contains(CollisionFlags::BLOCKED)
}

/// Every tile of the run `x0..=x1` at row `y` is free to walk, or the first one that is not.
fn row_is_free(map: &WorldMap, y: i32, x0: i32, x1: i32) -> Result<(), i32> {
    (x0..=x1).find(|&x| blocked(map, x, y)).map_or(Ok(()), Err)
}

#[test]
fn the_carriageway_is_six_free_tiles_wide_end_to_end() {
    let m = map();
    for y in 22..=27 {
        assert_eq!(
            row_is_free(&m, y, 105, 140),
            Ok(()),
            "the carriageway is blocked at row y={y}"
        );
    }
}

#[test]
fn the_north_footway_stays_walkable_past_the_compound() {
    let m = map();
    // The kerb strip beside the road and the 1 m strip behind the compound are never blocked by it. (Wall props,
    // the lit sign, terminal and vending, stand against the frontage further east; the kerb strip carries the walk.)
    assert_eq!(row_is_free(&m, 29, 105, 135), Ok(()), "kerb-side footway");
    assert_eq!(
        row_is_free(&m, 33, 105, 119),
        Ok(()),
        "strip behind the compound"
    );
}

#[test]
fn houses_stand_off_the_street_on_both_sides() {
    let m = map();
    assert!(blocked(&m, 114, 15), "the west south-side house is solid");
    assert!(blocked(&m, 135, 15), "the east south-side house is solid");
    assert!(blocked(&m, 125, 38), "the north-side shop is solid");
    // Where the old south shop stood is street and market row now, not a wall.
    assert!(
        !blocked(&m, 123, 25),
        "the old south shop's tiles are street"
    );
}

#[test]
fn the_market_row_faces_the_street_with_a_walkable_back_zone() {
    let m = map();
    assert!(blocked(&m, 121, 20), "first stall");
    assert!(blocked(&m, 126, 20), "second stall");
    // Between the stalls, in front of them and behind them, people can walk.
    assert!(!blocked(&m, 124, 20), "the gap between the stalls");
    assert!(!blocked(&m, 122, 22), "the aisle in front of the stalls");
    assert_eq!(row_is_free(&m, 17, 119, 131), Ok(()), "back zone");
}

#[test]
fn the_compound_is_on_the_north_footway_not_in_the_road() {
    let m = map();
    assert!(
        blocked(&m, 114, 31),
        "the substation stands in the compound"
    );
    for y in 22..=28 {
        assert!(
            !blocked(&m, 114, y),
            "the road beside the compound at y={y}"
        );
    }
}
