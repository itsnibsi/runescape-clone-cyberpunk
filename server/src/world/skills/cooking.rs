//! Cooking: making the catch safe to eat, when it does not burn.

use super::super::items::tell;
use super::super::player::PlayerId;
use super::super::scene::Recipe;
use super::super::{Outbound, World};
use super::with_article;

pub(super) const TURN_BEATS: u64 = 3;
pub(super) const START: &str = "You start cooking.";

impl World {
    /// One thing over the fire. Returns whether anything came off it, burnt or not.
    pub(super) fn cook_turn(
        &mut self,
        id: PlayerId,
        recipe: &Recipe,
        out: &mut Vec<Outbound>,
    ) -> bool {
        let level = self.level(id, recipe.skill);
        let burnt = recipe
            .burns
            .filter(|b| self.rng.percent(b.chance_at(level, recipe.level)));
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let what = self.spoken_name(recipe.output);
        let (text, result, xp) = match burnt {
            Some(burn) => (format!("You burn the {what}."), burn.item, 0),
            None => (
                format!("You cook {}.", with_article(&what)),
                recipe.output,
                recipe.xp,
            ),
        };
        tell(player, text, out);
        self.craft(id, recipe, result, xp, out)
    }
}
