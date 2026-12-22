//! Editing one TOML text in place: what is not touched keeps its bytes, and what is written looks as `taplo fmt` would
//! have it (`taplo.toml`: 120 columns, 4 spaces).

use toml_edit::{
    Array, ArrayOfTables, Decor, DocumentMut, InlineTable, Item, RawString, Table, TableLike, Value,
};

pub(crate) const WIDTH: usize = 120;
const INDENT: &str = "    ";
/// ` = `
const EQUALS: usize = 3;

/// One step into a definition: a field, or a place in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Field(String),
    At(usize),
}

pub fn path_text(path: &[Step]) -> String {
    let mut out = String::new();
    for step in path {
        match step {
            Step::Field(name) if out.is_empty() => out.push_str(name),
            Step::Field(name) => {
                out.push('.');
                out.push_str(name);
            }
            Step::At(i) => out.push_str(&format!("[{}]", i + 1)),
        }
    }
    out
}

/// A value without the spacing and comments around it.
pub(crate) fn bare(value: &Value) -> Value {
    let mut value = value.clone();
    value.decor_mut().clear();
    value
}

/// Every table of the document that has a header of its own, by a visitor.
fn each_table(table: &mut Table, visit: &mut impl FnMut(&mut Table)) {
    if table.position().is_some() {
        visit(table);
    }
    for (_, item) in table.iter_mut() {
        match item {
            Item::Table(inner) => each_table(inner, visit),
            Item::ArrayOfTables(list) => {
                for inner in list.iter_mut() {
                    each_table(inner, visit);
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn last_position(table: &mut Table) -> isize {
    let mut last = 0;
    each_table(table, &mut |t| last = last.max(t.position().unwrap_or(0)));
    last
}

/// Put `table` and all in it at one place of the file; they are written in the order they are held.
pub(crate) fn pin(table: &mut Table, position: isize) {
    if !table.is_implicit() {
        table.set_position(Some(position));
    }
    for (_, item) in table.iter_mut() {
        match item {
            Item::Table(inner) => pin(inner, position),
            Item::ArrayOfTables(list) => {
                for inner in list.iter_mut() {
                    pin(inner, position);
                }
            }
            _ => {}
        }
    }
}

fn text_of(raw: Option<&RawString>) -> &str {
    raw.and_then(RawString::as_str).unwrap_or("")
}

fn has_comment(value: &Value) -> bool {
    let decor = |d: &Decor| text_of(d.prefix()).contains('#') || text_of(d.suffix()).contains('#');
    match value {
        Value::Array(list) => {
            text_of(Some(list.trailing())).contains('#')
                || list.iter().any(|v| decor(v.decor()) || has_comment(v))
        }
        Value::InlineTable(table) => table.iter().any(|(_, v)| has_comment(v)),
        _ => false,
    }
}

/// Lay a value out afresh, the text before it on its line being `column` long: all on one line if that fits, or else
/// with every list in it broken over lines. One with comments in it is left as it is.
fn lay_out(value: &mut Value, column: usize) {
    if has_comment(value) {
        return;
    }
    flatten(value);
    if column + value.to_string().trim().chars().count() > WIDTH {
        break_lists(value, "");
    }
}

fn break_lists(value: &mut Value, indent: &str) {
    match value {
        Value::Array(list) if !list.is_empty() => {
            let inner = format!("{indent}{INDENT}");
            for item in list.iter_mut() {
                break_lists(item, &inner);
                item.decor_mut().set_prefix(format!("\n{inner}"));
            }
            list.set_trailing(format!("\n{indent}"));
            list.set_trailing_comma(true);
        }
        Value::InlineTable(table) => {
            for (_, item) in table.iter_mut() {
                break_lists(item, indent);
            }
        }
        _ => {}
    }
}

/// On one line, spaced as a person would.
fn flatten(value: &mut Value) {
    match value {
        Value::Array(list) => {
            for (i, item) in list.iter_mut().enumerate() {
                flatten(item);
                item.decor_mut().set_prefix(if i == 0 { "" } else { " " });
                item.decor_mut().set_suffix("");
            }
            list.set_trailing("");
            list.set_trailing_comma(false);
        }
        Value::InlineTable(table) => {
            for (mut key, item) in table.iter_mut() {
                key.leaf_decor_mut().clear();
                flatten(item);
                item.decor_mut().clear();
            }
            table.set_trailing("");
            table.set_trailing_comma(false);
        }
        _ => {}
    }
}

/// The definition `kind.name`, if this file has it.
pub fn entry<'a>(doc: &'a DocumentMut, key: &str) -> Option<&'a Item> {
    let (kind, name) = key.split_once('.')?;
    doc.get(kind)?.as_table_like()?.get(name)
}

fn entry_mut<'a>(doc: &'a mut DocumentMut, key: &str) -> Option<&'a mut Item> {
    let (kind, name) = key.split_once('.')?;
    doc.get_mut(kind)?.as_table_like_mut()?.get_mut(name)
}

fn missing(path: &[Step]) -> String {
    format!("there is no {}", path_text(path))
}

/// Run `edit` on the value or table at `path` (which may end inside inline lists and tables), then tidy the field that
/// holds it. `before` is how much of its line stands before the name of a field.
fn at_path(
    item: &mut Item,
    path: &[Step],
    before: usize,
    edit: &mut dyn FnMut(Spot<'_>) -> Result<(), String>,
) -> Result<(), String> {
    let Some((first, rest)) = path.split_first() else {
        return edit(Spot::Item(item, before));
    };
    if let (Item::ArrayOfTables(list), Step::At(i)) = (&mut *item, first) {
        let table = list.get_mut(*i).ok_or_else(|| missing(path))?;
        // An element is a table; borrow it as an item for the rest of the way.
        let mut held = Item::Table(std::mem::take(table));
        let done = at_path(&mut held, rest, 0, edit);
        if let Item::Table(back) = held {
            *list.get_mut(*i).ok_or_else(|| missing(path))? = back;
        }
        return done;
    }
    if let Item::Value(value) = item {
        return in_value(value, path, edit);
    }
    let Step::Field(name) = first else {
        return Err(missing(path));
    };
    let next = item.as_table_like_mut().and_then(|t| t.get_mut(name));
    let next = next.ok_or_else(|| missing(path))?;
    let name = before + name.chars().count();
    // `data.gather = ...` has the names of both on its line.
    let dotted = next.as_table().is_some_and(Table::is_dotted);
    let done = at_path(next, rest, if dotted { name + 1 } else { 0 }, edit);
    if let Item::Value(value) = next {
        tidy(value, name + EQUALS);
    }
    done
}

/// Lay a field's value out again, keeping what stands before it and a comment after it.
fn tidy(value: &mut Value, column: usize) {
    let decor = value.decor().clone();
    lay_out(value, column);
    *value.decor_mut() = decor;
}

fn in_value(
    value: &mut Value,
    path: &[Step],
    edit: &mut dyn FnMut(Spot<'_>) -> Result<(), String>,
) -> Result<(), String> {
    let Some((first, rest)) = path.split_first() else {
        return edit(Spot::Value(value));
    };
    let next = match (value, first) {
        (Value::Array(list), Step::At(i)) => list.get_mut(*i),
        (Value::InlineTable(table), Step::Field(name)) => table.get_mut(name),
        _ => None,
    };
    in_value(next.ok_or_else(|| missing(path))?, rest, edit)
}

enum Spot<'a> {
    /// With what stands before the name of a field of it.
    Item(&'a mut Item, usize),
    Value(&'a mut Value),
}

/// Set the field or list place at `path` of `key`, or with `None` take it out.
pub fn set(
    doc: &mut DocumentMut,
    key: &str,
    path: &[Step],
    value: Option<&Value>,
) -> Result<(), String> {
    let (last, parent) = path.split_last().ok_or("no field was named")?;
    let entry = entry_mut(doc, key).ok_or_else(|| format!("there is no {key}"))?;
    at_path(entry, parent, 0, &mut |spot| match (spot, last) {
        (Spot::Item(Item::ArrayOfTables(list), _), Step::At(i)) => {
            if *i >= list.len() {
                return Err(missing(path));
            }
            let Some(value) = value else {
                list.remove(*i);
                return Ok(());
            };
            let table = list.get_mut(*i).ok_or_else(|| missing(path))?;
            let mut fresh = table_of(value).ok_or("a list of tables holds only tables")?;
            pin(&mut fresh, table.position().unwrap_or(0));
            *fresh.decor_mut() = table.decor().clone();
            *table = fresh;
            Ok(())
        }
        (Spot::Item(Item::Value(within), _) | Spot::Value(within), _) => {
            set_in_value(within, last, value, path)
        }
        (Spot::Item(item, before), Step::Field(name)) => {
            let table = item.as_table_like_mut().ok_or_else(|| missing(path))?;
            set_field(table, name, value, before);
            Ok(())
        }
        (Spot::Item(..), Step::At(_)) => Err(missing(path)),
    })
}

fn set_field(table: &mut dyn TableLike, name: &str, value: Option<&Value>, before: usize) {
    let Some(value) = value else {
        table.remove(name);
        return;
    };
    let mut fresh = bare(value);
    lay_out(&mut fresh, before + name.chars().count() + EQUALS);
    match table.get_mut(name) {
        Some(Item::Value(old)) => {
            *fresh.decor_mut() = old.decor().clone();
            *old = fresh;
        }
        _ => {
            table.insert(name, Item::Value(fresh));
        }
    }
}

fn set_in_value(
    within: &mut Value,
    last: &Step,
    value: Option<&Value>,
    path: &[Step],
) -> Result<(), String> {
    match (within, last) {
        (Value::Array(list), Step::At(i)) if *i < list.len() => {
            match value {
                Some(value) => {
                    let old = list.get_mut(*i).ok_or_else(|| missing(path))?;
                    let mut fresh = bare(value);
                    flatten(&mut fresh);
                    *fresh.decor_mut() = old.decor().clone();
                    *old = fresh;
                }
                None => with_comments(list, |rows| {
                    rows.remove(*i);
                }),
            }
            Ok(())
        }
        (Value::InlineTable(table), Step::Field(name)) => {
            match value {
                Some(value) => {
                    table.insert(name, bare(value));
                }
                None => {
                    table.remove(name);
                }
            }
            Ok(())
        }
        _ => Err(missing(path)),
    }
}

/// An element of a list with the comments that are its own: those over it, and the one after it on its line.
struct Row {
    above: String,
    value: Value,
    after: String,
}

/// Rearrange a list so that comments go with their elements. In the document, what follows an element's comma belongs
/// to the next.
fn with_comments(list: &mut Array, work: impl FnOnce(&mut Vec<Row>)) {
    let (mut rows, tail) = rows_of(list);
    work(&mut rows);
    let comma = list.trailing_comma();
    list.clear();
    let mut before = String::new();
    for mut row in rows {
        row.value
            .decor_mut()
            .set_prefix(format!("{before}{}", row.above));
        before = row.after;
        list.push_formatted(row.value);
    }
    list.set_trailing(format!("{before}{tail}"));
    list.set_trailing_comma(comma);
}

/// The elements with their comments, and what stands after the last.
fn rows_of(list: &Array) -> (Vec<Row>, String) {
    let split = |text: &str| {
        let at = text.find('\n').unwrap_or(0);
        (text[..at].to_string(), text[at..].to_string())
    };
    let mut rows: Vec<Row> = Vec::new();
    for value in list {
        let (after, above) = split(text_of(value.decor().prefix()));
        if let Some(last) = rows.last_mut() {
            last.after = after;
        }
        rows.push(Row {
            above,
            value: value.clone(),
            after: String::new(),
        });
    }
    let (after, tail) = split(text_of(Some(list.trailing())));
    if let Some(last) = rows.last_mut() {
        last.after = after;
    }
    (rows, tail)
}

/// What is written at `path`, if it is a value and not a table with a header.
pub(crate) fn value_at<'a>(doc: &'a DocumentMut, key: &str, path: &[Step]) -> Option<&'a Value> {
    let mut item = entry(doc, key)?;
    for (i, step) in path.iter().enumerate() {
        if let Item::Value(value) = item {
            return path[i..].iter().try_fold(value, |value, step| match step {
                Step::Field(name) => value.as_inline_table()?.get(name),
                Step::At(at) => value.as_array()?.get(*at),
            });
        }
        item = match step {
            Step::Field(name) => item.get(name.as_str())?,
            Step::At(at) => item.get(*at)?,
        };
    }
    item.as_value()
}

/// The comments that are an inline list's element's own: those over it, and the one after it.
pub(crate) fn comments_of(doc: &DocumentMut, key: &str, path: &[Step]) -> Vec<String> {
    let Some((Step::At(at), list)) = path.split_last() else {
        return Vec::new();
    };
    let list = value_at(doc, key, list).and_then(Value::as_array);
    let row = list.and_then(|list| rows_of(list).0.into_iter().nth(*at));
    let text = row.map_or_else(String::new, |row| format!("{}\n{}", row.above, row.after));
    let lines = text.lines().map(str::trim);
    let comments = lines.filter(|line| line.starts_with('#'));
    comments.map(str::to_string).collect()
}

/// A table with a header out of plain values; tables and lists of tables in it stay inline.
pub(crate) fn table_of(value: &Value) -> Option<Table> {
    let mut table = Table::new();
    for (name, value) in value.as_inline_table()? {
        set_field(&mut table, name, Some(value), 0);
    }
    Some(table)
}

/// Put `value` into the list at `path`, before place `at`. A list that is not there yet is made: with a header for each
/// element if `headed`, or else inline.
pub fn insert(
    doc: &mut DocumentMut,
    key: &str,
    path: &[Step],
    at: usize,
    value: &Value,
    headed: bool,
) -> Result<(), String> {
    let last = last_position(doc.as_table_mut());
    let entry = entry_mut(doc, key).ok_or_else(|| format!("there is no {key}"))?;
    let own = entry.as_table_mut().map_or(last, last_position);
    if let (Some((Step::Field(name), parent)), true) = (path.split_last(), headed)
        && parent.is_empty()
        && let Some(table) = entry.as_table_mut()
        && table
            .get(name)
            .is_none_or(|i| i.as_array().is_some_and(Array::is_empty))
    {
        table.insert(name, Item::ArrayOfTables(ArrayOfTables::new()));
        let list = table.get_mut(name).and_then(Item::as_array_of_tables_mut);
        return headed_insert(list.ok_or("no list")?, 0, value, own);
    }
    if let Some((Step::Field(name), parent)) = path.split_last() {
        // Making the list first is an edit like any other.
        let mut absent = false;
        at_path(entry, parent, 0, &mut |spot| {
            absent = match spot {
                Spot::Item(item, _) => item.as_table_like().is_some_and(|t| t.get(name).is_none()),
                Spot::Value(value) => value
                    .as_inline_table()
                    .is_some_and(|t| !t.contains_key(name)),
            };
            Ok(())
        })?;
        if absent {
            let list = Value::Array(std::iter::once(value.clone()).collect());
            return set(doc, key, path, Some(&list));
        }
    }
    at_path(entry, path, 0, &mut |spot| match spot {
        Spot::Item(Item::ArrayOfTables(list), _) => headed_insert(list, at, value, own),
        Spot::Item(Item::Value(Value::Array(list)), _) | Spot::Value(Value::Array(list)) => {
            let at = at.min(list.len());
            let mut fresh = bare(value);
            flatten(&mut fresh);
            with_comments(list, |rows| {
                // In a list with comments, which is not laid out again, it stands as its neighbour does.
                let beside = rows.get(at).or_else(|| rows.last());
                let above = beside.map_or("", |b| b.above.as_str());
                let above = above.rfind('\n').map_or("", |i| &above[i..]).to_string();
                let row = Row {
                    above,
                    value: fresh,
                    after: String::new(),
                };
                rows.insert(at, row);
            });
            Ok(())
        }
        _ => Err(format!("{} is not a list", path_text(path))),
    })
}

fn headed_insert(
    list: &mut ArrayOfTables,
    at: usize,
    value: &Value,
    after: isize,
) -> Result<(), String> {
    let at = at.min(list.len());
    let mut table = table_of(value).ok_or("a list of tables holds only tables")?;
    // Beside its neighbour; those at one position are written in the order of the list.
    let position = match list.iter_mut().nth(at.saturating_sub(1)) {
        Some(before) if at > 0 => last_position(before),
        Some(first) => first.position().unwrap_or(after),
        None => after,
    };
    pin(&mut table, position);
    table.decor_mut().set_prefix("\n");
    list.insert(at, table);
    Ok(())
}

/// Move an element of the list at `path` to another place in it, with its comments.
pub fn shift(
    doc: &mut DocumentMut,
    key: &str,
    path: &[Step],
    from: usize,
    to: usize,
) -> Result<(), String> {
    let entry = entry_mut(doc, key).ok_or_else(|| format!("there is no {key}"))?;
    at_path(entry, path, 0, &mut |spot| match spot {
        Spot::Item(Item::ArrayOfTables(list), _) if from.max(to) < list.len() => {
            let position = list.get(0).and_then(Table::position).unwrap_or(0);
            let moved = list.remove(from);
            list.insert(to, moved);
            for table in list.iter_mut() {
                pin(table, position);
            }
            Ok(())
        }
        Spot::Item(Item::Value(Value::Array(list)), _) | Spot::Value(Value::Array(list))
            if from.max(to) < list.len() =>
        {
            with_comments(list, |rows| {
                let moved = rows.remove(from);
                rows.insert(to, moved);
            });
            Ok(())
        }
        _ => Err(missing(path)),
    })
}

/// Add a definition: after `beside` if this file has it, or else last. `like` gives it all its fields, comments and
/// layout; `fields` are then set on it.
pub fn add(
    doc: &mut DocumentMut,
    key: &str,
    like: Option<Item>,
    fields: &InlineTable,
    beside: Option<&str>,
) -> Result<(), String> {
    let (kind, name) = key.split_once('.').ok_or("a key is kind.name")?;
    if entry(doc, key).is_some() {
        return Err(format!("{key} is already there"));
    }
    let empty = doc.as_table().is_empty() && text_of(Some(doc.trailing())).trim().is_empty();
    let mut position = last_position(doc.as_table_mut()) + 1;
    if let Some(Item::Table(table)) = beside.and_then(|b| entry_mut(doc, b)) {
        position = last_position(table);
    }
    let mut table = match like {
        Some(Item::Table(table)) => table,
        Some(other) => other.into_table().map_err(|_| "it cannot be copied")?,
        None => Table::new(),
    };
    for (name, value) in fields {
        set_field(&mut table, name, Some(value), 0);
    }
    pin(&mut table, position);
    // A comment over the first one is about that one.
    let mut first = true;
    each_table(&mut table, &mut |t| {
        if std::mem::take(&mut first) {
            t.decor_mut().set_prefix(if empty { "" } else { "\n" });
        }
    });
    let kinds = doc.as_table_mut().entry(kind).or_insert_with(|| {
        let mut table = Table::new();
        table.set_implicit(true);
        Item::Table(table)
    });
    kinds
        .as_table_like_mut()
        .ok_or("the kind is not a table")?
        .insert(name, Item::Table(table));
    Ok(())
}

/// Take a definition out, with the comment that stands right over it. A comment further up, with a blank line between,
/// is about more than this one: it goes to what comes next.
pub fn remove(doc: &mut DocumentMut, key: &str) -> Result<Item, String> {
    let (kind, name) = key.split_once('.').ok_or("a key is kind.name")?;
    let kinds = doc.get_mut(kind).and_then(Item::as_table_like_mut);
    let mut gone = kinds
        .and_then(|t| t.remove(name))
        .ok_or_else(|| format!("there is no {key}"))?;
    leave_comments(doc, &mut gone);
    Ok(gone)
}

/// Give the comments over a table that was taken out, and that are not its own, to what came after it.
pub(crate) fn leave_comments(doc: &mut DocumentMut, gone: &mut Item) {
    let mut above: Option<(isize, String)> = None;
    if let Item::Table(table) = gone {
        each_table(table, &mut |t| {
            let at = t.position().unwrap_or(0);
            if above.as_ref().is_none_or(|(first, _)| at < *first) {
                above = Some((at, text_of(t.decor().prefix()).to_string()));
            }
        });
    }
    let Some((at, prefix)) = above else {
        return;
    };
    let kept = prefix.rfind("\n\n").map_or("", |i| &prefix[..=i]);
    if kept.contains('#') {
        leave_after(doc, at, kept);
    }
}

/// Put comments that stood last in `[owner.node]` over what comes after that table.
pub(crate) fn leave_text(doc: &mut DocumentMut, owner: &str, kept: &str) {
    let nodes = entry(doc, owner).and_then(|w| w.get("node")?.as_table());
    let at = nodes.and_then(Table::position).unwrap_or(0);
    leave_after(doc, at, &format!("\n{}", kept.trim_start_matches('\n')));
}

fn leave_after(doc: &mut DocumentMut, at: isize, kept: &str) {
    let mut next: Option<isize> = None;
    each_table(doc.as_table_mut(), &mut |t| {
        let position = t.position().unwrap_or(0);
        if position > at && next.is_none_or(|n| position < n) {
            next = Some(position);
        }
    });
    match next {
        Some(next) => each_table(doc.as_table_mut(), &mut |t| {
            if t.position() == Some(next) {
                let own = text_of(t.decor().prefix()).to_string();
                t.decor_mut().set_prefix(format!("{kept}{own}"));
            }
        }),
        None => {
            let own = text_of(Some(doc.trailing())).to_string();
            doc.set_trailing(format!("{kept}{own}"));
        }
    }
}

/// `text` with every whole quoted `old` replaced by `new`, and how many there were.
pub fn replace_quoted(text: &str, old: &str, new: &str) -> (String, usize) {
    let mut out = text.to_string();
    let mut count = 0;
    for quote in ['"', '\''] {
        let from = format!("{quote}{old}{quote}");
        count += out.matches(&from).count();
        out = out.replace(&from, &format!("{quote}{new}{quote}"));
    }
    (out, count)
}

/// `text` with the headers of `old` naming `new`: `[old]`, `[old.data]`, `[[old.steps]]`.
pub fn replace_headers(text: &str, old: &str, new: &str) -> String {
    text.split_inclusive('\n')
        .map(|line| {
            let name = line.trim_start_matches('[');
            let brackets = line.len() - name.len();
            match name.strip_prefix(old) {
                Some(rest) if (1..=2).contains(&brackets) && rest.starts_with([']', '.']) => {
                    format!("{}{new}{rest}", &line[..brackets])
                }
                _ => line.to_string(),
            }
        })
        .collect()
}
