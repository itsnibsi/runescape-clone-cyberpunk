//! What of the world is there at each stage of a character's progress. A placed object or NPC may name a var and the
//! values it is there for ("appears when" in the map editor); what blocks the way then differs from player to player.
//! The server and the client both work it out here.

use crate::collision::{CollisionFlags, CollisionMap};
use crate::coords::TileCoord;
use crate::map::Condition;
use std::sync::Arc;

/// One condition some entry of the maps has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct When {
    /// The var's key.
    pub var: String,
    pub from: Option<i32>,
    pub until: Option<i32>,
}

impl When {
    fn condition(&self) -> Condition<'_> {
        Condition {
            var: Some(&self.var),
            from: self.from,
            until: self.until,
        }
    }

    /// Whether what has this condition is there while the var is `value`.
    pub fn holds(&self, value: i32) -> bool {
        self.from.is_none_or(|from| value >= from) && self.until.is_none_or(|until| value < until)
    }
}

/// What a conditional object adds to one tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Block {
    /// Index into `Stages::whens`.
    when: usize,
    tile: TileCoord,
    flags: CollisionFlags,
}

/// The distinct conditions in the maps, and what blocks the way under each.
#[derive(Clone, Default)]
pub struct Stages {
    whens: Vec<When>,
    /// The collision with nothing conditional in it.
    base: CollisionMap,
    blocks: Vec<Block>,
}

impl Stages {
    pub fn new(base: CollisionMap) -> Stages {
        Stages {
            base,
            ..Stages::default()
        }
    }

    /// The conditions, in the order `holding` answers for them.
    pub fn whens(&self) -> &[When] {
        &self.whens
    }

    /// The index of a condition; `None` for what is always there.
    pub fn index_of(&self, condition: &Condition<'_>) -> Option<usize> {
        condition.var?;
        self.whens.iter().position(|w| w.condition() == *condition)
    }

    /// The same, noting a condition not met before.
    pub fn note(&mut self, condition: &Condition<'_>) -> Option<usize> {
        let var = condition.var?;
        self.index_of(condition).or_else(|| {
            self.whens.push(When {
                var: var.to_string(),
                from: condition.from,
                until: condition.until,
            });
            Some(self.whens.len() - 1)
        })
    }

    /// `flags` block `tile` while condition `when` holds, or always.
    pub fn block(&mut self, when: Option<usize>, tile: TileCoord, flags: CollisionFlags) {
        match when {
            None => self.base.add(tile, flags),
            Some(_) if flags == CollisionFlags::EMPTY => {}
            Some(when) => self.blocks.push(Block { when, tile, flags }),
        }
    }

    /// Which conditions hold for the var values `value` gives.
    pub fn holding(&self, value: impl Fn(&str) -> i32) -> Vec<bool> {
        self.whens.iter().map(|w| w.holds(value(&w.var))).collect()
    }

    /// Which conditions can hold at some moment when condition `when` does.
    pub fn beside(&self, when: usize) -> Vec<bool> {
        let Some(own) = self.whens.get(when) else {
            return vec![true; self.whens.len()];
        };
        let own = own.condition();
        let others = self.whens.iter();
        others.map(|w| own.coexists(&w.condition())).collect()
    }

    /// What blocks the way with nothing conditional there: the most open the world ever is.
    pub fn base(&self) -> &CollisionMap {
        &self.base
    }

    /// What blocks the way while exactly the conditions of `holding` hold.
    pub fn collision(&self, holding: &[bool]) -> CollisionMap {
        let mut map = self.base.clone();
        for block in &self.blocks {
            if holding.get(block.when).copied().unwrap_or(false) {
                map.add(block.tile, block.flags);
            }
        }
        map
    }

    /// For each condition, what can be in the way of something that is only there while it holds.
    pub fn beside_maps(&self) -> Vec<Arc<CollisionMap>> {
        (0..self.whens.len())
            .map(|when| Arc::new(self.collision(&self.beside(when))))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use CollisionFlags as F;

    fn when(var: &str, from: Option<i32>, until: Option<i32>) -> Condition<'_> {
        Condition {
            var: Some(var),
            from,
            until,
        }
    }

    fn t(x: i32) -> TileCoord {
        TileCoord::new(x, 0, 0)
    }

    /// Rubble on tile 1 before stage 2, a wall on it from stage 2, and a shed on tile 3 that goes by another var.
    fn town() -> Stages {
        let mut base = CollisionMap::new();
        base.load_square(0, 0, 0);
        let mut stages = Stages::new(base);
        for (condition, tile, flags) in [
            (when("var.town", None, Some(2)), 1, F::BLOCKED),
            (when("var.town", Some(2), None), 1, F::WALL_N),
            (when("var.shed", Some(1), None), 3, F::BLOCKED),
        ] {
            let index = stages.note(&condition);
            stages.block(index, t(tile), flags);
        }
        stages
    }

    #[test]
    fn a_condition_holds_from_one_value_until_another() {
        let ranged = |from, until| When {
            var: "var.town".into(),
            from,
            until,
        };
        let held = |w: When| (0..5).filter(|&v| w.holds(v)).collect::<Vec<_>>();
        assert_eq!(held(ranged(Some(1), Some(3))), [1, 2]);
        assert_eq!(held(ranged(None, Some(1))), [0]);
        assert_eq!(held(ranged(Some(4), None)), [4]);
    }

    #[test]
    fn the_way_is_blocked_by_what_is_there_and_nothing_else() {
        let stages = town();
        let at = |town, shed| {
            let holding = stages.holding(|var| if var == "var.town" { town } else { shed });
            let map = stages.collision(&holding);
            (map.get(t(1)), map.get(t(3)))
        };
        assert_eq!(at(0, 0), (F::BLOCKED, F::EMPTY));
        assert_eq!(at(2, 0), (F::WALL_N, F::EMPTY));
        assert_eq!(at(2, 1), (F::WALL_N, F::BLOCKED));
    }

    #[test]
    fn a_tile_that_is_blocked_for_good_stays_so_when_a_stage_is_over() {
        let mut stages = town();
        stages.block(None, t(1), F::BLOCKED);
        let open = stages.collision(&[false; 3]);
        assert_eq!(open.get(t(1)), F::BLOCKED);
    }

    #[test]
    fn a_condition_is_noted_once_and_nothing_conditional_has_no_index() {
        let mut stages = town();
        assert_eq!(stages.note(&when("var.town", Some(2), None)), Some(1));
        assert_eq!(stages.whens().len(), 3);
        assert_eq!(stages.note(&Condition::default()), None);
    }

    #[test]
    fn only_what_can_be_there_at_the_same_time_is_beside_something() {
        let stages = town();
        // Rubble is never there with the wall, but the shed may be.
        assert_eq!(stages.beside(0), [true, false, true]);
        assert_eq!(stages.beside_maps()[1].get(t(1)), F::WALL_N);
    }
}
