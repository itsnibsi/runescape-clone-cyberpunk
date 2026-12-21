//! Checks that need the whole content at once: recipes that loop, and icons that are not the right picture.

use crate::diag::{Category, Diagnostic};
use shared::content::Defs;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Icons are 64 x 64, 8-bit RGBA PNGs (`docs/design/assets.md`).
pub const ICON_SIZE: u32 = 64;

/// Items that can only be made out of themselves: following recipes from an output back through its inputs
/// returns to it. One diagnostic per loop, naming the items in order.
pub fn recipe_cycles(defs: &Defs) -> Vec<Diagnostic> {
    // item -> (recipe, inputs) for every way to make it.
    let mut made: BTreeMap<&str, Vec<(&str, Vec<&str>)>> = BTreeMap::new();
    let makes: Vec<_> = defs.makes().collect();
    for (key, recipe) in &makes {
        let inputs = recipe.inputs.keys().map(String::as_str).collect();
        made.entry(recipe.output.as_str())
            .or_default()
            .push((key, inputs));
    }
    let mut found: Vec<Vec<&str>> = Vec::new();
    let mut done = BTreeSet::new();
    for start in made.keys() {
        let mut path = Vec::new();
        walk(start, &made, &mut path, &mut done, &mut found);
    }
    found
        .into_iter()
        .map(|cycle| {
            let first = cycle[0];
            let mut names = cycle.clone();
            names.push(first);
            Diagnostic::new(
                Category::Cycle,
                format!("recipes loop: {}", names.join(" <- ")),
            )
            .for_key(first)
        })
        .collect()
}

fn walk<'a>(
    item: &'a str,
    made: &BTreeMap<&'a str, Vec<(&'a str, Vec<&'a str>)>>,
    path: &mut Vec<&'a str>,
    done: &mut BTreeSet<&'a str>,
    found: &mut Vec<Vec<&'a str>>,
) {
    if let Some(at) = path.iter().position(|p| *p == item) {
        let mut cycle = path[at..].to_vec();
        // Start the loop at its smallest key so it is reported once however it was entered.
        let low = (0..cycle.len()).min_by_key(|i| cycle[*i]).unwrap_or(0);
        cycle.rotate_left(low);
        if !found.contains(&cycle) {
            found.push(cycle);
        }
        return;
    }
    if done.contains(item) {
        return;
    }
    path.push(item);
    for (_, inputs) in made.get(item).into_iter().flatten() {
        for input in inputs {
            walk(input, made, path, done, found);
        }
    }
    path.pop();
    done.insert(item);
}

/// Item icons that are not 64 x 64 RGBA PNGs. A missing icon is the models check's business.
pub fn icon_formats(content_root: &Path, defs: &Defs) -> Vec<Diagnostic> {
    let mut problems = Vec::new();
    for (key, _) in defs.items.iter().filter(|(_, i)| !i.model.is_empty()) {
        let icon = format!("client/icons/{}.png", key.trim_start_matches("item."));
        let path = content_root.join("..").join(&icon);
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        if let Err(why) = check_icon(&bytes) {
            problems.push(Diagnostic::new(Category::Models, format!("{icon}: {why}")).for_key(key));
        }
    }
    problems
}

fn check_icon(bytes: &[u8]) -> Result<(), String> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    // 8 signature bytes, then the IHDR chunk: length, "IHDR", width, height, bit depth, colour type.
    if bytes.len() < 26 || !bytes.starts_with(SIGNATURE) || &bytes[12..16] != b"IHDR" {
        return Err("not a PNG".into());
    }
    let word =
        |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let (width, height) = (word(16), word(20));
    if (width, height) != (ICON_SIZE, ICON_SIZE) {
        return Err(format!(
            "is {width} x {height}, not {ICON_SIZE} x {ICON_SIZE}"
        ));
    }
    if (bytes[24], bytes[25]) != (8, 6) {
        return Err("must be 8-bit RGBA".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::content::load_defs;
    use std::fs;

    fn defs_with(recipes: &str) -> (tempfile::TempDir, Defs) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("data")).unwrap();
        let mut text = String::new();
        for name in ["a", "b", "c", "d"] {
            text += &format!(
                "[item.{name}]\nname = \"{name}\"\nexamine = \"e\"\nmodel = \"{name}.tscn\"\n"
            );
        }
        text += "[stat.fabrication]\nname = \"Fabrication\"\norder = 0\ndata = { make = \"Fabricate\" }\n";
        text += "[object.bench]\nname = \"Bench\"\nexamine = \"e\"\nmodel = \"b.tscn\"\noptions = [\"Fabricate\"]\n";
        text += recipes;
        fs::write(dir.path().join("data/x.toml"), text).unwrap();
        let defs = load_defs(dir.path()).unwrap();
        (dir, defs)
    }

    fn recipe(name: &str, input: &str, output: &str) -> String {
        format!(
            "[recipe.{name}.data]\nstat = \"stat.fabrication\"\nlevel = 1\nxp = 1\nstation = \"object.bench\"\n\
             inputs = {{ \"item.{input}\" = 1 }}\noutput = \"item.{output}\"\n"
        )
    }

    #[test]
    fn a_chain_is_fine_and_a_loop_is_named_once() {
        let chain = recipe("ab", "a", "b") + &recipe("bc", "b", "c");
        let (_dir, defs) = defs_with(&chain);
        assert!(recipe_cycles(&defs).is_empty());

        let looped = chain + &recipe("ca", "c", "a");
        let (_dir, defs) = defs_with(&looped);
        let found = recipe_cycles(&defs);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(
            found[0].to_string(),
            "item.a: recipes loop: item.a <- item.c <- item.b <- item.a"
        );
        assert_eq!(found[0].category, Category::Cycle);
    }

    #[test]
    fn making_a_thing_from_itself_is_a_loop() {
        let (_dir, defs) = defs_with(&recipe("aa", "a", "a"));
        assert_eq!(recipe_cycles(&defs).len(), 1);
    }

    fn png(width: u32, height: u32, depth: u8, colour: u8) -> Vec<u8> {
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        b.extend(width.to_be_bytes());
        b.extend(height.to_be_bytes());
        b.extend([depth, colour]);
        b
    }

    #[test]
    fn an_icon_is_a_64_square_rgba_png() {
        assert_eq!(check_icon(&png(64, 64, 8, 6)), Ok(()));
        assert_eq!(check_icon(b"GIF89a"), Err("not a PNG".into()));
        assert_eq!(
            check_icon(&png(32, 64, 8, 6)),
            Err("is 32 x 64, not 64 x 64".into())
        );
        assert_eq!(
            check_icon(&png(64, 64, 8, 2)),
            Err("must be 8-bit RGBA".into())
        );
    }
}
