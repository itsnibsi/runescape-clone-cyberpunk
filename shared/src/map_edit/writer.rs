//! The one writer of map files. Its output is the canonical form of `content/maps/*.toml`: what it writes for a square
//! it read is the file it read, byte for byte.
//!
//! Every struct is taken apart without `..`, so a new map field does not compile until it is written here.

use crate::map::{ItemSpawn, MapSquare, NpcSpawn, Placement};
use std::fmt::Write as _;

/// What of a file is not in its [`MapSquare`]: kept as read, so that saving does not rewrite it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStyle {
    /// The comment and blank lines before the first key, each ended by `\n`.
    pub header: String,
    pub crlf: bool,
}

impl Default for FileStyle {
    /// For a square the editor makes.
    fn default() -> Self {
        FileStyle {
            header: "# Made in the map editor.\n".into(),
            crlf: false,
        }
    }
}

impl FileStyle {
    pub fn of(text: &str) -> FileStyle {
        let mut header = String::new();
        for line in text.lines() {
            let trimmed = line.trim_start();
            if !(trimmed.is_empty() || trimmed.starts_with('#')) {
                break;
            }
            header.push_str(line);
            header.push('\n');
        }
        FileStyle {
            header,
            crlf: text.contains("\r\n"),
        }
    }
}

/// A TOML basic string.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {
                // Writing to a String cannot fail.
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn pair((a, b): (i32, i32)) -> String {
    format!("[{a}, {b}]")
}

fn condition(out: &mut String, var: Option<&str>, from: Option<i32>, until: Option<i32>) {
    if let Some(var) = var {
        let _ = writeln!(out, "var = {}", quoted(var));
    }
    if let Some(from) = from {
        let _ = writeln!(out, "from = {from}");
    }
    if let Some(until) = until {
        let _ = writeln!(out, "until = {until}");
    }
}

fn object(out: &mut String, placement: &Placement) {
    // `plane` is the square's level, written in its header.
    let Placement {
        key,
        x,
        y,
        rot,
        nudge,
        yaw,
        scale,
        var,
        from,
        until,
        plane: _,
    } = placement;
    let _ = write!(
        out,
        "\n[[object]]\nkey = {}\nx = {x}\ny = {y}\nrot = {rot}\n",
        quoted(key)
    );
    if *nudge != (0, 0) {
        let _ = writeln!(out, "nudge = [{}, {}]", nudge.0, nudge.1);
    }
    if *yaw != 0 {
        let _ = writeln!(out, "yaw = {yaw}");
    }
    if *scale != 100 {
        let _ = writeln!(out, "scale = {scale}");
    }
    condition(out, var.as_deref(), *from, *until);
}

fn npc(out: &mut String, spawn: &NpcSpawn) {
    let NpcSpawn {
        key,
        x,
        y,
        wander,
        route,
        var,
        from,
        until,
        plane: _,
    } = spawn;
    let _ = write!(out, "\n[[npc]]\nkey = {}\nx = {x}\ny = {y}\n", quoted(key));
    if *wander != 0 {
        let _ = writeln!(out, "wander = {wander}");
    }
    if !route.is_empty() {
        let stops: Vec<String> = route.iter().map(|&stop| pair(stop)).collect();
        let _ = writeln!(out, "route = [{}]", stops.join(", "));
    }
    condition(out, var.as_deref(), *from, *until);
}

fn item(out: &mut String, spawn: &ItemSpawn) {
    let ItemSpawn {
        key,
        x,
        y,
        plane: _,
    } = spawn;
    let _ = write!(out, "\n[[item]]\nkey = {}\nx = {x}\ny = {y}\n", quoted(key));
}

/// The file for `map`.
pub fn write_square(map: &MapSquare, style: &FileStyle) -> String {
    let MapSquare {
        square: (sx, sy),
        level,
        spawn,
        rows,
        heights,
        objects,
        npcs,
        items,
    } = map;
    let mut out = style.header.clone();
    let _ = writeln!(out, "version = {}", crate::map::FORMAT_VERSION);
    let _ = write!(out, "square = {{ x = {sx}, y = {sy}");
    if *level != 0 {
        let _ = write!(out, ", level = {level}");
    }
    out.push_str(" }\n");
    if let Some((x, y)) = spawn {
        let _ = writeln!(out, "spawn = {{ x = {x}, y = {y} }}");
    }
    out.push_str("\n[ground]\nrows = [\n");
    for row in rows {
        let _ = writeln!(out, "  {},", quoted(row));
    }
    out.push_str("]\n");
    if !heights.is_empty() {
        out.push_str("\n[heights]\nrows = [\n");
        for row in heights {
            let cells: Vec<String> = row.iter().map(ToString::to_string).collect();
            let _ = writeln!(out, "  [{}],", cells.join(","));
        }
        out.push_str("]\n");
    }
    objects.iter().for_each(|o| object(&mut out, o));
    npcs.iter().for_each(|n| npc(&mut out, n));
    items.iter().for_each(|i| item(&mut out, i));
    if style.crlf {
        out = out.replace('\n', "\r\n");
    }
    out
}
