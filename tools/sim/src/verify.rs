//! The cross-check: seeded runs through the real server against the labs' averages. A disagreement means the formulas
//! the labs report and the code the server plays have drifted apart.

use crate::{loot, progression};
use serde_json::{Value, json};
use server::harness::TestWorld;
use server::setup::build_world;
use shared::content::Content;
use shared::skills::gather_chance;
use shared::xp::xp_for_level;
use std::collections::BTreeMap;
use std::path::Path;

/// How many standard errors a result may sit from the average before it counts as drift.
const SIGMAS: f64 = 5.0;

/// One thing compared: what the lab says and what the server did.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub what: String,
    pub expected: f64,
    pub observed: f64,
    /// Standard error of `observed` around `expected`.
    pub error: f64,
}

impl Check {
    pub fn holds(&self) -> bool {
        (self.observed - self.expected).abs() <= SIGMAS * self.error + 1e-9
    }
}

/// Seeded kills of every placed creature that drops something, against `loot`.
pub fn drops(root: &Path, seed: u64, kills: u32) -> Result<Vec<Check>, String> {
    let content = Content::load(root).map_err(|e| format!("content: {e:?}"))?;
    let mut world = build_world(root, seed, true)?;
    let mut checks = Vec::new();
    for (key, npc) in &content.defs.npcs {
        let (Some(fight), Some(id)) = (&npc.fight, content.ids.id(key)) else {
            continue;
        };
        if fight.drops.always.is_empty() && fight.drops.main.is_empty() {
            continue;
        }
        let Some(rolled) = world.sample_drops(id, kills) else {
            continue; // Not placed anywhere, so no kill of it can happen.
        };
        let expected = loot(&content.defs, key)?;
        let n = f64::from(kills);
        let mut seen: BTreeMap<u32, (u32, Vec<f64>)> = BTreeMap::new();
        for kill in &rolled {
            let mut per_kill: BTreeMap<u32, u32> = BTreeMap::new();
            for stack in kill {
                *per_kill.entry(stack.item).or_default() += stack.count;
            }
            for (item, count) in per_kill {
                seen.entry(item).or_default().0 += 1;
                seen.entry(item).or_default().1.push(f64::from(count));
            }
        }
        for (item_key, chance, average) in &expected.lines {
            let counts = content.ids.id(item_key).and_then(|i| seen.get(&i));
            let (kills_with, total) = counts.map_or((0, 0.0), |(k, c)| (*k, c.iter().sum::<f64>()));
            let observed_chance = f64::from(kills_with) / n;
            checks.push(Check {
                what: format!("{key}: {item_key} chance per kill"),
                expected: *chance,
                observed: observed_chance,
                error: (chance * (1.0 - chance) / n).sqrt(),
            });
            // Count per kill is zero on a kill without it; its spread comes from the observed counts.
            let observed_average = total / n;
            let mean_sq = counts.map_or(0.0, |(_, c)| c.iter().map(|x| x * x).sum::<f64>()) / n;
            let spread = (mean_sq - observed_average * observed_average)
                .max(0.0)
                .sqrt();
            checks.push(Check {
                what: format!("{key}: {item_key} average per kill"),
                expected: *average,
                observed: observed_average,
                error: spread / n.sqrt(),
            });
        }
    }
    Ok(checks)
}

/// Seeded gathering turns at the level a gather opens and 20 above it, against the lab's chance.
pub fn gathers(root: &Path, seed: u64, turns: u32) -> Result<Vec<Check>, String> {
    let defs = shared::content::load_defs(root).map_err(|e| format!("content: {e:?}"))?;
    let mut checks = Vec::new();
    let mut done = std::collections::BTreeSet::new();
    for skill in crate::stats().ids() {
        for method in progression::methods(&defs, skill) {
            let progression::Kind::Gather(chance) = method.kind else {
                continue;
            };
            for level in [method.level, method.level.saturating_add(20).min(99)] {
                if !done.insert((skill, method.level, chance, level)) {
                    continue;
                }
                // The roll only reads the player's level, so open ground will do.
                let cfg = server::world::WorldConfig {
                    seed,
                    ..Default::default()
                };
                let mut w = TestWorld::with_map(cfg, server::world::demo::open_map());
                w.join_with_skills(&[(
                    shared::numeric::sat_u8(skill.index()),
                    xp_for_level(level),
                )]);
                w.step(2);
                let worked = w
                    .world
                    .sample_gather(skill, method.level, chance, turns)
                    .ok_or("nobody joined")?;
                let p = f64::from(gather_chance(chance, level, method.level)) / 100.0;
                let n = f64::from(turns);
                checks.push(Check {
                    what: format!(
                        "{} at level {level}: turns that bring something",
                        method.key
                    ),
                    expected: p,
                    observed: f64::from(worked) / n,
                    error: (p * (1.0 - p) / n).sqrt(),
                });
            }
        }
    }
    Ok(checks)
}

pub fn report(seed: u64, checks: &[Check]) -> Value {
    json!({
        "seed": seed,
        "sigmas": SIGMAS,
        "checked": checks.len(),
        "drifted": checks.iter().filter(|c| !c.holds()).map(|c| json!({
            "what": c.what, "expected": c.expected, "observed": c.observed, "error": c.error,
        })).collect::<Vec<_>>(),
        "ok": checks.iter().all(Check::holds),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_result_far_from_the_average_is_drift() {
        let fine = Check {
            what: "x".into(),
            expected: 0.5,
            observed: 0.51,
            error: 0.01,
        };
        let drifted = Check {
            observed: 0.6,
            ..fine.clone()
        };
        assert!(fine.holds());
        assert!(!drifted.holds());
        let sure = Check {
            what: "y".into(),
            expected: 1.0,
            observed: 1.0,
            error: 0.0,
        };
        assert!(sure.holds());
        assert!(
            !Check {
                observed: 0.99,
                ..sure
            }
            .holds()
        );
    }

    #[test]
    fn the_real_server_agrees_with_the_labs_and_gives_the_same_answer_twice() {
        let root = Path::new("../../content");
        let first = drops(root, 1, 4000).expect("drops");
        assert!(!first.is_empty(), "some placed creature drops something");
        let bad: Vec<_> = first.iter().filter(|c| !c.holds()).collect();
        assert!(bad.is_empty(), "drops drifted: {bad:?}");
        assert_eq!(
            first,
            drops(root, 1, 4000).expect("drops again"),
            "same seed, same kills"
        );
        let other = drops(root, 2, 4000).expect("drops");
        assert_ne!(first, other, "another seed rolls differently");
        let turns = gathers(root, 1, 4000).expect("gathers");
        assert!(!turns.is_empty());
        let bad: Vec<_> = turns.iter().filter(|c| !c.holds()).collect();
        assert!(bad.is_empty(), "gathers drifted: {bad:?}");
    }
}
