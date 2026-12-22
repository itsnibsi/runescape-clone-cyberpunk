//! A small content folder for the editor's tests, and the tests of entry edits and undo.

use super::*;
use crate::map::{NpcSpawn, Placement, file_name_of};
use crate::zones::{Zone, ZoneKind};
use proptest::prelude::*;
use tempfile::TempDir;

pub(super) const DEFS: &str = r#"
[object.crate]
name = "Crate"
examine = "x"
model = "crate.tscn"

[object.heap]
name = "Heap"
examine = "x"
model = "heap.tscn"
width = 2
length = 3

[object.desk]
model = "desk.tscn"
width = 2

[object.desk_left]
model = "desk.tscn"
width = 2
mirror_of = "object.desk"

[object.litter]
model = "litter.glb"
blocks_walk = false

[object.fence]
model = "fence.tscn"
shape = "wall"

[object.door]
model = "door.tscn"
shape = "wall"
blocks_walk = false

[npc.mara]
name = "Mara"
examine = "x"
model = "mara.tscn"

[npc.hauler]
name = "Hauler"
examine = "x"
model = "hauler.tscn"
size = 2

[object.ladder_up]
name = "Ladder"
examine = "x"
model = "ladder.tscn"
category = "levels"
options = ["Climb-up"]

[object.ladder_down]
name = "Hatch"
examine = "x"
model = "hatch.tscn"
category = "levels"
options = ["Climb-down"]

[item.scrip]
name = "Scrip"
examine = "x"

[var.stage]
type = "int"
default = 0
sync = true

[var.gate]
type = "int"
default = 0
sync = true
"#;

/// A square of dirt from edge to edge, at level 0, with whatever `extra` adds after its header.
pub(super) fn dirt(sx: i32, sy: i32, header: &str, extra: &str) -> String {
    let rows: String = (0..64)
        .map(|_| format!("  \"{}\",\n", "d".repeat(64)))
        .collect();
    format!(
        "# test\nversion = 2\nsquare = {{ x = {sx}, y = {sy} }}\n{header}\n[ground]\nrows = [\n{rows}]\n{extra}"
    )
}

pub(super) fn content(maps: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("data")).unwrap();
    fs::create_dir_all(dir.path().join("maps")).unwrap();
    fs::write(dir.path().join("data/t.toml"), DEFS).unwrap();
    for (name, text) in maps {
        fs::write(dir.path().join("maps").join(name), text).unwrap();
    }
    dir
}

/// Four squares of open ground about the origin, the spawn at (40, 40).
pub(super) fn four() -> TempDir {
    content(&[
        ("-1_-1.toml", &dirt(-1, -1, "", "")),
        ("-1_0.toml", &dirt(-1, 0, "", "")),
        ("0_-1.toml", &dirt(0, -1, "", "")),
        ("0_0.toml", &dirt(0, 0, "spawn = { x = 40, y = 40 }\n", "")),
    ])
}

pub(super) fn open(dir: &TempDir) -> Document {
    Document::open(dir.path()).unwrap()
}

pub(super) fn object(key: &str, x: i32, y: i32, rot: u8) -> Thing {
    Thing::Object(Placement {
        key: format!("object.{key}"),
        x,
        y,
        rot,
        nudge: (0, 0),
        yaw: 0,
        scale: 100,
        var: None,
        from: None,
        until: None,
        plane: 0,
    })
}

pub(super) fn npc(key: &str, x: i32, y: i32, route: &[(i32, i32)]) -> Thing {
    Thing::Npc(NpcSpawn {
        key: format!("npc.{key}"),
        x,
        y,
        wander: 0,
        route: route.to_vec(),
        var: None,
        from: None,
        until: None,
        plane: 0,
    })
}

pub(super) fn all_text(document: &Document) -> Vec<(Key, String)> {
    document
        .keys()
        .map(|k| (k, document.render(k).unwrap()))
        .collect()
}

pub(super) fn things(document: &Document) -> Vec<(u32, Thing)> {
    let mut all: Vec<_> = document.squares.values().flat_map(Square::things).collect();
    all.sort_by_key(|(uid, _)| *uid);
    all
}

#[test]
fn placing_and_undoing_gives_the_bytes_back() {
    let dir = four();
    let mut doc = open(&dir);
    let before = all_text(&doc);
    let delta = doc
        .place(&[object("heap", 5, 5, 1), npc("mara", -3, 7, &[(2, 7)])])
        .unwrap();
    assert_eq!(delta.added().count(), 2);
    assert_eq!(doc.dirty(), vec![(-1, 0, 0), (0, 0, 0)]);
    assert_eq!(doc.undo_label(), "Place 2 things");
    let back = doc.undo();
    assert_eq!(
        back.squares.iter().map(|s| s.removed.len()).sum::<usize>(),
        2
    );
    assert_eq!(all_text(&doc), before);
    assert!(doc.dirty().is_empty());
    assert_eq!(doc.redo().added().count(), 2);
    assert_eq!(doc.dirty().len(), 2);
}

#[test]
fn an_object_already_there_is_not_placed_again_and_a_wall_replaces() {
    let dir = four();
    let mut doc = open(&dir);
    doc.place(&[object("crate", 5, 5, 0)]).unwrap();
    assert!(doc.place(&[object("crate", 5, 5, 0)]).unwrap().is_empty());
    let wall = doc.place(&[object("fence", 8, 8, 0)]).unwrap();
    let wall = wall.added().next().unwrap();
    // The same edge, seen from the tile north of it.
    let door = doc.place(&[object("door", 8, 9, 2)]).unwrap();
    assert_eq!(door.squares[0].removed, vec![wall]);
    assert_eq!(doc.pick((8, 9), 0), door.added().collect::<Vec<_>>());
    assert_eq!(doc.pick((8, 8), 0), door.added().collect::<Vec<_>>());
    doc.undo();
    assert_eq!(doc.pick((8, 8), 0), vec![wall]);
}

#[test]
fn a_move_across_a_border_keeps_the_uid_and_undo_keeps_the_order() {
    let dir = four();
    let mut doc = open(&dir);
    let placed = doc
        .place(&[object("crate", 62, 1, 0), object("litter", 63, 1, 0)])
        .unwrap();
    let crate_uid = placed.added().next().unwrap();
    let before = all_text(&doc);
    let delta = doc.move_by(&[crate_uid], (-64, 0), 0).unwrap();
    assert_eq!(delta.squares.len(), 2);
    assert_eq!(delta.squares[0].at, (-1, 0, 0));
    assert_eq!(delta.squares[0].added, vec![crate_uid]);
    assert_eq!(delta.squares[1].removed, vec![crate_uid]);
    doc.undo();
    assert_eq!(all_text(&doc), before);
}

#[test]
fn a_move_off_the_map_changes_nothing() {
    let dir = four();
    let mut doc = open(&dir);
    let uid = doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let uid = uid.added().next().unwrap();
    let before = all_text(&doc);
    let error = doc.move_by(&[uid], (500, 0), 0).unwrap_err();
    assert!(error.0.contains("there is no square"), "{error}");
    assert_eq!(all_text(&doc), before);
    assert!(doc.move_by(&[uid], (1, 0), 1).is_err());
}

#[test]
fn an_open_step_is_one_undo_and_can_be_cancelled() {
    let dir = four();
    let mut doc = open(&dir);
    let before = all_text(&doc);
    doc.begin("Stroke");
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    doc.place(&[object("crate", 2, 1, 0)]).unwrap();
    doc.commit();
    assert_eq!(doc.undo_label(), "Stroke");
    doc.undo();
    assert_eq!(all_text(&doc), before);
    doc.begin("Drag");
    doc.place(&[object("crate", 3, 1, 0)]).unwrap();
    assert_eq!(doc.cancel().squares[0].removed.len(), 1);
    assert_eq!(all_text(&doc), before);
    assert_eq!(doc.undo_label(), "");
}

/// A turned 2 x 3 heap mirrored east-west takes another turn, whose anchor differs in both directions.
#[test]
fn a_mirrored_anchor_shifts_on_both_axes_when_the_turn_changes() {
    let dir = four();
    let doc = open(&dir);
    let defs = doc.defs();
    let heap = object("heap", 10, 10, 1);
    let flipped = Motion::FlipX(40).apply(&heap, defs);
    assert_eq!((flipped.rot(), flipped.tile()), (3, (29, 11)));
    let tiles = heap.tiles(defs);
    assert_eq!(
        flipped.tiles(defs),
        Tiles {
            x: 40 - tiles.x - tiles.width,
            ..tiles
        }
    );
    let flipped = Motion::FlipY(40).apply(&heap, defs);
    assert_eq!(
        flipped.tiles(defs),
        Tiles {
            y: 40 - tiles.y - tiles.length,
            ..tiles
        }
    );
}

/// A lopsided thing has a left-handed form: one mirror swaps to it, two bring the first back, turned about.
#[test]
fn the_mirror_swaps_an_object_for_its_other_hand() {
    let dir = four();
    let mut doc = open(&dir);
    assert!(doc.defs().is_flipped("object.desk_left") && !doc.defs().is_flipped("object.desk"));
    doc.set_mirror(Mirror {
        east_west: true,
        north_south: true,
        axis2: (40, 40),
    });
    let placed = doc.place(&[object("desk", 4, 4, 0)]).unwrap();
    let mut found: Vec<(String, u8)> = placed
        .added()
        .map(|uid| doc.get(uid).unwrap().1)
        .map(|t| (t.key().to_string(), t.rot()))
        .collect();
    found.sort();
    let expected = [("desk", 0), ("desk", 2), ("desk_left", 0), ("desk_left", 2)];
    let expected: Vec<_> = expected
        .iter()
        .map(|(key, rot)| (format!("object.{key}"), *rot))
        .collect();
    assert_eq!(found, expected);
    // Each knows the others as its twins, so what is done to one is done to all.
    let first: Vec<u32> = placed.added().take(1).collect();
    assert_eq!(doc.twins(&first).len(), 3);
    doc.erase(&first).unwrap();
    assert!(placed.added().all(|uid| doc.get(uid).is_none()));
}

#[test]
fn what_is_done_with_the_mirror_on_is_done_to_the_twin() {
    let dir = four();
    let mut doc = open(&dir);
    doc.set_mirror(Mirror {
        east_west: true,
        north_south: false,
        axis2: (21, 0),
    });
    let placed = doc.place(&[object("crate", 4, 4, 0)]).unwrap();
    let uids: Vec<u32> = placed.added().collect();
    assert_eq!(uids.len(), 2);
    assert_eq!(doc.get(uids[1]).unwrap().1.tile(), (16, 4));
    assert_eq!(doc.twins(&uids[..1]), vec![uids[1]]);
    // Its own twin: the middle column of an odd axis.
    let middle = doc.place(&[object("crate", 10, 4, 0)]).unwrap();
    assert_eq!(middle.added().count(), 1);
    doc.move_by(&uids[..1], (1, 2), 0).unwrap();
    assert_eq!(doc.get(uids[1]).unwrap().1.tile(), (15, 6));
    // Onto the mirror: one is enough.
    doc.move_by(&uids[..1], (5, 0), 0).unwrap();
    assert_eq!(doc.get(uids[0]).unwrap().1.tile(), (10, 6));
    assert!(doc.get(uids[1]).is_none());
    doc.undo();
    assert!(doc.get(uids[1]).is_some());
    doc.erase(&uids[..1]).unwrap();
    assert!(doc.get(uids[1]).is_none());
}

#[test]
fn problems_are_the_servers_and_follow_the_edits() {
    let dir = four();
    let mut doc = open(&dir);
    assert_eq!(doc.problems(), Vec::new());
    let delta = doc
        .place(&[object("heap", 62, 5, 0), object("crate", 63, 6, 0)])
        .unwrap();
    let last = delta.added().last().unwrap();
    let problems = doc.problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!((problems[0].code, problems[0].uid), ("overlap", Some(last)));
    assert_eq!(problems[0].square, Some((0, 0, 0)));
    assert_eq!(doc.save(false).error, "the maps have 1 errors");
    assert!(doc.save(true).ok);
    // The same words as the server would use on the saved files.
    let server = crate::map::load_maps(dir.path(), doc.defs()).err().unwrap();
    assert_eq!(server.len(), 1);
    assert!(server[0].to_string().contains("overlaps"), "{}", server[0]);
    doc.undo();
    assert_eq!(doc.problems(), Vec::new());
}

#[test]
fn save_writes_what_differs_and_never_over_someone_elses_work() {
    let dir = four();
    let recovery = TempDir::new().unwrap();
    let mut doc = open(&dir);
    doc.set_recovery_dir(recovery.path());
    let path = dir.path().join("maps/0_0.toml");
    let original = fs::read_to_string(&path).unwrap();
    assert_eq!(doc.save(false).written, Vec::<String>::new());
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    let report = doc.save(false);
    assert_eq!(report.written, vec!["maps/0_0.toml"]);
    assert!(doc.dirty().is_empty());
    assert_eq!(open(&dir).render((0, 0, 0)), doc.render((0, 0, 0)));

    fs::write(&path, &original).unwrap();
    assert_eq!(doc.changed_on_disk(), vec![(0, 0, 0)]);
    doc.place(&[object("crate", 2, 1, 0)]).unwrap();
    let refused = doc.save(true);
    assert!(!refused.ok);
    assert_eq!(refused.conflicts, vec!["maps/0_0.toml"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);

    let over = doc.save_over();
    assert!(over.ok, "{}", over.error);
    let backup = Path::new(&over.backup).join("maps/0_0.toml");
    assert_eq!(fs::read_to_string(backup).unwrap(), original);

    fs::write(&path, &original).unwrap();
    doc.place(&[object("crate", 3, 1, 0)]).unwrap();
    let ours = doc.render((0, 0, 0)).unwrap();
    let delta = doc.reload_from_disk(&[(0, 0, 0)]).unwrap();
    assert_eq!(delta.squares[0].removed.len(), 3);
    assert_eq!(doc.render((0, 0, 0)).unwrap(), original);
    assert_eq!(doc.undo_label(), "");
    assert!(doc.dirty().is_empty());
    let backup = Path::new(&delta.backup).join("maps/0_0.toml");
    assert_eq!(fs::read_to_string(backup).unwrap(), ours);
}

#[test]
fn the_zones_file_keeps_its_comments() {
    let dir = four();
    let text = "# Header.\n\n# The yard.\n[[zone]]\nkind = \"safe\"\nmin = [1, 2]\nmax = [3, 4]\n\n# The pier.\n[[zone]]\nkind = \"safe\"\nmin = [5, 6]\nmax = [7, 8]\n";
    fs::write(dir.path().join("zones.toml"), text).unwrap();
    let doc = open(&dir);
    assert_eq!(doc.zones().zones.len(), 2);
    assert_eq!(doc.zones().zones[1].0, "# The pier.\n");
    assert_eq!(doc.zones().write(), text);
    let crlf = text.replace('\n', "\r\n");
    assert_eq!(ZoneDoc::parse(&crlf).unwrap().write(), crlf);
    let shipped =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../content/zones.toml"))
            .unwrap();
    assert_eq!(ZoneDoc::parse(&shipped).unwrap().write(), shipped);
}

#[test]
fn check_place_says_what_would_be_wrong_and_nothing_else() {
    let dir = four();
    let mut doc = open(&dir);
    doc.place(&[object("heap", 5, 5, 0), object("fence", 20, 20, 0)])
        .unwrap();
    let why = doc.check_place(&[
        object("crate", 9, 9, 0),
        object("crate", 6, 6, 0),
        object("door", 20, 21, 2),
        object("crate", 900, 0, 0),
        npc("mara", 5, 5, &[]),
    ]);
    assert_eq!(why[0], "");
    assert!(why[1].contains("overlaps"), "{why:?}");
    assert_eq!(why[2], "");
    assert!(why[3].contains("no square"), "{why:?}");
    assert!(why[4].contains("blocked"), "{why:?}");
    let catalogue = doc.catalogue();
    assert_eq!(catalogue.len(), 12);
    let fence = catalogue.iter().find(|c| c.key == "object.fence").unwrap();
    assert_eq!((fence.name.as_str(), fence.wall), ("Fence", true));
}

#[test]
fn ground_height_walls_and_spawn_undo_to_the_same_bytes() {
    let dir = four();
    let mut doc = open(&dir);
    let before = all_text(&doc);
    doc.paint_ground(&[(0, 0), (-1, -1), (900, 900)], 0, 'w')
        .unwrap();
    assert_eq!(
        (doc.ground_at((0, 0), 0), doc.ground_at((-1, -1), 0)),
        ('w', 'w')
    );
    assert!(doc.paint_ground(&[(900, 900)], 0, 'g').is_err());
    assert!(doc.paint_ground(&[(1, 1)], 0, 'x').is_err());
    doc.fill_ground((10, 10), 0, 'g').unwrap();
    assert_eq!(
        (doc.ground_at((63, 63), 0), doc.ground_at((-64, -64), 0)),
        ('g', 'g')
    );
    assert_eq!(doc.ground_at((0, 0), 0), 'w');
    doc.paint_height(&[(4, 4)], HeightMode::Add, 6).unwrap();
    doc.paint_height(&[(4, 4)], HeightMode::Smooth, 0).unwrap();
    assert_eq!(doc.corner_height((4, 4)), 1);
    doc.paint_height(&[(4, 4)], HeightMode::Set, 0).unwrap();
    assert!(doc.square((0, 0, 0)).unwrap().map.heights.is_empty());
    assert!(doc.wall_line("object.crate", (0, 0), (3, 0), 0).is_err());
    assert!(doc.wall_line("object.fence", (0, 0), (3, 1), 0).is_err());
    let line = doc
        .wall_line("object.fence", (20, 20), (23, 20), 0)
        .unwrap();
    assert_eq!(line.added().count(), 3);
    // Drawn back over itself, the same edges are taken from the other side.
    let back = doc
        .wall_line("object.fence", (23, 20), (20, 20), 0)
        .unwrap();
    assert_eq!(
        (back.added().count(), back.squares[0].removed.len()),
        (3, 3)
    );
    let room = Tiles {
        x: 30,
        y: 30,
        width: 3,
        length: 2,
    };
    assert_eq!(
        doc.wall_room("object.door", room, 0)
            .unwrap()
            .added()
            .count(),
        10
    );
    doc.set_spawn((-5, -5)).unwrap();
    assert_eq!(doc.square((0, 0, 0)).unwrap().map.spawn, None);
    assert_eq!(doc.square((-1, -1, 0)).unwrap().map.spawn, Some((-5, -5)));
    while !doc.undo_label().is_empty() {
        doc.undo();
    }
    assert_eq!(all_text(&doc), before);
}

#[test]
fn squares_regions_and_zones_are_saved_and_undone() {
    let dir = four();
    let mut doc = open(&dir);
    let delta = doc.create_square((3, 3), 0).unwrap();
    assert_eq!(delta.squares[0].at, (3, 3, 0));
    assert!(doc.create_square((3, 3), 0).is_err());
    let area = Tiles {
        x: 3,
        y: 3,
        width: 2,
        length: 1,
    };
    assert_eq!(doc.create_region(area, 0, 'c').unwrap().squares.len(), 1);
    let zone = Zone {
        kind: ZoneKind::Safe,
        min: [1, 2],
        max: [3, 4],
    };
    assert!(doc.set_zone(None, Some(zone)).unwrap().zones);
    let report = doc.save(true);
    assert_eq!(
        report.written,
        vec!["maps/3_3.toml", "maps/4_3.toml", "zones.toml"]
    );
    let read = open(&dir);
    assert_eq!(read.zones().zones[0].1, zone);
    assert_eq!(read.ground_at((4 * 64, 3 * 64), 0), 'c');
    doc.undo();
    doc.undo();
    doc.undo();
    assert_eq!(doc.dirty(), vec![(3, 3, 0), (4, 3, 0)]);
    assert_eq!(doc.save(true).written.len(), 3);
    assert!(!dir.path().join("maps/3_3.toml").exists());
}

#[test]
fn a_clip_stamps_turned_and_mirrored() {
    let dir = four();
    let mut doc = open(&dir);
    doc.paint_ground(&[(10, 10)], 0, 'g').unwrap();
    let placed = doc
        .place(&[object("heap", 10, 10, 0), npc("mara", 12, 10, &[(12, 12)])])
        .unwrap();
    let uids: Vec<u32> = placed.added().collect();
    let none = Tiles {
        x: 0,
        y: 0,
        width: 0,
        length: 0,
    };
    let clip = doc.copy(&uids, none, 0, true);
    assert_eq!((clip.width, clip.length), (3, 3));
    assert_eq!(clip.ground, vec!["ddd", "ddd", "gdd"]);
    assert_eq!(clip.things[1].tile(), (2, 0));
    // Unturned at its own corner it is what is there.
    let there = doc.clip_entries(&clip, (10, 10), 0, 0);
    assert_eq!(there[1], doc.get(uids[1]).unwrap().1);
    for turns in 0..4 {
        for thing in doc.clip_entries(&clip, (0, 0), 0, turns) {
            let tiles = thing.tiles(doc.defs());
            assert!(tiles.x >= 0 && tiles.y >= 0, "{turns}: {thing:?}");
            assert!(
                tiles.x + tiles.width <= 3 && tiles.y + tiles.length <= 3,
                "{turns}: {thing:?}"
            );
        }
    }
    assert_eq!(doc.clip_entries(&clip, (0, 0), 0, 1)[1].tile(), (2, 2));
    doc.set_mirror(Mirror {
        east_west: true,
        north_south: false,
        axis2: (0, 0),
    });
    let stamped = doc.stamp(&clip, (30, 30), 0, 0).unwrap();
    assert_eq!(stamped.added().count(), 4);
    assert_eq!(
        (doc.ground_at((30, 30), 0), doc.ground_at((-31, 30), 0)),
        ('g', 'g')
    );
    let reflected = doc.reflect(&uids).unwrap();
    assert_eq!(reflected.added().count(), 2);
    assert!(doc.reflect(&uids).unwrap().is_empty());
}

#[test]
fn replacing_takes_off_looseness_the_new_piece_may_not_have() {
    let dir = four();
    let mut doc = open(&dir);
    let mut litter = object("litter", 3, 3, 0);
    if let Thing::Object(o) = &mut litter {
        o.yaw = 40;
    }
    doc.place(&[litter, object("litter", -3, 3, 0)]).unwrap();
    let delta = doc
        .replace_key("object.litter", "object.crate", &[])
        .unwrap();
    assert_eq!(delta.added().count(), 2);
    assert_eq!(doc.problems(), Vec::new());
    assert!(doc.replace_key("object.crate", "npc.mara", &[]).is_err());
}

fn when(mut thing: Thing, var: &str, from: Option<i32>, until: Option<i32>) -> Thing {
    let fields = match &mut thing {
        Thing::Object(o) => (&mut o.var, &mut o.from, &mut o.until),
        Thing::Npc(n) => (&mut n.var, &mut n.from, &mut n.until),
        Thing::Item(_) => return thing,
    };
    (*fields.0, *fields.1, *fields.2) = (Some(format!("var.{var}")), from, until);
    thing
}

#[test]
fn entries_that_are_never_there_together_may_share_a_spot() {
    let dir = four();
    let mut doc = open(&dir);
    let early = when(object("heap", 5, 5, 0), "stage", None, Some(2));
    let late = when(object("heap", 5, 5, 0), "stage", Some(2), None);
    assert_eq!(doc.place(&[early, late]).unwrap().added().count(), 2);
    let walls = [
        when(object("fence", 8, 8, 0), "stage", None, Some(1)),
        when(object("door", 8, 8, 0), "stage", Some(1), None),
    ];
    assert_eq!(doc.place(&walls).unwrap().added().count(), 2);
    assert_eq!(doc.problems(), Vec::new());
    assert!(doc.save(false).ok);
    let text = fs::read_to_string(dir.path().join("maps/0_0.toml")).unwrap();
    assert!(text.contains("var = \"var.stage\"\nuntil = 2\n"), "{text}");
    assert_eq!(open(&dir).render((0, 0, 0)), doc.render((0, 0, 0)));
    // The server reads them too.
    assert!(crate::map::load_maps(dir.path(), doc.defs()).is_ok());

    let other = when(object("heap", 6, 6, 0), "gate", None, None);
    let wrong = [
        other,
        when(npc("mara", 20, 20, &[]), "nothing", None, None),
        when(npc("mara", 21, 20, &[]), "stage", Some(3), Some(3)),
    ];
    let added: Vec<u32> = doc.place(&wrong).unwrap().added().collect();
    let codes: Vec<&str> = doc.problems().iter().map(|p| p.code).collect();
    for code in ["overlap", "unknown_var", "empty_range"] {
        assert!(codes.contains(&code), "{code}: {codes:?}");
    }
    let cleared = Fields {
        var: Some(None),
        from: Some(Some(1)),
        ..Fields::default()
    };
    doc.set_fields(added[1], &cleared).unwrap();
    assert!(doc.problems().iter().any(|p| p.code == "bound_without_var"));
}

#[test]
fn warnings_tell_of_dead_ends_and_walled_in_people() {
    let dir = four();
    let mut doc = open(&dir);
    let warned = |doc: &mut Document| -> Vec<&'static str> {
        let problems = doc.problems();
        assert!(
            problems.iter().all(|p| p.severity == Severity::Warning),
            "{problems:?}"
        );
        problems.iter().map(|p| p.code).collect()
    };
    // A shut room about someone.
    doc.place(&[npc("mara", 10, 10, &[])]).unwrap();
    assert_eq!(warned(&mut doc), Vec::<&str>::new());
    let room = Tiles {
        x: 9,
        y: 9,
        width: 3,
        length: 3,
    };
    doc.wall_room("object.fence", room, 0).unwrap();
    assert_eq!(warned(&mut doc), vec!["unreachable"]);
    doc.undo();
    // About the spawn: CI could not walk off.
    let room = Tiles {
        x: 39,
        y: 39,
        width: 3,
        length: 3,
    };
    doc.wall_room("object.fence", room, 0).unwrap();
    assert!(warned(&mut doc).contains(&"smoke_walk"));
    doc.undo();
    // A ladder with no hatch above it, and no floor to come out on.
    let up = doc.place(&[object("ladder_up", 20, 20, 0)]).unwrap();
    let up = up.added().next().unwrap();
    assert_eq!(warned(&mut doc), vec!["blocked_arrival", "no_partner"]);
    doc.create_region(
        Tiles {
            x: 0,
            y: 0,
            width: 1,
            length: 1,
        },
        1,
        'c',
    )
    .unwrap();
    assert_eq!(warned(&mut doc), vec!["no_partner"]);
    let mut hatch = object("ladder_down", 20, 20, 0);
    hatch.set_level(1);
    // Someone upstairs, who can only be reached by the ladder.
    let mut upstairs = npc("mara", 30, 30, &[]);
    upstairs.set_level(1);
    doc.place(&[hatch, upstairs]).unwrap();
    assert_eq!(warned(&mut doc), Vec::<&str>::new());
    doc.erase(&[up]).unwrap();
    assert!(warned(&mut doc).contains(&"unreachable"));
}

#[test]
fn a_hand_laid_file_is_flagged_until_saved() {
    let dir = four();
    let text = dirt(0, 0, "spawn = { x = 40, y = 40 }\n", "# a note\n");
    fs::write(dir.path().join("maps/0_0.toml"), text).unwrap();
    let mut doc = open(&dir);
    assert_eq!(doc.problems()[0].code, "not_canonical");
    doc.place(&[object("crate", 1, 1, 0)]).unwrap();
    assert!(doc.save(false).ok);
    assert_eq!(doc.problems(), Vec::new());
}

#[derive(Clone, Debug)]
pub(super) enum Op {
    Place(u8, i32, i32, u8),
    Erase(usize),
    Move(usize, i32, i32),
    Turn(usize, i32, i32, i32),
    Set(usize, u8, i16),
    Mirror(bool, bool, i32, i32),
    Paint(i32, i32, u8),
    Fill(i32, i32, u8),
    Raise(i32, i32, i16),
    Walls(i32, i32, i32, bool),
    Spawn(i32, i32),
    Square(i32, i32),
    Zone(i32, i32),
    Stamp(usize, i32, i32, i32),
    Begin,
    Commit,
}

pub(super) fn any_thing(which: u8, x: i32, y: i32, rot: u8) -> Thing {
    let item = || {
        Thing::Item(crate::map::ItemSpawn {
            key: "item.scrip".into(),
            x,
            y,
            plane: 0,
        })
    };
    match which % 7 {
        0 => object("crate", x, y, rot),
        1 => object("heap", x, y, rot),
        2 => object("fence", x, y, rot),
        3 => object("door", x, y, rot),
        4 => npc("mara", x, y, &[(x + 2, y)]),
        5 => npc("hauler", x, y, &[]),
        _ => item(),
    }
}

fn surface(n: u8) -> char {
    SURFACES
        .chars()
        .nth(usize::from(n) % SURFACES.len())
        .unwrap()
}

/// Apply one random edit; a refused one is as good as none.
pub(super) fn perform(doc: &mut Document, op: &Op) {
    let pick = |doc: &Document, n: usize| {
        let all = things(doc);
        (!all.is_empty()).then(|| all[n % all.len()].0)
    };
    match *op {
        Op::Place(which, x, y, rot) => drop(doc.place(&[any_thing(which, x, y, rot)])),
        Op::Erase(n) => drop(pick(doc, n).map(|u| doc.erase(&[u]))),
        Op::Move(n, x, y) => drop(pick(doc, n).map(|u| doc.move_by(&[u], (x, y), 0))),
        Op::Turn(n, turns, px, py) => {
            drop(pick(doc, n).map(|u| doc.rotate(&[u], turns, (px, py))));
        }
        Op::Set(n, rot, yaw) => {
            let fields = Fields {
                rot: Some(rot),
                yaw: Some(yaw),
                ..Fields::default()
            };
            drop(pick(doc, n).map(|u| doc.set_fields(u, &fields)));
        }
        Op::Mirror(east_west, north_south, x, y) => doc.set_mirror(Mirror {
            east_west,
            north_south,
            axis2: (x, y),
        }),
        Op::Paint(x, y, s) => drop(doc.paint_ground(&[(x, y), (x + 1, y)], 0, surface(s))),
        Op::Fill(x, y, s) => drop(doc.fill_ground((x, y), 0, surface(s))),
        Op::Raise(x, y, by) => drop(doc.paint_height(&[(x, y)], HeightMode::Add, by)),
        Op::Walls(x, y, length, up) => {
            let to = if up { (x, y + length) } else { (x + length, y) };
            drop(doc.wall_line("object.fence", (x, y), to, 0));
        }
        Op::Spawn(x, y) => drop(doc.set_spawn((x, y))),
        Op::Square(x, y) => drop(doc.create_square((x, y), 0)),
        Op::Zone(x, y) => {
            let zone = Zone {
                kind: ZoneKind::Safe,
                min: [x, y],
                max: [x + 3, y + 3],
            };
            drop(doc.set_zone(None, Some(zone)));
        }
        Op::Stamp(n, x, y, turns) => {
            if let Some(uid) = pick(doc, n) {
                let none = Tiles {
                    x: 0,
                    y: 0,
                    width: 0,
                    length: 0,
                };
                let clip = doc.copy(&[uid], none, 0, true);
                drop(doc.stamp(&clip, (x, y), 0, turns));
            }
        }
        Op::Begin => doc.begin("Stroke"),
        Op::Commit => doc.commit(),
    }
}

pub(super) fn entry_op() -> impl Strategy<Value = Op> {
    let tile = -60..60i32;
    prop_oneof![
        4 => (0..7u8, tile.clone(), tile, 0..4u8).prop_map(|(w, x, y, r)| Op::Place(w, x, y, r)),
        1 => any::<usize>().prop_map(Op::Erase),
        2 => (any::<usize>(), -70..70i32, -70..70i32).prop_map(|(n, x, y)| Op::Move(n, x, y)),
        1 => (any::<usize>(), -3..5i32, -40..40i32, -40..40i32)
            .prop_map(|(n, t, x, y)| Op::Turn(n, t, x, y)),
        1 => (any::<usize>(), 0..4u8, -20..20i16).prop_map(|(n, r, y)| Op::Set(n, r, y)),
        1 => (any::<bool>(), any::<bool>(), -20..20i32, -20..20i32)
            .prop_map(|(a, b, x, y)| Op::Mirror(a, b, x, y)),
        2 => (-70..70i32, -70..70i32, 0..6u8).prop_map(|(x, y, s)| Op::Paint(x, y, s)),
        1 => (-60..60i32, -60..60i32, 0..6u8).prop_map(|(x, y, s)| Op::Fill(x, y, s)),
        2 => (-70..70i32, -70..70i32, -5..6i16).prop_map(|(x, y, by)| Op::Raise(x, y, by)),
        1 => (-60..60i32, -60..60i32, -6..6i32, any::<bool>())
            .prop_map(|(x, y, l, up)| Op::Walls(x, y, l, up)),
        1 => (-60..60i32, -60..60i32).prop_map(|(x, y)| Op::Spawn(x, y)),
        1 => (-2..3i32, -2..3i32).prop_map(|(x, y)| Op::Square(x, y)),
        1 => (-20..20i32, -20..20i32).prop_map(|(x, y)| Op::Zone(x, y)),
        1 => (any::<usize>(), -60..60i32, -60..60i32, 0..4i32)
            .prop_map(|(n, x, y, t)| Op::Stamp(n, x, y, t)),
        1 => Just(Op::Begin),
        1 => Just(Op::Commit),
    ]
}

/// Undoing everything gives the files back byte for byte, redoing gives the edited document back, and what would be
/// saved reads back as what the document holds.
pub(super) fn holds_up(ops: &[Op]) -> Result<(), TestCaseError> {
    let dir = four();
    let mut doc = open(&dir);
    let before = all_text(&doc);
    for op in ops {
        perform(&mut doc, op);
    }
    while doc.depth > 0 {
        doc.commit();
    }
    let after = all_text(&doc);
    let maps: Vec<_> = doc.squares.values().map(|s| s.map.clone()).collect();
    for (map, (key, text)) in maps.iter().zip(&after) {
        let name = file_name_of(key.0, key.1, key.2);
        let read = crate::map::parse(&name, text);
        prop_assert_eq!(read.as_ref(), Ok(map));
    }
    let mut steps = 0;
    while !doc.undo_label().is_empty() {
        doc.undo();
        steps += 1;
    }
    prop_assert_eq!(&all_text(&doc), &before);
    prop_assert!(doc.dirty().is_empty());
    for _ in 0..steps {
        doc.redo();
    }
    prop_assert_eq!(&all_text(&doc), &after);
    prop_assert_eq!(doc.home.len(), things(&doc).len());
    // What counts as unsaved is what differs from the disk, wherever the edits were.
    let saved = |key: &Key| {
        before
            .iter()
            .find(|(at, _)| at == key)
            .map(|(_, text)| text)
    };
    let unsaved = |(key, text): &&(Key, String)| saved(key) != Some(text);
    let differs: Vec<Key> = after.iter().filter(unsaved).map(|(key, _)| *key).collect();
    prop_assert_eq!(doc.dirty(), differs);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn any_edits_undo_to_the_same_bytes(ops in prop::collection::vec(entry_op(), 0..40)) {
        holds_up(&ops)?;
    }

    /// Mirroring twice is identity, and a mirrored footprint is the reflected tile set.
    #[test]
    fn mirroring_is_its_own_inverse(which in 0..7u8, x in -30..30i32, y in -30..30i32, rot in 0..4u8, axis in -40..40i32) {
        let dir = four();
        let doc = open(&dir);
        let thing = any_thing(which, x, y, rot);
        for (motion, flip_x) in [(Motion::FlipX(axis), true), (Motion::FlipY(axis), false)] {
            let image = motion.apply(&thing, doc.defs());
            prop_assert_eq!(&motion.apply(&image, doc.defs()), &thing);
            let (a, b) = (thing.tiles(doc.defs()), image.tiles(doc.defs()));
            for x in -80..80 {
                for y in -80..80 {
                    let there = if flip_x { b.contains(axis - x - 1, y) } else { b.contains(x, axis - y - 1) };
                    prop_assert_eq!(a.contains(x, y), there);
                }
            }
        }
    }

    #[test]
    fn four_turns_are_identity(which in 0..7u8, x in -30..30i32, y in -30..30i32, rot in 0..4u8, px in -40..40i32, py in -40..40i32) {
        let dir = four();
        let doc = open(&dir);
        let thing = any_thing(which, x, y, rot);
        let motion = Motion::about((px, py));
        let turned = (0..4).fold(thing.clone(), |t, _| motion.apply(&t, doc.defs()));
        prop_assert_eq!(turned, thing);
    }
}
