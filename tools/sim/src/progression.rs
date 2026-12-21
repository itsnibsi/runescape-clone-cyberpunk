//! Progression Lab: how many turns and how much time a skill's levels take, from the content's gathers and recipes,
//! the XP curve and the same chance formulas the server rolls with.

use crate::Rules;
use serde_json::{Value, json};
use shared::content::Defs;
use shared::stats::StatId;
use shared::xp::{MAX_LEVEL, xp_for_level};

/// What a method's turn is, for working out how often it pays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Brings its item with the chance `[at the level it needs, 20 levels above]`.
    Gather([u8; 2]),
    /// Always makes its output, unless it can burn: `(chance, stops)`. A burnt turn gives no XP.
    Make(Option<(u8, u8)>),
}

/// One way to train a skill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Method {
    pub key: String,
    pub level: u8,
    /// XP for a turn that works.
    pub xp: u32,
    pub kind: Kind,
}

impl Method {
    /// XP a turn is worth on average for someone at `level`, by the chances of the game's own scripts.
    pub fn xp_per_turn(&self, rules: &Rules, level: u8) -> Result<f64, String> {
        let works = match self.kind {
            Kind::Gather(chance) => {
                f64::from(rules.gather_chance(chance, level, self.level)?) / 100.0
            }
            Kind::Make(None) => 1.0,
            Kind::Make(Some((chance, stops))) => {
                1.0 - f64::from(rules.burn_chance(chance, stops, level, self.level)?) / 100.0
            }
        };
        Ok(works * f64::from(self.xp))
    }
}

/// Every way to train `skill` in the content: what its objects and npcs gather, and its recipes.
pub fn methods(defs: &Defs, skill: StatId) -> Vec<Method> {
    let mut found: Vec<Method> = defs
        .gathers()
        .filter(|(_, g, _)| crate::stats().id(&g.stat) == Some(skill))
        .map(|(key, g, _)| Method {
            key: format!("{key} -> {}", g.item),
            level: g.level,
            xp: g.xp,
            kind: Kind::Gather(g.chance),
        })
        .collect();
    found.extend(
        defs.makes()
            .filter(|(_, r)| crate::stats().id(&r.stat) == Some(skill))
            .map(|(key, r)| Method {
                key: key.clone(),
                level: r.level,
                xp: r.xp,
                kind: Kind::Make(r.burns.as_ref().map(|b| (b.chance, b.stops))),
            }),
    );
    found.sort_by(|a, b| (a.level, &a.key).cmp(&(b.level, &b.key)));
    found
}

/// One level step: the best method there and what it takes to climb to the next level.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The level being left.
    pub level: u8,
    /// `None` when nothing trains the skill at this level.
    pub method: Option<String>,
    pub xp_per_turn: f64,
    pub turns: f64,
    pub minutes: f64,
}

/// Minutes in a beat (six ticks of 100 ms).
const MINUTES_PER_BEAT: f64 = 0.6 / 60.0;

/// The way up from level `from` to `to`, taking the method that pays most XP per beat at each level.
pub fn plan(
    rules: &Rules,
    methods: &[Method],
    skill: StatId,
    from: u8,
    to: u8,
) -> Result<Vec<Step>, String> {
    let beats =
        f64::from(u32::try_from(crate::stats().turn_beats(skill).max(1)).unwrap_or(u32::MAX));
    (from..to.min(MAX_LEVEL))
        .map(|level| {
            let mut best: Option<(&Method, f64)> = None;
            for method in methods.iter().filter(|m| m.level <= level) {
                let per_turn = method.xp_per_turn(rules, level)?;
                if best.is_none_or(|(_, most)| per_turn.total_cmp(&most).is_ge()) {
                    best = Some((method, per_turn));
                }
            }
            let needed = f64::from(xp_for_level(level + 1) - xp_for_level(level));
            Ok(match best {
                Some((method, per_turn)) if per_turn > 0.0 => {
                    let turns = needed / per_turn;
                    Step {
                        level,
                        method: Some(method.key.clone()),
                        xp_per_turn: per_turn,
                        turns,
                        minutes: turns * beats * MINUTES_PER_BEAT,
                    }
                }
                _ => Step {
                    level,
                    method: None,
                    xp_per_turn: 0.0,
                    turns: f64::INFINITY,
                    minutes: f64::INFINITY,
                },
            })
        })
        .collect()
}

fn round(x: f64) -> Value {
    if x.is_finite() {
        json!((x * 10.0).round() / 10.0)
    } else {
        Value::Null
    }
}

pub fn report(skill: StatId, from: u8, to: u8, methods: &[Method], steps: &[Step]) -> Value {
    json!({
        "skill": crate::stats().name(skill),
        "from": from,
        "to": to,
        "turn_beats": crate::stats().turn_beats(skill),
        "total_turns": round(steps.iter().map(|s| s.turns).sum()),
        "total_minutes": round(steps.iter().map(|s| s.minutes).sum()),
        "methods": methods.iter().map(|m| json!({"key": m.key, "level": m.level, "xp": m.xp})).collect::<Vec<_>>(),
        "levels": steps.iter().map(|s| json!({
            "level": s.level, "method": s.method, "xp_per_turn": round(s.xp_per_turn),
            "turns": round(s.turns), "minutes": round(s.minutes),
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules::load(std::path::Path::new("../../content")).expect("scripts load")
    }

    fn xp(method: &Method, level: u8) -> f64 {
        method.xp_per_turn(&rules(), level).expect("a chance")
    }

    fn plan(methods: &[Method], skill: StatId, from: u8, to: u8) -> Vec<Step> {
        super::plan(&rules(), methods, skill, from, to).expect("a plan")
    }

    fn gather(level: u8, xp: u32, chance: [u8; 2]) -> Method {
        Method {
            key: format!("gather{level}"),
            level,
            xp,
            kind: Kind::Gather(chance),
        }
    }

    #[test]
    fn a_gather_pays_its_chance_of_its_xp() {
        let m = gather(1, 10, [50, 90]);
        assert!((xp(&m, 1) - 5.0).abs() < 1e-9);
        assert!((xp(&m, 21) - 9.0).abs() < 1e-9);
    }

    #[test]
    fn a_burnt_turn_pays_nothing() {
        let m = Method {
            key: "cook".into(),
            level: 1,
            xp: 20,
            kind: Kind::Make(Some((40, 11))),
        };
        assert!((xp(&m, 1) - 12.0).abs() < 1e-9);
        assert!((xp(&m, 11) - 20.0).abs() < 1e-9);
    }

    #[test]
    fn the_first_level_takes_what_the_curve_says() {
        // Level 1 to 2 is 83 XP; a sure 10 XP a turn is 8.3 turns of four beats.
        let steps = plan(&[gather(1, 10, [100, 100])], StatId::SALVAGING, 1, 2);
        assert_eq!(steps.len(), 1);
        assert!((steps[0].turns - 8.3).abs() < 1e-9);
        assert!((steps[0].minutes - 8.3 * 4.0 * 0.01).abs() < 1e-9);
    }

    #[test]
    fn the_better_method_takes_over_once_it_opens() {
        let methods = [gather(1, 10, [100, 100]), gather(5, 30, [100, 100])];
        let steps = plan(&methods, StatId::SALVAGING, 3, 7);
        let used: Vec<_> = steps.iter().map(|s| s.method.as_deref()).collect();
        assert_eq!(
            used,
            [
                Some("gather1"),
                Some("gather1"),
                Some("gather5"),
                Some("gather5")
            ]
        );
    }

    #[test]
    fn a_level_nothing_trains_is_marked_not_guessed() {
        let steps = plan(&[gather(10, 10, [100, 100])], StatId::SALVAGING, 1, 3);
        assert!(steps.iter().all(|s| s.method.is_none()));
        let doc = report(StatId::SALVAGING, 1, 3, &[], &steps);
        assert!(doc["total_turns"].is_null());
    }

    #[test]
    fn the_real_content_trains_fabrication_from_one() {
        let defs = shared::content::load_defs(std::path::Path::new("../../content"))
            .expect("content loads");
        let found = methods(&defs, StatId::FABRICATION);
        assert!(!found.is_empty(), "fabrication has recipes");
        let steps = plan(&found, StatId::FABRICATION, 1, 10);
        assert!(steps.iter().all(|s| s.method.is_some() && s.minutes > 0.0));
        // The same input gives the same report.
        assert_eq!(
            report(StatId::FABRICATION, 1, 10, &found, &steps),
            report(
                StatId::FABRICATION,
                1,
                10,
                &found,
                &plan(&found, StatId::FABRICATION, 1, 10)
            ),
        );
    }
}
