//! The Exchange's numbers, read from `content/exchange.toml`: offers a person, the tax, buying limits and how the
//! guide price is made.

use crate::constants::TICKS_PER_BEAT;
use serde::Deserialize;
use std::path::Path;

pub const EXCHANGE_FILE: &str = "exchange.toml";
/// Most offer slots content may give: what the window has room for.
pub const MAX_OFFER_SLOTS: u8 = 12;
/// Most trades the guide price may be taken over.
pub const MAX_PRICE_TRADES: u32 = 1000;

/// One row of the buying limits.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Limit {
    /// Items worth no more than this; the last row leaves it out.
    #[serde(default)]
    pub up_to: Option<u32>,
    pub count: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub slots: u8,
    pub tax_percent: u32,
    pub limit_window_beats: u32,
    pub price_trades: u32,
    pub limit: Vec<Limit>,
}

impl Rules {
    /// How long a buying limit looks back, in ticks.
    pub fn window_ticks(&self) -> u64 {
        u64::from(self.limit_window_beats) * TICKS_PER_BEAT
    }

    /// The most of an item worth `value` that one person buys in a window.
    pub fn limit_for(&self, value: u32) -> u32 {
        let row = |l: &&Limit| l.up_to.is_none_or(|up_to| value <= up_to);
        self.limit.iter().find(row).map_or(0, |l| l.count)
    }

    fn check(&self) -> Result<(), String> {
        if !(1..=MAX_OFFER_SLOTS).contains(&self.slots) {
            return Err(format!("slots must be 1 to {MAX_OFFER_SLOTS}"));
        }
        if self.tax_percent > 100 {
            return Err("tax_percent must be 100 or less".into());
        }
        if self.limit_window_beats == 0 {
            return Err("limit_window_beats must be 1 or more".into());
        }
        if !(1..=MAX_PRICE_TRADES).contains(&self.price_trades) {
            return Err(format!("price_trades must be 1 to {MAX_PRICE_TRADES}"));
        }
        let Some((last, rows)) = self.limit.split_last() else {
            return Err("at least one [[limit]] is needed".into());
        };
        if last.up_to.is_some() || rows.iter().any(|l| l.up_to.is_none()) {
            return Err("every [[limit]] but the last needs up_to, and the last has none".into());
        }
        if !rows.windows(2).all(|pair| pair[0].up_to < pair[1].up_to) {
            return Err("up_to must rise from row to row".into());
        }
        if self.limit.iter().any(|l| l.count == 0) {
            return Err("a limit's count must be 1 or more".into());
        }
        Ok(())
    }
}

pub fn parse(text: &str) -> Result<Rules, String> {
    let rules: Rules = toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    rules.check()?;
    Ok(rules)
}

/// `root/exchange.toml`; no file means the Exchange is shut.
pub fn load(root: &Path) -> Result<Option<Rules>, String> {
    let wrong = |e: String| format!("{EXCHANGE_FILE}: {e}");
    match std::fs::read_to_string(root.join(EXCHANGE_FILE)) {
        Ok(text) => parse(&text).map(Some).map_err(wrong),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(wrong(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "slots = 6\ntax_percent = 1\nlimit_window_beats = 10\nprice_trades = 3\n\
                        [[limit]]\nup_to = 10\ncount = 1000\n[[limit]]\ncount = 10\n";

    #[test]
    fn a_limit_goes_by_value() {
        let rules = parse(GOOD).unwrap();
        assert_eq!(rules.limit_for(0), 1000);
        assert_eq!(rules.limit_for(10), 1000);
        assert_eq!(rules.limit_for(11), 10);
        assert_eq!(rules.window_ticks(), 10 * TICKS_PER_BEAT);
    }

    #[test]
    fn broken_rules_are_refused() {
        for (from, to) in [
            ("slots = 6", "slots = 0"),
            ("slots = 6", "slots = 13"),
            ("tax_percent = 1", "tax_percent = 101"),
            ("limit_window_beats = 10", "limit_window_beats = 0"),
            ("price_trades = 3", "price_trades = 0"),
            ("up_to = 10\n", ""),
            ("count = 10\n", "up_to = 5\ncount = 10\n"),
            ("count = 1000", "count = 0"),
            ("slots = 6", "slots = 6\nfees = 2"),
        ] {
            assert!(parse(&GOOD.replace(from, to)).is_err(), "{to}");
        }
    }

    #[test]
    fn the_shipped_rules_load() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        assert!(load(&root).unwrap().is_some());
    }
}
