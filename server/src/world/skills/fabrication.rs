//! Fabrication: turning salvage back into things that work.

use super::super::items::tell;
use super::super::player::PlayerId;
use super::super::scene::Recipe;
use super::super::{Outbound, World};
use super::with_article;

pub(super) const TURN_BEATS: u64 = 4;
pub(super) const START: &str = "You start fabricating.";

impl World {
    /// One piece at the bench. Returns whether it was made.
    pub(super) fn fabricate_turn(
        &mut self,
        id: PlayerId,
        recipe: &Recipe,
        out: &mut Vec<Outbound>,
    ) -> bool {
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let what = with_article(&self.spoken_name(recipe.output));
        tell(player, format!("You make {what}."), out);
        self.craft(id, recipe, recipe.output, recipe.xp, out)
    }
}
