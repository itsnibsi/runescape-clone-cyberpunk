//! `studio plans`: every plan in `docs/plans/` with the status from its frontmatter, so nobody opens
//! a dozen plans to learn what's in flight.

use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub file: String,
    pub status: String,
    pub updated: String,
    pub depends: Vec<String>,
    pub title: String,
}

/// Reads the frontmatter (`status`, `updated`, `depends`) and the first `# ` heading. A file without
/// frontmatter still lists, with status `?`, so a plan that lost it is visible rather than hidden.
pub fn parse(file: &str, text: &str) -> Plan {
    let mut plan = Plan {
        file: file.to_string(),
        status: "?".to_string(),
        updated: String::new(),
        depends: Vec::new(),
        title: String::new(),
    };
    let mut lines = text.lines();
    if text.starts_with("---") {
        lines.next();
        for line in lines.by_ref() {
            if line.trim() == "---" {
                break;
            }
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "status" => plan.status = value.to_string(),
                "updated" => plan.updated = value.to_string(),
                "depends" => {
                    plan.depends = value
                        .trim_start_matches('[')
                        .trim_end_matches(']')
                        .split(',')
                        .map(str::trim)
                        .filter(|d| !d.is_empty())
                        .map(str::to_string)
                        .collect();
                }
                _ => {}
            }
        }
    }
    if let Some(title) = lines.find_map(|l| l.strip_prefix("# ")) {
        plan.title = title.trim().to_string();
    }
    plan
}

/// Order of statuses in the listing: work in flight first.
fn rank(status: &str) -> u8 {
    match status {
        "in-progress" => 0,
        "playtest" => 1,
        "approved" => 2,
        "proposed" => 3,
        "done" => 5,
        _ => 4,
    }
}

/// The plans in `docs/plans/` (not `done/`), sorted by status then file name.
pub fn list(root: &Path) -> Result<Vec<Plan>, String> {
    let dir = root.join("docs/plans");
    let entries =
        std::fs::read_dir(&dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    let mut plans = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "md") {
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            plans.push(parse(&name, &text));
        }
    }
    plans.sort_by(|a, b| {
        rank(&a.status)
            .cmp(&rank(&b.status))
            .then(a.file.cmp(&b.file))
    });
    Ok(plans)
}

/// One line per plan: status, updated, file, title; dependencies indented under it.
pub fn render(plans: &[Plan], open_only: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for plan in plans.iter().filter(|p| !open_only || p.status != "done") {
        lines.push(format!(
            "{:<12} {:<10}  {}  {}",
            plan.status, plan.updated, plan.file, plan.title
        ));
        if !plan.depends.is_empty() {
            lines.push(format!("{:<24}  needs {}", "", plan.depends.join(", ")));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_and_title_are_read() {
        let text = "---\nstatus: playtest\nmilestone: m3\ndepends: [a.md, b.md]\nupdated: 2026-12-15\n---\n# Quest Lab\n\nStatus: ...\n";
        let plan = parse("x.md", text);
        assert_eq!(plan.status, "playtest");
        assert_eq!(plan.updated, "2026-12-15");
        assert_eq!(plan.depends, ["a.md", "b.md"]);
        assert_eq!(plan.title, "Quest Lab");
    }

    #[test]
    fn empty_depends_and_missing_frontmatter() {
        assert!(
            parse("x.md", "---\ndepends: []\n---\n# T\n")
                .depends
                .is_empty()
        );
        let bare = parse("old.md", "# Old plan\nStatus: approved\n");
        assert_eq!(
            (bare.status.as_str(), bare.title.as_str()),
            ("?", "Old plan")
        );
    }

    #[test]
    fn listing_puts_work_in_flight_first_and_can_hide_done() {
        let plans = |s: &[(&str, &str)]| -> Vec<Plan> {
            let mut v: Vec<Plan> = s
                .iter()
                .map(|(f, st)| parse(f, &format!("---\nstatus: {st}\n---\n# {f}\n")))
                .collect();
            v.sort_by(|a, b| {
                rank(&a.status)
                    .cmp(&rank(&b.status))
                    .then(a.file.cmp(&b.file))
            });
            v
        };
        let v = plans(&[("c", "proposed"), ("a", "done"), ("b", "in-progress")]);
        assert_eq!(
            v.iter().map(|p| p.file.as_str()).collect::<Vec<_>>(),
            ["b", "c", "a"]
        );
        assert_eq!(render(&v, true).len(), 2);
    }

    #[test]
    fn the_real_plans_all_have_frontmatter() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for plan in list(&root).unwrap() {
            assert_ne!(plan.status, "?", "{} has no frontmatter status", plan.file);
            assert!(!plan.title.is_empty(), "{} has no title", plan.file);
        }
    }
}
