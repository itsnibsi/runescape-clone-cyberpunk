//! Reading and validating `<content>/data/**/*.toml`.

use super::{Defs, Kind, VarDef, VarValue, VarbitDef};
use super::{Stacking, did_you_mean};
use crate::containers::{BANK, Layout};
use crate::inventory::MAX_STACK;
use crate::shop::{CURRENCY_KEY, SHOP_SLOTS};
use crate::xp::MAX_LEVEL;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// What sort of problem it is. Tools map these to stable diagnostic codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// A file that cannot be read or is not valid TOML.
    Syntax,
    /// A definition that is the wrong shape, or has a value that is not allowed.
    Definition,
    /// A key that is badly formed or defined twice.
    Key,
    /// A definition pointing at something that is missing or unsuitable.
    Reference,
    /// A map file.
    Map,
    /// The id lock.
    Lock,
}

/// One problem, with where it is. Paths are relative to the content directory and use `/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentError {
    pub kind: ErrorKind,
    pub file: String,
    pub key: Option<String>,
    /// 1-based line of the problem, or of the key's header, when it can be found.
    pub line: Option<u32>,
    pub message: String,
}

impl ContentError {
    pub fn new(kind: ErrorKind, file: &str, key: Option<&str>, message: impl Into<String>) -> Self {
        ContentError {
            kind,
            file: file.to_string(),
            key: key.map(str::to_string),
            line: None,
            message: message.into(),
        }
    }
}

/// The line of `[key]`, `[key.sub]` or `[[key.sub]]` in a TOML text.
pub fn header_line(text: &str, key: &str) -> Option<u32> {
    let line = text.lines().position(|line| {
        let line = line.trim_start().trim_start_matches('[').trim_start();
        line.strip_prefix(key)
            .is_some_and(|rest| rest.starts_with([']', '.', ' ']))
    })?;
    u32::try_from(line + 1).ok()
}

/// The first definition key (`item.plank`) a message speaks of.
fn named_in(message: &str) -> Option<&str> {
    let words = message.split(|c: char| !(c.is_ascii_alphanumeric() || "._".contains(c)));
    words.map(|word| word.trim_end_matches('.')).find(|word| {
        word.split_once('.')
            .is_some_and(|(kind, name)| Kind::from_prefix(kind).is_some() && !name.is_empty())
    })
}

/// The line on which the definition of `key` names `other`.
fn line_naming(text: &str, key: &str, other: &str) -> Option<u32> {
    let quoted = [format!("\"{other}\""), format!("'{other}'")];
    let mut within = false;
    for (number, line) in (1..).zip(text.lines()) {
        if line.trim_start().starts_with('[') && line.trim_end().ends_with(']') {
            within = header_line(line, key).is_some() || (within && !is_header(line));
        }
        if within && quoted.iter().any(|q| line.contains(q)) {
            return Some(number);
        }
    }
    None
}

/// Where a key stands that has no plain header: `[item."Scrap Steel"]`, or `a = 1` under `[item]`.
fn odd_line(text: &str, key: &str) -> Option<u32> {
    let (_, name) = key.split_once('.')?;
    let quoted = format!("\"{name}\"");
    let found = (1..).zip(text.lines()).find(|(_, line)| {
        let line = line.trim_start();
        let rest = line.strip_prefix(name).map(str::trim_start);
        rest.is_some_and(|rest| rest.starts_with('=')) || line.contains(&quoted)
    });
    found.map(|(number, _)| number)
}

/// `[kind.name…]` rather than a list's own bracket.
fn is_header(line: &str) -> bool {
    let inner = line.trim().trim_matches(['[', ']']);
    inner
        .split_once('.')
        .is_some_and(|(kind, _)| Kind::from_prefix(kind).is_some())
}

/// The 1-based line holding byte `offset`.
fn line_at(text: &str, offset: usize) -> Option<u32> {
    let before = text.get(..offset.min(text.len()))?;
    u32::try_from(before.matches('\n').count() + 1).ok()
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.file)?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
        }
        f.write_str(": ")?;
        if let Some(key) = &self.key {
            write!(f, "{key}: ")?;
        }
        f.write_str(&self.message)
    }
}

/// Menu entries the client adds to everything, so data must not list them.
const RESERVED_OPTIONS: [&str; 3] = ["Examine", "Walk here", "Cancel"];

/// Load every definition under `root/data`, reporting all problems at once.
pub fn load_defs(root: &Path) -> Result<Defs, Vec<ContentError>> {
    let mut loader = Loader::default();
    let mut files = Vec::new();
    loader.find_files(&root.join("data"), "data", &mut files);
    files.sort();
    let mut texts = Vec::new();
    for (label, path) in &files {
        match fs::read_to_string(path) {
            Ok(text) => texts.push((label.as_str(), text)),
            Err(e) => loader.error_of(ErrorKind::Syntax, label, None, format!("cannot read: {e}")),
        }
    }
    let texts: Vec<(&str, &str)> = texts.iter().map(|(l, t)| (*l, t.as_str())).collect();
    loader.load(&texts)
}

/// The same from texts in hand, each with its path relative to the content directory: what an editor has not saved.
pub fn load_texts(files: &[(&str, &str)]) -> Result<Defs, Vec<ContentError>> {
    Loader::default().load(files)
}

fn check_all(loader: &mut Loader) {
    loader.check_ability_stats();
    loader.check_varbits();
    loader.check_shops();
    loader.check_gathering();
    loader.check_cleared();
    loader.check_mirrored();
    loader.check_drops();
    loader.check_recipes();
    loader.check_wearing();
    loader.check_implants();
    loader.check_quests();
}

#[derive(Default)]
struct Loader {
    defs: Defs,
    errors: Vec<ContentError>,
    /// Every key met, even if its definition was broken, and the file it was first in.
    seen: BTreeMap<String, String>,
}

/// A var as written; `default` is checked against `type` afterwards.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawVar {
    /// `int` or `bool`.
    #[serde(rename = "type")]
    ty: VarType,
    /// Starts as this; must match the type. Defaults to 0 or false.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(schema_with = "default_schema"))]
    default: Option<toml::Value>,
    /// Sent to the client.
    #[serde(default)]
    sync: bool,
}

#[cfg(feature = "schema")]
fn default_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({ "type": ["integer", "boolean"] })
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum VarType {
    Int,
    Bool,
}

impl Loader {
    fn load(mut self, files: &[(&str, &str)]) -> Result<Defs, Vec<ContentError>> {
        for (label, text) in files {
            self.read_file(label, text);
        }
        check_all(&mut self);
        if self.errors.is_empty() {
            return Ok(self.defs);
        }
        self.errors.sort_by(|a, b| a.file.cmp(&b.file));
        self.find_lines(files);
        Err(self.errors)
    }

    fn error(&mut self, file: &str, key: Option<&str>, message: impl Into<String>) {
        self.error_of(ErrorKind::Definition, file, key, message);
    }

    fn error_of(
        &mut self,
        kind: ErrorKind,
        file: &str,
        key: Option<&str>,
        message: impl Into<String>,
    ) {
        self.errors
            .push(ContentError::new(kind, file, key, message));
    }

    /// Give errors on a key the line of the thing they name, or else of its header, and say what a misspelt key may
    /// have been meant to be.
    fn find_lines(&mut self, files: &[(&str, &str)]) {
        for error in &mut self.errors {
            let (Some(key), None) = (&error.key, error.line) else {
                continue;
            };
            let text = files.iter().find(|(label, _)| *label == error.file);
            let Some((_, text)) = text else { continue };
            error.line = header_line(text, key).or_else(|| odd_line(text, key));
            let Some(missing) = named_in(&error.message) else {
                continue;
            };
            if self.seen.contains_key(missing) {
                continue;
            }
            error.line = line_naming(text, key, missing).or(error.line);
            let hint = did_you_mean(missing, self.seen.keys().map(String::as_str));
            error.message.push_str(&hint);
        }
    }

    fn find_files(&mut self, dir: &Path, label: &str, out: &mut Vec<(String, PathBuf)>) {
        let entries = match fs::read_dir(dir).and_then(|d| d.collect::<Result<Vec<_>, _>>()) {
            Ok(entries) => entries,
            Err(e) => {
                let message = format!("cannot read directory {}: {e}", dir.display());
                return self.error_of(ErrorKind::Syntax, label, None, message);
            }
        };
        for entry in entries {
            let path = entry.path();
            let child = format!("{label}/{}", entry.file_name().to_string_lossy());
            if path.is_dir() {
                self.find_files(&path, &child, out);
            } else if path.extension().is_some_and(|e| e == "toml") {
                out.push((child, path));
            }
        }
    }

    fn read_file(&mut self, file: &str, text: &str) {
        let text = text.trim_start_matches('\u{feff}');
        let table: toml::Table = match text.parse() {
            Ok(table) => table,
            Err(e) => {
                self.error_of(ErrorKind::Syntax, file, None, e.to_string().trim_end());
                if let Some(error) = self.errors.last_mut() {
                    error.line = e.span().and_then(|span| line_at(text, span.start));
                }
                return;
            }
        };
        for (prefix, entries) in table {
            let Some(kind) = Kind::from_prefix(&prefix) else {
                let message = "unknown kind (expected item, npc, object, var, varbit, shop, recipe, quest, ability, stat or container)";
                self.error(file, Some(&prefix), message);
                continue;
            };
            let toml::Value::Table(entries) = entries else {
                self.error(file, Some(&prefix), "expected a table of definitions");
                continue;
            };
            for (name, value) in entries {
                self.read_def(file, kind, &name, value);
            }
        }
    }

    fn read_def(&mut self, file: &str, kind: Kind, name: &str, value: toml::Value) {
        let key = format!("{}.{name}", kind.prefix());
        if !valid_name(name) {
            let message = "bad key: use a lowercase letter, then lowercase letters, digits or _";
            return self.error_of(ErrorKind::Key, file, Some(&key), message);
        }
        if let Some(first) = self.seen.get(&key) {
            let message = format!("already defined in {first}");
            return self.error_of(ErrorKind::Key, file, Some(&key), message);
        }
        self.seen.insert(key.clone(), file.to_string());
        if !value.is_table() {
            return self.error(file, Some(&key), "expected a table of fields");
        }
        if let Err(message) = self.insert(kind, key.clone(), value) {
            self.error(file, Some(&key), message);
        }
    }

    /// Parse and check one definition on its own.
    fn insert(&mut self, kind: Kind, key: String, value: toml::Value) -> Result<(), String> {
        match kind {
            Kind::Item => {
                let def: super::ItemDef = parse(value)?;
                check_text(&def.name, &def.examine)?;
                check_options(&def.actions)?;
                check_item_actions(&def)?;
                check_gear(&def)?;
                check_data(&def.data)?;
                if !def.model.is_empty() {
                    check_model(&def.model)?;
                }
                self.defs.items.insert(key, def);
            }
            Kind::Npc => {
                let def: super::NpcDef = parse(value)?;
                check_text(&def.name, &def.examine)?;
                check_options(&def.options)?;
                check_size("size", def.size)?;
                check_model(&def.model)?;
                check_lines(&def.says)?;
                check_fight(&def)?;
                check_data(&def.data)?;
                self.defs.npcs.insert(key, def);
            }
            Kind::Object => {
                let def: super::ObjectDef = parse(value)?;
                match (&def.name, &def.examine) {
                    (Some(name), Some(examine)) => check_text(name, examine)?,
                    (None, None) if def.options.is_empty() => {}
                    (None, None) => return Err("scenery has no options".into()),
                    _ => return Err("name and examine come together".into()),
                }
                check_model(&def.model)?;
                check_options(&def.options)?;
                check_size("width", def.width)?;
                check_size("length", def.length)?;
                check_data(&def.data)?;
                if def.shape == super::ObjectShape::Wall && (def.width, def.length) != (1, 1) {
                    return Err("a wall is 1x1".into());
                }
                // Reaching a wall piece from either side needs doors; until then it can only be examined.
                if def.shape == super::ObjectShape::Wall && !def.options.is_empty() {
                    return Err("walls cannot have options yet".into());
                }
                self.defs.objects.insert(key, def);
            }
            Kind::Var => {
                let raw: RawVar = parse(value)?;
                let default = var_default(&raw.ty, raw.default)?;
                let sync = raw.sync;
                self.defs.vars.insert(key, VarDef { default, sync });
            }
            Kind::Varbit => {
                let def: VarbitDef = parse(value)?;
                if def.msb > 31 {
                    return Err("msb must be at most 31".into());
                }
                if def.lsb > def.msb {
                    return Err("lsb must not be above msb".into());
                }
                self.defs.varbits.insert(key, def);
            }
            Kind::Ability => {
                let def: super::AbilityDef = parse(value)?;
                check_ability(&def)?;
                self.defs.abilities.insert(key, def);
            }
            Kind::Stat => {
                let def: super::StatDef = parse(value)?;
                if def.name.trim().is_empty() {
                    return Err("name must not be empty".into());
                }
                if !(1..=99).contains(&def.start_level) {
                    return Err("start_level must be 1 to 99".into());
                }
                check_data(&def.data)?;
                self.defs.stats.insert(key, def);
            }
            Kind::Container => {
                let def: super::ContainerDef = parse(value)?;
                check_container(&def)?;
                if key == BANK && def.stacking != Stacking::All {
                    return Err("the bank needs stacking = \"all\"".into());
                }
                self.defs.containers.insert(key, def);
            }
            Kind::Quest => {
                let def: super::QuestDef = parse(value)?;
                if def.name.trim().is_empty() {
                    return Err("name must not be empty".into());
                }
                if def
                    .log
                    .iter()
                    .any(|l| l.at.is_empty() || l.text.trim().is_empty())
                {
                    return Err("a log line needs at and text".into());
                }
                for step in &def.steps {
                    if step.at.is_empty() || step.places.is_empty() || step.text.trim().is_empty() {
                        return Err("a step needs at, places and text".into());
                    }
                    if step.places.iter().any(|p| i16::try_from(p[2]).is_err()) {
                        return Err("a place's level is out of range".into());
                    }
                }
                self.defs.quests.insert(key, def);
            }
            Kind::Recipe => {
                let def: super::RecipeDef = parse(value)?;
                self.defs.recipes.insert(key, def);
            }
            Kind::Shop => {
                let def: super::ShopDef = parse(value)?;
                if def.name.trim().is_empty() {
                    return Err("name must not be empty".into());
                }
                if def.restock_beats == 0 || def.clear_beats == 0 {
                    return Err("restock_beats and clear_beats must be at least 1".into());
                }
                if def.stock.len() > SHOP_SLOTS {
                    return Err(format!("a shelf holds {SHOP_SLOTS} different things"));
                }
                self.defs.shops.insert(key, def);
            }
        }
        Ok(())
    }

    /// What shops stock and who keeps them, once every file is in.
    fn check_shops(&mut self) {
        let mut problems = Vec::new();
        for (key, shop) in &self.defs.shops {
            for (i, line) in shop.stock.iter().enumerate() {
                let item = &line.item;
                let wrong = match self.defs.items.get(item) {
                    // An item that was declared but broken already has its own error.
                    None if self.seen.contains_key(item) => continue,
                    None => format!("no such item {item:?}"),
                    Some(_) if item == CURRENCY_KEY => format!("{item} is the money"),
                    Some(def) if !def.tradeable => format!("{item} cannot be traded"),
                    Some(def) if def.value == 0 => format!("{item} is worth nothing"),
                    Some(_) if line.count == 0 || line.count > MAX_STACK => {
                        format!("{item}: count must be at least 1")
                    }
                    Some(_) if shop.stock[..i].iter().any(|l| &l.item == item) => {
                        format!("{item} is listed twice")
                    }
                    Some(_) => continue,
                };
                problems.push((key.clone(), wrong));
            }
        }
        for (key, npc) in &self.defs.npcs {
            let trades = npc.options.iter().any(|o| o == "Trade");
            match &npc.shop {
                // A shop that was declared but broken already has its own error.
                Some(shop) if !(shop.starts_with("shop.") && self.seen.contains_key(shop)) => {
                    problems.push((key.clone(), format!("no such shop {shop:?}")));
                }
                shop if shop.is_some() != trades => {
                    let message = "the Trade option and a shop come together";
                    problems.push((key.clone(), message.into()));
                }
                _ => {}
            }
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// An object that a var clears needs a synced var, or the client could not hide it.
    fn check_cleared(&mut self) {
        let mut problems = Vec::new();
        for (key, def) in &self.defs.objects {
            let Some(var) = &def.cleared_by else { continue };
            match self.defs.vars.get(var) {
                Some(v) if v.sync => {}
                Some(_) => problems.push((key.clone(), format!("{var} must be sync = true"))),
                None => problems.push((key.clone(), format!("no such var {var:?}"))),
            }
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// A left-handed form fills the same tiles as the object it is the mirror of, and each has one at most, or the
    /// editor's mirror could not go there and back.
    fn check_mirrored(&mut self) {
        let mut problems = Vec::new();
        let mut taken: BTreeMap<&str, &str> = BTreeMap::new();
        for (key, def) in &self.defs.objects {
            let Some(base_key) = &def.mirror_of else {
                continue;
            };
            let message = match self.defs.objects.get(base_key) {
                None => format!("mirror_of: no such object {base_key:?}"),
                Some(_) if base_key == key => "mirror_of: it names itself".into(),
                Some(base) if base.mirror_of.is_some() => {
                    format!("mirror_of: {base_key} is itself the mirror of something")
                }
                Some(base)
                    if (base.width, base.length, base.shape)
                        != (def.width, def.length, def.shape) =>
                {
                    format!("mirror_of: {base_key} has another width, length or shape")
                }
                Some(_) => match taken.insert(base_key, key) {
                    Some(other) => format!("mirror_of: {other} is already that of {base_key}"),
                    None => continue,
                },
            };
            problems.push((key.clone(), message));
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// What gathering gives and needs, once every file is in.
    /// The stat that opens an ability is declared and a combat stat. (Gathering and recipes check theirs as they go.)
    fn check_ability_stats(&mut self) {
        let mut problems: Vec<(String, String)> = Vec::new();
        for (key, ability) in &self.defs.abilities {
            let Some(stat) = &ability.stat else { continue };
            match self.defs.stats.get(stat) {
                None => problems.push((key.clone(), format!("there is no {stat}"))),
                Some(def) if def.group != "combat" => {
                    problems.push((
                        key.clone(),
                        format!("{stat} is not a combat stat (group \"combat\")"),
                    ));
                }
                Some(_) => {}
            }
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    fn check_gathering(&mut self) {
        let objects = self.defs.objects.iter();
        let objects = objects.map(|(k, d)| (k, &d.data, &d.options));
        let npcs = self.defs.npcs.iter();
        let npcs = npcs.map(|(k, d)| (k, &d.data, &d.options));
        let mut problems = Vec::new();
        for (key, data, options) in objects.chain(npcs) {
            let gather = match super::work::gather_of(data) {
                None => continue,
                Some(Err(why)) => {
                    problems.push((key.clone(), why));
                    continue;
                }
                Some(Ok(gather)) => gather,
            };
            for item in [Some(&gather.item), gather.tool.as_ref()]
                .into_iter()
                .flatten()
            {
                // An item that was declared but broken already has its own error.
                if !(item.starts_with("item.") && self.seen.contains_key(item)) {
                    problems.push((key.clone(), format!("no such item {item:?}")));
                }
            }
            match self.defs.stat_text(&gather.stat, "gather") {
                None => {
                    let message = format!("{} is not gathered", gather.stat);
                    problems.push((key.clone(), message));
                }
                Some(usual) => {
                    for option in gather.options(usual) {
                        if !options.contains(&option) {
                            let message = format!("gathering needs the option {option:?}");
                            problems.push((key.clone(), message));
                        }
                    }
                }
            }
            for (name, way) in &gather.ways {
                let fair = |[low, high]: [u8; 2]| low > 0 && low <= high && high <= 100;
                if way.count.is_some_and(|n| !(1..=100).contains(&n))
                    || way.turn_beats.is_some_and(|n| !(1..=100).contains(&n))
                    || way.noise.is_some_and(|n| !(1..=100).contains(&n))
                    || way.chance.is_some_and(|c| !fair(c))
                {
                    let message = format!(
                        "the way {name:?}: count, turn_beats and noise are 1 to 100, chance two percentages, 1 to 100, not falling"
                    );
                    problems.push((key.clone(), message));
                }
            }
            if !(1..=MAX_LEVEL).contains(&gather.level) {
                problems.push((key.clone(), format!("level must be 1 to {MAX_LEVEL}")));
            }
            if gather.xp == 0 {
                problems.push((key.clone(), "xp must be at least 1".into()));
            }
            let [low, high] = gather.chance;
            if low == 0 || low > high || high > 100 {
                problems.push((
                    key.clone(),
                    "chance is two percentages, 1 to 100, not falling".into(),
                ));
            }
            if let Some(dry) = gather.runs_dry {
                if dry.one_in == 0 || dry.beats == 0 {
                    problems.push((
                        key.clone(),
                        "runs_dry needs one_in and beats of at least 1".into(),
                    ));
                }
                if !key.starts_with("object.") {
                    problems.push((key.clone(), "only a placed object can run dry".into()));
                }
            }
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// What a drop table gives, once every item is in.
    fn check_drops(&mut self) {
        let mut problems = Vec::new();
        for (key, def) in &self.defs.npcs {
            let Some(fight) = &def.fight else { continue };
            let lines = fight.drops.always.iter().chain(&fight.drops.main);
            for line in lines {
                if !(line.item.starts_with("item.") && self.seen.contains_key(&line.item)) {
                    problems.push((key.clone(), format!("no such item {:?}", line.item)));
                }
            }
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// The var each quest follows and the items its steps want.
    fn check_quests(&mut self) {
        // A quest with no var of its own gets one, named like the quest.
        let bare: Vec<String> = (self.defs.quests.iter())
            .filter(|(_, q)| q.var.is_empty())
            .map(|(key, _)| key.clone())
            .collect();
        for key in bare {
            let var = format!("var.{}", key.trim_start_matches("quest."));
            let default = VarValue::Int(0);
            let made = VarDef {
                default,
                sync: true,
            };
            self.defs.vars.entry(var.clone()).or_insert(made);
            let file = self.seen[&key].clone();
            self.seen.entry(var.clone()).or_insert(file);
            self.defs.quests.get_mut(&key).expect("listed above").var = var;
        }
        let mut problems = Vec::new();
        for (key, quest) in &self.defs.quests {
            // Something declared but broken already has its own error.
            let known = |wanted: &str, kind: &str| {
                wanted.starts_with(kind) && self.seen.contains_key(wanted)
            };
            match self.defs.vars.get(&quest.var) {
                Some(VarDef {
                    default: VarValue::Int(_),
                    sync: true,
                }) => {}
                Some(_) => {
                    let message = format!("{} must be an int var with sync = true", quest.var);
                    problems.push((key.clone(), message));
                }
                None if known(&quest.var, "var.") => {}
                None => problems.push((key.clone(), format!("no such var {:?}", quest.var))),
            }
            for item in quest.steps.iter().filter_map(|s| s.having.as_ref()) {
                if !known(item, "item.") {
                    problems.push((key.clone(), format!("no such item {item:?}")));
                }
            }
            let named = quest.npc.iter();
            let named = named.chain(quest.steps.iter().filter_map(|s| s.npc.as_ref()));
            for npc in named {
                if !known(npc, "npc.") {
                    problems.push((key.clone(), format!("no such npc {npc:?}")));
                }
            }
            if !quest.stages.is_empty() {
                let mut used = BTreeMap::new();
                for (name, value) in &quest.stages {
                    let plain = name.starts_with(|c: char| c.is_ascii_lowercase())
                        && name
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
                    if !plain {
                        problems.push((
                            key.clone(),
                            format!("stage name {name:?} must be lower_snake_case"),
                        ));
                    }
                    if let Some(other) = used.insert(*value, name) {
                        let message = format!("stages {other} and {name} share the value {value}");
                        problems.push((key.clone(), message));
                    }
                }
                let wanted = (quest.log.iter().flat_map(|l| &l.at))
                    .chain(quest.steps.iter().flat_map(|s| &s.at))
                    .chain(quest.done.iter().flat_map(|d| &d.at));
                let missing: BTreeSet<i32> =
                    wanted.filter(|v| !used.contains_key(*v)).copied().collect();
                for value in missing {
                    problems.push((key.clone(), format!("no stage named for {value}")));
                }
            }
            // An ending is a state after the last step: positive, and with no step of its own.
            for value in quest.done.iter().flat_map(|d| &d.at) {
                if *value < 1 {
                    problems.push((
                        key.clone(),
                        format!("an ending at {value} must be 1 or more"),
                    ));
                } else if quest.steps.iter().any(|s| s.at.contains(value)) {
                    problems.push((
                        key.clone(),
                        format!("an ending at {value} still has a step"),
                    ));
                }
            }
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// Where things are worn and fitted, once every file is in: the slot exists, what is shot stacks and nothing else
    /// worn does, what shows has a model, a weapon has a speed and nothing else does.
    fn check_wearing(&mut self) {
        // Content that declares no containers gets the shipped ones.
        let layout = Layout::new(&self.defs).unwrap_or_default();
        let mut problems = Vec::new();
        for (key, item) in &self.defs.items {
            if let Some(wear) = &item.wear {
                let slots = &layout.equipment;
                if slots.slot_named(&wear.slot).is_none() {
                    problems.push((key.clone(), format!("no worn slot called {:?}", wear.slot)));
                    continue;
                }
                if item.stackable != slots.piles.contains(&wear.slot) {
                    problems.push((
                        key.clone(),
                        "what is worn in a pile stacks, and nothing else worn does".into(),
                    ));
                }
                let shows = slots
                    .slot_named(&wear.slot)
                    .is_some_and(|i| slots.slot_shown(i));
                if shows && wear.model.is_empty() {
                    problems.push((key.clone(), "this slot shows, so wear needs a model".into()));
                }
                if let Some(gear) = item.gear {
                    let weapon = wear.slot == crate::containers::MAIN_HAND;
                    if gear.speed != 0 && !weapon {
                        problems
                            .push((key.clone(), "a speed belongs to a main-hand weapon".into()));
                    }
                    if weapon && gear.speed == 0 {
                        problems.push((key.clone(), "a weapon needs a speed in beats".into()));
                    }
                    if gear.range != 0 && !weapon {
                        problems
                            .push((key.clone(), "a range belongs to a main-hand weapon".into()));
                    }
                }
            }
            if let Some(implant) = &item.implant
                && layout.implants.slot_named(&implant.slot).is_none()
            {
                problems.push((
                    key.clone(),
                    format!("no implant slot called {:?}", implant.slot),
                ));
            }
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// The abilities implants give, once every file is in.
    fn check_implants(&mut self) {
        let mut problems = Vec::new();
        for (key, item) in &self.defs.items {
            let Some(wanted) = item.implant.as_ref().and_then(|i| i.ability.as_ref()) else {
                continue;
            };
            let wrong = match self.defs.abilities.get(wanted) {
                Some(def) if def.kind == crate::combat::AbilityKind::Implant => continue,
                Some(_) => format!("{wanted} is not an implant's ability"),
                // An ability that was declared but broken already has its own error.
                None if wanted.starts_with("ability.") && self.seen.contains_key(wanted) => {
                    continue;
                }
                None => format!("no such ability {wanted:?}"),
            };
            problems.push((key.clone(), wrong));
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// What recipes use, make and are made at, once every file is in.
    fn check_recipes(&mut self) {
        let mut problems = Vec::new();
        for (key, def) in &self.defs.recipes {
            let recipe = match super::work::make_of(&def.data) {
                Ok(recipe) => recipe,
                Err(why) => {
                    problems.push((key.clone(), why));
                    continue;
                }
            };
            let mut wrong = |message: String| problems.push((key.clone(), message));
            // Something declared but broken already has its own error.
            let known = |wanted: &str, kind: &str| {
                wanted.starts_with(kind) && self.seen.contains_key(wanted)
            };
            let burnt = recipe.burns.as_ref().map(|b| &b.item);
            let items = recipe.inputs.keys().chain([&recipe.output]).chain(burnt);
            for item in items {
                if !known(item, "item.") {
                    wrong(format!("no such item {item:?}"));
                }
            }
            if recipe.inputs.is_empty() {
                wrong("a recipe needs something to make it from".into());
            }
            if recipe.inputs.values().any(|&n| n == 0 || n > MAX_STACK) {
                wrong("an input's count must be at least 1".into());
            }
            let station = &recipe.station;
            match (
                self.defs.stat_text(&recipe.stat, "make"),
                self.defs.objects.get(station),
            ) {
                (None, _) => wrong(format!("{} is not made with", recipe.stat)),
                (_, None) if !known(station, "object.") => {
                    wrong(format!("no such object {station:?}"));
                }
                (Some(option), Some(def)) if !def.options.iter().any(|o| o == option) => {
                    wrong(format!("{station} needs the option {option:?}"));
                }
                _ => {}
            }
            if !(1..=MAX_LEVEL).contains(&recipe.level) {
                wrong(format!("level must be 1 to {MAX_LEVEL}"));
            }
            if recipe.xp == 0 {
                wrong("xp must be at least 1".into());
            }
            let stacks = self.defs.items.get(&recipe.output).map(|i| i.stackable);
            if recipe.count == 0 || recipe.count > MAX_STACK {
                wrong("a recipe makes at least 1".into());
            } else if recipe.count > 1 && stacks == Some(false) {
                wrong("only what stacks is made more than one at a time".into());
            }
            if let Some(burns) = &recipe.burns {
                if !(1..=100).contains(&burns.chance) {
                    wrong("a burn chance is 1 to 100".into());
                }
                if burns.stops <= recipe.level {
                    wrong("burning stops above the recipe's level".into());
                }
            }
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }

    /// References and overlaps, once every file is in.
    fn check_varbits(&mut self) {
        let mut problems = Vec::new();
        let mut taken: Vec<(&str, &str, &VarbitDef)> = Vec::new();
        for (key, bit) in &self.defs.varbits {
            match self.defs.vars.get(&bit.var) {
                Some(VarDef {
                    default: VarValue::Int(_),
                    ..
                }) => {}
                Some(_) => problems.push((key.clone(), format!("{} is not an int var", bit.var))),
                // A var that was declared but broken already has its own error.
                None if self.seen.contains_key(&bit.var) => {}
                None => problems.push((key.clone(), format!("no such var {:?}", bit.var))),
            }
            let clash = taken.iter().find(|(var, _, other)| {
                *var == bit.var && bit.lsb <= other.msb && other.lsb <= bit.msb
            });
            if let Some((_, other, _)) = clash {
                problems.push((key.clone(), format!("bits overlap {other}")));
            }
            taken.push((&bit.var, key, bit));
        }
        for (key, message) in problems {
            let file = self.seen[&key].clone();
            self.error_of(ErrorKind::Reference, &file, Some(&key), message);
        }
    }
}

/// `key` and `name` are what a script's `def` already holds, so data may not use them.
fn check_data(data: &super::Data) -> Result<(), String> {
    for reserved in ["key", "name"] {
        if data.contains_key(reserved) {
            return Err(format!(
                "data.{reserved} is taken: a script's def(...).{reserved} is the definition's own"
            ));
        }
    }
    Ok(())
}

/// A container is `size` plain slots or `slots` named ones, never both; at most 255 (slot numbers travel as a byte).
fn check_container(def: &super::ContainerDef) -> Result<(), String> {
    match (def.size, def.slots.is_empty()) {
        (0, true) => return Err("give size or slots".into()),
        (_, false) if def.size != 0 => return Err("give size or slots, not both".into()),
        _ => {}
    }
    if def.slots.len() > 255 {
        return Err("slots: at most 255".into());
    }
    let mut seen = BTreeSet::new();
    for name in &def.slots {
        if !valid_name(name) {
            return Err(format!(
                "slot name {name:?}: use a lowercase letter, then lowercase letters, digits or _"
            ));
        }
        if !seen.insert(name) {
            return Err(format!("slot {name} is listed twice"));
        }
    }
    for (field, names) in [("shown", &def.shown), ("piles", &def.piles)] {
        if let Some(name) = names.iter().find(|name| !seen.contains(name)) {
            return Err(format!(
                "{field} names {name}, which is not one of the slots"
            ));
        }
    }
    if def.closes_gaps && !def.slots.is_empty() {
        return Err("closes_gaps is for plain slots".into());
    }
    Ok(())
}

pub fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn parse<T: DeserializeOwned>(value: toml::Value) -> Result<T, String> {
    value
        .try_into()
        .map_err(|e: toml::de::Error| e.to_string().trim_end().replace('\n', " "))
}

fn check_text(name: &str, examine: &str) -> Result<(), String> {
    for (field, text) in [("name", name), ("examine", examine)] {
        if text.trim().is_empty() {
            return Err(format!("{field} must not be empty"));
        }
    }
    Ok(())
}

fn check_model(model: &str) -> Result<(), String> {
    let plain = !model.is_empty()
        && !model.contains(['\\', ':'])
        && model
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."));
    let known = [".tscn", ".glb", ".gltf"]
        .iter()
        .any(|end| model.ends_with(end));
    if plain && known {
        Ok(())
    } else {
        Err("model must be a .tscn, .glb or .gltf path under client/models/".into())
    }
}

fn check_lines(lines: &[String]) -> Result<(), String> {
    if lines.iter().any(|line| line.trim().is_empty()) {
        return Err("an empty line of speech".into());
    }
    Ok(())
}

fn check_options(options: &[String]) -> Result<(), String> {
    for (i, option) in options.iter().enumerate() {
        if option.trim().is_empty() {
            return Err("an option is empty".into());
        }
        if RESERVED_OPTIONS
            .iter()
            .any(|r| r.eq_ignore_ascii_case(option.trim()))
        {
            return Err(format!("{option:?} is added by the client; remove it"));
        }
        if options[..i].contains(option) {
            return Err(format!("option {option:?} is listed twice"));
        }
    }
    Ok(())
}

/// Options every item already has, and the ones the server can carry out.
const STANDARD_ITEM_OPTIONS: [&str; 2] = ["Use", "Drop"];
const WEAR_OPTIONS: [&str; 2] = ["Wear", "Equip"];

fn check_item_actions(def: &super::ItemDef) -> Result<(), String> {
    if let Some(implant) = &def.implant {
        if implant.load == 0 {
            return Err("an implant has a load of at least 1".into());
        }
        if def.stackable || def.wear.is_some() || def.heal > 0 || def.charge > 0 {
            return Err("an implant does not stack, and is neither worn nor used up".into());
        }
    }
    let charged = def.actions.iter().any(|a| a == "Charge");
    if charged || def.charge > 0 {
        let whole =
            def.actions == ["Charge"] && (1..=crate::implant::CHARGE_MAX).contains(&def.charge);
        return if whole && def.wear.is_none() && def.heal == 0 {
            Ok(())
        } else {
            Err("a charge cell has the one option Charge and a charge of 1 to 100".into())
        };
    }
    let eaten = def.actions.iter().any(|a| a == "Eat");
    if eaten && def.heal == 0 {
        return Err("something eaten needs a heal".into());
    }
    if def.heal > 0 && def.wear.is_none() {
        return if def.actions == ["Eat"] {
            Ok(())
        } else {
            Err("food has the one option Eat".into())
        };
    }
    for action in &def.actions {
        if STANDARD_ITEM_OPTIONS.contains(&action.as_str()) {
            return Err(format!("{action:?} is added by the client; remove it"));
        }
    }
    let Some(wear) = &def.wear else {
        return match def.actions.first() {
            Some(action) => Err(format!("nothing handles the option {action:?} yet")),
            None => Ok(()),
        };
    };
    if def.actions.len() != 1 || !WEAR_OPTIONS.contains(&def.actions[0].as_str()) {
        return Err("something wearable has the one option Wear or Equip".into());
    }
    if !wear.model.is_empty() {
        check_model(&wear.model)?;
    }
    Ok(())
}

fn check_size(field: &str, value: u8) -> Result<(), String> {
    if value == 0 {
        return Err(format!("{field} must be at least 1"));
    }
    Ok(())
}

fn var_default(ty: &VarType, default: Option<toml::Value>) -> Result<VarValue, String> {
    match (ty, default) {
        (VarType::Int, None) => Ok(VarValue::Int(0)),
        (VarType::Bool, None) => Ok(VarValue::Bool(false)),
        (VarType::Int, Some(toml::Value::Integer(n))) => i32::try_from(n)
            .map(VarValue::Int)
            .map_err(|_| format!("default {n} does not fit in an int var")),
        (VarType::Bool, Some(toml::Value::Boolean(b))) => Ok(VarValue::Bool(b)),
        (_, Some(other)) => Err(format!("default {other} does not match the var's type")),
    }
}

fn check_ability(def: &super::AbilityDef) -> Result<(), String> {
    use crate::combat::AbilityKind;
    if def.name.trim().is_empty() || def.description.trim().is_empty() {
        return Err("name and description must not be empty".into());
    }
    if def.kind == AbilityKind::Implant {
        if def.stat.is_some() || !(1..=crate::implant::CHARGE_MAX).contains(&def.charge) {
            return Err("an implant's ability takes 1 to 100 charge and no stat".into());
        }
    } else if def.charge > 0 || def.sure > 0 {
        return Err("charge and sure belong to implant abilities".into());
    }
    if def.kind != AbilityKind::Implant && def.stat.is_none() {
        return Err("an ability is opened by a combat stat".into());
    }
    if !(1..=MAX_LEVEL).contains(&def.level) {
        return Err(format!("level must be 1 to {MAX_LEVEL}"));
    }
    if def.hits.is_empty() {
        if def.accuracy > 0 || def.bleed.is_some() || def.stun > 0 {
            return Err("accuracy, bleed and stun need hits".into());
        }
        if def.guard.is_none() && def.heal == 0 && def.sure == 0 {
            return Err("an ability needs hits, a guard, a heal or a sure hit".into());
        }
    }
    if def.hits.len() > 4 || def.hits.iter().any(|&p| !(1..=1000).contains(&p)) {
        return Err("hits are up to four percentages, 1 to 1000".into());
    }
    if let Some(b) = def.bleed
        && (!(1..=1000).contains(&b.percent)
            || b.beats < u32::from(crate::combat::BLEED_EVERY_BEATS))
    {
        return Err("a bleed needs a percentage of 1 to 1000 and at least 2 beats".into());
    }
    if let Some(g) = def.guard
        && (!(1..=100).contains(&g.percent) || g.beats == 0)
    {
        return Err("a guard needs a percentage of 1 to 100 and a length".into());
    }
    if def.heal > 100 {
        return Err("a heal is at most 100 percent".into());
    }
    Ok(())
}

/// Shooting never reaches past what a player can see.
const MAX_RANGE: u8 = 10;

/// Fighting stats only on what is worn, and a swing speed only on a main-hand item.
fn check_gear(def: &super::ItemDef) -> Result<(), String> {
    let Some(gear) = def.gear else {
        return Ok(());
    };
    if def.wear.is_none() {
        return Err("gear stats need the item to be worn".into());
    }
    // Whether it is a weapon depends on the slot, which `check_wearing` knows.
    if gear.range > MAX_RANGE {
        return Err(format!("a range is at most {MAX_RANGE} tiles"));
    }
    Ok(())
}

fn check_fight(def: &super::NpcDef) -> Result<(), String> {
    let Some(fight) = &def.fight else {
        return Ok(());
    };
    let attackable = def.options.iter().any(|o| o == "Attack");
    if fight.guard && attackable {
        return Err("a guard cannot have the option \"Attack\"".into());
    }
    if !fight.guard && !attackable {
        return Err("a creature that fights needs the option \"Attack\"".into());
    }
    if fight.guard && fight.sight == 0 {
        return Err("a guard needs a sight of at least 1".into());
    }
    if !fight.guard && fight.sight > 0 && def.combat_level.is_none() {
        return Err("a creature with sight needs a combat_level".into());
    }
    for (name, value) in [
        ("health", u32::from(fight.health > 0)),
        ("speed", u32::from(fight.speed > 0)),
        ("leash", u32::from(fight.leash > 0)),
        ("attack", u32::from(fight.attack > 0)),
        ("strength", u32::from(fight.strength > 0)),
        ("defence", u32::from(fight.defence > 0)),
    ] {
        if value == 0 {
            return Err(format!("{name} must be at least 1"));
        }
    }
    let drops = &fight.drops;
    for line in drops.always.iter().chain(&drops.main) {
        let [low, high] = line.count;
        if low == 0 || low > high {
            return Err("a drop's count is two numbers, from 1, not falling".into());
        }
    }
    if drops.main.iter().any(|line| line.weight == 0) {
        return Err("a drop's weight must be at least 1".into());
    }
    if drops.main.is_empty() && drops.nothing > 0 {
        return Err("nothing is a weight in the main table, which is empty".into());
    }
    Ok(())
}
