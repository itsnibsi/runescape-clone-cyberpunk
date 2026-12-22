//! Copying part of the map and stamping it elsewhere, and mirroring a selection.

use super::change::Delta;
use super::ops::labelled;
use super::terrain::Paint;
use super::{Document, EditError, Mirror, Motion, Thing, Tiles};

/// A piece of map, told from its south-west corner: what stamps are made of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clip {
    pub name: String,
    pub width: i32,
    pub length: i32,
    /// Tiles and route stops relative to the corner; level 0.
    pub things: Vec<Thing>,
    /// Surfaces by tile, north row first as in a map file; empty if the ground is not part of it.
    pub ground: Vec<String>,
}

fn shift(thing: &mut Thing, by: (i32, i32)) {
    let moved = |(x, y): (i32, i32)| (x.saturating_add(by.0), y.saturating_add(by.1));
    thing.set_tile(moved(thing.tile()));
    if let Thing::Npc(n) = thing {
        n.route.iter_mut().for_each(|stop| *stop = moved(*stop));
    }
}

impl Document {
    /// The entries given, and the ground of `area` if asked. The corner is `area`'s if it has an extent, else that of
    /// what the entries cover.
    pub fn copy(&self, uids: &[u32], area: Tiles, level: i16, with_ground: bool) -> Clip {
        let things: Vec<Thing> = uids
            .iter()
            .filter_map(|&uid| self.get(uid))
            .map(|(_, t)| t)
            .collect();
        let area = if area.width > 0 && area.length > 0 {
            area
        } else {
            let tiles = things.iter().map(|t| t.tiles(&self.defs));
            let bounds = tiles.fold(None, |bounds: Option<((i32, i32), (i32, i32))>, t| {
                let (low, high) = ((t.x, t.y), (t.x + t.width, t.y + t.length));
                Some(bounds.map_or((low, high), |(a, b)| {
                    (
                        (a.0.min(low.0), a.1.min(low.1)),
                        (b.0.max(high.0), b.1.max(high.1)),
                    )
                }))
            });
            bounds.map_or(area, |(low, high)| Tiles {
                x: low.0,
                y: low.1,
                width: high.0 - low.0,
                length: high.1 - low.1,
            })
        };
        let ground = if with_ground && area.width <= 192 && area.length <= 192 {
            (0..area.length)
                .rev()
                .map(|dy| {
                    (0..area.width)
                        .map(|dx| self.ground_at((area.x + dx, area.y + dy), level))
                        .collect()
                })
                .collect()
        } else {
            Vec::new()
        };
        let things = things
            .into_iter()
            .map(|mut thing| {
                shift(
                    &mut thing,
                    (area.x.saturating_neg(), area.y.saturating_neg()),
                );
                thing.set_level(0);
                thing
            })
            .collect();
        Clip {
            name: String::new(),
            width: area.width,
            length: area.length,
            things,
            ground,
        }
    }

    /// What stamping would place, and the surfaces it would paint.
    fn laid_out(
        &self,
        clip: &Clip,
        at: (i32, i32),
        level: i16,
        turns: i32,
    ) -> (Vec<Thing>, Vec<Paint>) {
        let mut things = clip.things.clone();
        let mut ground: Vec<Paint> = clip
            .ground
            .iter()
            .rev()
            .enumerate()
            .flat_map(|(dy, row)| {
                let dy = i32::try_from(dy).unwrap_or(0);
                row.chars()
                    .enumerate()
                    .map(move |(dx, surface)| ((i32::try_from(dx).unwrap_or(0), dy), surface))
            })
            .filter(|(_, surface)| *surface != '.')
            .collect();
        let (mut width, mut length) = (clip.width, clip.length);
        for _ in 0..turns.rem_euclid(4) {
            // A quarter turn that leaves the corner of the clip where it was.
            let turn = Motion::Ccw(length, length);
            things = things.iter().map(|t| turn.apply(t, &self.defs)).collect();
            for (tile, _) in &mut ground {
                *tile = turn.tile(*tile);
            }
            (width, length) = (length, width);
        }
        for thing in &mut things {
            shift(thing, at);
            thing.set_level(level);
        }
        for (tile, _) in &mut ground {
            *tile = (tile.0.saturating_add(at.0), tile.1.saturating_add(at.1));
        }
        (things, ground)
    }

    /// The entries stamping would place, for the ghost.
    pub fn clip_entries(&self, clip: &Clip, at: (i32, i32), level: i16, turns: i32) -> Vec<Thing> {
        self.laid_out(clip, at, level, turns).0
    }

    pub fn stamp(
        &mut self,
        clip: &Clip,
        at: (i32, i32),
        level: i16,
        turns: i32,
    ) -> Result<Delta, EditError> {
        let (things, mut ground) = self.laid_out(clip, at, level, turns);
        let mirror = self.mirror;
        ground = ground
            .into_iter()
            .flat_map(|(tile, surface)| mirror.tiles(tile).into_iter().map(move |t| (t, surface)))
            .collect();
        if ground.iter().any(|(_, s)| !super::SURFACES.contains(*s)) {
            return Err(EditError::new("the stamp has an unknown surface"));
        }
        let label = if clip.name.is_empty() {
            "Stamp".to_string()
        } else {
            format!("Stamp {}", clip.name)
        };
        self.edit(
            |_, _| label,
            |d, done| {
                d.set_surfaces(&ground, level, done);
                d.add_things(&things, done)
            },
        )
    }

    /// Add the mirror images of these entries that are not there yet.
    pub fn reflect(&mut self, uids: &[u32]) -> Result<Delta, EditError> {
        if !self.mirror.is_on() {
            return Err(EditError::new("turn the mirror on first"));
        }
        let mirror = self.mirror;
        let things: Vec<Thing> = uids
            .iter()
            .filter_map(|&uid| self.get(uid))
            .map(|(_, t)| t)
            .collect();
        let mut missing: Vec<Thing> = Vec::new();
        for thing in &things {
            for motions in mirror.images() {
                let image = Mirror::thing(&motions, thing, &self.defs);
                let there = thing.covers(&image, &self.defs)
                    || self
                        .things_in(image.tiles(&self.defs), image.level())
                        .iter()
                        .any(|(_, t)| t.key() == image.key() && t.same_spot(&image, &self.defs))
                    || missing.contains(&image);
                if !there {
                    missing.push(image);
                }
            }
        }
        // The images are placed as they are: no twins of twins.
        self.mirror = Mirror::default();
        let delta = self.edit(labelled("Mirror"), |d, done| d.add_things(&missing, done));
        self.mirror = mirror;
        delta
    }
}
