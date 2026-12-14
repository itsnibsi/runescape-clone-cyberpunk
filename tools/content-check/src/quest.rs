//! `content-check --quests`: one graph per quest for the Quest Lab in Jig. Nodes are the var's values (from the
//! quest's stages, log, steps and endings); script sites are the places a script writes or reads those values. Found
//! by reading the TOML and scanning the scripts for `Stage.<quest>.<name>`, `.advance(...)`, `.set(...)` and
//! `set_var("<var>", n)`; there is no second quest engine. Edges between stages come from `advance(from, to)` and,
//! later, from recorded simulator runs.

use serde_json::{Value, json};
use server::script::read_sources;
use shared::content::{Content, QuestDef};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Bump when the shape changes.
const VERSION: u32 = 1;

pub fn build(root: &Path, content: &Content) -> Result<Value, String> {
    let sources = read_sources(root).map_err(|e| format!("scripts: {e}"))?;
    let mut quests = BTreeMap::new();
    for (key, quest) in &content.defs.quests {
        let short = key.trim_start_matches("quest.");
        let file = quest_file(root, key);
        let mut sites = Vec::new();
        let mut keys = BTreeSet::new();
        for source in &sources {
            scan(
                &source.name,
                &source.code,
                short,
                quest,
                content,
                &mut sites,
                &mut keys,
            );
        }
        let mut writes: BTreeMap<i32, Vec<Value>> = BTreeMap::new();
        let mut reads: BTreeMap<i32, Vec<Value>> = BTreeMap::new();
        let mut edges = Vec::new();
        for site in &sites {
            let place = json!({ "file": site.file, "line": site.line });
            if let Some(to) = site.to {
                writes.entry(to).or_default().push(place.clone());
            }
            for value in &site.reads {
                reads.entry(*value).or_default().push(place.clone());
            }
            if let (Some(from), Some(to)) = (site.from, site.to) {
                edges.push(json!({ "from": from, "to": to, "file": site.file, "line": site.line }));
            }
        }
        let mut values: BTreeSet<i32> = quest.stages.values().copied().collect();
        values.extend(quest.log.iter().flat_map(|l| l.at.iter().copied()));
        values.extend(quest.steps.iter().flat_map(|s| s.at.iter().copied()));
        values.extend(quest.done.iter().flat_map(|d| d.at.iter().copied()));
        values.extend(writes.keys().copied());
        let nodes: Vec<Value> = values
            .iter()
            .map(|&value| {
                let name = quest
                    .stages
                    .iter()
                    .find(|(_, v)| **v == value)
                    .map(|(n, _)| n);
                let log: Vec<&str> = (quest.log.iter())
                    .filter(|l| l.at.contains(&value))
                    .map(|l| l.text.as_str())
                    .collect();
                let steps: Vec<&str> = (quest.steps.iter())
                    .filter(|s| s.at.contains(&value))
                    .map(|s| s.text.as_str())
                    .collect();
                let ending = quest.done.iter().find(|d| d.at.contains(&value));
                // Where the first step at this value points: a place to start a playtest from.
                let place = (quest.steps.iter())
                    .find(|s| s.at.contains(&value))
                    .and_then(|s| s.places.first());
                json!({
                    "value": value,
                    "name": name,
                    "log": log,
                    "steps": steps,
                    "place": place,
                    "ending": ending.map(|d| json!({ "rewards": d.rewards })),
                    "written_by": writes.get(&value).cloned().unwrap_or_default(),
                    "read_by": reads.get(&value).cloned().unwrap_or_default(),
                })
            })
            .collect();
        quests.insert(
            key.clone(),
            json!({
                "name": quest.name,
                "var": quest.var,
                "file": file,
                "region": quest.region,
                "difficulty": quest.difficulty,
                "length": quest.length,
                "requires": quest.requires,
                "nodes": nodes,
                "edges": edges,
                "references": keys,
                "scripts": sites.iter().map(|s| s.file.clone()).collect::<BTreeSet<_>>(),
            }),
        );
    }
    Ok(json!({ "version": VERSION, "quests": quests }))
}

/// The data file with `[quest.<name>]` in it, as a path under the content folder.
fn quest_file(root: &Path, key: &str) -> Option<String> {
    let header = format!("[{key}]");
    let mut stack = vec![root.join("data")];
    let mut found = Vec::new();
    while let Some(dir) = stack.pop() {
        for path in fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
        {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "toml")
                && fs::read_to_string(&path).is_ok_and(|t| t.lines().any(|l| l.trim() == header))
            {
                let relative = path.strip_prefix(root).unwrap_or(&path);
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found.sort();
    found.into_iter().next()
}

/// One line of a script that writes or reads the quest's var.
struct Site {
    file: String,
    line: usize,
    from: Option<i32>,
    to: Option<i32>,
    reads: Vec<i32>,
}

/// `Stage.<quest>.<name>` and bare numbers in `set_var("<var>", n)`, line by line.
fn scan(
    file: &str,
    code: &str,
    short: &str,
    quest: &QuestDef,
    content: &Content,
    sites: &mut Vec<Site>,
    keys: &mut BTreeSet<String>,
) {
    let prefix = format!("Stage.{short}.");
    let set_var = format!("set_var(\"{}\",", quest.var);
    let mut touched = false;
    let mut found = Vec::new();
    for (index, line) in code.lines().enumerate() {
        let code_part = line.split("--").next().unwrap_or("");
        // The stages named on this line, in order.
        let mut named = Vec::new();
        let mut rest = code_part;
        while let Some(at) = rest.find(&prefix) {
            rest = &rest[at + prefix.len()..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            if let Some(&value) = quest.stages.get(&rest[..end]) {
                named.push(value);
            }
        }
        let mut site = Site {
            file: file.into(),
            line: index + 1,
            from: None,
            to: None,
            reads: Vec::new(),
        };
        if let Some(at) = code_part.find(&set_var) {
            let number: String = (code_part[at + set_var.len()..].trim_start().chars())
                .take_while(|c| c.is_ascii_digit() || *c == '-')
                .collect();
            site.to = number.parse().ok();
        } else if code_part.contains(".advance(") && named.len() == 2 {
            (site.from, site.to) = (Some(named[0]), Some(named[1]));
        } else if code_part.contains(".set(") && named.len() == 1 {
            site.to = Some(named[0]);
        } else {
            site.reads = named;
        }
        if site.to.is_some() || !site.reads.is_empty() {
            touched = true;
            found.push(site);
        }
    }
    if touched || code.contains(&format!("\"{}\"", quest.var)) {
        let known: BTreeSet<&str> = shared::content::Kind::ALL
            .iter()
            .flat_map(|kind| content.defs.keys(*kind).map(String::as_str))
            .collect();
        super::index::quoted_keys(code, &known, keys);
    }
    sites.append(&mut found);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = r#"
[npc.clerk]
name = "Clerk"
examine = "Stamping."
model = "c.tscn"
options = ["Talk to"]
[quest.q]
name = "Q"
[quest.q.stages]
not_started = 0
asked = 1
done = 2
[[quest.q.steps]]
at = [1]
text = "Ask"
places = [[1, 1, 0]]
[[quest.q.done]]
at = [2]
rewards = ["5 Scrip"]
"#;

    const SCRIPT: &str = "local q = Quest.bind('var.q')\n\
        on_npc('npc.clerk', 'Talk to', function()\n\
        \tif q.get() == Stage.q.not_started then\n\
        \t\tq.set(Stage.q.asked)\n\
        \telseif q.advance(Stage.q.asked, Stage.q.done) then -- Stage.q.not_started\n\
        \tend\n\
        end)\n";

    #[test]
    fn the_graph_has_stage_nodes_script_sites_and_advance_edges() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("data")).unwrap();
        fs::create_dir_all(dir.path().join("scripts/server/quests")).unwrap();
        fs::write(dir.path().join("data/q.toml"), DATA).unwrap();
        fs::write(dir.path().join("scripts/server/quests/q.luau"), SCRIPT).unwrap();
        let lock = "version = 1\n[next]\nnpc = 2\nvar = 2\nquest = 2\n[npc]\nclerk = 1\n[var]\nq = 1\n[quest]\nq = 1\n";
        fs::write(dir.path().join("ids.lock"), lock).unwrap();
        let content = Content::load(dir.path()).unwrap();
        let graph = build(dir.path(), &content).unwrap();
        let quest = &graph["quests"]["quest.q"];
        assert_eq!(quest["file"], "data/q.toml");
        let nodes = quest["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[1]["name"], "asked");
        assert_eq!(nodes[1]["steps"][0], "Ask");
        assert_eq!(nodes[2]["ending"]["rewards"][0], "5 Scrip");
        assert_eq!(nodes[1]["place"], json!([1, 1, 0]));
        assert!(nodes[0]["place"].is_null());
        // `set` writes, `advance` writes and makes an edge, the comparison reads, comments are ignored.
        assert_eq!(nodes[1]["written_by"][0]["line"], 4);
        assert_eq!(nodes[0]["read_by"][0]["line"], 3);
        assert_eq!(nodes[0]["read_by"].as_array().unwrap().len(), 1);
        let edge = &quest["edges"][0];
        assert_eq!(
            (edge["from"].as_i64(), edge["to"].as_i64()),
            (Some(1), Some(2))
        );
        assert_eq!(edge["line"], 5);
        assert_eq!(quest["references"][0], "npc.clerk");
    }
}
