//! `content/zones.toml` as the editor holds it: the zones, with the comments that are about each.

use crate::zones::{Zone, ZoneKind};
use std::fmt::Write as _;

/// The zones file: its header, each zone with the comment lines above it, and any lines after the last.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ZoneDoc {
    /// Every line before what belongs to the first zone, each ended by `\n`.
    pub header: String,
    pub zones: Vec<(String, Zone)>,
    pub tail: String,
    pub crlf: bool,
}

/// Split comment and blank lines into what stands apart and what sits right on top of the next zone.
fn split_above(block: &[&str]) -> (String, String) {
    let attached = block
        .iter()
        .rev()
        .take_while(|line| line.trim_start().starts_with('#'))
        .count();
    let (apart, above) = block.split_at(block.len() - attached);
    let join = |lines: &[&str]| lines.iter().map(|l| format!("{l}\n")).collect::<String>();
    (join(apart), join(above))
}

impl ZoneDoc {
    /// Read the file. `Err` as the server would refuse it.
    pub fn parse(text: &str) -> Result<ZoneDoc, String> {
        let zones = crate::zones::parse(text)?;
        let mut doc = ZoneDoc {
            crlf: text.contains("\r\n"),
            ..ZoneDoc::default()
        };
        let mut block: Vec<&str> = Vec::new();
        let mut found = zones.into_iter();
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                block.push(line);
                continue;
            }
            if trimmed.starts_with("[[zone]]") {
                let (apart, above) = split_above(&block);
                let above = if doc.zones.is_empty() {
                    doc.header = apart;
                    above
                } else {
                    // The blank line between zones is the writer's; anything more is the next zone's.
                    format!("{}{above}", apart.strip_prefix('\n').unwrap_or(&apart))
                };
                let zone = found
                    .next()
                    .ok_or("zones are not written as [[zone]] tables")?;
                doc.zones.push((above, zone));
            }
            // A header or a field: comment lines before it are spoken for.
            block.clear();
        }
        if found.next().is_some() {
            return Err("zones are not written as [[zone]] tables".into());
        }
        let rest: String = block.iter().map(|l| format!("{l}\n")).collect();
        if doc.zones.is_empty() {
            doc.header = rest;
        } else {
            doc.tail = rest;
        }
        Ok(doc)
    }

    /// The file.
    pub fn write(&self) -> String {
        let mut out = self.header.clone();
        for (index, (above, zone)) in self.zones.iter().enumerate() {
            if index > 0 {
                out.push('\n');
            }
            out.push_str(above);
            let kind = match zone.kind {
                ZoneKind::Safe => "safe",
            };
            // Writing to a String cannot fail.
            let _ = write!(
                out,
                "[[zone]]\nkind = \"{kind}\"\nmin = [{}, {}]\nmax = [{}, {}]\n",
                zone.min[0], zone.min[1], zone.max[0], zone.max[1]
            );
        }
        out.push_str(&self.tail);
        if self.crlf {
            out = out.replace('\n', "\r\n");
        }
        out
    }
}
