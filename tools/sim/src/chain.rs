//! Material chains: what a stretch of recipe training asks of the skills that feed it (pillar 1: no skill is an
//! island), walked back from each input to what can be gathered, bought or dropped.

use crate::progression::Step;
use serde_json::{Value, json};
use shared::content::Defs;
use shared::stats::StatId;
use std::collections::{BTreeMap, BTreeSet};

/// A recipe as the chain walk sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Make {
    pub skill: StatId,
    pub output: String,
    pub count: u32,
    pub inputs: BTreeMap<String, u32>,
}

/// A gather as the chain walk sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Take {
    pub source: String,
    pub skill: StatId,
    pub level: u8,
    pub item: String,
    /// Percent chance a turn works, at the level it opens.
    pub chance: u8,
}

/// Everything that can put an item in a player's hands, from the content.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub recipes: BTreeMap<String, Make>,
    pub gathers: Vec<Take>,
    pub shelves: BTreeSet<String>,
    pub drops: BTreeSet<String>,
}

impl Catalog {
    pub fn from_defs(defs: &Defs) -> Catalog {
        let recipes = defs
            .recipes
            .iter()
            .filter_map(|(key, r)| {
                let make = Make {
                    skill: crate::stats().id(&r.stat)?,
                    output: r.output.clone(),
                    count: r.count.max(1),
                    inputs: r.inputs.clone(),
                };
                Some((key.clone(), make))
            })
            .collect();
        let objects = defs.objects.iter().map(|(k, d)| (k, d.gather.as_ref()));
        let npcs = defs.npcs.iter().map(|(k, d)| (k, d.gather.as_ref()));
        let mut gathers: Vec<Take> = objects
            .chain(npcs)
            .filter_map(|(key, gather)| Some((key, gather?)))
            .filter_map(|(key, g)| {
                Some(Take {
                    source: key.clone(),
                    skill: crate::stats().id(&g.stat)?,
                    level: g.level,
                    item: g.item.clone(),
                    chance: g.chance[0].max(1),
                })
            })
            .collect();
        gathers.sort_by(|a, b| (a.level, &a.source).cmp(&(b.level, &b.source)));
        let shelves = defs
            .shops
            .values()
            .flat_map(|s| s.stock.iter().map(|l| l.item.clone()))
            .collect();
        let drops = defs
            .npcs
            .values()
            .filter_map(|n| n.fight.as_ref())
            .flat_map(|f| f.drops.always.iter().chain(&f.drops.main))
            .map(|d| d.item.clone())
            .collect();
        Catalog {
            recipes,
            gathers,
            shelves,
            drops,
        }
    }
}

/// What a stretch of training asks for, in turns of other skills' work.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Materials {
    /// `(skill, what it works, item)` to turns. A gather is worked at the level it opens, so the slowest case.
    pub supply: BTreeMap<(String, String, String), f64>,
    /// Item to units, for what is only sold.
    pub bought: BTreeMap<String, f64>,
    /// Item to units, for what only npcs drop.
    pub dropped: BTreeMap<String, f64>,
    /// Items nothing gathers, makes, sells or drops.
    pub dead_ends: BTreeSet<String>,
}

const MAX_DEPTH: u8 = 8;

impl Catalog {
    /// Add what `units` of `item` come to: the gather that opens first if any, else a recipe, else a shelf or a drop.
    fn need(&self, item: &str, units: f64, depth: u8, into: &mut Materials) {
        if let Some(take) = self.gathers.iter().find(|t| t.item == item) {
            let turns = units / (f64::from(take.chance) / 100.0);
            let key = (
                crate::stats().name(take.skill).to_string(),
                take.source.clone(),
                item.to_string(),
            );
            *into.supply.entry(key).or_default() += turns;
        } else if let Some((key, make)) = self
            .recipes
            .iter()
            .find(|(_, m)| m.output == item)
            .filter(|_| depth < MAX_DEPTH)
        {
            let turns = units / f64::from(make.count);
            let supply = (
                crate::stats().name(make.skill).to_string(),
                key.clone(),
                item.to_string(),
            );
            *into.supply.entry(supply).or_default() += turns;
            for (input, each) in &make.inputs {
                self.need(input, turns * f64::from(*each), depth + 1, into);
            }
        } else if self.shelves.contains(item) {
            *into.bought.entry(item.to_string()).or_default() += units;
        } else if self.drops.contains(item) {
            *into.dropped.entry(item.to_string()).or_default() += units;
        } else {
            into.dead_ends.insert(item.to_string());
        }
    }

    /// What the recipes the steps train with ask for, summed over the steps.
    pub fn materials(&self, steps: &[Step]) -> Materials {
        let mut into = Materials::default();
        for step in steps {
            let Some(make) = step.method.as_ref().and_then(|m| self.recipes.get(m)) else {
                continue;
            };
            for (input, each) in &make.inputs {
                self.need(input, step.turns * f64::from(*each), 1, &mut into);
            }
        }
        into
    }

    /// Inputs of `skill`'s recipes that nothing can supply, whatever levels are asked for.
    pub fn dead_ends(&self, skill: StatId) -> BTreeSet<String> {
        let mut into = Materials::default();
        for make in self.recipes.values().filter(|m| m.skill == skill) {
            for input in make.inputs.keys() {
                self.need(input, 1.0, 1, &mut into);
            }
        }
        into.dead_ends
    }
}

fn round(x: f64) -> Value {
    json!((x * 10.0).round() / 10.0)
}

pub fn report(materials: &Materials, dead_ends: &BTreeSet<String>) -> Value {
    let minutes = |skill: &str, turns: f64| {
        let stats = crate::stats();
        let beats = stats
            .id_named(&skill.to_lowercase())
            .map_or(1, |s| stats.turn_beats(s).max(1));
        turns * f64::from(u32::try_from(beats).unwrap_or(u32::MAX)) * 0.01
    };
    json!({
        "supply": materials.supply.iter().map(|((skill, what, item), turns)| json!({
            "skill": skill, "from": what, "item": item, "turns": round(*turns),
            "minutes": round(minutes(skill, *turns)),
        })).collect::<Vec<_>>(),
        "bought": materials.bought.iter().map(|(i, n)| json!({"item": i, "units": round(*n)})).collect::<Vec<_>>(),
        "dropped": materials.dropped.iter().map(|(i, n)| json!({"item": i, "units": round(*n)})).collect::<Vec<_>>(),
        "dead_ends": dead_ends,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        let mut c = Catalog::default();
        c.gathers.push(Take {
            source: "object.heap".into(),
            skill: StatId::SALVAGING,
            level: 1,
            item: "item.scrap".into(),
            chance: 50,
        });
        c.recipes.insert(
            "recipe.plate".into(),
            Make {
                skill: StatId::FABRICATION,
                output: "item.plate".into(),
                count: 2,
                inputs: BTreeMap::from([("item.scrap".into(), 3)]),
            },
        );
        c.recipes.insert(
            "recipe.gun".into(),
            Make {
                skill: StatId::FABRICATION,
                output: "item.gun".into(),
                count: 1,
                inputs: BTreeMap::from([
                    ("item.plate".into(), 4),
                    ("item.wire".into(), 2),
                    ("item.cell".into(), 1),
                    ("item.mystery".into(), 1),
                ]),
            },
        );
        c.shelves.insert("item.wire".into());
        c.drops.insert("item.cell".into());
        c
    }

    fn step(method: &str, turns: f64) -> Step {
        Step {
            level: 1,
            method: Some(method.into()),
            xp_per_turn: 1.0,
            turns,
            minutes: 0.0,
        }
    }

    #[test]
    fn a_gathered_input_costs_turns_at_its_chance() {
        // Ten plates take five turns, each three scrap; scrap works half the time.
        let m = catalog().materials(&[step("recipe.plate", 10.0)]);
        assert_eq!(m.supply.len(), 1);
        let turns = m.supply[&(
            "Salvaging".into(),
            "object.heap".into(),
            "item.scrap".into(),
        )];
        assert!((turns - 30.0 / 0.5).abs() < 1e-9);
    }

    #[test]
    fn a_made_input_is_walked_back_to_what_feeds_it() {
        // Two guns want eight plates: four plate turns, twelve scrap, twenty-four salvage turns.
        let m = catalog().materials(&[step("recipe.gun", 2.0)]);
        let plates = m.supply[&(
            "Fabrication".into(),
            "recipe.plate".into(),
            "item.plate".into(),
        )];
        assert!((plates - 4.0).abs() < 1e-9);
        let scrap = m.supply[&(
            "Salvaging".into(),
            "object.heap".into(),
            "item.scrap".into(),
        )];
        assert!((scrap - 24.0).abs() < 1e-9);
    }

    #[test]
    fn what_is_sold_or_dropped_is_named_not_costed_and_the_rest_is_a_dead_end() {
        let m = catalog().materials(&[step("recipe.gun", 2.0)]);
        assert_eq!(m.bought["item.wire"], 4.0);
        assert_eq!(m.dropped["item.cell"], 2.0);
        assert_eq!(m.dead_ends, BTreeSet::from(["item.mystery".to_string()]));
        assert_eq!(catalog().dead_ends(StatId::FABRICATION), m.dead_ends);
    }

    #[test]
    fn a_loop_of_recipes_stops_instead_of_running_forever() {
        let mut c = Catalog::default();
        for (key, out, input) in [
            ("recipe.a", "item.a", "item.b"),
            ("recipe.b", "item.b", "item.a"),
        ] {
            c.recipes.insert(
                key.into(),
                Make {
                    skill: StatId::FABRICATION,
                    output: out.into(),
                    count: 1,
                    inputs: BTreeMap::from([(input.into(), 1)]),
                },
            );
        }
        let m = c.materials(&[step("recipe.a", 1.0)]);
        assert!(m.dead_ends.contains("item.a") || m.dead_ends.contains("item.b"));
    }

    #[test]
    fn the_real_fabrication_inputs_all_come_from_somewhere() {
        let defs = shared::content::load_defs(std::path::Path::new("../../content"))
            .expect("content loads");
        let c = Catalog::from_defs(&defs);
        for skill in [StatId::FABRICATION, StatId::COOKING] {
            assert!(
                c.dead_ends(skill).is_empty(),
                "{skill:?}: {:?}",
                c.dead_ends(skill)
            );
        }
    }
}
