//! For the gathering and making tests: the shipped scripts over the real content, with the numbers of the things under
//! test written over the content's own.
use crate::script::{ScriptHost, ScriptSource, read_sources};
use shared::content::{Content, Data};
use std::path::PathBuf;
use std::sync::OnceLock;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content")
}

pub(super) fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| Content::load(&root()).unwrap())
}

/// The content id of a key.
pub(super) fn id_of(key: &str) -> u32 {
    content().ids.id(key).unwrap()
}

/// The shipped combat, gathering and making scripts. Each of `fields` is TOML for a definition's `data`: it is laid over an
/// object's or NPC's, and takes the place of a recipe's.
pub(super) fn shipped(fields: &[(&str, String)]) -> ScriptHost {
    shipped_and(fields, "")
}

/// The same, with a script of the test's own beside them.
pub(super) fn shipped_and(fields: &[(&str, String)], code: &str) -> ScriptHost {
    let mut content = content().clone();
    for (key, text) in fields {
        let data: Data = toml::from_str(text).unwrap();
        let defs = &mut content.defs;
        if let Some(recipe) = defs.recipes.get_mut(*key) {
            recipe.data = data;
        } else if let Some(object) = defs.objects.get_mut(*key) {
            object.data.extend(data);
        } else {
            defs.npcs.get_mut(*key).unwrap().data.extend(data);
        }
    }
    let mut sources = read_sources(&root()).unwrap();
    // Not `skills/fishing_spots.luau`: its timers move the real spots and roll the world's dice.
    let wanted = [
        "combat/",
        "shared/",
        "skills/chances",
        "skills/gather",
        "skills/make",
    ];
    sources.retain(|s| wanted.iter().any(|start| s.name.starts_with(start)));
    sources.push(ScriptSource {
        name: "test.luau".into(),
        code: code.into(),
    });
    ScriptHost::load(&sources, &content).unwrap()
}

/// A transcript in one number, to hold it to what was recorded.
pub(super) fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}
