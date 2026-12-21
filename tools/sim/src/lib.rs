//! Balance labs: what the content's numbers add up to, worked out from the same formulas and drop weights the server
//! uses (the combat scripts, the drop tables), so tuning can start from figures rather than feel.

pub mod chain;
pub mod progression;
pub mod quest;
pub mod verify;

/// The stats the game ships with; the labs speak of skills by their short names.
pub fn stats() -> &'static StatTable {
    static STATS: LazyLock<StatTable> = LazyLock::new(StatTable::shipped);
    &STATS
}

use serde_json::{Value, json};
use server::script::{ScriptHost, read_sources};
use shared::combat::{HEALTH_PER_LEVEL, UNARMED_SPEED_BEATS};
use shared::content::{Content, Defs};
use shared::stats::StatTable;
use std::path::Path;
use std::sync::LazyLock;

/// The game's own combat maths, asked of its scripts (`content/scripts/server/combat/formulas.luau`): the labs have no
/// copy of the formulas to drift from the game's.
pub struct Rules {
    host: ScriptHost,
}

impl Rules {
    /// The shipped scripts under `root`, loaded as the server loads them.
    pub fn load(root: &Path) -> Result<Rules, String> {
        let content = Content::load(root).map_err(|e| format!("content: {e:?}"))?;
        let sources = read_sources(root).map_err(|e| format!("scripts: {e}"))?;
        let host = ScriptHost::load(&sources, &content).map_err(|e| e.join("; "))?;
        Ok(Rules { host })
    }

    fn ask(&self, formula: &str, args: &[i64]) -> Result<u32, String> {
        let answer = self.host.formula(formula, args)?;
        u32::try_from(answer).map_err(|_| format!("{formula} answered {answer}"))
    }

    /// The chance in thousandths that a swing lands.
    pub fn hit_chance(
        &self,
        attack: u8,
        accuracy: u32,
        defence: u8,
        armour: u32,
    ) -> Result<u32, String> {
        self.ask(
            "hit_chance",
            &[
                attack.into(),
                accuracy.into(),
                defence.into(),
                armour.into(),
            ],
        )
    }

    /// The percent chance a gathering turn brings something, for someone at `level` on a thing needing `needed`.
    pub fn gather_chance(&self, chance: [u8; 2], level: u8, needed: u8) -> Result<u32, String> {
        self.ask(
            "gather_chance",
            &[
                chance[0].into(),
                chance[1].into(),
                level.into(),
                needed.into(),
            ],
        )
    }

    /// The percent chance a turn over a fire burns what it makes.
    pub fn burn_chance(&self, chance: u8, stops: u8, level: u8, needed: u8) -> Result<u32, String> {
        self.ask(
            "burn_chance",
            &[chance.into(), stops.into(), level.into(), needed.into()],
        )
    }

    /// The largest ordinary hit.
    pub fn max_hit(&self, strength: u8, damage: u32) -> Result<u32, String> {
        self.ask("max_hit", &[strength.into(), damage.into()])
    }
}

/// A player's side of a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Build {
    pub attack: u8,
    pub strength: u8,
    pub defence: u8,
    pub constitution: u8,
    pub accuracy: u32,
    pub damage: u32,
    pub armour: u32,
    /// Beats between swings.
    pub speed: u8,
}

impl Default for Build {
    fn default() -> Self {
        Build {
            attack: 1,
            strength: 1,
            defence: 1,
            constitution: shared::combat::START_CONSTITUTION,
            accuracy: 0,
            damage: 0,
            armour: 0,
            speed: UNARMED_SPEED_BEATS,
        }
    }
}

/// One side's output against the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offence {
    pub hit_chance: f64,
    pub max_hit: u32,
    /// Damage per swing, counting misses. A hit is anything from 0 to the maximum, evenly.
    pub per_swing: f64,
    /// Beats between swings.
    pub speed: u8,
}

impl Offence {
    pub fn new(chance_permille: u32, most: u32, speed: u8) -> Self {
        let hit_chance = f64::from(chance_permille) / 1000.0;
        Offence {
            hit_chance,
            max_hit: most,
            per_swing: hit_chance * f64::from(most) / 2.0,
            speed: speed.max(1),
        }
    }

    pub fn per_beat(&self) -> f64 {
        self.per_swing / f64::from(self.speed)
    }

    /// Beats to deal `health` on average, or `None` when it never would.
    pub fn beats_to_deal(&self, health: u32) -> Option<f64> {
        (self.per_beat() > 0.0).then(|| f64::from(health) / self.per_beat())
    }
}

/// The two sides of a fight with an NPC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fight {
    pub player: Offence,
    pub npc: Offence,
    pub npc_health: u32,
    pub player_health: u32,
}

impl Fight {
    /// Beats until the NPC is down, and until the player is, on average.
    pub fn beats(&self) -> (Option<f64>, Option<f64>) {
        (
            self.player.beats_to_deal(self.npc_health),
            self.npc.beats_to_deal(self.player_health),
        )
    }

    /// Who wins on average: `Some(true)` the player.
    pub fn player_wins(&self) -> Option<bool> {
        match self.beats() {
            (Some(win), Some(lose)) => Some(win <= lose),
            (Some(_), None) => Some(true),
            (None, Some(_)) => Some(false),
            (None, None) => None,
        }
    }
}

/// `npc` fighting `build`, or why it cannot.
pub fn combat(rules: &Rules, defs: &Defs, npc_key: &str, build: Build) -> Result<Fight, String> {
    let npc = defs
        .npcs
        .get(npc_key)
        .ok_or_else(|| format!("no npc {npc_key}"))?;
    let fight = npc
        .fight
        .as_ref()
        .ok_or_else(|| format!("{npc_key} does not fight"))?;
    let player_chance =
        rules.hit_chance(build.attack, build.accuracy, fight.defence, fight.armour)?;
    let npc_chance = rules.hit_chance(fight.attack, fight.accuracy, build.defence, build.armour)?;
    Ok(Fight {
        player: Offence::new(
            player_chance,
            rules.max_hit(build.strength, build.damage)?,
            build.speed,
        ),
        npc: Offence::new(
            npc_chance,
            rules.max_hit(fight.strength, fight.damage)?,
            fight.speed,
        ),
        npc_health: fight.health,
        player_health: u32::from(build.constitution) * HEALTH_PER_LEVEL,
    })
}

/// A beat count as seconds (six ticks of 100 ms), for reading.
fn seconds(beats: Option<f64>) -> Value {
    beats.map_or(Value::Null, |b| json!((b * 0.6 * 10.0).round() / 10.0))
}

pub fn combat_report(npc_key: &str, fight: &Fight) -> Value {
    let (win, lose) = fight.beats();
    json!({
        "npc": npc_key,
        "player": {"hit_chance": fight.player.hit_chance, "max_hit": fight.player.max_hit,
            "per_swing": fight.player.per_swing, "health": fight.player_health},
        "npc_side": {"hit_chance": fight.npc.hit_chance, "max_hit": fight.npc.max_hit,
            "per_swing": fight.npc.per_swing, "health": fight.npc_health},
        "seconds_to_defeat_npc": seconds(win),
        "seconds_to_be_defeated": seconds(lose),
        "player_wins_on_average": fight.player_wins(),
    })
}

/// What one kill of `npc_key` is worth on average.
#[derive(Clone, Debug, PartialEq)]
pub struct Loot {
    /// `(item key, chance of at least one per kill, average count per kill)`.
    pub lines: Vec<(String, f64, f64)>,
    /// Value of the average kill, from the items' `value`.
    pub value_per_kill: f64,
}

fn mean(count: [u32; 2]) -> f64 {
    f64::from(count[0] + count[1]) / 2.0
}

pub fn loot(defs: &Defs, npc_key: &str) -> Result<Loot, String> {
    let npc = defs
        .npcs
        .get(npc_key)
        .ok_or_else(|| format!("no npc {npc_key}"))?;
    let drops = &npc
        .fight
        .as_ref()
        .ok_or_else(|| format!("{npc_key} does not fight"))?
        .drops;
    let total: u32 = drops.main.iter().map(|d| d.weight).sum::<u32>() + drops.nothing;
    let mut lines: Vec<(String, f64, f64)> = drops
        .always
        .iter()
        .map(|d| (d.item.clone(), 1.0, mean(d.count)))
        .collect();
    for d in &drops.main {
        let chance = if total == 0 {
            0.0
        } else {
            f64::from(d.weight) / f64::from(total)
        };
        lines.push((d.item.clone(), chance, chance * mean(d.count)));
    }
    let value_per_kill = lines
        .iter()
        .map(|(key, _, average)| average * defs.items.get(key).map_or(0.0, |i| f64::from(i.value)))
        .sum();
    Ok(Loot {
        lines,
        value_per_kill,
    })
}

/// Kills for an even chance of seeing a drop that comes with `chance` each time, or `None` if it never does.
pub fn kills_for_even_odds(chance: f64) -> Option<f64> {
    (chance > 0.0 && chance < 1.0).then(|| (0.5_f64).ln() / (1.0 - chance).ln())
}

pub fn loot_report(npc_key: &str, loot: &Loot) -> Value {
    json!({
        "npc": npc_key,
        "value_per_kill": loot.value_per_kill,
        "drops": loot.lines.iter().map(|(item, chance, average)| json!({
            "item": item, "chance_per_kill": chance, "average_per_kill": average,
            "kills_for_even_odds": kills_for_even_odds(*chance).map(f64::ceil),
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_even_match_is_even_per_swing() {
        // Equal levels, asked of the game's own scripts.
        let rules = Rules::load(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../content"
        )))
        .unwrap();
        let chance = rules.hit_chance(10, 0, 10, 0).unwrap();
        let side = Offence::new(chance, 10, 4);
        // Equal levels land about half the swings; a hit averages half the maximum.
        assert!((side.hit_chance - 0.5).abs() < 0.02);
        assert!((side.per_swing - side.hit_chance * 5.0).abs() < 1e-9);
        assert!((side.per_beat() - side.per_swing / 4.0).abs() < 1e-9);
    }

    #[test]
    fn damage_that_never_lands_never_wins() {
        let nothing = Offence::new(0, 10, 4);
        assert_eq!(nothing.beats_to_deal(10), None);
        let some = Offence::new(1000, 10, 1);
        assert_eq!(some.beats_to_deal(10), Some(2.0));
    }

    #[test]
    fn the_stronger_side_wins() {
        let strong = Offence::new(800, 20, 4);
        let weak = Offence::new(200, 2, 4);
        let fight = Fight {
            player: strong,
            npc: weak,
            npc_health: 30,
            player_health: 100,
        };
        assert_eq!(fight.player_wins(), Some(true));
        let swapped = Fight {
            player: weak,
            npc: strong,
            ..fight
        };
        assert_eq!(swapped.player_wins(), Some(false));
    }

    #[test]
    fn even_odds_of_a_one_in_ten_drop_take_seven_kills() {
        let kills = kills_for_even_odds(0.1).expect("it can drop");
        assert!((kills - 6.58).abs() < 0.01);
        assert_eq!(kills_for_even_odds(0.0), None);
        assert_eq!(kills_for_even_odds(1.0), None);
    }
}
