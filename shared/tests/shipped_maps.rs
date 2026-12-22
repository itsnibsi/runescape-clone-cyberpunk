//! The shipped maps hang together: the places in them can be walked to, and every ladder and staircase lands somewhere.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use shared::collision::CollisionFlags;
use shared::content::Content;
use shared::coords::TileCoord;
use shared::map::{WorldMap, load_maps};
use shared::pathfinding::find_path;
use shared::reach::Footprint;
use std::path::PathBuf;

fn shipped() -> (Content, WorldMap) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let map = load_maps(&root, &content.defs).ok().unwrap();
    (content, map)
}

/// Walk from one stop to the next on a level, each leg short enough for one path search.
#[track_caller]
fn walk(map: &WorldMap, level: i16, mut from: TileCoord, stops: &[(i32, i32)]) {
    for &(x, y) in stops {
        let to = TileCoord::new(x, y, level);
        let path = find_path(&map.collision, from, to);
        assert!(path.reached, "no way from {from:?} to {to:?}");
        from = to;
    }
}

#[test]
fn the_places_east_of_the_junction_can_be_walked_to() {
    let (_, map) = shipped();
    // Legs short enough for one path search each, along the road, then through the estate's gate.
    let stops = [
        (70, 32),
        (110, 32),
        (150, 32),
        (196, 32), // out of the market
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
        (472, 20), // the commissary counter
        (479, 32),
        (540, 32), // the end of the road
    ];
    walk(&map, 0, map.spawn, &stops);
}

#[test]
fn the_rail_yard_and_the_archive_can_be_walked_through() {
    let (_, map) = shipped();
    // Under the wasteland: from the foot of the manhole ladder to the great hall, then to the Shunter's chamber.
    let ladder = TileCoord::new(206, 51, -1);
    walk(&map, -1, ladder, &[(185, 51), (160, 51)]);
    walk(&map, -1, ladder, &[(222, 51), (238, 51)]);
    // In at the clubhouse door to the foot of the stairs, and from their top to the filing cabinets.
    walk(&map, 0, TileCoord::new(479, 16, 0), &[(479, 10), (473, 4)]);
    walk(&map, 1, TileCoord::new(473, 8, 1), &[(478, 10)]);
}

#[test]
fn every_ladder_and_staircase_lands_on_open_ground() {
    let (content, map) = shipped();
    let mut climbs = 0;
    for placed in &map.objects {
        // As `scripts/server/objects/climbing.luau`: steps ahead of the anchor, and levels climbed.
        let def = &content.defs.objects[&placed.key];
        let turned = Footprint::of_object(def, placed.x, placed.y, placed.rot, placed.plane);
        let run = if placed.rot % 2 == 0 {
            turned.length
        } else {
            turned.width
        };
        let (steps, up) = match placed.key.as_str() {
            "object.ladder_up" => (-1, 1),
            "object.ladder_down" | "object.manhole" | "object.stairs_down" => (-1, -1),
            "object.stairs_up" => (run, 1),
            _ => continue,
        };
        let (dx, dy) = [(0, 1), (-1, 0), (0, -1), (1, 0)][usize::from(placed.rot % 4)];
        let to = TileCoord::new(
            placed.x + dx * steps,
            placed.y + dy * steps,
            placed.plane + up,
        );
        assert!(
            !map.collision.get(to).contains(CollisionFlags::BLOCKED),
            "{} at {}, {} on level {} lands on blocked {to:?}",
            placed.key,
            placed.x,
            placed.y,
            placed.plane
        );
        climbs += 1;
    }
    assert!(climbs >= 4, "only {climbs} climbs found");
}

#[test]
fn every_quest_marker_stands_on_the_map() {
    let (content, map) = shipped();
    for (key, quest) in &content.defs.quests {
        for &[x, y, level] in quest.steps.iter().flat_map(|s| &s.places) {
            let at = TileCoord::new(x, y, i16::try_from(level).unwrap());
            // The thing itself may block its tile (a cabinet, a ladder): it or a neighbour is open.
            let open = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| {
                    let near = TileCoord::new(x + dx, y + dy, i16::try_from(level).unwrap());
                    !map.collision.get(near).contains(CollisionFlags::BLOCKED)
                });
            assert!(open, "{key}: nothing to stand on at {at:?}");
        }
    }
}
