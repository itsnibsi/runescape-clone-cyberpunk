//! Exported maps (`<content>/maps/<sx>_<sy>.toml`, one per map square) and the collision they imply. The server,
//! `content-check` and the client read them through here. See `docs/design/maps.md`.

use crate::collision::{CollisionFlags, CollisionMap};
use crate::constants::MAP_SQUARE_SIZE;
use crate::content::{ContentError, Defs, ErrorKind, ObjectDef, ObjectShape};
use crate::coords::TileCoord;
use crate::numeric::sat_i32;
use crate::pathfinding::find_path;
use crate::reach::{Footprint, in_reach};
use crate::stages::Stages;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Version of the export format the loader reads.
pub(crate) const FORMAT_VERSION: u32 = 2;
/// Furthest a square may be from the origin, so tile sums cannot overflow.
pub(crate) const SQUARE_LIMIT: i32 = 1 << 14;
const SIZE: i32 = MAP_SQUARE_SIZE;
pub const MAX_WANDER: u8 = 16;
/// How many metres one step of height is.
pub const HEIGHT_STEP_METRES: f32 = 0.25;
/// The most a tile's corners may differ, in steps, for it to be walked on: a metre across a metre.
pub const MAX_SLOPE_STEPS: i32 = 4;

/// Every map, merged into what the server needs.
pub struct WorldMap {
    /// With everything in it that is there at any stage: what NPCs keep clear of.
    pub collision: CollisionMap,
    /// What blocks the way at each stage of a character's progress.
    pub stages: Stages,
    pub spawn: TileCoord,
    pub squares: usize,
    /// Every placed object and NPC spawn, across all squares.
    pub objects: Vec<Placement>,
    pub npcs: Vec<NpcSpawn>,
    pub items: Vec<ItemSpawn>,
    /// Equal on two machines when their maps, object and NPC definitions agree.
    pub fingerprint: u64,
}

/// One map square (`content/maps/*.toml`, the source of the world).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapSquare {
    pub square: (i32, i32),
    /// 0 is the ground; below ground is negative, upper floors positive.
    pub level: i16,
    pub spawn: Option<(i32, i32)>,
    /// 64 rows of 64 surface letters, northernmost first; `.` is no ground.
    pub rows: Vec<String>,
    /// The height in steps of the south-west corner of every tile, 64 rows of 64 like `rows`; empty where the square
    /// is flat. Only the ground level has them.
    pub heights: Vec<Vec<i16>>,
    /// Anchored in this square; coordinates are world tiles.
    pub objects: Vec<Placement>,
    pub npcs: Vec<NpcSpawn>,
    pub items: Vec<ItemSpawn>,
}

/// An item that lies here and comes back after being picked up.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemSpawn {
    pub key: String,
    pub x: i32,
    pub y: i32,
    /// The level of the square it is in.
    #[serde(skip)]
    pub plane: i16,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub key: String,
    pub x: i32,
    pub y: i32,
    /// Quarter turns counter-clockwise.
    pub rot: u8,
    /// How far the model is drawn from where it stands, in centimetres east and north. Looks only, like `yaw` and
    /// `scale`: what is blocked and where it is used from stay on the tiles.
    #[serde(default)]
    pub nudge: (i16, i16),
    /// Degrees counter-clockwise on top of `rot`.
    #[serde(default)]
    pub yaw: i16,
    /// Size in percent of the model's own.
    #[serde(default = "full_size")]
    pub scale: u16,
    /// The entry is there, for each player, while this var of theirs is `>= from` and `< until`
    /// (`docs/design/maps.md`, "Appears when").
    #[serde(default)]
    pub var: Option<String>,
    #[serde(default)]
    pub from: Option<i32>,
    #[serde(default)]
    pub until: Option<i32>,
    /// The level of the square it is in.
    #[serde(skip)]
    pub plane: i16,
}

fn full_size() -> u16 {
    100
}

/// How loosely an object may be drawn: each nudge in centimetres either way, the turn in degrees either way, and the
/// size in percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LooseLimits {
    pub nudge: u16,
    pub yaw: u16,
    pub scale_min: u16,
    pub scale_max: u16,
}

/// What blocks has to go on looking as if it fills the tiles it blocks, or people walk into air and through walls.
pub fn loose_limits(def: &ObjectDef) -> LooseLimits {
    let (nudge, yaw, scale_min, scale_max) = if def.shape == ObjectShape::Wall {
        (0, 0, 100, 100)
    } else {
        match (
            def.blocks_walk,
            u32::from(def.width) * u32::from(def.length),
        ) {
            (false, _) => (50, 45, 50, 200),
            (true, 1) => (25, 45, 80, 125),
            (true, 2..=12) => (20, 15, 90, 115),
            (true, _) => (15, 6, 95, 105),
        }
    };
    LooseLimits {
        nudge,
        yaw,
        scale_min,
        scale_max,
    }
}

/// Why this placement may not be drawn as loosely as it asks.
pub(crate) fn too_loose(object: &Placement, def: &ObjectDef) -> Option<String> {
    let loose = object.nudge != (0, 0) || object.yaw != 0 || object.scale != 100;
    if !loose {
        return None;
    }
    if def.shape == ObjectShape::Wall {
        return Some("a wall stays on its edge: no nudge, yaw or scale".into());
    }
    let LooseLimits {
        nudge,
        yaw,
        scale_min,
        scale_max,
    } = loose_limits(def);
    let off = object
        .nudge
        .0
        .unsigned_abs()
        .max(object.nudge.1.unsigned_abs());
    if off > nudge {
        return Some(format!(
            "nudged {off} cm; this can be nudged {nudge} at most"
        ));
    }
    if object.yaw.unsigned_abs() > yaw {
        return Some(format!(
            "turned {} degrees; this can be turned {yaw} at most",
            object.yaw
        ));
    }
    if !(scale_min..=scale_max).contains(&object.scale) {
        return Some(format!(
            "scale {}; this can be {scale_min} to {scale_max}",
            object.scale
        ));
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NpcSpawn {
    pub key: String,
    pub x: i32,
    pub y: i32,
    /// Strolls at random up to this many tiles from where it stands; 0 stays put.
    #[serde(default)]
    pub wander: u8,
    /// Or walks to these tiles in turn, round and round.
    #[serde(default)]
    pub route: Vec<(i32, i32)>,
    /// The entry is there, for each player, while this var of theirs is `>= from` and `< until`
    /// (`docs/design/maps.md`, "Appears when").
    #[serde(default)]
    pub var: Option<String>,
    #[serde(default)]
    pub from: Option<i32>,
    #[serde(default)]
    pub until: Option<i32>,
    /// The level of the square it is in.
    #[serde(skip)]
    pub plane: i16,
}

/// When a conditional entry is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Condition<'a> {
    pub var: Option<&'a str>,
    pub from: Option<i32>,
    pub until: Option<i32>,
}

impl<'a> Condition<'a> {
    /// Whether there is a value at which both are there. Different vars are taken to be independent.
    pub fn coexists(&self, other: &Condition<'_>) -> bool {
        if self.var.is_none() || self.var != other.var {
            return true;
        }
        let apart = |until: Option<i32>, from: Option<i32>| {
            until.zip(from).is_some_and(|(until, from)| until <= from)
        };
        !apart(self.until, other.from) && !apart(other.until, self.from)
    }

    /// An object's own condition, or else the one its definition's `cleared_by` amounts to.
    pub fn of_object(object: &'a Placement, def: &'a ObjectDef) -> Condition<'a> {
        let own = object.condition();
        match &def.cleared_by {
            Some(var) if own.var.is_none() => Condition {
                var: Some(var),
                from: None,
                until: Some(1),
            },
            _ => own,
        }
    }

    /// What is wrong with it in itself.
    fn problem(&self, defs: &Defs) -> Option<(&'static str, String)> {
        let Some(var) = self.var else {
            return (self.from.is_some() || self.until.is_some())
                .then(|| ("bound_without_var", "from and until need a var".to_string()));
        };
        if !defs.vars.contains_key(var) {
            return Some(("unknown_var", format!("unknown var {var:?}")));
        }
        if !defs.vars[var].sync {
            let message = format!("{var} must be sync = true, or the client could not follow it");
            return Some(("unsynced_var", message));
        }
        self.from
            .zip(self.until)
            .filter(|(from, until)| from >= until)
            .map(|_| ("empty_range", "from must be below until".to_string()))
    }
}

impl Placement {
    pub fn condition(&self) -> Condition<'_> {
        Condition {
            var: self.var.as_deref(),
            from: self.from,
            until: self.until,
        }
    }
}

impl NpcSpawn {
    pub fn condition(&self) -> Condition<'_> {
        Condition {
            var: self.var.as_deref(),
            from: self.from,
            until: self.until,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MapFile {
    version: u32,
    square: SquareId,
    spawn: Option<Tile>,
    ground: Ground,
    heights: Option<Heights>,
    #[serde(default, rename = "object")]
    objects: Vec<Placement>,
    #[serde(default, rename = "npc")]
    npcs: Vec<NpcSpawn>,
    #[serde(default, rename = "item")]
    items: Vec<ItemSpawn>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct SquareId {
    x: i32,
    y: i32,
    #[serde(default)]
    level: i16,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tile {
    x: i32,
    y: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ground {
    rows: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Heights {
    rows: Vec<Vec<i16>>,
}

/// Which tiles of the squares looked at have ground, and what each starts as. One grid per square that has any.
#[derive(Default)]
pub(crate) struct Floor(BTreeMap<(i32, i32, i16), Grid>);

/// What each tile of one square starts as; `None` where it has no ground.
type Grid = Box<[Option<CollisionFlags>]>;

/// Where a tile is in its square's grid.
fn cell(x: i32, y: i32) -> usize {
    // Both remainders are in 0..64, so this cannot fail.
    usize::try_from(y.rem_euclid(SIZE) * SIZE + x.rem_euclid(SIZE)).unwrap_or(0)
}

impl Floor {
    fn add(&mut self, map: &MapSquare) {
        let mut grid = vec![None; cell(SIZE - 1, SIZE - 1) + 1].into_boxed_slice();
        let mut any = false;
        for (dy, row) in map.rows.iter().rev().enumerate().take(64) {
            for (dx, surface) in row.chars().enumerate().take(64) {
                let flags = match surface {
                    '.' => continue,
                    'w' => CollisionFlags::BLOCKED | CollisionFlags::WATER,
                    _ => CollisionFlags::EMPTY,
                };
                grid[cell(sat_i32(dx), sat_i32(dy))] = Some(flags);
                any = true;
            }
        }
        if any {
            self.0.insert((map.square.0, map.square.1, map.level), grid);
        }
    }

    pub(crate) fn get(&self, x: i32, y: i32, level: i16) -> Option<CollisionFlags> {
        let grid = self
            .0
            .get(&(x.div_euclid(SIZE), y.div_euclid(SIZE), level))?;
        grid[cell(x, y)]
    }

    /// Every ground tile as `(x, y, level, flags)`.
    fn tiles(&self) -> impl Iterator<Item = (i32, i32, i16, CollisionFlags)> + '_ {
        self.0.iter().flat_map(|(&(sx, sy, level), grid)| {
            (0..SIZE).flat_map(move |dy| {
                (0..SIZE).filter_map(move |dx| {
                    let (x, y) = (sx * SIZE + dx, sy * SIZE + dy);
                    grid[cell(x, y)].map(|flags| (x, y, level, flags))
                })
            })
        })
    }
}

/// Parse every `*.toml` under `content_root/maps`. This checks each file on its own, not the content keys.
pub fn read_squares(content_root: &Path) -> Result<Vec<MapSquare>, Vec<ContentError>> {
    let mut errors = Vec::new();
    let squares = read_files(content_root, &mut errors);
    if errors.is_empty() {
        Ok(squares.into_iter().map(|f| f.square).collect())
    } else {
        Err(errors)
    }
}

/// What kind of thing in a square a [`Finding`] is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryKind {
    Object,
    Npc,
    Item,
}

/// One thing wrong with the maps: what [`load_maps`] says, and where it is for the editor to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// A stable short name for the rule.
    pub code: &'static str,
    /// `maps/<name>`, or `maps` for what is wrong with them as a whole.
    pub file: String,
    pub key: Option<String>,
    pub message: String,
    /// `(sx, sy, level)`.
    pub square: Option<(i32, i32, i16)>,
    pub tile: Option<(i32, i32)>,
    /// Which entry of the square: its kind and place in that list.
    pub entry: Option<(EntryKind, usize)>,
}

impl Finding {
    pub fn to_error(&self) -> ContentError {
        error(&self.file, self.key.as_deref(), self.message.clone())
    }

    pub(crate) fn about_maps(code: &'static str, message: impl Into<String>) -> Finding {
        Finding {
            code,
            file: "maps".into(),
            key: None,
            message: message.into(),
            square: None,
            tile: None,
            entry: None,
        }
    }
}

/// The square a file holds, for building a [`Finding`].
struct At<'a> {
    label: &'a str,
    map: &'a MapSquare,
}

impl At<'_> {
    fn find(
        &self,
        code: &'static str,
        key: Option<&str>,
        entry: Option<(EntryKind, usize)>,
        tile: (i32, i32),
        message: impl Into<String>,
    ) -> Finding {
        Finding {
            code,
            file: self.label.to_string(),
            key: key.map(str::to_string),
            message: message.into(),
            square: Some((self.map.square.0, self.map.square.1, self.map.level)),
            tile: Some(tile),
            entry,
        }
    }
}

/// The collision some squares imply and everything wrong with them.
pub(crate) struct Checked {
    pub collision: CollisionMap,
    pub stages: Stages,
    pub findings: Vec<Finding>,
}

/// Check `files` (each a label and its square, in file name order) together. `spawn` is the square that holds the
/// world's one player spawn, the first in name order, whether or not it is among `files`.
pub(crate) fn check(
    files: &[(&str, &MapSquare)],
    defs: &Defs,
    spawn: Option<(i32, i32, i16)>,
) -> Checked {
    let mut findings = Vec::new();

    // All ground first: footprints may reach into a neighbouring square.
    let mut ground = Floor::default();
    for (_, map) in files {
        ground.add(map);
    }
    let mut collision = collision_of(&ground);
    let conditional = |map: &MapSquare| {
        let cleared = |o: &Placement| {
            defs.objects
                .get(&o.key)
                .is_some_and(|d| d.cleared_by.is_some())
        };
        map.objects.iter().any(|o| o.var.is_some() || cleared(o))
            || map.npcs.iter().any(|n| n.var.is_some())
    };
    // Most maps have nothing conditional in them, and then one collision does for everyone.
    let mut stages = files
        .iter()
        .any(|f| conditional(f.1))
        .then(|| Stages::new(collision.clone()));

    let mut filled = Filled::new();
    for &(label, map) in files {
        add_objects(
            &At { label, map },
            defs,
            &ground,
            &mut collision,
            stages.as_mut(),
            &mut filled,
            &mut findings,
        );
    }

    for tile in too_steep(files, defs, &ground, &mut findings) {
        collision.add(tile, CollisionFlags::BLOCKED);
        if let Some(stages) = &mut stages {
            stages.block(None, tile, CollisionFlags::BLOCKED);
        }
    }
    let conditions = files.iter().flat_map(|f| &f.1.npcs);
    for condition in conditions.map(NpcSpawn::condition) {
        if let Some(stages) = &mut stages {
            stages.note(&condition);
        }
    }
    let stages = stages.unwrap_or_else(|| Stages::new(collision.clone()));
    // Someone who is only there at some stage has to get by what can be there with them, not everything.
    let beside = stages.beside_maps();

    let blocked = |collision: &CollisionMap, x, y, level| {
        collision
            .get(TileCoord::new(x, y, level))
            .contains(CollisionFlags::BLOCKED)
    };
    for &(label, map) in files {
        let at = At { label, map };
        if let Some((x, y)) = map.spawn {
            if spawn != Some((map.square.0, map.square.1, map.level)) {
                let message = "more than one player spawn";
                findings.push(at.find("spawn_count", None, None, (x, y), message));
            } else if blocked(&collision, x, y, map.level) {
                let message = "the player spawn is on a blocked tile";
                findings.push(at.find("blocked_spawn", None, None, (x, y), message));
            }
        }
        for (index, npc) in map.npcs.iter().enumerate() {
            let entry = Some((EntryKind::Npc, index));
            let mut fail = |code, message: String| {
                findings.push(at.find(code, Some(&npc.key), entry, (npc.x, npc.y), message));
            };
            let Some(def) = defs.npcs.get(&npc.key) else {
                fail("unknown_key", "unknown npc".into());
                continue;
            };
            if let Some((code, message)) = npc.condition().problem(defs) {
                fail(code, message);
            }
            let when = stages.index_of(&npc.condition());
            let collision = when.map_or(&collision, |when| &*beside[when]);
            if def.in_water {
                if let Some(problem) = water_problem(collision, npc, def.size) {
                    fail("water_npc", problem);
                }
            } else if blocked(collision, npc.x, npc.y, npc.plane) {
                fail("blocked_npc", "stands on a blocked tile".into());
            } else if let Some(problem) = movement_problem(collision, npc) {
                fail("bad_movement", problem);
            }
        }
        for (index, item) in map.items.iter().enumerate() {
            let problem = if !defs.items.contains_key(&item.key) {
                Some(("unknown_key", "unknown item"))
            } else if blocked(&collision, item.x, item.y, item.plane) {
                Some(("blocked_item", "lies on a blocked tile"))
            } else {
                None
            };
            if let Some((code, message)) = problem {
                let entry = Some((EntryKind::Item, index));
                findings.push(at.find(code, Some(&item.key), entry, (item.x, item.y), message));
            }
        }
    }
    if spawn.is_none() && !files.is_empty() {
        findings.push(Finding::about_maps(
            "spawn_count",
            "no player spawn in any map",
        ));
    }

    Checked {
        collision,
        stages,
        findings,
    }
}

/// Load every map and check it against the definitions, reporting all problems at once.
pub fn load_maps(content_root: &Path, defs: &Defs) -> Result<WorldMap, Vec<ContentError>> {
    let mut errors = Vec::new();
    let files = read_files(content_root, &mut errors);
    let named: Vec<(&str, &MapSquare)> = files
        .iter()
        .map(|f| (f.label.as_str(), &f.square))
        .collect();
    let first = files.iter().map(|f| &f.square).find(|s| s.spawn.is_some());
    let spawn_square = first.map(|s| (s.square.0, s.square.1, s.level));
    let spawn = first.and_then(|s| s.spawn.map(|(x, y)| TileCoord::new(x, y, s.level)));
    let checked = check(&named, defs, spawn_square);
    errors.extend(checked.findings.iter().map(Finding::to_error));

    match spawn {
        Some(spawn) if errors.is_empty() => Ok(WorldMap {
            collision: checked.collision,
            stages: checked.stages,
            spawn,
            squares: files.len(),
            objects: files
                .iter()
                .flat_map(|f| f.square.objects.clone())
                .collect(),
            npcs: files.iter().flat_map(|f| f.square.npcs.clone()).collect(),
            items: files.iter().flat_map(|f| f.square.items.clone()).collect(),
            fingerprint: fingerprint(&files, defs),
        }),
        _ => Err(errors),
    }
}

/// Why something in the water cannot be where this spawn says, if it cannot. Its route stops are the other places it
/// may be moved to; each must be water that can be reached from the bank.
fn water_problem(collision: &CollisionMap, npc: &NpcSpawn, size: u8) -> Option<String> {
    if npc.wander > 0 {
        return Some("something in the water does not wander".into());
    }
    for &(x, y) in std::iter::once(&(npc.x, npc.y)).chain(&npc.route) {
        if !collision
            .get(TileCoord::new(x, y, npc.plane))
            .contains(CollisionFlags::WATER)
        {
            return Some(format!("stands in water, and {x}, {y} is not"));
        }
        let footprint = Footprint {
            x,
            y,
            width: size.into(),
            length: size.into(),
            plane: npc.plane,
        };
        let reach = i32::from(size);
        let banked = (x - 1..=x + reach).any(|bx| {
            (y - 1..=y + reach).any(|by| {
                let from = TileCoord::new(bx, by, npc.plane);
                !collision.get(from).contains(CollisionFlags::BLOCKED)
                    && in_reach(collision, from, &footprint, false)
            })
        });
        if !banked {
            return Some(format!("no bank to reach {x}, {y} from"));
        }
    }
    None
}

/// Why this spawn's wandering or route cannot be walked, if it cannot.
fn movement_problem(collision: &CollisionMap, npc: &NpcSpawn) -> Option<String> {
    if npc.wander > 0 && !npc.route.is_empty() {
        return Some("wander or a route, not both".into());
    }
    if npc.wander > MAX_WANDER {
        return Some(format!("wander is at most {MAX_WANDER}"));
    }
    let tile = |&(x, y): &(i32, i32)| TileCoord::new(x, y, npc.plane);
    for stop in &npc.route {
        if collision.get(tile(stop)).contains(CollisionFlags::BLOCKED) {
            return Some(format!(
                "route stop {}, {} is on a blocked tile",
                stop.0, stop.1
            ));
        }
    }
    // From the spawn to the first stop, between stops, and from the last back to the first.
    let home = (npc.x, npc.y);
    let legs = std::iter::once(&home)
        .chain(&npc.route)
        .zip(npc.route.iter().chain(npc.route.first()));
    for (from, to) in legs {
        if !find_path(collision, tile(from), tile(to)).reached {
            return Some(format!("no way to route stop {}, {}", to.0, to.1));
        }
    }
    None
}

/// FNV-1a over the map files (ignoring carriage returns) and the object and NPC definitions. It only has to spot a
/// difference between honest copies, not resist tampering.
fn fingerprint(files: &[Loaded], defs: &Defs) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |text: &str| {
        for byte in text.bytes().filter(|&b| b != b'\r').chain([0]) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for file in files {
        eat(&file.label);
        eat(&file.text);
    }
    for (key, def) in &defs.objects {
        eat(key);
        eat(&format!("{def:?}"));
    }
    for (key, def) in &defs.npcs {
        eat(key);
        eat(&format!("{def:?}"));
    }
    hash
}

fn error(file: &str, key: Option<&str>, message: impl Into<String>) -> ContentError {
    ContentError::new(ErrorKind::Map, file, key, message)
}

struct Loaded {
    label: String,
    text: String,
    square: MapSquare,
}

/// The good map files in name order; problems go to `errors`.
fn read_files(content_root: &Path, errors: &mut Vec<ContentError>) -> Vec<Loaded> {
    let dir = content_root.join("maps");
    let entries = match fs::read_dir(&dir).and_then(|d| d.collect::<Result<Vec<_>, _>>()) {
        Ok(entries) => entries,
        Err(e) => {
            let message = format!("no maps: cannot read directory {}: {e}", dir.display());
            errors.push(error("maps", None, message));
            return Vec::new();
        }
    };
    let mut paths: Vec<_> = entries.into_iter().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|e| e == "toml"));
    paths.sort();
    if paths.is_empty() {
        errors.push(error("maps", None, "no maps (export them from the editor)"));
    }
    let mut files = Vec::new();
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let label = format!("maps/{name}");
        let parsed = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read: {e}"))
            .and_then(|text| parse(&name, &text).map(|square| (text, square)));
        match parsed {
            Ok((text, square)) => files.push(Loaded {
                label,
                text,
                square,
            }),
            Err(message) => errors.push(error(&label, None, message)),
        }
    }
    files
}

pub(crate) fn parse(file_name: &str, text: &str) -> Result<MapSquare, String> {
    let file: MapFile = toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    if file.version != FORMAT_VERSION {
        return Err(format!("unsupported version {}", file.version));
    }
    let (sx, sy) = (file.square.x, file.square.y);
    let range = -SQUARE_LIMIT..=SQUARE_LIMIT;
    if !range.contains(&sx) || !range.contains(&sy) {
        return Err("square is out of range".into());
    }
    let level = file.square.level;
    if file_name != file_name_of(sx, sy, level) {
        return Err(format!(
            "square {sx}, {sy} at level {level} does not match the file name"
        ));
    }
    let rows = &file.ground.rows;
    if rows.len() != SIZE as usize || rows.iter().any(|r| r.chars().count() != SIZE as usize) {
        return Err("ground must be 64 rows of 64".into());
    }
    if let Some(other) = rows
        .iter()
        .flat_map(|r| r.chars())
        .find(|c| !".dgcmapw".contains(*c))
    {
        return Err(format!("unknown surface {other:?}"));
    }
    let heights = file
        .heights
        .as_ref()
        .map(|h| h.rows.clone())
        .unwrap_or_default();
    if !heights.is_empty() {
        if level != 0 {
            return Err("only the ground level has heights".into());
        }
        if heights.len() != SIZE as usize || heights.iter().any(|r| r.len() != SIZE as usize) {
            return Err("heights must be 64 rows of 64".into());
        }
    }
    let spawn = file.spawn.map(|t| (t.x, t.y));
    let outside = |x: i32, y: i32| (x.div_euclid(SIZE), y.div_euclid(SIZE)) != (sx, sy);
    let stray = spawn
        .into_iter()
        .chain(file.objects.iter().map(|o| (o.x, o.y)))
        .chain(file.npcs.iter().map(|n| (n.x, n.y)))
        .chain(file.items.iter().map(|i| (i.x, i.y)))
        .find(|&(x, y)| outside(x, y));
    if let Some((x, y)) = stray {
        return Err(format!("{x}, {y} is outside this square"));
    }
    let mut file = file;
    file.objects.iter_mut().for_each(|o| o.plane = level);
    file.npcs.iter_mut().for_each(|n| n.plane = level);
    file.items.iter_mut().for_each(|i| i.plane = level);
    Ok(MapSquare {
        square: (sx, sy),
        level,
        spawn,
        rows: file.ground.rows,
        heights,
        objects: file.objects,
        npcs: file.npcs,
        items: file.items,
    })
}

/// `<sx>_<sy>.toml` for the ground level, `<sx>_<sy>.L<level>.toml` for any other.
pub fn file_name_of(sx: i32, sy: i32, level: i16) -> String {
    if level == 0 {
        format!("{sx}_{sy}.toml")
    } else {
        format!("{sx}_{sy}.L{level}.toml")
    }
}

/// The heights of the squares that are not flat, by square: rows north first, as in the file.
struct Corners<'a>(BTreeMap<(i32, i32), &'a [Vec<i16>]>);

impl<'a> Corners<'a> {
    fn of(maps: impl Iterator<Item = &'a MapSquare>) -> Self {
        Corners(
            maps.filter(|map| map.heights.iter().flatten().any(|h| *h != 0))
                .map(|map| ((map.square.0, map.square.1), map.heights.as_slice()))
                .collect(),
        )
    }

    /// The height at the south-west corner of a tile; 0 where nothing says.
    fn at(&self, x: i32, y: i32) -> i32 {
        let square = (x.div_euclid(SIZE), y.div_euclid(SIZE));
        self.0
            .get(&square)
            .and_then(|rows| {
                let north = usize::try_from(y.rem_euclid(SIZE)).ok()?;
                let row = rows.get(rows.len().checked_sub(north + 1)?)?;
                row.get(usize::try_from(x.rem_euclid(SIZE)).ok()?)
            })
            .map_or(0, |&height| i32::from(height))
    }
}

/// The tiles too steep to stand on. Water or buildings on a slope are refused.
fn too_steep(
    files: &[(&str, &MapSquare)],
    defs: &Defs,
    ground: &Floor,
    findings: &mut Vec<Finding>,
) -> Vec<TileCoord> {
    let mut steep = Vec::new();
    let corners = Corners::of(files.iter().map(|f| f.1));
    if corners.0.is_empty() {
        return steep;
    }
    let tile = |x: i32, y: i32| {
        [(0, 0), (1, 0), (0, 1), (1, 1)]
            .map(|(dx, dy)| corners.at(x.saturating_add(dx), y.saturating_add(dy)))
    };
    // Only the first wet slope is reported: the one furthest west, then south.
    let mut wet: Option<(i32, i32)> = None;
    for (x, y, level, flags) in ground.tiles() {
        if level != 0 {
            continue;
        }
        let heights = tile(x, y);
        let low = heights.into_iter().min().unwrap_or(0);
        let high = heights.into_iter().max().unwrap_or(0);
        if flags.contains(CollisionFlags::WATER) {
            if (low, high) != (0, 0) && wet.is_none_or(|first| (x, y) < first) {
                wet = Some((x, y));
            }
        } else if high - low > MAX_SLOPE_STEPS {
            steep.push(TileCoord::new(x, y, 0));
        }
    }
    if let Some((x, y)) = wet {
        let message = format!("water at {x}, {y} must lie flat at height 0");
        findings.push(Finding {
            square: Some((x.div_euclid(SIZE), y.div_euclid(SIZE), 0)),
            tile: Some((x, y)),
            ..Finding::about_maps("wet_slope", message)
        });
    }
    for &(label, map) in files.iter().filter(|f| f.1.level == 0) {
        for (index, object) in map.objects.iter().enumerate() {
            let Some(def) = defs.objects.get(&object.key) else {
                continue;
            };
            let large = u32::from(def.width) * u32::from(def.length) > 1;
            if def.shape != ObjectShape::Wall && !large {
                continue;
            }
            let heights: Vec<i32> = footprint_of(object, def, 0)
                .into_iter()
                .flat_map(|(x, y, _)| tile(x, y))
                .collect();
            if heights.iter().any(|h| *h != heights[0]) {
                let message = format!("at {}, {}: stands on uneven ground", object.x, object.y);
                findings.push(At { label, map }.find(
                    "uneven",
                    Some(&object.key),
                    Some((EntryKind::Object, index)),
                    (object.x, object.y),
                    message,
                ));
            }
        }
    }
    steep
}

/// The tiles an object covers: offsets east and north of its anchor, turned counter-clockwise about it.
pub(crate) fn footprint_of(
    object: &Placement,
    def: &ObjectDef,
    level: i16,
) -> Vec<(i32, i32, i16)> {
    (0..i32::from(def.width))
        .flat_map(|dx| (0..i32::from(def.length)).map(move |dy| (dx, dy)))
        .map(|(dx, dy)| match object.rot {
            0 => (dx, dy),
            1 => (-dy, dx),
            2 => (-dx, -dy),
            _ => (dy, -dx),
        })
        .map(|(dx, dy)| {
            (
                object.x.saturating_add(dx),
                object.y.saturating_add(dy),
                level,
            )
        })
        .collect()
}

/// Every map square with any ground starts fully blocked; ground tiles then get their own flags.
fn collision_of(ground: &Floor) -> CollisionMap {
    let mut collision = CollisionMap::new();
    for &(sx, sy, level) in ground.0.keys() {
        for x in sx * SIZE..(sx + 1) * SIZE {
            for y in sy * SIZE..(sy + 1) * SIZE {
                collision.set(TileCoord::new(x, y, level), CollisionFlags::BLOCKED);
            }
        }
    }
    for (x, y, level, flags) in ground.tiles() {
        collision.set(TileCoord::new(x, y, level), flags);
    }
    collision
}

/// What an object adds to the tiles of its footprint.
pub(crate) fn object_flags(object: &Placement, def: &ObjectDef) -> CollisionFlags {
    let mut flags = CollisionFlags::EMPTY;
    if def.blocks_walk {
        flags = flags
            | match def.shape {
                ObjectShape::Solid => CollisionFlags::BLOCKED,
                ObjectShape::Wall => match object.rot {
                    0 => CollisionFlags::WALL_N,
                    1 => CollisionFlags::WALL_W,
                    2 => CollisionFlags::WALL_S,
                    _ => CollisionFlags::WALL_E,
                },
            };
    }
    if def.blocks_projectiles {
        flags = flags | CollisionFlags::BLOCK_PROJECTILE;
    }
    flags
}

/// What already fills each tile with something solid.
/// The tiles solid objects fill so far, each with when.
type Filled<'a> = BTreeMap<(i32, i32, i16), Vec<Condition<'a>>>;

fn add_objects<'a>(
    at: &At<'a>,
    defs: &'a Defs,
    ground: &Floor,
    collision: &mut CollisionMap,
    mut stages: Option<&mut Stages>,
    filled: &mut Filled<'a>,
    findings: &mut Vec<Finding>,
) {
    let map = at.map;
    let mut seen: BTreeMap<_, Vec<Condition<'_>>> = BTreeMap::new();
    for (index, object) in map.objects.iter().enumerate() {
        let mut fail = |code, message: String| {
            let message = format!("at {}, {}: {message}", object.x, object.y);
            let entry = Some((EntryKind::Object, index));
            let tile = (object.x, object.y);
            findings.push(at.find(code, Some(&object.key), entry, tile, message));
        };
        let Some(def) = defs.objects.get(&object.key) else {
            fail("unknown_key", "unknown object".into());
            continue;
        };
        if object.rot > 3 {
            fail("bad_rot", "rot must be 0 to 3".into());
            continue;
        }
        if let Some(problem) = too_loose(object, def) {
            fail("too_loose", problem);
            continue;
        }
        let when = Condition::of_object(object, def);
        if let Some((code, problem)) = object.condition().problem(defs) {
            fail(code, problem);
        }
        let same = seen
            .entry((&object.key, object.x, object.y, object.rot))
            .or_default();
        if same.iter().any(|other| when.coexists(other)) {
            fail("placed_twice", "placed twice".into());
            continue;
        }
        same.push(when);
        let tiles = footprint_of(object, def, map.level);
        if !def.opening && tiles.iter().any(|&(x, y, l)| ground.get(x, y, l).is_none()) {
            fail("off_ground", "is off the ground".into());
            continue;
        }
        let solid = def.blocks_walk && def.shape == ObjectShape::Solid;
        if solid {
            let mut overlaps = false;
            for &tile in &tiles {
                let there = filled.entry(tile).or_default();
                overlaps |= there.iter().any(|other| when.coexists(other));
                there.push(when);
            }
            if overlaps {
                fail("overlap", "overlaps another solid object".into());
            }
        }
        let flags = object_flags(object, def);
        let index = stages.as_mut().and_then(|s| s.note(&when));
        for (x, y, level) in tiles {
            let tile = TileCoord::new(x, y, level);
            collision.add(tile, flags);
            if let Some(stages) = &mut stages {
                stages.block(index, tile, flags);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionFlags as F;
    use crate::content::load_defs;
    use std::fs;
    use tempfile::TempDir;

    const OBJECTS: &str = r#"
[object.heap]
name = "Heap"
examine = "x"
model = "heap.tscn"
width = 2
length = 3
blocks_projectiles = true

[object.fence]
model = "fence.tscn"
category = "fences"
shape = "wall"

[object.well]
model = "well.tscn"
opening = true

[object.litter]
model = "litter.glb"
blocks_walk = false

[npc.ripple]
name = "Ripple"
examine = "x"
model = "ripple.tscn"
in_water = true

[npc.mara]
name = "Mara"
examine = "x"
model = "mara.tscn"

[item.x]
model = "x.tscn"
name = "X"
examine = "x"

[var.town]
type = "int"
sync = true

[var.secret]
type = "int"
"#;

    /// A square file: 64x64 with dirt on `ground` (world tiles), plus `extra`.
    fn square(sx: i32, sy: i32, ground: &[(i32, i32, i32, i32)], extra: &str) -> String {
        let rows: Vec<String> = (0..64)
            .rev()
            .map(|dy| {
                let row: String = (0..64)
                    .map(|dx| {
                        let (x, y) = (sx * 64 + dx, sy * 64 + dy);
                        let inside = ground
                            .iter()
                            .any(|&(gx, gy, w, h)| x >= gx && x < gx + w && y >= gy && y < gy + h);
                        if inside { 'd' } else { '.' }
                    })
                    .collect();
                format!("\"{row}\"")
            })
            .collect();
        format!(
            "version = 2\nsquare = {{ x = {sx}, y = {sy} }}\n{extra}\n[ground]\nrows = [{}]\n",
            rows.join(", ")
        )
    }

    /// An 8x8 dirt patch with its south-west tile at (10, 20), spawn at (11, 21), plus `extra` tables.
    fn yard(extra: &str) -> String {
        square(0, 0, &[(10, 20, 8, 8)], "spawn = { x = 11, y = 21 }") + extra
    }

    fn content(maps: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("data")).unwrap();
        fs::create_dir_all(dir.path().join("maps")).unwrap();
        fs::write(dir.path().join("data/o.toml"), OBJECTS).unwrap();
        for (name, text) in maps {
            fs::write(dir.path().join("maps").join(name), text).unwrap();
        }
        dir
    }

    fn load(maps: &[(&str, &str)]) -> Result<WorldMap, Vec<ContentError>> {
        let dir = content(maps);
        load_maps(dir.path(), &load_defs(dir.path()).unwrap())
    }

    fn ok(extra: &str) -> WorldMap {
        match load(&[("0_0.toml", &yard(extra))]) {
            Ok(map) => map,
            Err(e) => panic!("{e:?}"),
        }
    }

    fn errors(text: &str) -> String {
        match load(&[("0_0.toml", text)]) {
            Ok(_) => panic!("loaded"),
            Err(e) => e
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }

    #[test]
    fn something_in_the_water_stands_only_on_water() {
        let spawn = |x: i32| {
            format!(
                "[[npc]]
key = \"npc.ripple\"
x = {x}
y = 20
"
            )
        };
        // The second row from the south is open ground; its first tile is made water.
        let dry = yard(&spawn(12));
        assert!(errors(&dry).contains("stands in water"), "{}", errors(&dry));
        let wet = yard(&spawn(10));
        let row = format!("\"{}{}", ".".repeat(10), "dddddddd");
        let at = wet.rfind(&row).expect("the south row of the patch");
        let mut text = wet;
        text.replace_range(at + 11..at + 12, "w");
        assert!(
            load(&[("0_0.toml", &text)]).is_ok(),
            "{:?}",
            load(&[("0_0.toml", &text)]).err()
        );
    }

    #[test]
    fn every_place_of_something_in_the_water_is_water_with_a_bank() {
        let spawn = "[[npc]]\nkey = \"npc.ripple\"\nx = 12\ny = 22\n";
        // A block of water with a middle, west of the spawn's column.
        let flooded = |extra: &str| {
            let mut text = yard(&format!("{spawn}{extra}"));
            for (row, from, to) in [(21, 12, 16), (22, 12, 16), (23, 12, 16)] {
                // The rows are listed from the north.
                let start = text.find("rows = [").unwrap() + "rows = [".len();
                let at = start + (63 - row) * (64 + 4) + 1;
                text.replace_range(at + from..at + to, &"w".repeat(to - from));
            }
            text
        };
        let good = flooded("route = [[13, 23]]\n");
        assert!(load(&[("0_0.toml", &good)]).is_ok(), "{}", errors(&good));
        let dry = errors(&flooded("route = [[17, 22]]\n"));
        assert!(dry.contains("17, 22 is not"), "{dry}");
        let cut_off = errors(&flooded("route = [[13, 22]]\n"));
        assert!(cut_off.contains("no bank to reach 13, 22"), "{cut_off}");
        let wanders = errors(&flooded("wander = 2\n"));
        assert!(wanders.contains("does not wander"), "{wanders}");
    }

    #[test]
    fn npc_movement_is_read() {
        let map = ok("[[npc]]
key = \"npc.mara\"
x = 12
y = 22
wander = 3
             [[npc]]
key = \"npc.mara\"
x = 13
y = 22
route = [[15, 22], [13, 25]]
");
        assert_eq!((map.npcs[0].wander, map.npcs[0].route.len()), (3, 0));
        assert_eq!(map.npcs[1].route, vec![(15, 22), (13, 25)]);
    }

    #[test]
    fn npc_movement_that_cannot_work_is_refused() {
        let npc = "[[npc]]
key = \"npc.mara\"
x = 12
y = 22
";
        for (extra, want) in [
            (
                "wander = 2
route = [[13, 22]]
",
                "wander or a route, not both",
            ),
            (
                "route = [[40, 40]]
",
                "route stop 40, 40 is on a blocked tile",
            ),
            (
                "wander = 40
",
                "wander is at most 16",
            ),
        ] {
            let got = errors(&yard(&format!("{npc}{extra}")));
            assert!(got.contains(want), "{got}");
        }
        // A pen of water-free but walled-off ground: the stop exists and cannot be walked to.
        let two = square(
            0,
            0,
            &[(10, 20, 3, 3), (20, 20, 3, 3)],
            "spawn = { x = 11, y = 21 }",
        );
        let got = errors(&format!(
            "{two}[[npc]]
key = \"npc.mara\"
x = 10
y = 20
route = [[21, 21]]
"
        ));
        assert!(got.contains("no way to route stop 21, 21"), "{got}");
    }

    fn at(map: &WorldMap, x: i32, y: i32) -> F {
        map.collision.get(TileCoord::new(x, y, 0))
    }

    fn object(key: &str, x: i32, y: i32, rot: u8) -> String {
        format!("[[object]]\nkey = \"object.{key}\"\nx = {x}\ny = {y}\nrot = {rot}\n")
    }

    #[test]
    fn what_blocks_the_way_follows_the_var_of_what_is_there() {
        let rubble = object("heap", 11, 24, 0) + "var = \"var.town\"\nuntil = 2\n";
        let shop = object("fence", 11, 24, 0) + "var = \"var.town\"\nfrom = 2\n";
        let map = ok(&(rubble + &shop));
        let tile = TileCoord::new(11, 24, 0);
        let at = |town| {
            map.stages
                .collision(&map.stages.holding(|_| town))
                .get(tile)
        };
        assert_eq!(at(0), F::BLOCKED | F::BLOCK_PROJECTILE);
        assert_eq!(at(2), F::WALL_N);
        // NPCs keep clear of all of it.
        assert!(map.collision.get(tile).contains(F::BLOCKED | F::WALL_N));
        assert_eq!(map.stages.base().get(tile), F::EMPTY);
    }

    #[test]
    fn someone_who_moves_in_may_stand_where_the_rubble_was() {
        let rubble = object("heap", 11, 24, 0) + "var = \"var.town\"\nuntil = 2\n";
        let mara = "[[npc]]\nkey = \"npc.mara\"\nx = 11\ny = 24\nvar = \"var.town\"\n";
        ok(&format!("{rubble}{mara}from = 2\nwander = 1\n"));
        let early = errors(&yard(&format!("{rubble}{mara}from = 1\n")));
        assert!(early.contains("stands on a blocked tile"), "{early}");
    }

    #[test]
    fn a_condition_on_a_var_the_client_is_not_told_of_is_refused() {
        let hidden = object("litter", 11, 24, 0) + "var = \"var.secret\"\nfrom = 1\n";
        let got = errors(&yard(&hidden));
        assert!(got.contains("var.secret must be sync = true"), "{got}");
    }

    #[test]
    fn ground_is_open_and_the_rest_of_its_square_is_blocked() {
        let map = ok("");
        assert_eq!(map.spawn, TileCoord::new(11, 21, 0));
        assert_eq!(map.squares, 1);
        assert_eq!(at(&map, 10, 20), F::EMPTY);
        assert_eq!(at(&map, 17, 27), F::EMPTY);
        for (x, y) in [(9, 20), (18, 20), (10, 19), (10, 28), (0, 0), (63, 63)] {
            assert_eq!(at(&map, x, y), F::BLOCKED, "{x},{y}");
        }
    }

    #[test]
    fn rows_run_north_to_south_and_water_blocks() {
        let mut text = square(0, 0, &[(0, 0, 2, 2)], "spawn = { x = 0, y = 0 }");
        // The second row from the south starts "dd": make its first tile water.
        let row = format!("\"dd{}\"", ".".repeat(62));
        text = text.replacen(&row, &row.replacen('d', "w", 1), 1);
        let map = load(&[("0_0.toml", &text)]).ok().unwrap();
        assert_eq!(at(&map, 0, 1), F::BLOCKED | F::WATER);
        assert_eq!(at(&map, 1, 1), F::EMPTY);
        assert_eq!(at(&map, 0, 0), F::EMPTY);
    }

    #[test]
    fn solid_footprint_turns_about_its_anchor() {
        // 2 wide (east) by 3 long (north), anchored at (14, 24).
        let expected: [(u8, [(i32, i32); 6]); 4] = [
            (
                0,
                [(14, 24), (15, 24), (14, 25), (15, 25), (14, 26), (15, 26)],
            ),
            (
                1,
                [(14, 24), (14, 25), (13, 24), (13, 25), (12, 24), (12, 25)],
            ),
            (
                2,
                [(14, 24), (13, 24), (14, 23), (13, 23), (14, 22), (13, 22)],
            ),
            (
                3,
                [(14, 24), (14, 23), (15, 24), (15, 23), (16, 24), (16, 23)],
            ),
        ];
        for (rot, tiles) in expected {
            let map = ok(&object("heap", 14, 24, rot));
            for x in 10..18 {
                for y in 20..28 {
                    let want = if tiles.contains(&(x, y)) {
                        F::BLOCKED | F::BLOCK_PROJECTILE
                    } else {
                        F::EMPTY
                    };
                    assert_eq!(at(&map, x, y), want, "rot {rot} at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn drawing_something_loosely_changes_nothing_about_how_it_plays() {
        let plain = ok(&object("heap", 14, 24, 0));
        let loose = object("heap", 14, 24, 0) + "nudge = [12, -15]\nyaw = 9\nscale = 104\n";
        let loose = ok(&loose);
        for x in 10..18 {
            for y in 20..28 {
                assert_eq!(at(&loose, x, y), at(&plain, x, y), "at {x},{y}");
            }
        }
    }

    #[test]
    fn how_loose_a_thing_may_be_depends_on_what_it_blocks() {
        ok(&(object("litter", 12, 22, 0) + "nudge = [50, -50]\nyaw = -45\nscale = 200\n"));
        ok(&(object("heap", 14, 24, 0) + "nudge = [20, 20]\nyaw = 15\nscale = 90\n"));
        for (extra, want) in [
            (
                object("litter", 12, 22, 0) + "nudge = [51, 0]",
                "nudged 51 cm",
            ),
            (
                object("litter", 12, 22, 0) + "yaw = 46",
                "turned 46 degrees",
            ),
            (object("litter", 12, 22, 0) + "scale = 0", "scale 0"),
            (
                object("heap", 14, 24, 0) + "nudge = [0, -21]",
                "nudged 21 cm",
            ),
            (
                object("heap", 14, 24, 0) + "yaw = -16",
                "turned -16 degrees",
            ),
            (object("heap", 14, 24, 0) + "scale = 140", "scale 140"),
            (
                object("fence", 14, 24, 0) + "yaw = 3",
                "a wall stays on its edge",
            ),
        ] {
            let got = errors(&yard(&extra));
            assert!(got.contains(want), "{want}: {got}");
        }
    }

    #[test]
    fn wall_edge_turns_north_west_south_east() {
        for (rot, flag) in [
            (0, F::WALL_N),
            (1, F::WALL_W),
            (2, F::WALL_S),
            (3, F::WALL_E),
        ] {
            let map = ok(&object("fence", 14, 24, rot));
            assert_eq!(at(&map, 14, 24), flag, "rot {rot}");
        }
    }

    #[test]
    fn two_walls_may_share_a_tile_and_non_blocking_objects_add_nothing() {
        let extra =
            object("fence", 14, 24, 0) + &object("fence", 14, 24, 1) + &object("litter", 15, 24, 0);
        let map = ok(&extra);
        assert_eq!(at(&map, 14, 24), F::WALL_N | F::WALL_W);
        assert_eq!(at(&map, 15, 24), F::EMPTY);
    }

    #[test]
    fn an_opening_needs_no_ground_and_still_blocks() {
        let map = ok(&object("well", 17, 27, 0));
        assert!(at(&map, 17, 27).contains(F::BLOCKED));
    }

    #[test]
    fn placement_errors_name_the_file_and_the_thing() {
        let cases = [
            (
                object("nothing", 12, 22, 0),
                "object.nothing: at 12, 22: unknown object",
            ),
            (object("heap", 12, 22, 4), "rot must be 0 to 3"),
            (object("heap", 17, 27, 0), "off the ground"),
            (
                object("heap", 12, 22, 0) + &object("heap", 13, 22, 0),
                "overlaps",
            ),
            (
                object("fence", 12, 22, 0) + &object("fence", 12, 22, 0),
                "placed twice",
            ),
            (
                object("heap", 11, 21, 0),
                "player spawn is on a blocked tile",
            ),
            (
                "[[npc]]\nkey = \"npc.nobody\"\nx = 12\ny = 22\n".into(),
                "npc.nobody: unknown npc",
            ),
            (
                "[[npc]]\nkey = \"npc.mara\"\nx = 40\ny = 22\n".into(),
                "npc.mara: stands on a blocked tile",
            ),
        ];
        for (extra, want) in cases {
            let got = errors(&yard(&extra));
            assert!(
                got.contains("maps/0_0.toml") && got.contains(want),
                "{want}: {got}"
            );
        }
    }

    #[test]
    fn file_errors_are_reported() {
        let good = yard("");
        let cases = [
            (
                good.replace("version = 2", "version = 1"),
                "unsupported version",
            ),
            (yard("colour = 1\n"), "unknown field"),
            ("version = [".to_string(), "maps/0_0.toml"),
            (good.replacen(&".".repeat(64), "..", 1), "64 rows of 64"),
            (good.replacen("dddddddd", "zddddddd", 1), "unknown surface"),
            (
                good.replace("spawn = { x = 11, y = 21 }", ""),
                "no player spawn",
            ),
            (
                good.replace("square = { x = 0", "square = { x = 1"),
                "file name",
            ),
            (yard(&object("heap", 70, 22, 0)), "outside this square"),
            (
                good.replace("x = 11, y = 21", "x = 75, y = 21"),
                "outside this square",
            ),
        ];
        for (text, want) in cases {
            let got = errors(&text);
            assert!(got.contains(want), "{want}: {got}");
        }
    }

    #[test]
    fn no_maps_and_two_spawns_are_errors() {
        let none = load(&[]).err().unwrap();
        assert!(none[0].to_string().contains("no maps"), "{none:?}");
        let second = square(1, 0, &[(64, 0, 4, 4)], "spawn = { x = 64, y = 0 }");
        let both = load(&[("0_0.toml", &yard("")), ("1_0.toml", &second)])
            .err()
            .unwrap();
        assert!(
            both[0].to_string().contains("more than one player spawn"),
            "{both:?}"
        );
    }

    #[test]
    fn footprints_cross_square_borders_and_negative_squares_work() {
        let west = square(-1, -1, &[(-4, -4, 4, 4)], "spawn = { x = -4, y = -4 }")
            + &object("heap", -1, -3, 0);
        let east = square(0, -1, &[(0, -4, 4, 4)], "");
        let map = load(&[("-1_-1.toml", &west), ("0_-1.toml", &east)])
            .ok()
            .unwrap();
        for (x, y) in [(-1, -3), (0, -3), (-1, -1), (0, -1)] {
            assert!(at(&map, x, y).contains(F::BLOCKED), "{x},{y}");
        }
        assert_eq!(at(&map, 1, -3), F::EMPTY);
    }

    #[test]
    fn fingerprint_ignores_line_endings_and_follows_maps_and_objects() {
        let print = |map: &str, objects: &str| {
            let dir = content(&[("0_0.toml", map)]);
            fs::write(dir.path().join("data/o.toml"), objects).unwrap();
            let defs = load_defs(dir.path()).unwrap();
            load_maps(dir.path(), &defs).ok().unwrap().fingerprint
        };
        let base = print(&yard(""), OBJECTS);
        assert_eq!(base, print(&yard("").replace('\n', "\r\n"), OBJECTS));
        assert_ne!(base, print(&yard(&object("heap", 14, 24, 0)), OBJECTS));
        assert_ne!(
            base,
            print(&yard(""), &OBJECTS.replace("length = 3", "length = 2"))
        );
    }

    #[test]
    fn fingerprint_follows_npcs_and_the_map_lists_what_stands_on_it() {
        let npc = "[[npc]]\nkey = \"npc.mara\"\nx = 12\ny = 22\n";
        let text = yard(&(object("heap", 14, 24, 0) + npc));
        let print = |objects: &str| {
            let dir = content(&[("0_0.toml", &text)]);
            fs::write(dir.path().join("data/o.toml"), objects).unwrap();
            let defs = load_defs(dir.path()).unwrap();
            load_maps(dir.path(), &defs).ok().unwrap()
        };
        let map = print(OBJECTS);
        assert_eq!((map.npcs.len(), map.objects.len()), (1, 1));
        assert_eq!((map.npcs[0].x, map.npcs[0].y), (12, 22));
        let renamed = OBJECTS.replace("name = \"Mara\"", "name = \"Marra\"");
        assert_ne!(map.fingerprint, print(&renamed).fingerprint);
    }

    #[test]
    fn item_spawns_are_read_and_checked() {
        let spawn = |key: &str| {
            format!(
                "[[item]]
key = \"item.{key}\"
x = 12
y = 22
"
            )
        };
        let found = errors(&yard(&spawn("nothing")));
        assert!(found.contains("unknown item"), "{found}");
    }

    /// A square below ground: `<sx>_<sy>.L<level>.toml` with `level` in the header.
    fn below(sx: i32, sy: i32, ground: &[(i32, i32, i32, i32)], extra: &str) -> String {
        square(sx, sy, ground, extra).replace(
            &format!("square = {{ x = {sx}, y = {sy} }}"),
            &format!("square = {{ x = {sx}, y = {sy}, level = -1 }}"),
        )
    }

    #[test]
    fn levels_have_their_own_ground_objects_and_spawns() {
        let cellar = below(
            0,
            0,
            &[(30, 30, 4, 4)],
            &(object("heap", 30, 30, 0)
                + "[[npc]]
key = \"npc.mara\"
x = 33
y = 33
" + "[[item]]
key = \"item.x\"
x = 33
y = 30
"),
        );
        let map = match load(&[("0_0.toml", &yard("")), ("0_0.L-1.toml", &cellar)]) {
            Ok(map) => map,
            Err(e) => panic!("{e:?}"),
        };
        let at = |x, y, level| map.collision.get(TileCoord::new(x, y, level));
        assert_eq!(at(33, 33, -1), F::EMPTY, "cellar floor");
        assert_eq!(at(33, 33, 0), F::BLOCKED, "no ground above it");
        assert_eq!(at(12, 22, -1), F::BLOCKED, "the yard is not below");
        assert_eq!(at(12, 22, 0), F::EMPTY);
        assert!(at(30, 30, -1).contains(F::BLOCKED), "the heap sits below");
        assert_eq!(map.objects[0].plane, -1);
        assert_eq!(map.npcs[0].plane, -1);
        assert_eq!(map.items[0].plane, -1);
        assert_eq!(map.spawn.plane, 0);
    }

    #[test]
    fn a_level_must_match_its_file_name() {
        let cellar = below(0, 0, &[(30, 30, 4, 4)], "");
        for name in ["0_0.toml", "0_0.L-2.toml", "0_0.L1.toml"] {
            let found = match load(&[(name, &cellar)]) {
                Ok(_) => panic!("loaded {name}"),
                Err(e) => format!("{e:?}"),
            };
            assert!(found.contains("does not match the file name"), "{found}");
        }
    }

    #[test]
    fn npc_definitions_need_a_model() {
        for (fields, want) in [
            ("", "missing field `model`"),
            (
                "model = \"../a.tscn\"
",
                "model must be",
            ),
            (
                "model = \"a.png\"
",
                "model must be",
            ),
        ] {
            let dir = TempDir::new().unwrap();
            fs::create_dir_all(dir.path().join("data")).unwrap();
            let text = format!(
                "[npc.n]
name = \"N\"
examine = \"E\"
{fields}"
            );
            fs::write(dir.path().join("data/o.toml"), text).unwrap();
            let got = load_defs(dir.path()).expect_err(want);
            assert!(got[0].to_string().contains(want), "{want}: {got:?}");
        }
    }

    #[test]
    fn object_definitions_are_checked() {
        let cases = [
            (
                "model = \"a.tscn\"\nshape = \"wall\"\nname = \"N\"\nexamine = \"E\"\noptions = [\"Open\"]\n",
                "walls cannot have options yet",
            ),
            (
                "model = \"a.tscn\"\nshape = \"wall\"\nwidth = 2\n",
                "a wall is 1x1",
            ),
            ("", "missing field `model`"),
            ("model = \"../a.tscn\"\n", "model must be"),
            ("model = \"a.png\"\n", "model must be"),
            (
                "model = \"a.tscn\"\nname = \"N\"\n",
                "name and examine come together",
            ),
            (
                "model = \"a.tscn\"\noptions = [\"Open\"]\n",
                "scenery has no options",
            ),
        ];
        for (fields, want) in cases {
            let dir = TempDir::new().unwrap();
            fs::create_dir_all(dir.path().join("data")).unwrap();
            let text = format!("[object.o]\n{fields}");
            fs::write(dir.path().join("data/o.toml"), text).unwrap();
            let got = load_defs(dir.path()).err().unwrap();
            assert!(got[0].to_string().contains(want), "{want}: {got:?}");
        }
    }

    /// A `[heights]` table raising these corners (local to the square) of an otherwise flat square.
    fn heights(corners: &[(usize, usize, i16)]) -> String {
        let mut rows = vec![vec![0i16; 64]; 64];
        for &(x, y, h) in corners {
            rows[63 - y][x] = h;
        }
        format!(
            "
[heights]
rows = {rows:?}
"
        )
    }

    fn walkable(map: &WorldMap, x: i32, y: i32) -> bool {
        !map.collision
            .get(TileCoord::new(x, y, 0))
            .contains(F::BLOCKED)
    }

    #[test]
    fn a_tile_too_steep_to_stand_on_is_blocked() {
        // A rise of a metre across a tile can be walked; more cannot.
        let map = ok(&heights(&[(12, 22, 4), (15, 25, 5)]));
        for (x, y) in [(11, 21), (12, 21), (11, 22), (12, 22)] {
            assert!(walkable(&map, x, y), "{x}, {y}");
        }
        for (x, y) in [(14, 24), (15, 24), (14, 25), (15, 25)] {
            assert!(!walkable(&map, x, y), "{x}, {y}");
        }
        assert!(walkable(&map, 13, 23));
    }

    #[test]
    fn a_square_gets_its_far_corners_from_its_neighbour() {
        let west = square(0, 0, &[(60, 20, 4, 4)], "spawn = { x = 60, y = 20 }");
        let east = square(1, 0, &[(64, 20, 4, 4)], "") + &heights(&[(0, 22, 8)]);
        let map = load(&[("0_0.toml", &west), ("1_0.toml", &east)])
            .ok()
            .unwrap();
        assert!(!walkable(&map, 63, 22));
        assert!(walkable(&map, 62, 22));
    }

    #[test]
    fn water_lies_flat_at_ground_level() {
        let wet = yard("").replacen("dddddddd", "wddddddd", 1);
        // The first of them is the north-west tile of the patch, at 10, 27.
        let text = wet + &heights(&[(10, 27, 1)]);
        assert!(errors(&text).contains("water"), "{}", errors(&text));
    }

    #[test]
    fn buildings_need_level_ground_and_small_things_do_not() {
        let slope = heights(&[(13, 23, 2)]);
        let litter = "
[[object]]
key = \"object.litter\"
x = 12
y = 22
rot = 0
";
        ok(&format!("{litter}{slope}"));
        for key in ["object.heap", "object.fence"] {
            let text = yard(&format!(
                "
[[object]]
key = \"{key}\"
x = 12
y = 22
rot = 0
{slope}"
            ));
            assert!(errors(&text).contains("uneven"), "{}", errors(&text));
        }
    }

    #[test]
    fn heights_are_64_rows_of_64_on_the_ground_level_only() {
        let short = yard(
            "
[heights]
rows = [[0, 1]]
",
        );
        assert!(errors(&short).contains("64"), "{}", errors(&short));
        let upstairs = yard("").replace("x = 0, y = 0 }", "x = 0, y = 0, level = 1 }")
            + &heights(&[(12, 22, 1)]);
        let upstairs = upstairs.replace("spawn = { x = 11, y = 21 }", "");
        let message = match load(&[("0_0.toml", &yard("")), ("0_0.L1.toml", &upstairs)]) {
            Ok(_) => panic!("loaded"),
            Err(e) => format!("{e:?}"),
        };
        assert!(message.contains("ground level"), "{message}");
    }
}
