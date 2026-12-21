#![forbid(unsafe_code)]
use std::process::ExitCode;
const USAGE: &str = "usage: sim [--content <dir>] <combat|loot> <npc.key> [--json] [--attack N] [--strength N] [--defence N]
           [--constitution N] [--accuracy N] [--damage N] [--armour N] [--speed BEATS]
       sim [--content <dir>] progression <skill> [--from N] [--to N] [--json]
       sim [--content <dir>] progression --for <quest.key> [--have skill=N ...] [--json]
  verify       seeded kills through the real server against the labs' averages [--seed N] [--count N]
  progression  turns and minutes per level of a skill, taking the best method it has at each level
  combat   a player build against an npc: hit chances, damage per swing, seconds to win or lose, on average
  loot     what one kill of an npc leaves on average: chance and count per drop, value per kill";

fn number(args: &[String], name: &str) -> Result<Option<u32>, String> {
    match args.iter().position(|a| a == name) {
        None => Ok(None),
        Some(at) => args
            .get(at + 1)
            .and_then(|v| v.parse().ok())
            .map(Some)
            .ok_or_else(|| format!("{name} needs a number")),
    }
}

fn run(args: &[String]) -> Result<String, String> {
    let content = args
        .iter()
        .position(|a| a == "--content")
        .and_then(|at| args.get(at + 1))
        .map_or("content", String::as_str);
    let defs = shared::content::load_defs(std::path::Path::new(content))
        .map_err(|errors| format!("content does not load: {} problems", errors.len()))?;
    let json = args.iter().any(|a| a == "--json");
    if args.iter().any(|a| a == "verify") {
        let seed = number(args, "--seed")?.map_or(1, u64::from);
        let count = number(args, "--count")?.unwrap_or(20_000);
        let root = std::path::Path::new(content);
        let checks = sim::verify::drops(root, seed, count)?;
        let document = sim::verify::report(seed, &checks);
        let text = if json {
            document.to_string()
        } else {
            serde_json::to_string_pretty(&document).map_err(|e| e.to_string())?
        };
        return if document["ok"] == true {
            Ok(text)
        } else {
            Err(format!("the server and the labs disagree:\n{text}"))
        };
    }
    let document = if args.iter().any(|a| a == "progression") {
        progression(std::path::Path::new(content), &defs, args)?
    } else {
        fight_or_loot(std::path::Path::new(content), &defs, args)?
    };
    Ok(if json {
        document.to_string()
    } else {
        serde_json::to_string_pretty(&document).map_err(|e| e.to_string())?
    })
}

fn progression(
    root: &std::path::Path,
    defs: &shared::content::Defs,
    args: &[String],
) -> Result<serde_json::Value, String> {
    let rules = sim::Rules::load(root)?;
    if let Some(at) = args.iter().position(|a| a == "--for") {
        let quest = args.get(at + 1).ok_or("--for needs a quest key")?;
        let mut have = std::collections::BTreeMap::new();
        for (at, flag) in args.iter().enumerate() {
            if flag == "--have" {
                let spec = args.get(at + 1).ok_or("--have needs skill=N")?;
                let (skill, level) = spec.split_once('=').ok_or("--have needs skill=N")?;
                let skill = sim::stats()
                    .id_named(&skill.to_lowercase())
                    .ok_or_else(|| format!("no skill {skill}"))?;
                have.insert(
                    skill,
                    level.parse().map_err(|_| "--have level is a number")?,
                );
            }
        }
        return sim::quest::report_for(&rules, defs, quest, &have);
    }
    let name = args
        .iter()
        .find_map(|a| sim::stats().id_named(&a.to_lowercase()))
        .ok_or("progression needs a skill name, like fabrication")?;
    let level = |flag, default: u8| -> Result<u8, String> {
        let n = number(args, flag)?.map_or(default, |n| u8::try_from(n).unwrap_or(u8::MAX));
        Ok(n.clamp(1, shared::xp::MAX_LEVEL))
    };
    let (from, to) = (level("--from", 1)?, level("--to", shared::xp::MAX_LEVEL)?);
    if from >= to {
        return Err("--from must be below --to".into());
    }
    let methods = sim::progression::methods(defs, name);
    let steps = sim::progression::plan(&rules, &methods, name, from, to)?;
    let mut document = sim::progression::report(name, from, to, &methods, &steps);
    let catalog = sim::chain::Catalog::from_defs(defs);
    let materials = catalog.materials(&steps);
    document["materials"] = sim::chain::report(&materials, &catalog.dead_ends(name));
    Ok(document)
}

fn fight_or_loot(
    root: &std::path::Path,
    defs: &shared::content::Defs,
    args: &[String],
) -> Result<serde_json::Value, String> {
    let (Some(command), Some(npc)) = (
        args.iter().find(|a| *a == "combat" || *a == "loot"),
        args.iter().find(|a| a.starts_with("npc.")),
    ) else {
        return Err("needs combat or loot, and an npc key".into());
    };
    let level = |name, default: u8| -> Result<u8, String> {
        Ok(number(args, name)?.map_or(default, |n| u8::try_from(n).unwrap_or(u8::MAX)))
    };
    let document = if command == "combat" {
        let base = sim::Build::default();
        let build = sim::Build {
            attack: level("--attack", base.attack)?,
            strength: level("--strength", base.strength)?,
            defence: level("--defence", base.defence)?,
            constitution: level("--constitution", base.constitution)?,
            accuracy: number(args, "--accuracy")?.unwrap_or(0),
            damage: number(args, "--damage")?.unwrap_or(0),
            armour: number(args, "--armour")?.unwrap_or(0),
            speed: level("--speed", base.speed)?,
        };
        let rules = sim::Rules::load(root)?;
        sim::combat_report(npc, &sim::combat(&rules, defs, npc, build)?)
    } else {
        sim::loot_report(npc, &sim::loot(defs, npc)?)
    };
    Ok(document)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("sim: {why}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
