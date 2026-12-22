//! The map editor's document (`docs/design/map-editor.md`): every map square and the zones in memory, changed only by
//! small reversible changes, and written back as the files they were read from.

mod change;
mod checks;
mod clip;
mod journal;
mod ops;
mod query;
mod save;
mod terrain;
mod thing;
mod warnings;
mod writer;
mod zones;

#[cfg(test)]
mod journal_tests;
#[cfg(test)]
mod testing;

pub use change::{Delta, SquareDelta};
pub use checks::{Problem, Severity};
pub use clip::Clip;
pub use journal::Recovery;
pub use ops::{Fields, Kinds, short_name};
pub use query::CatalogueItem;
pub use save::SaveReport;
pub use terrain::{HeightMode, MAX_HEIGHT, SURFACES};
pub use thing::{Edge, Mirror, Motion, Thing, Tiles, edge};
pub use writer::{FileStyle, write_square};
pub use zones::ZoneDoc;

use crate::constants::MAP_SQUARE_SIZE;
use crate::content::{Defs, load_defs};
use crate::map::{EntryKind, Finding, MapSquare, file_name_of};
use change::{Change, Step};
use journal::{Journal, Part};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

/// The square's name in the content folder, such as `maps/0_0.toml`.
pub(crate) fn label_of((sx, sy, level): Key) -> String {
    format!("maps/{}", file_name_of(sx, sy, level))
}

pub(crate) const SIZE: i32 = MAP_SQUARE_SIZE;

/// A map square and its level: `(sx, sy, level)`.
pub type Key = (i32, i32, i16);

/// Why an edit changed nothing.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct EditError(pub String);

impl EditError {
    pub(crate) fn new(message: impl Into<String>) -> EditError {
        EditError(message.into())
    }
}

/// The square that holds a tile.
pub fn key_of((x, y): (i32, i32), level: i16) -> Key {
    (x.div_euclid(SIZE), y.div_euclid(SIZE), level)
}

/// One square of the document.
#[derive(Clone, Debug)]
pub struct Square {
    pub map: MapSquare,
    pub(crate) style: FileStyle,
    /// The uid of each entry of `map`, by kind: objects, people, items, each in the order of its list.
    pub(crate) uids: [Vec<u32>; 3],
}

fn positions<T>(list: &[T], wanted: impl Fn(&T) -> bool) -> Vec<usize> {
    let found = list.iter().enumerate().filter(|(_, entry)| wanted(entry));
    found.map(|(index, _)| index).collect()
}

const fn list(kind: EntryKind) -> usize {
    match kind {
        EntryKind::Object => 0,
        EntryKind::Npc => 1,
        EntryKind::Item => 2,
    }
}

pub(crate) const KINDS: [EntryKind; 3] = [EntryKind::Object, EntryKind::Npc, EntryKind::Item];

impl Square {
    pub fn uids(&self, kind: EntryKind) -> &[u32] {
        &self.uids[list(kind)]
    }

    /// Where in its list the entry with this uid is.
    pub(crate) fn index(&self, kind: EntryKind, uid: u32) -> Option<usize> {
        self.uids(kind).iter().position(|&u| u == uid)
    }

    pub fn thing(&self, kind: EntryKind, index: usize) -> Option<Thing> {
        match kind {
            EntryKind::Object => self.map.objects.get(index).cloned().map(Thing::Object),
            EntryKind::Npc => self.map.npcs.get(index).cloned().map(Thing::Npc),
            EntryKind::Item => self.map.items.get(index).cloned().map(Thing::Item),
        }
    }

    /// Every entry with its uid: objects, then people, then items.
    pub fn things(&self) -> impl Iterator<Item = (u32, Thing)> + '_ {
        let objects = self.map.objects.iter().cloned().map(Thing::Object);
        let npcs = self.map.npcs.iter().cloned().map(Thing::Npc);
        let items = self.map.items.iter().cloned().map(Thing::Item);
        self.uids
            .iter()
            .flatten()
            .copied()
            .zip(objects.chain(npcs).chain(items))
    }

    /// The entries of a kind anchored on `tile` or right beside it. Only those are copied: a mirrored edit asks this for
    /// each thing it moves.
    fn anchored_near(&self, kind: EntryKind, (x, y): (i32, i32)) -> Vec<(u32, Thing)> {
        let close = |(ax, ay): (i32, i32)| ax.abs_diff(x) <= 1 && ay.abs_diff(y) <= 1;
        let anchors: Vec<usize> = match kind {
            EntryKind::Object => positions(&self.map.objects, |o| close((o.x, o.y))),
            EntryKind::Npc => positions(&self.map.npcs, |n| close((n.x, n.y))),
            EntryKind::Item => positions(&self.map.items, |i| close((i.x, i.y))),
        };
        anchors
            .into_iter()
            .filter_map(|index| Some((*self.uids(kind).get(index)?, self.thing(kind, index)?)))
            .collect()
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (u32, EntryKind)> + '_ {
        KINDS
            .into_iter()
            .flat_map(|kind| self.uids(kind).iter().map(move |&uid| (uid, kind)))
    }

    pub(crate) fn len(&self, kind: EntryKind) -> usize {
        self.uids(kind).len()
    }

    pub(crate) fn insert(&mut self, index: usize, uid: u32, thing: Thing) {
        let kind = thing.kind();
        let index = index.min(self.len(kind));
        self.uids[list(kind)].insert(index, uid);
        match thing {
            Thing::Object(o) => self.map.objects.insert(index, o),
            Thing::Npc(n) => self.map.npcs.insert(index, n),
            Thing::Item(i) => self.map.items.insert(index, i),
        }
    }

    pub(crate) fn remove(&mut self, index: usize, kind: EntryKind) {
        if index >= self.len(kind) {
            return;
        }
        self.uids[list(kind)].remove(index);
        match kind {
            EntryKind::Object => drop(self.map.objects.remove(index)),
            EntryKind::Npc => drop(self.map.npcs.remove(index)),
            EntryKind::Item => drop(self.map.items.remove(index)),
        }
    }

    pub(crate) fn replace(&mut self, index: usize, thing: Thing) {
        if index >= self.len(thing.kind()) {
            return;
        }
        match thing {
            Thing::Object(o) => self.map.objects[index] = o,
            Thing::Npc(n) => self.map.npcs[index] = n,
            Thing::Item(i) => self.map.items[index] = i,
        }
    }
}

/// A square as it is on disk, as far as the document knows.
#[derive(Clone, Debug)]
pub(crate) struct Base {
    pub text: String,
    pub map: MapSquare,
}

pub struct Document {
    root: PathBuf,
    defs: Defs,
    squares: BTreeMap<Key, Square>,
    zones: ZoneDoc,
    /// `zones.toml` as read: its text (`None` if there is no file) and what it holds.
    zones_base: (Option<String>, ZoneDoc),
    /// Where the recovery journal and the backups go.
    recovery_dir: Option<PathBuf>,
    journal: Journal,
    /// What the last checks found, by square position.
    found: BTreeMap<(i32, i32), Vec<Finding>>,
    warned: BTreeMap<(i32, i32), Vec<Finding>>,
    /// Squares whose file the writer would not give back as it is: saving one drops hand layout or comments.
    odd: BTreeSet<Key>,
    base: BTreeMap<Key, Base>,
    /// Which square each entry is in. Only ever looked up.
    home: HashMap<u32, (Key, EntryKind)>,
    next_uid: u32,
    undo: Vec<Step>,
    redo: Vec<Step>,
    open: Option<Step>,
    depth: u32,
    mirror: Mirror,
    /// Where changes were since the checks last ran.
    touched: BTreeSet<Tiles>,
    /// Every square changed since opening: the only ones that can differ from the disk.
    edited: BTreeSet<Key>,
}

impl std::fmt::Debug for Document {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Document({}, {} squares)",
            self.root.display(),
            self.squares.len()
        )
    }
}

/// Read and parse one map file.
fn read_square(path: &Path) -> Result<(String, MapSquare), String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    fs::read_to_string(path)
        .map_err(|e| format!("cannot read: {e}"))
        .and_then(|text| crate::map::parse(&name, &text).map(|square| (text, square)))
        .map_err(|message| format!("maps/{name}: {message}"))
}

/// The map files of a content folder, in name order.
fn map_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let dir = root.join("maps");
    let entries = fs::read_dir(&dir)
        .and_then(|d| d.collect::<Result<Vec<_>, _>>())
        .map_err(|e| format!("cannot read the maps in {}: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = entries.into_iter().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|e| e == "toml"));
    paths.sort();
    Ok(paths)
}

impl Document {
    /// The definitions, maps and zones of a content folder. The maps need not pass the server's checks, but each must
    /// be readable.
    pub fn open(root: &Path) -> Result<Document, String> {
        let defs = load_defs(root).map_err(|errors| {
            let first = errors.first().map(ToString::to_string).unwrap_or_default();
            format!("{first} ({} problems with the definitions)", errors.len())
        })?;
        let mut document = Document {
            root: root.to_path_buf(),
            defs,
            squares: BTreeMap::new(),
            zones: ZoneDoc::default(),
            zones_base: (None, ZoneDoc::default()),
            recovery_dir: None,
            journal: Journal::default(),
            found: BTreeMap::new(),
            warned: BTreeMap::new(),
            odd: BTreeSet::new(),
            base: BTreeMap::new(),
            home: HashMap::new(),
            next_uid: 1,
            undo: Vec::new(),
            redo: Vec::new(),
            open: None,
            depth: 0,
            mirror: Mirror::default(),
            touched: BTreeSet::new(),
            edited: BTreeSet::new(),
        };
        let mut errors = Vec::new();
        for path in map_files(root)? {
            match read_square(&path) {
                Ok((text, map)) => {
                    let key = (map.square.0, map.square.1, map.level);
                    let square = document.adopt(map.clone(), FileStyle::of(&text));
                    for (uid, kind) in square.entries() {
                        document.home.insert(uid, (key, kind));
                    }
                    if write_square(&map, &square.style) != text {
                        document.odd.insert(key);
                    }
                    document.squares.insert(key, square);
                    document.base.insert(key, Base { text, map });
                    document.touched.insert(Tiles::of_square(key));
                }
                Err(message) => errors.push(message),
            }
        }
        match save::read_if_there(&document.zones_path()) {
            Ok(Some(text)) => match ZoneDoc::parse(&text) {
                Ok(zones) => {
                    document.zones = zones.clone();
                    document.zones_base = (Some(text), zones);
                }
                Err(message) => errors.push(format!("zones.toml: {message}")),
            },
            Ok(None) => {}
            Err(message) => errors.push(message),
        }
        if let Some(first) = errors.first() {
            return Err(format!("{first} ({} unreadable files)", errors.len()));
        }
        Ok(document)
    }

    /// A square of the document for `map`, with new uids for what is in it.
    fn adopt(&mut self, map: MapSquare, style: FileStyle) -> Square {
        let counts = [map.objects.len(), map.npcs.len(), map.items.len()];
        let uids = counts.map(|count| (0..count).map(|_| self.new_uid()).collect());
        Square { map, style, uids }
    }

    fn new_uid(&mut self) -> u32 {
        let uid = self.next_uid;
        self.next_uid += 1;
        uid
    }

    /// Remember where a change was, for the checks.
    fn note(&mut self, change: &Change) {
        match change {
            Change::Insert { at, .. }
            | Change::Remove { at, .. }
            | Change::Replace { at, .. }
            | Change::Rows { at, .. }
            | Change::Heights { at, .. }
            | Change::Spawn { at, .. }
            | Change::Create { at, .. }
            | Change::Delete { at, .. } => {
                self.edited.insert(*at);
                self.journal_later(Part::Square(*at));
            }
            Change::Zones { .. } => self.journal_later(Part::Zones),
        }
        match change {
            Change::Insert { thing, .. } | Change::Remove { thing, .. } => {
                self.touched.insert(thing.tiles(&self.defs));
            }
            Change::Replace { before, after, .. } => {
                self.touched.insert(before.tiles(&self.defs));
                self.touched.insert(after.tiles(&self.defs));
            }
            Change::Rows { at, before, after } => {
                let differs = |row: usize, column: usize| {
                    let tile = |rows: &[String]| rows.get(row)?.as_bytes().get(column).copied();
                    tile(before) != tile(after)
                };
                self.touched.extend(Tiles::changed_in(*at, differs));
            }
            Change::Heights { at, before, after } if before.len() == after.len() => {
                let differs = |row: usize, column: usize| {
                    let corner = |rows: &[Vec<i16>]| rows.get(row)?.get(column).copied();
                    corner(before) != corner(after)
                };
                self.touched.extend(Tiles::changed_in(*at, differs));
            }
            Change::Heights { at, .. }
            | Change::Spawn { at, .. }
            | Change::Create { at, .. }
            | Change::Delete { at, .. } => {
                self.touched.insert(Tiles::of_square(*at));
            }
            Change::Zones { .. } => {}
        }
    }

    /// Take the definitions as they are on disk now; every square is checked against them again.
    pub fn reread_definitions(&mut self) -> Result<(), String> {
        self.defs = load_defs(&self.root)
            .map_err(|errors| errors.first().map(ToString::to_string).unwrap_or_default())?;
        self.touched
            .extend(self.squares.keys().map(|&key| Tiles::of_square(key)));
        Ok(())
    }

    pub fn defs(&self) -> &Defs {
        &self.defs
    }

    pub fn content_dir(&self) -> &Path {
        &self.root
    }

    pub fn keys(&self) -> impl Iterator<Item = Key> + '_ {
        self.squares.keys().copied()
    }

    pub fn square(&self, key: Key) -> Option<&Square> {
        self.squares.get(&key)
    }

    /// The file that saving would write for a square.
    pub fn render(&self, key: Key) -> Option<String> {
        self.squares
            .get(&key)
            .map(|s| write_square(&s.map, &s.style))
    }

    /// The squares that differ from the disk, including any the disk has and the document no longer does.
    pub fn dirty(&self) -> Vec<Key> {
        self.edited
            .iter()
            .copied()
            .filter(|key| {
                self.squares.get(key).map(|s| &s.map) != self.base.get(key).map(|b| &b.map)
            })
            .collect()
    }

    /// The entry with this uid, and the square it is in.
    pub fn get(&self, uid: u32) -> Option<(Key, Thing)> {
        let &(key, kind) = self.home.get(&uid)?;
        let square = self.squares.get(&key)?;
        let thing = square.thing(kind, square.index(kind, uid)?)?;
        Some((key, thing))
    }

    /// Every entry of `thing`'s kind that is anchored where it is or right beside it, as the same wall may be.
    fn beside(&self, thing: &Thing) -> Vec<(u32, Thing)> {
        let (x, y) = thing.tile();
        let corners = [(-1, -1), (1, -1), (-1, 1), (1, 1)];
        let keys: BTreeSet<Key> = corners
            .iter()
            .map(|&(dx, dy)| key_of((x.saturating_add(dx), y.saturating_add(dy)), thing.level()))
            .collect();
        keys.iter()
            .filter_map(|key| self.squares.get(key))
            .flat_map(|square| square.anchored_near(thing.kind(), (x, y)))
            .collect()
    }

    /// Every entry whose footprint meets `area`, or a square about it.
    fn things_in(&self, area: Tiles, level: i16) -> Vec<(u32, Thing)> {
        // A footprint reaches less than a square from its anchor.
        let (west, south, _) = key_of((area.x, area.y), level);
        let (east, north, _) = key_of(
            (
                area.x.saturating_add(area.width.saturating_sub(1).max(0)),
                area.y.saturating_add(area.length.saturating_sub(1).max(0)),
            ),
            level,
        );
        let columns = west.saturating_sub(1)..=east.saturating_add(1);
        let rows = south.saturating_sub(1)..=north.saturating_add(1);
        self.squares
            .iter()
            .filter(|(k, _)| k.2 == level && columns.contains(&k.0) && rows.contains(&k.1))
            .flat_map(|(_, square)| square.things())
            .filter(|(_, thing)| thing.tiles(&self.defs).overlaps(&area))
            .collect()
    }

    /// What is under the cursor on `tile`, topmost first: people, items, small things, walls on its edges, large
    /// things.
    pub fn pick(&self, tile: (i32, i32), level: i16) -> Vec<u32> {
        let near = Tiles {
            x: tile.0.saturating_sub(1),
            y: tile.1.saturating_sub(1),
            width: 3,
            length: 3,
        };
        let edges: Vec<Edge> = (0..4).map(|rot| edge(tile.0, tile.1, rot)).collect();
        let mut found: Vec<((u8, i32, u32), u32)> = self
            .things_in(near, level)
            .into_iter()
            .filter_map(|(uid, thing)| {
                let tiles = thing.tiles(&self.defs);
                let area = tiles.width.saturating_mul(tiles.length);
                let here = tiles.contains(tile.0, tile.1);
                let rank = match (&thing, thing.edge(&self.defs)) {
                    (Thing::Npc(_), _) if here => 0,
                    (Thing::Item(_), _) if here => 1,
                    // Its own walls before a neighbour's.
                    (_, Some(_)) if here => 3,
                    (_, Some(e)) if edges.contains(&e) => 4,
                    (Thing::Object(_), None) if here && area == 1 => 2,
                    (Thing::Object(_), None) if here => 5,
                    _ => return None,
                };
                // The newest is drawn over the older.
                Some(((rank, area, u32::MAX - uid), uid))
            })
            .collect();
        found.sort_unstable();
        found.into_iter().map(|(_, uid)| uid).collect()
    }

    /// Every entry of the kinds asked for whose footprint meets `area`, in uid order.
    pub fn in_rect(&self, area: Tiles, level: i16, kinds: Kinds) -> Vec<u32> {
        let mut found: Vec<u32> = self
            .things_in(area, level)
            .into_iter()
            .filter(|(_, thing)| kinds.has(thing.kind()))
            .map(|(uid, _)| uid)
            .collect();
        found.sort_unstable();
        found
    }

    /// The surface letter of a tile, `.` where there is none.
    pub fn ground_at(&self, tile: (i32, i32), level: i16) -> char {
        let Some(square) = self.squares.get(&key_of(tile, level)) else {
            return '.';
        };
        let (column, row) = cell(tile);
        square
            .map
            .rows
            .get(row)
            .and_then(|r| r.as_bytes().get(column))
            .map_or('.', |&b| char::from(b))
    }

    /// The height in steps of a grid corner.
    pub fn corner_height(&self, corner: (i32, i32)) -> i16 {
        let Some(square) = self.squares.get(&key_of(corner, 0)) else {
            return 0;
        };
        let (column, row) = cell(corner);
        square
            .map
            .heights
            .get(row)
            .and_then(|r| r.get(column))
            .copied()
            .unwrap_or(0)
    }

    pub fn zones(&self) -> &ZoneDoc {
        &self.zones
    }

    pub fn mirror(&self) -> Mirror {
        self.mirror
    }

    pub fn set_mirror(&mut self, mirror: Mirror) {
        self.mirror = mirror;
    }
}

/// The column and row of a tile in its square's lists: rows run from the north.
fn cell((x, y): (i32, i32)) -> (usize, usize) {
    // Both remainders are in 0..64, so these cannot fail.
    let column = usize::try_from(x.rem_euclid(SIZE)).unwrap_or(0);
    let row = usize::try_from(SIZE - 1 - y.rem_euclid(SIZE)).unwrap_or(0);
    (column, row)
}
