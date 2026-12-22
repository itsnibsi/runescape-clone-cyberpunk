//! An entry of a map square and the geometry of moving it about: footprints, wall edges, turning and mirroring.

use crate::content::{Defs, ObjectShape};
use crate::map::{Condition, EntryKind, ItemSpawn, NpcSpawn, Placement};
use crate::reach::Footprint;

/// One entry of a square: an object, a person or a spawned item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Thing {
    Object(Placement),
    Npc(NpcSpawn),
    Item(ItemSpawn),
}

/// A rectangle of tiles: south-west tile, then size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tiles {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub length: i32,
}

impl Tiles {
    /// The tiles of a map square.
    pub fn of_square((sx, sy, _): super::Key) -> Tiles {
        Tiles {
            x: sx.saturating_mul(super::SIZE),
            y: sy.saturating_mul(super::SIZE),
            width: super::SIZE,
            length: super::SIZE,
        }
    }

    /// The smallest rectangle round the tiles of a square whose row (northernmost first) and column `differs` names;
    /// `None` if it names none.
    pub fn changed_in(key: super::Key, differs: impl Fn(usize, usize) -> bool) -> Option<Tiles> {
        let whole = Tiles::of_square(key);
        let mut found: Option<(i32, i32, i32, i32)> = None;
        for (row, down) in (0..super::SIZE).enumerate() {
            for (column, east) in (0..super::SIZE).enumerate() {
                if differs(row, column) {
                    let up = super::SIZE - 1 - down;
                    let (west, south, last, north) = found.unwrap_or((east, up, east, up));
                    found = Some((west.min(east), south.min(up), last.max(east), north.max(up)));
                }
            }
        }
        found.map(|(west, south, last, north)| Tiles {
            x: whole.x + west,
            y: whole.y + south,
            width: last - west + 1,
            length: north - south + 1,
        })
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        (self.x..self.x.saturating_add(self.width)).contains(&x)
            && (self.y..self.y.saturating_add(self.length)).contains(&y)
    }

    pub fn overlaps(&self, other: &Tiles) -> bool {
        self.x < other.x.saturating_add(other.width)
            && other.x < self.x.saturating_add(self.width)
            && self.y < other.y.saturating_add(other.length)
            && other.y < self.y.saturating_add(self.length)
    }
}

/// The edge a wall stands on, the same from either side of it: whether it runs east-west, and the corner it starts at.
pub type Edge = (bool, i32, i32);

pub fn edge(x: i32, y: i32, rot: u8) -> Edge {
    match rot % 4 {
        0 => (true, x, y.saturating_add(1)),
        1 => (false, x, y),
        2 => (true, x, y),
        _ => (false, x.saturating_add(1), y),
    }
}

impl Thing {
    pub fn kind(&self) -> EntryKind {
        match self {
            Thing::Object(_) => EntryKind::Object,
            Thing::Npc(_) => EntryKind::Npc,
            Thing::Item(_) => EntryKind::Item,
        }
    }

    pub fn key(&self) -> &str {
        match self {
            Thing::Object(o) => &o.key,
            Thing::Npc(n) => &n.key,
            Thing::Item(i) => &i.key,
        }
    }

    pub fn set_key(&mut self, key: &str) {
        let slot = match self {
            Thing::Object(o) => &mut o.key,
            Thing::Npc(n) => &mut n.key,
            Thing::Item(i) => &mut i.key,
        };
        key.clone_into(slot);
    }

    /// The anchor tile.
    pub fn tile(&self) -> (i32, i32) {
        match self {
            Thing::Object(o) => (o.x, o.y),
            Thing::Npc(n) => (n.x, n.y),
            Thing::Item(i) => (i.x, i.y),
        }
    }

    pub fn set_tile(&mut self, (x, y): (i32, i32)) {
        match self {
            Thing::Object(o) => (o.x, o.y) = (x, y),
            Thing::Npc(n) => (n.x, n.y) = (x, y),
            Thing::Item(i) => (i.x, i.y) = (x, y),
        }
    }

    pub fn level(&self) -> i16 {
        match self {
            Thing::Object(o) => o.plane,
            Thing::Npc(n) => n.plane,
            Thing::Item(i) => i.plane,
        }
    }

    pub fn set_level(&mut self, level: i16) {
        match self {
            Thing::Object(o) => o.plane = level,
            Thing::Npc(n) => n.plane = level,
            Thing::Item(i) => i.plane = level,
        }
    }

    pub fn rot(&self) -> u8 {
        match self {
            Thing::Object(o) => o.rot,
            _ => 0,
        }
    }

    /// When it is there; items always are.
    pub fn condition(&self) -> Condition<'_> {
        match self {
            Thing::Object(o) => o.condition(),
            Thing::Npc(n) => n.condition(),
            Thing::Item(_) => Condition::default(),
        }
    }

    /// Whether this is a piece that stands on the edge of a tile.
    pub fn is_wall(&self, defs: &Defs) -> bool {
        matches!(self, Thing::Object(o)
            if defs.objects.get(&o.key).is_some_and(|d| d.shape == ObjectShape::Wall))
    }

    /// The edge it stands on, if it is a wall.
    pub fn edge(&self, defs: &Defs) -> Option<Edge> {
        let (x, y) = self.tile();
        self.is_wall(defs).then(|| edge(x, y, self.rot()))
    }

    /// The tiles it covers. Something with an unknown key covers its anchor.
    pub fn tiles(&self, defs: &Defs) -> Tiles {
        let (x, y) = self.tile();
        let square = |size: i32| Tiles {
            x,
            y,
            width: size,
            length: size,
        };
        match self {
            Thing::Object(o) => defs.objects.get(&o.key).map_or_else(
                || square(1),
                |def| {
                    let f = Footprint::of_object(def, o.x, o.y, o.rot, o.plane);
                    Tiles {
                        x: f.x,
                        y: f.y,
                        width: f.width,
                        length: f.length,
                    }
                },
            ),
            Thing::Npc(n) => square(defs.npcs.get(&n.key).map_or(1, |d| i32::from(d.size))),
            Thing::Item(_) => square(1),
        }
    }

    /// Whether the two stand on the same spot: the same edge for walls, the same anchor and turn for anything else.
    pub fn same_spot(&self, other: &Thing, defs: &Defs) -> bool {
        if self.kind() != other.kind() || self.level() != other.level() {
            return false;
        }
        match (self.edge(defs), other.edge(defs)) {
            (Some(a), Some(b)) => a == b,
            (None, None) => self.tile() == other.tile() && self.rot() == other.rot(),
            _ => false,
        }
    }

    /// Whether `image`, a mirror of this, covers what this covers, so that no second one is wanted.
    pub fn covers(&self, image: &Thing, defs: &Defs) -> bool {
        match (self.edge(defs), image.edge(defs)) {
            (Some(a), Some(b)) => a == b,
            _ => self.tiles(defs) == image.tiles(defs),
        }
    }
}

/// One way of moving things about the grid. Points it turns or mirrors about are doubled, so that they can lie on a
/// tile line or through the middle of a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// East becomes west, about the line `x = axis2 / 2`.
    FlipX(i32),
    /// North becomes south, about the line `y = axis2 / 2`.
    FlipY(i32),
    /// A quarter turn counter-clockwise about `(px / 2, py / 2)`. `px` and `py` are both even or both odd.
    Ccw(i32, i32),
}

impl Motion {
    /// A quarter turn about a doubled pivot, moved half a tile north if it would not land things on the grid.
    pub fn about((px, py): (i32, i32)) -> Motion {
        let odd = px.rem_euclid(2) != py.rem_euclid(2);
        Motion::Ccw(px, py.saturating_add(i32::from(odd)))
    }

    pub fn tiles(self, t: Tiles) -> Tiles {
        match self {
            Motion::FlipX(axis2) => Tiles {
                x: axis2.saturating_sub(t.x).saturating_sub(t.width),
                ..t
            },
            Motion::FlipY(axis2) => Tiles {
                y: axis2.saturating_sub(t.y).saturating_sub(t.length),
                ..t
            },
            Motion::Ccw(px, py) => Tiles {
                x: (px.saturating_add(py) / 2)
                    .saturating_sub(t.y)
                    .saturating_sub(t.length),
                y: (py.saturating_sub(px) / 2).saturating_add(t.x),
                width: t.length,
                length: t.width,
            },
        }
    }

    pub fn tile(self, (x, y): (i32, i32)) -> (i32, i32) {
        let t = self.tiles(Tiles {
            x,
            y,
            width: 1,
            length: 1,
        });
        (t.x, t.y)
    }

    /// A corner of the grid.
    pub fn corner(self, (x, y): (i32, i32)) -> (i32, i32) {
        let t = self.tiles(Tiles {
            x,
            y,
            width: 0,
            length: 0,
        });
        (t.x, t.y)
    }

    fn rot(self, rot: u8) -> u8 {
        let rot = rot % 4;
        match self {
            Motion::FlipX(_) => [0, 3, 2, 1][usize::from(rot)],
            Motion::FlipY(_) => [2, 1, 0, 3][usize::from(rot)],
            Motion::Ccw(..) => (rot + 1) % 4,
        }
    }

    /// Where something of `size` tiles square anchored on `tile` comes to be anchored.
    fn square(self, (x, y): (i32, i32), size: i32) -> (i32, i32) {
        let t = self.tiles(Tiles {
            x,
            y,
            width: size,
            length: size,
        });
        (t.x, t.y)
    }

    /// `thing` moved this way, so that what it covers is exactly the image of what it covered.
    pub fn apply(self, thing: &Thing, defs: &Defs) -> Thing {
        let mut out = thing.clone();
        match &mut out {
            Thing::Object(o) => {
                let target = self.tiles(thing.tiles(defs));
                o.rot = self.rot(o.rot);
                let (nx, ny) = o.nudge;
                o.nudge = match self {
                    Motion::FlipX(_) => (nx.saturating_neg(), ny),
                    Motion::FlipY(_) => (nx, ny.saturating_neg()),
                    Motion::Ccw(..) => (ny.saturating_neg(), nx),
                };
                if !matches!(self, Motion::Ccw(..)) {
                    o.yaw = o.yaw.saturating_neg();
                    if let Some(image) = defs.mirror_image(&o.key) {
                        image.clone_into(&mut o.key);
                    }
                }
                // Where the footprint of this turn begins, told from its anchor.
                o.x = 0;
                o.y = 0;
                let offset = Thing::Object(o.clone()).tiles(defs);
                o.x = target.x.saturating_sub(offset.x);
                o.y = target.y.saturating_sub(offset.y);
            }
            Thing::Npc(n) => {
                let size = defs.npcs.get(&n.key).map_or(1, |d| i32::from(d.size));
                (n.x, n.y) = self.square((n.x, n.y), size);
                for stop in &mut n.route {
                    *stop = self.square(*stop, size);
                }
            }
            Thing::Item(i) => (i.x, i.y) = self.tile((i.x, i.y)),
        }
        out
    }
}

/// The live mirror: which axes, and where they lie (doubled).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mirror {
    pub east_west: bool,
    pub north_south: bool,
    pub axis2: (i32, i32),
}

impl Mirror {
    pub fn is_on(&self) -> bool {
        self.east_west || self.north_south
    }

    /// Each image the mirror makes, as the motions that make it.
    pub fn images(&self) -> Vec<Vec<Motion>> {
        let x = Motion::FlipX(self.axis2.0);
        let y = Motion::FlipY(self.axis2.1);
        match (self.east_west, self.north_south) {
            (false, false) => Vec::new(),
            (true, false) => vec![vec![x]],
            (false, true) => vec![vec![y]],
            (true, true) => vec![vec![x], vec![y], vec![x, y]],
        }
    }

    pub fn thing(motions: &[Motion], thing: &Thing, defs: &Defs) -> Thing {
        motions.iter().fold(thing.clone(), |t, m| m.apply(&t, defs))
    }

    /// The other things that mirroring `thing` calls for: none that stands where it or another image already does.
    pub fn twins(&self, thing: &Thing, defs: &Defs) -> Vec<Thing> {
        let mut twins: Vec<Thing> = Vec::new();
        for motions in self.images() {
            let image = Mirror::thing(&motions, thing, defs);
            if !thing.covers(&image, defs) && !twins.iter().any(|t| t.covers(&image, defs)) {
                twins.push(image);
            }
        }
        twins
    }

    /// `tile` and its images, each once.
    pub fn tiles(&self, tile: (i32, i32)) -> Vec<(i32, i32)> {
        self.points(tile, Motion::tile)
    }

    /// A grid corner and its images, each once.
    pub fn corners(&self, corner: (i32, i32)) -> Vec<(i32, i32)> {
        self.points(corner, Motion::corner)
    }

    fn points(
        &self,
        point: (i32, i32),
        apply: fn(Motion, (i32, i32)) -> (i32, i32),
    ) -> Vec<(i32, i32)> {
        let mut all = vec![point];
        for motions in self.images() {
            let image = motions.iter().fold(point, |p, &m| apply(m, p));
            if !all.contains(&image) {
                all.push(image);
            }
        }
        all
    }
}
