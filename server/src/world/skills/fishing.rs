//! Fishing: a line or a trap in water that is not always clean.

use super::super::items::tell;
use super::super::player::PlayerId;
use super::super::scene::Gather;
use super::super::{Outbound, World};
use super::with_article;

pub(super) const TURN_BEATS: u64 = 4;
pub(super) const START: &str = "You start fishing.";
/// Said to whoever was fishing a spot that has gone elsewhere.
pub(in crate::world) const MOVED: &str = "The fish have moved on.";

impl World {
    /// One try at the water. Returns whether to carry on.
    pub(super) fn fish_turn(
        &mut self,
        id: PlayerId,
        gather: &Gather,
        out: &mut Vec<Outbound>,
    ) -> bool {
        if !self.roll_gather(id, gather) {
            return true;
        }
        let Some(player) = self.players.get(&id) else {
            return false;
        };
        let what = with_article(&self.spoken_name(gather.item));
        tell(player, format!("You catch {what}."), out);
        self.take_gathered(id, gather, out)
    }
}
