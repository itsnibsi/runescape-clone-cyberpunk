//! The interface editor's document (`docs/design/ui-editor.md`): the files under `content/ui`, edited in place with undo.
//! It works on what is written, so a window that is wrong for the moment can be edited like any other; only saving asks
//! that all of it holds together.

use super::Sort;
use super::load::{UI_DIR, load_ui_texts};
use super::raw::RawType;
use super::window::{CENTER, DOCK};
use super::{Data, Intent, Role, Ui};
use crate::content::{ContainerDef, ContentError, load_defs, valid_name};
use crate::data_edit::toml_ops::{self, WIDTH, bare, last_position, pin, table_of};
use crate::data_edit::{Problem, SaveReport, Step, Value};
use crate::edited::{EditedFiles, Recovery, read_folder, read_if_there};
use std::collections::BTreeMap;
use std::path::Path;
use toml_edit::{Decor, Document, DocumentMut, InlineTable, Item, RawString, Table};

pub struct UiDocument {
    held: EditedFiles,
    containers: BTreeMap<String, ContainerDef>,
}

fn field(name: &str) -> Step {
    Step::Field(name.to_string())
}

/// The way to what is written for a node.
fn node_path(name: &str) -> Vec<Step> {
    vec![field("node"), field(name)]
}

fn text_of(raw: Option<&RawString>) -> &str {
    raw.and_then(RawString::as_str).unwrap_or("")
}

/// The key under which a node of this type names what is inside it.
fn list_of(kind: &str) -> Option<&'static str> {
    match kind {
        "row" | "column" | "panel" => Some("children"),
        "tabs" => Some("pages"),
        _ => None,
    }
}

/// `second_page` as words: "Second page".
fn words(name: &str) -> String {
    let mut text = name.replace('_', " ");
    if let Some(first) = text.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    text
}

/// What is written of a window, as far as it can be made out.
struct Written {
    root: String,
    /// The nodes in the order they stand in the file.
    nodes: Vec<(String, toml::Table)>,
}

/// Where a node hangs.
struct Hung {
    parent: String,
    key: &'static str,
    at: usize,
}

impl Hung {
    fn path(&self) -> Vec<Step> {
        let steps = vec![field(self.key), Step::At(self.at)];
        [node_path(&self.parent), steps].concat()
    }
}

impl Written {
    /// Whether a page has a title of its own.
    fn titled(&self, hung: &Hung) -> bool {
        let titles = self.node(&hung.parent).and_then(|n| n.get("titles"));
        let titles = titles.and_then(toml::Value::as_array);
        hung.key == "pages" && titles.is_some_and(|t| t.len() > hung.at)
    }

    fn node(&self, name: &str) -> Option<&toml::Table> {
        self.nodes.iter().find(|(n, _)| n == name).map(|(_, t)| t)
    }

    fn need(&self, name: &str) -> Result<&toml::Table, String> {
        self.node(name)
            .ok_or_else(|| format!("there is no node `{name}`"))
    }

    fn kind(&self, name: &str) -> &str {
        let kind = self.node(name).and_then(|n| n.get("type")?.as_str());
        kind.unwrap_or("")
    }

    fn inside(&self, name: &str) -> Vec<&str> {
        self.places(name).into_iter().map(|(_, n)| n).collect()
    }

    /// The names a node lists, each with its place in the list.
    fn places(&self, name: &str) -> Vec<(usize, &str)> {
        let list = list_of(self.kind(name)).and_then(|key| self.node(name)?.get(key)?.as_array());
        let names = list.into_iter().flatten().enumerate();
        names.filter_map(|(i, n)| Some((i, n.as_str()?))).collect()
    }

    fn hung(&self, name: &str) -> Option<Hung> {
        self.listings(name).into_iter().next()
    }

    /// Everywhere a node is listed: once, unless the file is wrong.
    fn listings(&self, name: &str) -> Vec<Hung> {
        let mut out = Vec::new();
        for (parent, _) in &self.nodes {
            let Some(key) = list_of(self.kind(parent)) else {
                continue;
            };
            let there = self.places(parent).into_iter();
            out.extend(there.filter(|(_, n)| *n == name).map(|(at, _)| Hung {
                parent: parent.clone(),
                key,
                at,
            }));
        }
        out
    }

    fn not_in_a_list(&self, name: &str) -> String {
        if name == self.root {
            format!("`{name}` holds the whole window")
        } else {
            format!("`{name}` is in no part of the window")
        }
    }

    /// A node and everything in it, each before what is inside it.
    fn under(&self, name: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut waiting = vec![name];
        while let Some(name) = waiting.pop() {
            if self.node(name).is_none() || out.iter().any(|n| n == name) {
                continue;
            }
            out.push(name.to_string());
            waiting.extend(self.inside(name).into_iter().rev());
        }
        out
    }

    /// `base`, or with the first number that makes it new.
    fn fresh(&self, base: &str, also: &[String]) -> String {
        let stem = base.trim_end_matches(|c: char| c.is_ascii_digit());
        let stem = stem.strip_suffix('_').unwrap_or(base);
        std::iter::once(base.to_string())
            .chain((2..).map(|n| format!("{stem}_{n}")))
            .find(|name| self.node(name).is_none() && !also.contains(name))
            .unwrap_or_default()
    }

    /// Where a node is spoken of, other than by the one it is in: the paths of those fields.
    fn mentions(&self, name: &str) -> Vec<Vec<Step>> {
        let mut out = Vec::new();
        let is = |table: &toml::Table, key: &str| {
            table.get(key).and_then(toml::Value::as_str) == Some(name)
        };
        for (owner, node) in &self.nodes {
            for key in ["search", "worn_when_shown"] {
                if is(node, key) {
                    out.push([node_path(owner), vec![field(key)]].concat());
                }
            }
            let menu = node.get("menu").and_then(toml::Value::as_array);
            for (i, entry) in menu.into_iter().flatten().enumerate() {
                for key in ["amounts", "first_when_shown"] {
                    if entry.as_table().is_some_and(|e| is(e, key)) {
                        let steps = vec![field("menu"), Step::At(i), field(key)];
                        out.push([node_path(owner), steps].concat());
                    }
                }
            }
        }
        out
    }
}

/// What a new node says, so that it can be seen at once.
fn starter(kind: RawType) -> &'static str {
    match kind {
        RawType::Row | RawType::Column | RawType::Panel | RawType::Scroll => {
            "children = [], gap = \"gap\""
        }
        RawType::Tabs => "pages = [], titles = []",
        RawType::Label => "text = \"Label\"",
        RawType::Button => "text = \"Button\", do = \"close\"",
        RawType::Field => "text = \"Search\", clear = true",
        RawType::Amount => "text = \"Amount\", choices = [1, 5, 10, \"all\"]",
        RawType::List => "bind = \"skills.tiles\", gap = \"tight\"",
        RawType::Picture => "picture = \"health\"",
        RawType::Line => "text = \"Combat level\", bind = \"character.level\"",
        RawType::Choice => {
            "bind = \"combat.style\", titles = [\"Accurate\", \"Aggressive\", \"Defensive\", \"Controlled\"]"
        }
        RawType::Dropdown => {
            "bind = \"journal.filter\", titles = [\"All\", \"Not started\", \"Active\", \"Done\"]"
        }
        RawType::Cycle => "bind = \"journal.order\", titles = [\"Status\", \"A-Z\"]",
        RawType::Separator => "",
        RawType::Price => "text = \"Price\", bind = \"shop.money\"",
        RawType::Quantity => "text = \"Max\", choices = [1, 5, 10, \"all\"]",
        RawType::Slots => {
            "bind = \"inventory.slots\", cell = 40, across = 4, rows = 7, \
             menu = [{ do = \"examine\" }, { do = \"cancel\" }]"
        }
    }
}

/// The types a node can have.
pub fn node_types() -> Vec<&'static str> {
    RawType::ALL.into_iter().map(RawType::name).collect()
}

/// Every key a node of this type may have, and whether it must have it by itself.
pub fn node_keys(kind: &str) -> Vec<(&'static str, bool)> {
    RawType::named(kind).map_or_else(Vec::new, RawType::all_keys)
}

/// The style of a node of this type that names none.
pub fn usual_style(kind: &str) -> &'static str {
    RawType::named(kind).map_or("", RawType::style)
}

/// Every key a window placed so may have beside `place`, `root` and `node`.
pub fn window_keys(place: &str) -> &'static [&'static str] {
    if place == "center" { CENTER } else { DOCK }
}

/// The data names a node of this type can show.
pub fn data_for(kind: &str) -> Vec<&'static str> {
    let sort = match RawType::named(kind) {
        Some(RawType::Slots) => Sort::Items,
        Some(RawType::Label | RawType::Line) => Sort::Words,
        Some(RawType::Price) => Sort::Price,
        Some(RawType::List) => Sort::List,
        Some(RawType::Choice | RawType::Dropdown | RawType::Cycle) => Sort::Choice,
        _ => return Vec::new(),
    };
    let all = Data::ALL.iter().filter(|data| data.sort() == sort);
    all.map(|data| data.name()).collect()
}

/// The intents that may stand in `place` (`button`, `on_close`, `drag`, `menu`), the last two of slots that show `data`.
pub fn intents_for(place: &str, data: &str) -> Vec<&'static str> {
    let data = Data::named(data);
    let role = match (place, data) {
        ("button", _) => Role::Button,
        ("on_close", _) => Role::OnClose,
        ("drag", Some(data)) => Role::Drag(data),
        ("menu", Some(data)) => Role::Menu(data),
        _ => return Vec::new(),
    };
    let all = Intent::ALL.iter().filter(|intent| intent.role() == role);
    all.map(|intent| intent.name()).collect()
}

fn inline(text: &str) -> Result<InlineTable, String> {
    let value: Value = format!("{{ {text} }}")
        .parse()
        .map_err(|e: toml_edit::TomlError| e.to_string())?;
    value
        .as_inline_table()
        .cloned()
        .ok_or_else(|| "not a table".to_string())
}

impl UiDocument {
    /// Read `root/ui`. The rest of the content must be readable: it says which slots there are.
    pub fn open(root: &Path) -> Result<UiDocument, String> {
        let defs =
            load_defs(root).map_err(|e| e.first().map(ToString::to_string).unwrap_or_default())?;
        let mut document = UiDocument {
            held: EditedFiles::new(root, "ui"),
            containers: defs.containers,
        };
        for (file, text) in read_folder(root, UI_DIR, "toml")? {
            document.held.hold(file, Some(text));
        }
        Ok(document)
    }

    /// The files as edited, by label.
    pub fn texts(&self) -> Vec<(&str, &str)> {
        let files = self.held.files.iter();
        files
            .filter_map(|(file, held)| Some((file.as_str(), held.text.as_deref()?)))
            .collect()
    }

    /// `window.<id>` and `theme.<id>`, each with its file.
    pub fn owners(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (file, text) in self.texts() {
            let table = text.parse::<toml::Table>().unwrap_or_default();
            for kind in ["window", "theme"] {
                let of_kind = table.get(kind).and_then(toml::Value::as_table);
                let ids = of_kind.into_iter().flat_map(toml::Table::keys);
                out.extend(ids.map(|id| (format!("{kind}.{id}"), file.to_string())));
            }
        }
        out.sort();
        out
    }

    /// Every window that a file may speak of, by its id.
    pub fn window_names(&self) -> Vec<String> {
        let owners = self.owners().into_iter();
        owners
            .filter_map(|(id, _)| Some(id.strip_prefix("window.")?.to_string()))
            .collect()
    }

    pub fn file_of(&self, owner: &str) -> Option<String> {
        let mut owners = self.owners().into_iter();
        owners.find(|(name, _)| name == owner).map(|(_, file)| file)
    }

    fn doc(&self, owner: &str) -> Result<(String, DocumentMut), String> {
        let file = self
            .file_of(owner)
            .ok_or_else(|| format!("there is no {owner}"))?;
        let doc = self.held.text(&file).unwrap_or_default().parse();
        let doc = doc.map_err(|e| format!("{file} cannot be read: {e}"))?;
        Ok((file, doc))
    }

    /// Everything written for a window or theme.
    pub fn value(&self, owner: &str) -> Option<Value> {
        let (_, doc) = self.doc(owner).ok()?;
        toml_ops::entry(&doc, owner)?.clone().into_value().ok()
    }

    fn written(&self, window: &str) -> Result<Written, String> {
        let owner = format!("window.{window}");
        let (_, doc) = self.doc(&owner)?;
        let entry = toml_ops::entry(&doc, &owner).and_then(Item::as_table_like);
        let entry = entry.ok_or_else(|| format!("{owner} is not a table"))?;
        let root = entry.get("root").and_then(Item::as_str).unwrap_or("");
        let nodes = entry.get("node").and_then(Item::as_table_like);
        let plain = |item: &Item| -> Option<toml::Table> {
            let value = item.clone().into_value().ok()?.to_string();
            let mut held: toml::Table = toml::from_str(&format!("v = {}", value.trim())).ok()?;
            held.remove("v")?.as_table().cloned()
        };
        Ok(Written {
            root: root.to_string(),
            nodes: nodes
                .into_iter()
                .flat_map(|t| t.iter())
                .filter_map(|(name, item)| Some((name.to_string(), plain(item)?)))
                .collect(),
        })
    }

    /// Edit the text of `owner` as one step.
    fn edit(
        &mut self,
        owner: &str,
        label: String,
        open: Option<String>,
        work: impl FnOnce(&mut DocumentMut) -> Result<(), String>,
    ) -> Result<(), String> {
        let (file, mut doc) = self.doc(owner)?;
        work(&mut doc)?;
        if owner.starts_with("window.") {
            give_long_ones_a_table(&mut doc, owner);
        }
        let text = doc.to_string();
        text.parse::<DocumentMut>()
            .map_err(|e| format!("{file} would be broken: {e}"))?;
        self.held
            .commit(label, vec![(file, Some(text))], vec![], open);
        Ok(())
    }

    /// Set a field, or with `None` leave it out. `typing` joins it to the step before if that set the same field.
    pub fn set(
        &mut self,
        owner: &str,
        path: &[Step],
        value: Option<&Value>,
        typing: bool,
    ) -> Result<(), String> {
        let name = toml_ops::path_text(path);
        let verb = if value.is_some() { "Set" } else { "Clear" };
        let open = typing.then(|| format!("{owner} {name}"));
        self.edit(owner, format!("{verb} {name} of {owner}"), open, |doc| {
            toml_ops::set(doc, owner, path, value)?;
            for other in value.map_or(&[][..], |value| instead_of(path, value)) {
                let mut other_path = path.to_vec();
                other_path.pop();
                other_path.push(field(other));
                if toml_ops::value_at(doc, owner, &other_path).is_some() {
                    toml_ops::set(doc, owner, &other_path, None)?;
                }
            }
            Ok(())
        })
    }

    /// Put a value into a list before place `at`.
    pub fn insert(
        &mut self,
        owner: &str,
        path: &[Step],
        at: usize,
        value: &Value,
    ) -> Result<(), String> {
        let label = format!("Add to {} of {owner}", toml_ops::path_text(path));
        self.edit(owner, label, None, |doc| {
            toml_ops::insert(doc, owner, path, at, value, false)
        })
    }

    pub fn shift(
        &mut self,
        owner: &str,
        path: &[Step],
        from: usize,
        to: usize,
    ) -> Result<(), String> {
        let label = format!("Reorder {} of {owner}", toml_ops::path_text(path));
        self.edit(owner, label, None, |doc| {
            toml_ops::shift(doc, owner, path, from, to)
        })
    }

    /// Add a node of this type inside `parent`, before place `at`. Answers its name.
    pub fn add(
        &mut self,
        window: &str,
        kind: &str,
        parent: &str,
        at: usize,
    ) -> Result<String, String> {
        let written = self.written(window)?;
        let raw = RawType::named(kind).ok_or_else(|| format!("there is no type `{kind}`"))?;
        let name = written.fresh(kind, &[]);
        let mut fields = inline(&format!("type = \"{kind}\", {}", starter(raw)))?;
        let mut more = Vec::new();
        if raw == RawType::Tabs {
            let page = written.fresh("page", std::slice::from_ref(&name));
            fields.insert("pages", Value::from_iter([page.as_str()]));
            fields.insert("titles", Value::from_iter([words(&page)]));
            more.push((page, inline("type = \"column\", children = []")?));
        }
        let owner = format!("window.{window}");
        let title = words(&name);
        self.edit(&owner, format!("Add {name}"), None, |doc| {
            put_node(doc, &owner, &name, fields)?;
            for (name, fields) in more {
                put_node(doc, &owner, &name, fields)?;
            }
            hang(doc, &owner, &written, &name, parent, at, &title)
        })?;
        Ok(name)
    }

    /// Take a node out with all in it. What spoke of them no longer does.
    pub fn remove(&mut self, window: &str, name: &str) -> Result<(), String> {
        let written = self.written(window)?;
        written.need(name)?;
        if name == written.root {
            return Err(format!("`{name}` holds the whole window"));
        }
        let owner = format!("window.{window}");
        let gone = written.under(name);
        self.edit(&owner, format!("Remove {name}"), None, |doc| {
            let gone_too = |hung: &Hung| gone.contains(&hung.parent);
            let listings = gone.iter().flat_map(|n| written.listings(n));
            unhang(
                doc,
                &owner,
                &written,
                listings.filter(|h| !gone_too(h)).collect(),
            )?;
            for name in &gone {
                for path in written.mentions(name) {
                    let within = matches!(path.get(1), Some(Step::Field(n)) if gone.contains(n));
                    if !within {
                        toml_ops::set(doc, &owner, &path, None)?;
                    }
                }
            }
            for name in &gone {
                drop_node(doc, &owner, name)?;
            }
            Ok(())
        })
    }

    /// Hang a node into `parent`, before what is at place `at` there now.
    pub fn move_to(
        &mut self,
        window: &str,
        name: &str,
        parent: &str,
        at: usize,
    ) -> Result<(), String> {
        let written = self.written(window)?;
        written.need(name)?;
        if written.under(name).iter().any(|n| n == parent) {
            return Err(format!("`{name}` cannot go inside itself"));
        }
        if name == written.root {
            return Err(written.not_in_a_list(name));
        }
        let listings = written.listings(name);
        let owner = format!("window.{window}");
        let title = listings
            .first()
            .and_then(|h| written.node(&h.parent)?.get("titles")?.get(h.at)?.as_str())
            .map_or_else(|| words(name), str::to_string);
        // Once it is taken out, those after it are one place further on.
        let before = |h: &&Hung| h.parent == parent && h.at < at;
        let at = at - listings.iter().filter(before).count();
        if let [hung] = listings.as_slice()
            && hung.parent == parent
        {
            if at == hung.at {
                return Ok(());
            }
            return self.edit(&owner, format!("Move {name}"), None, |doc| {
                let mut lists = vec![hung.key];
                if written.titled(hung) {
                    lists.push("titles");
                }
                for key in lists {
                    let list = [node_path(parent), vec![field(key)]].concat();
                    let last = list_length(doc, &owner, &list).saturating_sub(1);
                    toml_ops::shift(doc, &owner, &list, hung.at, at.min(last))?;
                }
                Ok(())
            });
        }
        self.edit(&owner, format!("Move {name}"), None, |doc| {
            let said = unhang(doc, &owner, &written, listings)?;
            hang(doc, &owner, &written, name, parent, at, &title)?;
            say_over(doc, &owner, name, &said)
        })
    }

    /// Give a node another name, wherever this window says it.
    pub fn rename(&mut self, window: &str, old: &str, new: &str) -> Result<(), String> {
        let written = self.written(window)?;
        written.need(old)?;
        if old == new {
            return Ok(());
        }
        if !valid_name(new) {
            return Err("use a lowercase letter, then lowercase letters, digits or _".into());
        }
        if written.node(new).is_some() {
            return Err(format!("there is already a node `{new}`"));
        }
        let owner = format!("window.{window}");
        self.edit(&owner, format!("Rename {old} to {new}"), None, |doc| {
            let value = Value::from(new);
            for path in written.mentions(old) {
                toml_ops::set(doc, &owner, &path, Some(&value))?;
            }
            for hung in written.listings(old) {
                toml_ops::set(doc, &owner, &hung.path(), Some(&value))?;
            }
            if old == written.root {
                toml_ops::set(doc, &owner, &[field("root")], Some(&value))?;
            }
            let whole = |doc: &DocumentMut, name: &str| {
                Some(bare(&node_item(doc, &owner, name)?.clone().into_value().ok()?).to_string())
            };
            let before = whole(doc, old);
            let text = doc.to_string();
            let node = format!("{owner}.node");
            let headed = toml_ops::replace_headers(
                &text,
                &format!("{node}.{old}"),
                &format!("{node}.{new}"),
            );
            let text = if headed == text {
                rename_key(&text, window, old, new)?
            } else {
                headed
            };
            *doc = text
                .parse()
                .map_err(|e: toml_edit::TomlError| e.to_string())?;
            // Written in pieces (`old.type = ...`), only one of them has the new name now.
            if node_item(doc, &owner, old).is_some() || whole(doc, new) != before {
                return Err(format!(
                    "`{old}` is written in pieces; put it in one table first"
                ));
            }
            Ok(())
        })
    }

    /// Put a copy of a node and all in it right after it. Answers the copy's name.
    pub fn duplicate(&mut self, window: &str, name: &str) -> Result<String, String> {
        let written = self.written(window)?;
        let hung = written
            .hung(name)
            .ok_or_else(|| written.not_in_a_list(name))?;
        let owner = format!("window.{window}");
        let mut names: Vec<(String, String)> = Vec::new();
        for old in written.under(name) {
            let taken: Vec<String> = names.iter().map(|(_, new)| new.clone()).collect();
            let new = written.fresh(&old, &taken);
            names.push((old, new));
        }
        let first = names.first().map(|(_, new)| new.clone());
        let first = first.ok_or_else(|| format!("there is no node `{name}`"))?;
        let title = words(&first);
        self.edit(&owner, format!("Copy {name}"), None, |doc| {
            for (old, new) in &names {
                let item = node_item(doc, &owner, old).ok_or("it cannot be copied")?;
                let value = item
                    .clone()
                    .into_value()
                    .map_err(|_| "it cannot be copied")?;
                let fields = value.as_inline_table().ok_or("it cannot be copied")?;
                put_node(doc, &owner, new, plain_table(fields))?;
            }
            // Names in the copies that are of the copied: they mean the copies.
            for (old, new) in &names {
                let value = Value::from(new.as_str());
                let mut paths = written.mentions(old);
                if old != name {
                    paths.extend(written.listings(old).iter().map(Hung::path));
                }
                for mut path in paths {
                    let Some(Step::Field(within)) = path.get_mut(1) else {
                        continue;
                    };
                    if let Some((_, copy)) = names.iter().find(|(o, _)| o == within) {
                        within.clone_from(copy);
                        toml_ops::set(doc, &owner, &path, Some(&value))?;
                    }
                }
            }
            hang(
                doc,
                &owner,
                &written,
                &first,
                &hung.parent,
                hung.at + 1,
                &title,
            )
        })?;
        Ok(first)
    }

    /// Put a row, column or panel around a node. Answers its name.
    pub fn wrap(&mut self, window: &str, name: &str, kind: &str) -> Result<String, String> {
        let written = self.written(window)?;
        let node = written.need(name)?;
        if list_of(kind) != Some("children") {
            return Err(format!("a `{kind}` cannot go around something"));
        }
        let outer = written.fresh(kind, &[]);
        let mut fields = inline(&format!("type = \"{kind}\", children = [\"{name}\"]"))?;
        // It takes the room its content had.
        for key in ["width", "height"] {
            match node.get(key) {
                Some(toml::Value::String(rule)) => {
                    fields.insert(key, Value::from(rule.as_str()));
                }
                Some(toml::Value::Integer(points)) => {
                    fields.insert(key, Value::from(*points));
                }
                _ => {}
            }
        }
        let owner = format!("window.{window}");
        self.edit(&owner, format!("Put {name} in a {kind}"), None, |doc| {
            put_node(doc, &owner, &outer, fields)?;
            let place = match written.hung(name) {
                Some(hung) => hung.path(),
                None if name == written.root => vec![field("root")],
                None => return Err(written.not_in_a_list(name)),
            };
            toml_ops::set(doc, &owner, &place, Some(&Value::from(outer.as_str())))
        })?;
        Ok(outer)
    }

    /// Start a window the player opens, in a file of its own.
    pub fn create(&mut self, id: &str) -> Result<(), String> {
        if !valid_name(id) {
            return Err("use a lowercase letter, then lowercase letters, digits or _".into());
        }
        let file = format!("{UI_DIR}/{id}.toml");
        let owner = format!("window.{id}");
        if self.held.text(&file).is_some() || self.file_of(&owner).is_some() {
            return Err(format!("there is already a window or a file called `{id}`"));
        }
        if read_if_there(&self.held.root.join(&file))?.is_some() {
            return Err(format!("{file} is there already, made by something else"));
        }
        let text = format!(
            "# {title} (docs/design/ui-format.md).\n\n[window.{id}]\ntitle = \"{title}\"\nplace = \"dock\"\n\
             icon = \"inventory\"\nmin = [160, 100]\nhome = [854, 376, 212, 328]\nroot = \"frame\"\n\n\
             [window.{id}.node]\nframe = {{ type = \"column\", gap = \"gap\", children = [] }}\n",
            title = words(id)
        );
        self.held.commit(
            format!("New window {id}"),
            vec![(file, Some(text))],
            vec![],
            None,
        );
        Ok(())
    }

    /// What the files say as edited, or everything that is wrong.
    pub fn read(&self) -> Result<Ui, Vec<ContentError>> {
        load_ui_texts(&self.texts(), &self.containers)
    }

    /// How many slots each kind of data has.
    pub fn slot_counts(&self) -> BTreeMap<Data, usize> {
        Data::slot_counts(&self.containers)
    }

    /// The names of the slots of an item container that has names for them.
    pub fn slot_names(&self, data: &str) -> Vec<String> {
        let container = Data::named(data).and_then(|d| self.containers.get(d.container()?));
        container.map_or_else(Vec::new, |c| c.slots.clone())
    }

    /// Everything that is wrong.
    pub fn problems(&self) -> Vec<Problem> {
        match self.read() {
            Ok(_) => Vec::new(),
            Err(errors) => errors.into_iter().map(Problem::from).collect(),
        }
    }

    pub fn undo(&mut self) -> Result<Option<String>, String> {
        Ok(self.held.undo()?.map(|s| s.label))
    }

    pub fn redo(&mut self) -> Result<Option<String>, String> {
        Ok(self.held.redo()?.map(|s| s.label))
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.held.undo_label()
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.held.redo_label()
    }

    pub fn dirty(&self) -> Vec<String> {
        self.held.dirty()
    }

    pub fn set_recovery_dir(&mut self, dir: &Path) {
        self.held.set_recovery_dir(dir);
    }

    pub fn take_journal_error(&mut self) -> Option<String> {
        self.held.take_journal_error()
    }

    pub fn recovery(&self) -> Option<Recovery> {
        self.held.recovery()
    }

    pub fn recover(&mut self) -> Result<(), String> {
        self.held.recover().map(drop)
    }

    pub fn discard_recovery(&mut self) {
        self.held.discard_recovery();
    }

    /// Read again what changed on disk and is not edited here. Answers those files.
    pub fn refresh(&mut self) -> Result<Vec<String>, String> {
        let on_disk = read_folder(&self.held.root, UI_DIR, "toml")?;
        let known = self.held.files.keys();
        let gone = known.filter(|file| !on_disk.iter().any(|(there, _)| there == *file));
        let mut now: Vec<_> = gone.map(|file| (file.clone(), None)).collect();
        now.extend(on_disk.into_iter().map(|(file, text)| (file, Some(text))));
        Ok(self.held.refresh(now))
    }

    pub fn take_disk(&mut self, file: &str) -> Result<(), String> {
        self.held.take_disk(file)
    }

    /// Write what changed: not over a file changed by someone else, and nothing that does not hold together.
    pub fn save(&mut self) -> SaveReport {
        self.try_save().unwrap_or_else(|error| SaveReport {
            error,
            ..SaveReport::default()
        })
    }

    fn try_save(&mut self) -> Result<SaveReport, String> {
        let mut report = SaveReport {
            conflicts: self.held.conflicts()?,
            ..SaveReport::default()
        };
        if !report.conflicts.is_empty() {
            report.error = "changed on disk since".into();
            return Ok(report);
        }
        self.refresh()?;
        report.problems = self.problems();
        if !report.problems.is_empty() {
            report.error = "the interface does not hold together like this".into();
            return Ok(report);
        }
        report.written = self.held.write()?;
        self.held.saved();
        report.ok = true;
        Ok(report)
    }
}

fn node_item<'a>(doc: &'a DocumentMut, owner: &str, name: &str) -> Option<&'a Item> {
    let nodes = toml_ops::entry(doc, owner)?.as_table_like()?.get("node")?;
    nodes.as_table_like()?.get(name)
}

fn window_table<'a>(doc: &'a mut DocumentMut, owner: &str) -> Result<&'a mut Table, String> {
    let id = owner.strip_prefix("window.").unwrap_or(owner);
    let windows = doc.get_mut("window").and_then(Item::as_table_like_mut);
    let window = windows.and_then(|w| w.get_mut(id)?.as_table_mut());
    window.ok_or_else(|| format!("[{owner}] has to be a table of its own"))
}

fn node_table<'a>(doc: &'a mut DocumentMut, owner: &str) -> Result<&'a mut Table, String> {
    let nodes = window_table(doc, owner)?.get_mut("node");
    nodes
        .and_then(Item::as_table_mut)
        .ok_or_else(|| format!("[{owner}.node] has to be a table of its own"))
}

/// The fields without spacing or comments.
fn plain_table(fields: &InlineTable) -> InlineTable {
    let mut out = InlineTable::new();
    for (key, value) in fields {
        out.insert(key, bare(value));
    }
    out
}

/// Write a new node: on a line of `[window.<id>.node]`, or as a table where a window has only those.
fn put_node(
    doc: &mut DocumentMut,
    owner: &str,
    name: &str,
    fields: InlineTable,
) -> Result<(), String> {
    if node_table(doc, owner).is_ok_and(|nodes| !nodes.is_implicit()) {
        let path = node_path(name);
        return toml_ops::set(doc, owner, &path, Some(&Value::InlineTable(fields)));
    }
    let last = last_position(window_table(doc, owner)?);
    let mut table = table_of(&Value::InlineTable(fields)).ok_or("a node is a table")?;
    pin(&mut table, last);
    table.decor_mut().set_prefix("\n");
    node_table(doc, owner)?.insert(name, Item::Table(table));
    Ok(())
}

fn hang(
    doc: &mut DocumentMut,
    owner: &str,
    written: &Written,
    name: &str,
    parent: &str,
    at: usize,
    title: &str,
) -> Result<(), String> {
    written.need(parent)?;
    let key = list_of(written.kind(parent))
        .ok_or_else(|| format!("nothing goes inside `{parent}`, a {}", written.kind(parent)))?;
    let mut put = |key: &str, text: &str| {
        let path = [node_path(parent), vec![field(key)]].concat();
        toml_ops::insert(doc, owner, &path, at, &Value::from(text), false)
    };
    put(key, name)?;
    if key == "pages" {
        put("titles", title)?;
    }
    Ok(())
}

/// Take names out of the lists they are in. Answers the comments that were about them there.
fn unhang(
    doc: &mut DocumentMut,
    owner: &str,
    written: &Written,
    mut listings: Vec<Hung>,
) -> Result<Vec<String>, String> {
    listings.sort_by_key(|hung| std::cmp::Reverse(hung.at)); // so that the places before stay as they are
    let mut said = Vec::new();
    for hung in listings {
        if written.titled(&hung) {
            let title = vec![field("titles"), Step::At(hung.at)];
            let path = [node_path(&hung.parent), title].concat();
            said.extend(toml_ops::comments_of(doc, owner, &path));
            toml_ops::set(doc, owner, &path, None)?;
        }
        said.extend(toml_ops::comments_of(doc, owner, &hung.path()));
        toml_ops::set(doc, owner, &hung.path(), None)?;
    }
    Ok(said)
}

fn list_length(doc: &DocumentMut, owner: &str, path: &[Step]) -> usize {
    let list = toml_ops::value_at(doc, owner, path).and_then(Value::as_array);
    list.map_or(0, toml_edit::Array::len)
}

/// The keys of a node, or of a line of a menu, that cannot stand beside the one that `path` sets.
fn instead_of(path: &[Step], value: &Value) -> &'static [&'static str] {
    let [Step::Field(node), _, .., Step::Field(key)] = path else {
        return &[];
    };
    let in_a_menu = path.len() == 5;
    if node != "node" || !(in_a_menu || path.len() == 3) {
        return &[];
    }
    match key.as_str() {
        "do" if in_a_menu => &["intent", "verb", "amounts"],
        "do" => &["intent", "worn_when_shown"],
        "intent" => &["do"],
        "icon" => &["text"],
        "text" => &["icon"],
        "across" if value.is_integer() => &["places"],
        "across" => &["places", "rows"],
        "places" => &["across", "rows", "flush", "drag", "search"],
        _ => &[],
    }
}

/// Put comments right over a node.
fn say_over(
    doc: &mut DocumentMut,
    owner: &str,
    name: &str,
    comments: &[String],
) -> Result<(), String> {
    if comments.is_empty() {
        return Ok(());
    }
    let said = comments.join("\n");
    let nodes = node_table(doc, owner)?;
    if let Some(table) = nodes.get_mut(name).and_then(Item::as_table_mut) {
        let above = text_of(table.decor().prefix()).to_string();
        table.decor_mut().set_prefix(format!("{above}{said}\n"));
    } else if let Some(mut key) = nodes.key_mut(name) {
        let above = text_of(key.leaf_decor().prefix()).to_string();
        key.leaf_decor_mut().set_prefix(format!("{above}{said}\n"));
    }
    Ok(())
}

/// The part of the comments over something that is not about it: above a blank line.
fn not_its_own(prefix: &str) -> &str {
    let kept = prefix.rfind("\n\n").map_or("", |i| &prefix[..i + 2]);
    if kept.contains('#') { kept } else { "" }
}

/// Take a node's text out with the comments that are its own.
fn drop_node(doc: &mut DocumentMut, owner: &str, name: &str) -> Result<(), String> {
    let nodes = node_table(doc, owner)?;
    let missing = || format!("there is no node `{name}`");
    if nodes.get(name).is_some_and(Item::is_table) {
        let mut gone = nodes.remove(name).ok_or_else(missing)?;
        toml_ops::leave_comments(doc, &mut gone);
        return Ok(());
    }
    let prefix = nodes.key(name).map(|k| k.leaf_decor().prefix());
    let kept = not_its_own(text_of(prefix.flatten())).to_string();
    let lines: Vec<String> = nodes
        .iter()
        .filter(|(_, item)| item.is_value())
        .map(|(key, _)| key.to_string())
        .collect();
    let next = lines.iter().skip_while(|n| *n != name).nth(1).cloned();
    nodes.remove(name).ok_or_else(missing)?;
    if kept.is_empty() {
        return Ok(());
    }
    match next.and_then(|n| nodes.key_mut(&n)) {
        Some(mut key) => {
            let own = text_of(key.leaf_decor().prefix()).to_string();
            key.leaf_decor_mut().set_prefix(format!("{kept}{own}"));
        }
        None => toml_ops::leave_text(doc, owner, &kept),
    }
    Ok(())
}

/// A node on one line that has grown past the width of the file, or got a menu, gets a table of its own, after the last
/// of its window.
fn give_long_ones_a_table(doc: &mut DocumentMut, owner: &str) {
    let Ok(nodes) = node_table(doc, owner) else {
        return;
    };
    let long: Vec<String> = nodes
        .iter()
        .filter(|(name, item)| {
            let Some(value) = item.as_value() else {
                return false;
            };
            let text = bare(value).to_string();
            let menu = value
                .as_inline_table()
                .is_some_and(|t| t.contains_key("menu"));
            menu || text.contains('\n') || name.len() + 3 + text.chars().count() > WIDTH
        })
        .map(|(name, _)| name.to_string())
        .collect();
    for name in long {
        let Ok(window) = window_table(doc, owner) else {
            return;
        };
        let last = last_position(window);
        let Some(nodes) = window.get_mut("node").and_then(Item::as_table_mut) else {
            return;
        };
        let above = text_of(nodes.key(&name).and_then(|k| k.leaf_decor().prefix())).to_string();
        let Some(Item::Value(value)) = nodes.get(&name) else {
            continue;
        };
        let after = text_of(value.decor().suffix()).to_string();
        let Some(mut table) = table_of(value) else {
            continue;
        };
        nodes.remove(&name);
        pin(&mut table, last);
        *table.decor_mut() = Decor::new(format!("\n{}", above.trim_start_matches('\n')), after);
        nodes.insert(&name, Item::Table(table));
    }
}

/// `text` with the node on the line `old = {...}` called `new`.
fn rename_key(text: &str, window: &str, old: &str, new: &str) -> Result<String, String> {
    let document = Document::parse(text).map_err(|e| e.to_string())?;
    let nodes = document
        .get("window")
        .and_then(|w| w.get(window)?.get("node")?.as_table_like());
    let span = nodes
        .and_then(|n| n.get_key_value(old))
        .and_then(|(key, _)| key.span())
        .ok_or_else(|| format!("there is no node `{old}`"))?;
    Ok(format!("{}{new}{}", &text[..span.start], &text[span.end..]))
}
