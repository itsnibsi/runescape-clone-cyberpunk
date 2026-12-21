//! Quest skill checks: how long it takes to reach what a quest's `requires` lines ask of the skills.
//! The lines are journal text, so a requirement is read from "<StatId> <level>" in them.

use crate::Rules;
use crate::chain::Catalog;
use crate::progression::{methods, plan, report};
use serde_json::{Value, json};
use shared::content::Defs;
use shared::stats::StatId;
use std::collections::BTreeMap;

/// The skill levels the lines name, highest kept when a skill is named twice. Words that are not a skill and
/// a number are ignored.
pub fn requirements(lines: &[String]) -> BTreeMap<StatId, u8> {
    let mut found = BTreeMap::new();
    for line in lines {
        let words: Vec<&str> = line
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        for pair in words.windows(2) {
            let (Some(skill), Ok(level)) = (
                crate::stats().id_named(&pair[0].to_lowercase()),
                pair[1].parse::<u8>(),
            ) else {
                continue;
            };
            let best = found.entry(skill).or_insert(level);
            *best = (*best).max(level);
        }
    }
    found
}

/// What reaching each requirement costs from `have` (levels not listed start at 1).
pub fn report_for(
    rules: &Rules,
    defs: &Defs,
    quest: &str,
    have: &BTreeMap<StatId, u8>,
) -> Result<Value, String> {
    let def = defs
        .quests
        .get(quest)
        .ok_or_else(|| format!("no quest {quest}"))?;
    let needed = requirements(&def.requires);
    let catalog = Catalog::from_defs(defs);
    let mut total = 0.0;
    let mut rows = Vec::new();
    for (skill, to) in needed {
        let from = have.get(&skill).copied().unwrap_or(1).max(1);
        if from >= to {
            rows.push(json!({"skill": crate::stats().name(skill), "level": to, "from": from, "minutes": 0.0, "already": true}));
            continue;
        }
        let found = methods(defs, skill);
        let steps = plan(rules, &found, skill, from, to)?;
        let doc = report(skill, from, to, &found, &steps);
        let minutes: f64 = steps.iter().map(|s| s.minutes).sum();
        total += minutes;
        rows.push(json!({
            "skill": crate::stats().name(skill), "level": to, "from": from,
            "turns": doc["total_turns"], "minutes": doc["total_minutes"],
            "materials": crate::chain::report(&catalog.materials(&steps), &catalog.dead_ends(skill)),
        }));
    }
    Ok(json!({
        "quest": quest,
        "requires": def.requires,
        "skill_checks": rows,
        "total_minutes": (total * 10.0).round() / 10.0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &[&str]) -> Vec<String> {
        text.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_skill_and_a_level_in_a_line_is_a_requirement() {
        let found = requirements(&lines(&["Salvaging 5, to open the archive drawer"]));
        assert_eq!(found, BTreeMap::from([(StatId::SALVAGING, 5)]));
    }

    #[test]
    fn the_highest_of_a_skill_named_twice_wins_and_other_numbers_are_ignored() {
        let found = requirements(&lines(&[
            "fishing 3 first",
            "Fishing 12, later",
            "Talk to 4 people",
            "Cooking",
        ]));
        assert_eq!(found, BTreeMap::from([(StatId::FISHING, 12)]));
    }

    #[test]
    fn no_requirements_means_no_checks() {
        assert!(requirements(&[]).is_empty());
    }

    #[test]
    fn the_real_crossing_asks_for_salvaging_and_a_head_start_removes_it() {
        let rules = Rules::load(std::path::Path::new("../../content")).expect("scripts load");
        let defs = shared::content::load_defs(std::path::Path::new("../../content"))
            .expect("content loads");
        let cold =
            report_for(&rules, &defs, "quest.crossing", &BTreeMap::new()).expect("it is a quest");
        let row = &cold["skill_checks"][0];
        assert_eq!(row["skill"], "Salvaging");
        assert_eq!(row["level"], 5);
        assert!(row["minutes"].as_f64().unwrap() > 0.0);
        let warm = report_for(
            &rules,
            &defs,
            "quest.crossing",
            &BTreeMap::from([(StatId::SALVAGING, 5)]),
        )
        .expect("quest");
        assert_eq!(warm["skill_checks"][0]["already"], true);
        assert_eq!(warm["total_minutes"], 0.0);
        assert!(report_for(&rules, &defs, "quest.nope", &BTreeMap::new()).is_err());
    }
}
