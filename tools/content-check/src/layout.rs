//! Layout lint: what a civil engineer or a town planner would check on the built maps, in numbers. Findings are
//! `ERROR` (cannot be right: fix it) or `warn` (look at it: it may be on purpose). `content-check --layout [--area x0,y0,x1,y1]`.

use crate::diag::{Category, Diagnostic};
use shared::collision::CollisionFlags;
use shared::content::Defs;
use shared::coords::{Direction, TileCoord};
use shared::map::{HEIGHT_STEP_METRES, WorldMap, read_squares};
use shared::numeric::sat_i32;
use shared::reach::Footprint;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::Path;

const SIZE: i32 = 64;
/// A walkable tile whose corners differ by this many steps (a quarter metre each) or more is a steep walk.
const STEEP_STEPS: i32 = 3;
/// Rail and tram track wants to be gentle: most a track may climb in one tile (a metre), in metres. Trams manage about
/// 10 %, heavy rail far less.
const TRACK_GRADE_M: f32 = 0.10;
/// A one-tile-wide corridor this many tiles long is a pinch.
const PINCH_RUN: usize = 5;

type Area = Option<(i32, i32, i32, i32)>;

pub fn parse_area(text: &str) -> Result<(i32, i32, i32, i32), String> {
    let n: Vec<i32> = text
        .split(',')
        .map(|p| p.trim().parse::<i32>())
        .collect::<Result<_, _>>()
        .map_err(|_| format!("--area wants x0,y0,x1,y1, got {text:?}"))?;
    match n[..] {
        [x0, y0, x1, y1] => Ok((x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1))),
        _ => Err(format!("--area wants x0,y0,x1,y1, got {text:?}")),
    }
}

fn inside(area: Area, x: i32, y: i32) -> bool {
    area.is_none_or(|(x0, y0, x1, y1)| (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
}

struct Ground {
    /// Surface letter per ground tile (level 0).
    letters: HashMap<(i32, i32), char>,
    /// Height in steps of a tile's south-west corner.
    corners: HashMap<(i32, i32), i32>,
}

impl Ground {
    fn corner(&self, x: i32, y: i32) -> i32 {
        self.corners.get(&(x, y)).copied().unwrap_or(0)
    }
    fn steps(&self, x: i32, y: i32) -> i32 {
        let h = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| self.corner(x + dx, y + dy));
        h.iter().fold(h[0], |a, &b| a.max(b)) - h.iter().fold(h[0], |a, &b| a.min(b))
    }
    fn mean_metres(&self, x: i32, y: i32) -> f32 {
        let h = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| self.corner(x + dx, y + dy));
        f32::from(i16::try_from(h.iter().sum::<i32>()).unwrap_or(i16::MAX)) / 4.0
            * HEIGHT_STEP_METRES
    }
}

fn read_ground(root: &Path) -> Result<Ground, Vec<Diagnostic>> {
    let squares = read_squares(root).map_err(crate::diag::from_errors)?;
    let mut ground = Ground {
        letters: HashMap::new(),
        corners: HashMap::new(),
    };
    for sq in squares.iter().filter(|s| s.level == 0) {
        let (west, south) = (sq.square.0 * SIZE, sq.square.1 * SIZE);
        for (r, row) in sq.rows.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                ground
                    .letters
                    .insert((west + sat_i32(c), south + SIZE - 1 - sat_i32(r)), ch);
            }
        }
        for (r, row) in sq.heights.iter().enumerate() {
            for (c, h) in row.iter().enumerate().filter(|(_, h)| **h != 0) {
                ground.corners.insert(
                    (west + sat_i32(c), south + SIZE - 1 - sat_i32(r)),
                    i32::from(*h),
                );
            }
        }
    }
    Ok(ground)
}

fn is_lamp(key: &str, category: &str) -> bool {
    category == "lights"
        || ["lamp", "lantern", "bulbs", "floodlight", "last_light"]
            .iter()
            .any(|w| key.contains(w))
}

fn blocked(map: &WorldMap, x: i32, y: i32) -> bool {
    map.collision
        .get(TileCoord::new(x, y, 0))
        .contains(CollisionFlags::BLOCKED)
}

struct Report {
    errors: Vec<Diagnostic>,
    lines: Vec<String>,
}

impl Report {
    fn error(&mut self, key: &str, x: i32, y: i32, text: String) {
        self.errors.push(
            Diagnostic::new(Category::World, text)
                .for_key(key)
                .at_tile(x, y, 0),
        );
    }
    fn warn(&mut self, text: String) {
        self.lines.push(format!("warn  {text}"));
    }
    fn section(&mut self, title: &str) {
        self.lines.push(format!("-- {title}"));
    }
}

/// Group tiles into 8-connected patches; returns (count, bounding box) per patch, biggest first.
fn patches(tiles: &HashSet<(i32, i32)>) -> Vec<(usize, (i32, i32, i32, i32))> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let mut sorted: Vec<_> = tiles.iter().copied().collect();
    sorted.sort_unstable();
    for start in sorted {
        if !seen.insert(start) {
            continue;
        }
        let mut queue = VecDeque::from([start]);
        let (mut n, mut bb) = (0, (start.0, start.1, start.0, start.1));
        while let Some((x, y)) = queue.pop_front() {
            n += 1;
            bb = (bb.0.min(x), bb.1.min(y), bb.2.max(x), bb.3.max(y));
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let next = (x + dx, y + dy);
                if tiles.contains(&next) && seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        out.push((n, bb));
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.0));
    out
}

fn bbox_text(bb: (i32, i32, i32, i32)) -> String {
    format!("({},{})..({},{})", bb.0, bb.1, bb.2, bb.3)
}

pub fn run(
    root: &Path,
    map: &WorldMap,
    defs: &Defs,
    area: Area,
) -> Result<Vec<String>, Vec<Diagnostic>> {
    let ground = read_ground(root)?;
    let mut r = Report {
        errors: Vec::new(),
        lines: Vec::new(),
    };
    let ground_objects: Vec<_> = map
        .objects
        .iter()
        .filter(|o| o.plane == 0 && defs.objects.contains_key(&o.key))
        .collect();

    // ---- Placement sanity: duplicates, ground under things.
    r.section("placement");
    let mut seen_at: HashMap<(&str, i32, i32, u8), usize> = HashMap::new();
    for o in &ground_objects {
        *seen_at.entry((&o.key, o.x, o.y, o.rot)).or_default() += 1;
    }
    for ((key, x, y, _), n) in &seen_at {
        if *n > 1 && inside(area, *x, *y) {
            r.error(
                key,
                *x,
                *y,
                format!("{n} copies of {key} stand on the same tile and way round"),
            );
        }
    }
    let mut footprints: Vec<(usize, Footprint)> = Vec::new();
    for (i, o) in ground_objects.iter().enumerate() {
        let def = &defs.objects[&o.key];
        let fp = Footprint::of_object(def, o.x, o.y, o.rot, 0);
        footprints.push((i, fp));
        if !inside(area, fp.x, fp.y) || def.opening || def.category == "levels" {
            continue;
        }
        let bridging = o.key.contains("bridge")
            || o.key.contains("pier")
            || o.key.contains("dock")
            || o.key.contains("jetty");
        for dx in 0..fp.width {
            for dy in 0..fp.length {
                let at = (fp.x + dx, fp.y + dy);
                match ground.letters.get(&at) {
                    None | Some('.') if def.blocks_walk => {
                        r.error(
                            &o.key,
                            o.x,
                            o.y,
                            format!("{} stands on no ground at ({}, {})", o.key, at.0, at.1),
                        );
                    }
                    Some('w') if def.blocks_walk && !bridging && def.category != "rail" => {
                        r.error(
                            &o.key,
                            o.x,
                            o.y,
                            format!("{} stands in water at ({}, {})", o.key, at.0, at.1),
                        );
                    }
                    _ => continue,
                }
                break;
            }
        }
    }
    // Blocking footprints that overlap: two solid things in one tile.
    let mut cell: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, fp) in &footprints {
        let def = &defs.objects[&ground_objects[*i].key];
        if !def.blocks_walk || def.shape == shared::content::ObjectShape::Wall || def.opening {
            continue;
        }
        for dx in 0..fp.width {
            for dy in 0..fp.length {
                cell.entry((fp.x + dx, fp.y + dy)).or_default().push(*i);
            }
        }
    }
    let mut pairs: BTreeMap<(String, String), Vec<(i32, i32)>> = BTreeMap::new();
    for ((x, y), list) in &cell {
        if list.len() > 1 && inside(area, *x, *y) {
            let mut keys: Vec<String> = list
                .iter()
                .map(|i| ground_objects[*i].key.clone())
                .collect();
            keys.sort();
            pairs
                .entry((keys[0].clone(), keys[1].clone()))
                .or_default()
                .push((*x, *y));
        }
    }
    for ((a, b), mut tiles) in pairs {
        tiles.sort_unstable();
        r.warn(format!(
            "{a} overlaps {b} on {} tile(s), first at {:?}",
            tiles.len(),
            tiles[0]
        ));
    }
    for n in map
        .npcs
        .iter()
        .filter(|n| n.plane == 0 && inside(area, n.x, n.y))
    {
        let wet = ground.letters.get(&(n.x, n.y)) == Some(&'w');
        if blocked(map, n.x, n.y) && !wet {
            r.error(
                &n.key,
                n.x,
                n.y,
                format!("{} is placed on a blocked tile ({}, {})", n.key, n.x, n.y),
            );
        }
    }

    // ---- Earthworks: slopes and track grade.
    r.section("earthworks");
    let steep: HashSet<(i32, i32)> = ground
        .letters
        .iter()
        .filter(|((x, y), ch)| **ch != 'w' && **ch != '.' && inside(area, *x, *y))
        .filter(|((x, y), _)| !blocked(map, *x, *y) && ground.steps(*x, *y) >= STEEP_STEPS)
        .map(|(p, _)| *p)
        .collect();
    for (n, bb) in patches(&steep).into_iter().take(12) {
        let max = steep
            .iter()
            .filter(|p| p.0 >= bb.0 && p.0 <= bb.2 && p.1 >= bb.1 && p.1 <= bb.3)
            .map(|p| ground.steps(p.0, p.1))
            .max()
            .unwrap_or(0);
        r.warn(format!(
            "steep walk: {n} tile(s) over {bb}, up to {:.2} m a tile",
            f32::from(i16::try_from(max).unwrap_or(i16::MAX)) * HEIGHT_STEP_METRES,
            bb = bbox_text(bb)
        ));
    }
    let rail_tiles: HashSet<(i32, i32)> = footprints
        .iter()
        .filter(|(i, _)| {
            let key: &str = &ground_objects[*i].key;
            key == "object.rail"
                || key == "object.line_rail"
                || key.starts_with("object.line_track")
        })
        .flat_map(|(_, fp)| {
            (0..fp.width).flat_map(move |dx| (0..fp.length).map(move |dy| (fp.x + dx, fp.y + dy)))
        })
        .collect();
    let mut grade_hits = HashSet::new();
    for &(x, y) in &rail_tiles {
        if !inside(area, x, y) {
            continue;
        }
        for (nx, ny) in [(x + 1, y), (x, y + 1)] {
            if rail_tiles.contains(&(nx, ny)) {
                let d = (ground.mean_metres(nx, ny) - ground.mean_metres(x, y)).abs();
                if d > TRACK_GRADE_M + 1e-4 {
                    grade_hits.insert((x, y));
                }
            }
        }
    }
    for (n, bb) in patches(&grade_hits).into_iter().take(8) {
        r.warn(format!(
            "track steeper than {TRACK_GRADE_M} m a tile: {n} tile(s) over {}",
            bbox_text(bb)
        ));
    }
    r.lines.push(format!(
        "      {} steep walkable tiles, {} track tiles ({} over grade)",
        steep.len(),
        rail_tiles.len(),
        grade_hits.len()
    ));

    // ---- Access: what is walled off, what is in reach, where the corridors pinch.
    r.section("access");
    let reached = crate::world::reachable(map, defs);
    let walkable_all: HashSet<(i32, i32)> = ground
        .letters
        .iter()
        .filter(|((x, y), ch)| {
            **ch != '.' && **ch != 'w' && inside(area, *x, *y) && !blocked(map, *x, *y)
        })
        .map(|(p, _)| *p)
        .collect();
    let pockets: HashSet<(i32, i32)> = walkable_all
        .iter()
        .filter(|(x, y)| !reached.contains(&TileCoord::new(*x, *y, 0)))
        .copied()
        .collect();
    // 4-connected components of unreachable ground, with what stands in them.
    let mut shown = 0;
    for (n, bb) in patches(&pockets) {
        if n < 6 || shown >= 15 {
            break;
        }
        let within = |x: i32, y: i32| (bb.0..=bb.2).contains(&x) && (bb.1..=bb.3).contains(&y);
        // Groves ringed by trees are scenery; a pocket matters when something to use or someone stands in it.
        let things = map
            .objects
            .iter()
            .filter(|o| o.plane == 0 && within(o.x, o.y))
            .filter(|o| {
                defs.objects
                    .get(&o.key)
                    .is_some_and(|d| !d.options.is_empty())
            })
            .count();
        let npcs = map
            .npcs
            .iter()
            .filter(|o| o.plane == 0 && within(o.x, o.y))
            .count();
        if things + npcs == 0 {
            continue;
        }
        r.warn(format!("walled-off ground: {n} tile(s) over {} with {things} usable object(s) and {npcs} npc(s)", bbox_text(bb)));
        shown += 1;
    }
    // Buildings with no walkable, reachable ground on any side.
    for (i, fp) in &footprints {
        let o = ground_objects[*i];
        let def = &defs.objects[&o.key];
        if def.category != "buildings" || o.key.contains("grey_") || !inside(area, fp.x, fp.y) {
            continue;
        }
        let mut open = 0;
        for dx in -1..=fp.width {
            for dy in -1..=fp.length {
                let edge = (dx == -1 || dx == fp.width) != (dy == -1 || dy == fp.length);
                if edge && reached.contains(&TileCoord::new(fp.x + dx, fp.y + dy, 0)) {
                    open += 1;
                }
            }
        }
        if open == 0 {
            r.warn(format!(
                "{} at ({}, {}) has no reachable ground on any side",
                o.key, o.x, o.y
            ));
        }
    }
    // Things people use should have room for a crowd: at least three reachable tiles touching them.
    for (i, fp) in &footprints {
        let o = ground_objects[*i];
        let def = &defs.objects[&o.key];
        if def.options.is_empty()
            || !def.blocks_walk
            || o.key.contains("grey_")
            || !inside(area, fp.x, fp.y)
        {
            continue;
        }
        let mut room = 0;
        for dx in -1..=fp.width {
            for dy in -1..=fp.length {
                let ring = dx == -1 || dx == fp.width || dy == -1 || dy == fp.length;
                if ring && reached.contains(&TileCoord::new(fp.x + dx, fp.y + dy, 0)) {
                    room += 1;
                }
            }
        }
        if room < 3 {
            r.warn(format!(
                "{} at ({}, {}) has room for {room} on its sides: a queue of one",
                o.key, o.x, o.y
            ));
        }
    }
    // One-tile corridors on reachable ground.
    let shut = |x: i32, y: i32| !reached.contains(&TileCoord::new(x, y, 0));
    let mut pinch_runs: Vec<(usize, (i32, i32), &str)> = Vec::new();
    let mut ew = HashSet::<(i32, i32)>::new();
    let mut ns = HashSet::<(i32, i32)>::new();
    for t in reached
        .iter()
        .filter(|t| t.plane == 0 && inside(area, t.x, t.y))
    {
        let (x, y) = (t.x, t.y);
        if shut(x - 1, y) && shut(x + 1, y) && !shut(x, y - 1) && !shut(x, y + 1) {
            ns.insert((x, y)); // walls east and west: a corridor running north-south
        }
        if shut(x, y - 1) && shut(x, y + 1) && !shut(x - 1, y) && !shut(x + 1, y) {
            ew.insert((x, y));
        }
    }
    for (set, name, step) in [(&ns, "north-south", (0, 1)), (&ew, "east-west", (1, 0))] {
        let mut starts: Vec<_> = set
            .iter()
            .filter(|(x, y)| !set.contains(&(x - step.0, y - step.1)))
            .copied()
            .collect();
        starts.sort_unstable();
        for s in starts {
            let mut len = 0;
            while set.contains(&(s.0 + step.0 * sat_i32(len), s.1 + step.1 * sat_i32(len))) {
                len += 1;
            }
            if len >= PINCH_RUN {
                pinch_runs.push((len, s, name));
            }
        }
    }
    pinch_runs.sort_by_key(|p| std::cmp::Reverse(p.0));
    for (len, s, name) in pinch_runs.iter().take(15) {
        r.warn(format!(
            "one-tile {name} corridor, {len} long, from ({}, {})",
            s.0, s.1
        ));
    }
    if pinch_runs.len() > 15 {
        r.lines.push(format!(
            "      ... and {} more corridors",
            pinch_runs.len() - 15
        ));
    }

    // ---- Lighting: the street lamps.
    r.section("lights");
    let lamps: Vec<(i32, i32, &str)> = ground_objects
        .iter()
        .filter(|o| is_lamp(&o.key, &defs.objects[&o.key].category) && inside(area, o.x, o.y))
        .map(|o| (o.x, o.y, o.key.as_str()))
        .collect();
    for (i, a) in lamps.iter().enumerate() {
        for b in lamps.iter().skip(i + 1) {
            if a.2 == b.2 && (a.0 - b.0).abs().max((a.1 - b.1).abs()) <= 1 {
                r.warn(format!(
                    "lamps {} and {} are within a tile of each other at ({}, {})",
                    a.2, b.2, a.0, a.1
                ));
            }
        }
    }
    // Reachable ground more than 22 tiles from any lamp, grouped, inside the area only when an area is given.
    if area.is_some() {
        let dark: HashSet<(i32, i32)> = reached
            .iter()
            .filter(|t| t.plane == 0 && inside(area, t.x, t.y))
            .filter(|t| {
                lamps
                    .iter()
                    .all(|l| (l.0 - t.x).abs().max((l.1 - t.y).abs()) > 12)
            })
            .map(|t| (t.x, t.y))
            .collect();
        for (n, bb) in patches(&dark).into_iter().take(5) {
            r.warn(format!(
                "{n} walkable tile(s) more than 12 from any lamp, over {}",
                bbox_text(bb)
            ));
        }
    }

    // ---- A plan sheet of the area, when it is small enough to read.
    if let Some((x0, y0, x1, y1)) = area.filter(|a| a.2 - a.0 < 100 && a.3 - a.1 < 80) {
        r.section("plan sheet (north up; # solid, ~ water, . walk, , walled off, ^ steep, = track, L lamp, o usable, n npc)");
        let mut marks: HashMap<(i32, i32), char> = HashMap::new();
        for (i, fp) in &footprints {
            let def = &defs.objects[&ground_objects[*i].key];
            let ch = if def.category == "lights" {
                'L'
            } else if !def.options.is_empty() {
                'o'
            } else {
                continue;
            };
            for dx in 0..fp.width {
                for dy in 0..fp.length {
                    marks.insert((fp.x + dx, fp.y + dy), ch);
                }
            }
        }
        for n in map.npcs.iter().filter(|n| n.plane == 0) {
            marks.insert((n.x, n.y), 'n');
        }
        r.lines.push(format!("      x {x0}..{x1}"));
        for y in (y0..=y1).rev() {
            let row: String = (x0..=x1)
                .map(|x| {
                    if let Some(c) = marks.get(&(x, y)) {
                        return *c;
                    }
                    match ground.letters.get(&(x, y)) {
                        None | Some('.') => ' ',
                        Some('w') => '~',
                        _ if rail_tiles.contains(&(x, y)) => '=',
                        _ if blocked(map, x, y) => '#',
                        _ if ground.steps(x, y) >= STEEP_STEPS => '^',
                        _ if reached.contains(&TileCoord::new(x, y, 0)) => '.',
                        _ => ',',
                    }
                })
                .collect();
            r.lines.push(format!("{y:5} {row}"));
        }
    }

    let counts = format!(
        "layout: {} objects, {} lamps, {} track tiles, {} reachable tiles; {} error(s)",
        ground_objects.len(),
        lamps.len(),
        rail_tiles.len(),
        reached.iter().filter(|t| t.plane == 0).count(),
        r.errors.len()
    );
    if !r.errors.is_empty() {
        for line in &r.lines {
            println!("{line}");
        }
        return Err(r.errors);
    }
    let _ = Direction::ALL;
    r.lines.push(counts);
    Ok(r.lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_is_ordered_and_checked() {
        assert_eq!(parse_area("10, 5,-2,0"), Ok((-2, 0, 10, 5)));
        assert!(parse_area("1,2,3").is_err());
        assert!(parse_area("a,b,c,d").is_err());
    }

    #[test]
    fn patches_join_diagonals_and_sort_by_size() {
        let tiles: HashSet<(i32, i32)> = [(0, 0), (1, 1), (2, 2), (10, 10)].into_iter().collect();
        let found = patches(&tiles);
        assert_eq!(found[0], (3, (0, 0, 2, 2)));
        assert_eq!(found[1], (1, (10, 10, 10, 10)));
    }
}
