//! Keeping order on a server others can join (`docs/tech/protocol.md`). The world has no database: it checks the words
//! and the asker's rank and queues an [`Act`]; the desk (`desk.rs`) writes it down and answers with an [`Order`], which
//! comes back as an input. It also keeps, briefly, what people said, for `/report`.

use super::player::{ConnId, PlayerId};
use super::{Outbound, World};
use crate::persist::moderation::Rank;
use serde::{Deserialize, Serialize};
use shared::constants::TICK_MS;
use shared::names::{canonical_key, validate_name};
use shared::protocol::{DisconnectReason, ServerMessage};
use shared::social::{Command, Span, longest_name, parse_span};
use std::collections::{BTreeMap, VecDeque};

/// How long a line is kept to be reported (5 min).
pub const HEARD_TICKS: u64 = 3000;
/// Most lines that go with a report.
pub const REPORT_LINES: usize = 10;
/// One report from one person every 30 s.
pub const REPORT_GAP_TICKS: u64 = 300;
/// Most people one speaker's whispers are remembered for: the least recent goes first.
const WHISPERED_MOST: usize = 20;
/// How often what is old is thrown away (1 min).
const FORGET_EVERY: u64 = 600;
const TICKS_PER_SECOND: u64 = 1000 / TICK_MS;

/// Something for the desk to do, asked for in the world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    pub conn: ConnId,
    /// The asker's name.
    pub by: String,
    pub deed: Deed,
}

/// Names are as typed or as known; `seconds` is `None` for ever.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed {
    Eject {
        whom: String,
        why: String,
    },
    Mute {
        whom: String,
        seconds: Option<u64>,
        why: String,
    },
    Unmute {
        whom: String,
    },
    Ban {
        whom: String,
        seconds: Option<u64>,
        why: String,
    },
    Unban {
        whom: String,
    },
    Announce {
        text: String,
    },
    Look {
        whom: String,
    },
    Reports,
    Close {
        number: i64,
    },
    Save,
    Report {
        whom: String,
        words: String,
        said: Vec<String>,
    },
    /// Not typed: a moderator has come in and is told how many reports wait.
    Waiting,
}

/// What the desk has decided, once it is written down. `whom` and `to` are canonical names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    Tell {
        to: String,
        lines: Vec<String>,
    },
    Mute {
        whom: String,
        seconds: Option<u64>,
        why: String,
    },
    Unmute {
        whom: String,
    },
    Ban {
        whom: String,
        seconds: Option<u64>,
        why: String,
    },
    /// Only the tick runner minds this one: it stops refusing the name.
    Unban {
        whom: String,
    },
    Eject {
        whom: String,
        why: String,
    },
    Announce {
        text: String,
    },
    SaveAll,
}

/// The tick a mute that starts `now` ends on; `u64::MAX` for ever.
pub fn until_tick(now: u64, seconds: Option<u64>) -> u64 {
    seconds.map_or(u64::MAX, |s| {
        now.saturating_add(s.saturating_mul(TICKS_PER_SECOND))
    })
}

/// A length of time in the largest unit that says it well enough.
pub fn span_words(seconds: u64) -> String {
    let minutes = seconds.div_ceil(60).max(1);
    let (n, unit) = match minutes {
        0..120 => (minutes, "minute"),
        120..2880 => (minutes.div_ceil(60), "hour"),
        _ => (minutes.div_ceil(1440), "day"),
    };
    let s = if n == 1 { "" } else { "s" };
    format!("{n} {unit}{s}")
}

/// What somebody banned is told as they are put off.
pub fn banned_text(seconds: Option<u64>, why: &str) -> String {
    match seconds {
        None => format!("You are banned from this server for good: {why}"),
        Some(s) => format!(
            "You are banned from this server for about {}: {why}",
            span_words(s)
        ),
    }
}

/// The two messages that end a session, in the order the client reads them.
pub(crate) fn put_off_messages(text: String) -> [ServerMessage; 2] {
    [
        ServerMessage::PutOff { text },
        ServerMessage::Disconnect {
            reason: DisconnectReason::PutOff,
        },
    ]
}

#[derive(Debug)]
struct Line {
    tick: u64,
    /// How it was said.
    how: &'static str,
    text: String,
}

/// Who heard one speaker lately.
#[derive(Debug, Default)]
struct Heard {
    public: VecDeque<Line>,
    /// By the canonical name of whom it was whispered to.
    whispers: BTreeMap<String, VecDeque<Line>>,
}

fn keep(lines: &mut VecDeque<Line>, line: Line) {
    lines.push_back(line);
    if lines.len() > REPORT_LINES {
        lines.pop_front();
    }
}

#[derive(Debug, Default)]
pub(super) struct Orders {
    acts: Vec<Act>,
    /// Connections put off since the runner last looked.
    put_off: Vec<ConnId>,
    /// By the speaker's canonical name.
    heard: BTreeMap<String, Heard>,
    /// People who have left lately, so that a name with spaces is still known: canonical name and when.
    gone: BTreeMap<String, u64>,
    /// By canonical name, so that signing in again does not reset it: the first tick of the next report.
    report_ready: BTreeMap<String, u64>,
}

/// `"Mara Voss" rest`: the quoted name and what follows.
fn quoted(text: &str) -> Option<(&str, &str)> {
    let (name, rest) = text.strip_prefix('"')?.split_once('"')?;
    Some((name.trim(), rest.trim()))
}

/// A command that takes a name and nothing else: all of it is the name.
fn whole_name(text: &str) -> &str {
    quoted(text).map_or(text, |(name, _)| name)
}

impl World {
    /// Connections put off since the last call. They have been told; the runner cuts them.
    pub fn drain_put_off(&mut self) -> Vec<ConnId> {
        std::mem::take(&mut self.orders.put_off)
    }

    /// What has been asked of the desk since the last call.
    pub fn drain_acts(&mut self) -> Vec<Act> {
        std::mem::take(&mut self.orders.acts)
    }

    fn ask_desk(&mut self, id: PlayerId, deed: Deed) {
        if let Some(player) = self.players.get(&id) {
            self.orders.acts.push(Act {
                conn: player.conn,
                by: player.name.clone(),
                deed,
            });
        }
    }

    /// Somebody has come in who may have reports to read.
    pub(super) fn orders_greet(&mut self, id: PlayerId) {
        let staff = (self.players.get(&id)).is_some_and(|p| p.rank >= Rank::Moderator);
        if self.cfg.orders && staff {
            self.ask_desk(id, Deed::Waiting);
        }
    }

    /// Whether `id` is muted, telling them if so.
    pub(super) fn muted(&self, id: PlayerId, out: &mut Vec<Outbound>) -> bool {
        let Some(until) = self.players.get(&id).and_then(|p| p.muted_until) else {
            return false;
        };
        if until <= self.tick {
            return false;
        }
        let text = if until == u64::MAX {
            "You are muted.".to_string()
        } else {
            let left = span_words((until - self.tick).div_ceil(TICKS_PER_SECOND));
            format!("You are muted for about {left} more.")
        };
        self.tell_player(id, text, out);
        true
    }

    /// Remember a line for `/report`. `to` is whom it was whispered to.
    pub(super) fn heard(&mut self, speaker: &str, to: Option<&str>, how: &'static str, text: &str) {
        if !self.cfg.orders {
            return;
        }
        let line = Line {
            tick: self.tick,
            how,
            text: text.to_string(),
        };
        let heard = self.orders.heard.entry(canonical_key(speaker)).or_default();
        let Some(to) = to else {
            return keep(&mut heard.public, line);
        };
        let to = canonical_key(to);
        if !heard.whispers.contains_key(&to) && heard.whispers.len() >= WHISPERED_MOST {
            let oldest = (heard.whispers.iter())
                .min_by_key(|(_, lines)| lines.back().map_or(0, |l| l.tick))
                .map(|(who, _)| who.clone());
            if let Some(oldest) = oldest {
                heard.whispers.remove(&oldest);
            }
        }
        keep(heard.whispers.entry(to).or_default(), line);
    }

    /// The last lines `speaker` said that `reporter` may pass on: public ones, and whispers to the reporter alone.
    fn lines_for(&self, speaker: &str, reporter: &str) -> Vec<String> {
        let Some(heard) = self.orders.heard.get(speaker) else {
            return Vec::new();
        };
        let mut lines: Vec<&Line> = (heard.public.iter())
            .chain(heard.whispers.get(reporter).into_iter().flatten())
            .filter(|l| self.tick.saturating_sub(l.tick) < HEARD_TICKS)
            .collect();
        lines.sort_by_key(|l| l.tick);
        (lines.iter().skip(lines.len().saturating_sub(REPORT_LINES)))
            .map(|l| format!("[{}] {}", l.how, l.text))
            .collect()
    }

    pub(super) fn orders_left(&mut self, name: &str) {
        if self.cfg.orders {
            self.orders.gone.insert(canonical_key(name), self.tick);
        }
    }

    /// Once a minute, throw away what is too old to matter.
    pub(super) fn stage_forget(&mut self) {
        if !self.tick.is_multiple_of(FORGET_EVERY) {
            return;
        }
        let now = self.tick;
        let fresh = |tick: u64| now.saturating_sub(tick) < HEARD_TICKS;
        self.orders.heard.retain(|_, heard| {
            heard.public.retain(|l| fresh(l.tick));
            heard.whispers.retain(|_, lines| {
                lines.retain(|l| fresh(l.tick));
                !lines.is_empty()
            });
            !heard.public.is_empty() || !heard.whispers.is_empty()
        });
        self.orders.gone.retain(|_, &mut left| fresh(left));
        self.orders.report_ready.retain(|_, &mut ready| ready > now);
    }

    /// The name at the start of `text` and what follows: in quotes, or the longest of somebody here or just gone, or
    /// the first word.
    fn named<'a>(&self, text: &'a str) -> (&'a str, &'a str) {
        if let Some(found) = quoted(text) {
            return found;
        }
        let known =
            |key: &str| self.social_find(key).is_some() || self.orders.gone.contains_key(key);
        longest_name(text, known).unwrap_or_else(|| {
            let (name, rest) = text.split_once(' ').unwrap_or((text, ""));
            (name, rest.trim())
        })
    }

    /// The words of running a server. Any other command does nothing.
    pub(super) fn order_word(
        &mut self,
        id: PlayerId,
        command: Command<'_>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        if !self.cfg.orders {
            return self.tell_player(id, super::social::NO_SUCH_COMMAND, out);
        }
        let needed = match command {
            Command::Report(_) => Rank::Player,
            Command::Ban(_) | Command::Unban(_) | Command::Announce(_) | Command::Save => {
                Rank::Operator
            }
            _ => Rank::Moderator,
        };
        if player.rank < needed {
            return self.tell_player(id, "You may not do that.", out);
        }
        let deed = match command {
            Command::Report(rest) => self.report(id, rest),
            Command::Eject(rest) => self.eject_deed(rest),
            Command::Mute(rest) => self
                .timed(rest, "/mute [name] [time] [why]")
                .map(|(whom, seconds, why)| Deed::Mute { whom, seconds, why }),
            Command::Ban(rest) => self
                .timed(rest, "/ban [name] [time or forever] [why]")
                .map(|(whom, seconds, why)| Deed::Ban { whom, seconds, why }),
            Command::Unmute(rest) => {
                person(whole_name(rest), "/unmute [name]").map(|whom| Deed::Unmute { whom })
            }
            Command::Unban(rest) => {
                person(whole_name(rest), "/unban [name]").map(|whom| Deed::Unban { whom })
            }
            Command::Look(rest) => {
                person(whole_name(rest), "/look [name]").map(|whom| Deed::Look { whom })
            }
            Command::Announce("") => Err("Usage: /announce [text]".to_string()),
            Command::Announce(text) => Ok(Deed::Announce { text: text.into() }),
            Command::Reports => Ok(Deed::Reports),
            Command::Close(word) => (word.trim_start_matches('#').parse())
                .map(|number| Deed::Close { number })
                .map_err(|_| "Usage: /close [number]".to_string()),
            Command::Save => Ok(Deed::Save),
            _ => return,
        };
        match deed {
            Ok(deed) => self.ask_desk(id, deed),
            Err(why) => self.tell_player(id, why, out),
        }
    }

    fn eject_deed(&self, rest: &str) -> Result<Deed, String> {
        let usage = "/eject [name] [why]";
        let (name, why) = self.named(rest);
        let whom = person(name, usage)?;
        if why.is_empty() {
            return Err(format!("A reason is needed. Usage: {usage}"));
        }
        if self.social_find(&canonical_key(&whom)).is_none() {
            return Err("Nobody of that name is online.".into());
        }
        Ok(Deed::Eject {
            whom,
            why: why.into(),
        })
    }

    /// A name, a time and a reason.
    fn timed(&self, rest: &str, usage: &str) -> Result<(String, Option<u64>, String), String> {
        let (name, rest) = self.named(rest);
        let whom = person(name, usage)?;
        let (word, why) = rest.split_once(' ').unwrap_or((rest, ""));
        let seconds = match parse_span(word) {
            Some(Span::Seconds(s)) => Some(s),
            Some(Span::Forever) => None,
            None => {
                return Err(format!(
                    "A time is like 10m, 2h or 3d, at most a year, or forever. Usage: {usage}"
                ));
            }
        };
        let why = why.trim();
        if why.is_empty() {
            return Err(format!("A reason is needed. Usage: {usage}"));
        }
        Ok((whom, seconds, why.to_string()))
    }

    fn report(&mut self, id: PlayerId, rest: &str) -> Result<Deed, String> {
        let usage = "/report [name] [what happened]";
        let (name, words) = self.named(rest);
        let whom = person(name, usage)?;
        if words.is_empty() {
            return Err(format!("Say what happened. Usage: {usage}"));
        }
        let Some(reporter) = self.players.get(&id).map(|p| canonical_key(&p.name)) else {
            return Err(String::new());
        };
        let reported = canonical_key(&whom);
        if reported == reporter {
            return Err("That is you.".into());
        }
        if (self.orders.report_ready.get(&reporter)).is_some_and(|&ready| self.tick < ready) {
            return Err("One report every thirty seconds.".into());
        }
        let said = self.lines_for(&reported, &reporter);
        self.orders
            .report_ready
            .insert(reporter, self.tick + REPORT_GAP_TICKS);
        Ok(Deed::Report {
            whom,
            words: words.into(),
            said,
        })
    }

    /// Carry out what the desk has written down.
    pub(super) fn order(&mut self, order: Order, out: &mut Vec<Outbound>) -> Option<PlayerId> {
        match order {
            Order::Tell { to, lines } => {
                if let Some(id) = self.social_find(&to) {
                    for line in lines {
                        self.tell_player(id, line, out);
                    }
                }
            }
            Order::Mute { whom, seconds, why } => {
                let id = self.social_find(&whom)?;
                self.players.get_mut(&id)?.muted_until = Some(until_tick(self.tick, seconds));
                let how_long =
                    seconds.map_or(String::new(), |s| format!(" for about {}", span_words(s)));
                self.tell_player(id, format!("You are muted{how_long}: {why}"), out);
            }
            Order::Unmute { whom } => {
                let id = self.social_find(&whom)?;
                self.players.get_mut(&id)?.muted_until = None;
                self.tell_player(id, "You may speak again.", out);
            }
            Order::Ban { whom, seconds, why } => {
                let id = self.social_find(&whom)?;
                self.put_off(id, banned_text(seconds, &why), out);
                // At once, fight or no fight.
                self.take_out(id, out);
                return Some(id);
            }
            Order::Eject { whom, why } => {
                let id = self.social_find(&whom)?;
                let conn = self.players.get(&id)?.conn;
                let text = format!("An operator has put you off the server: {why}");
                self.put_off(id, text, out);
                // As if they had left: a fight keeps the character.
                self.line_ended(conn, true, out);
                return Some(id);
            }
            Order::Unban { .. } => {}
            Order::Announce { text } => {
                let ids: Vec<PlayerId> = self.players.keys().copied().collect();
                for id in ids {
                    self.tell_player(id, format!("Announcement: {text}"), out);
                }
            }
            Order::SaveAll => {
                let saves = self.saves_for_all();
                self.saves.extend(saves);
            }
        }
        None
    }

    fn put_off(&mut self, id: PlayerId, text: String, out: &mut Vec<Outbound>) {
        let Some(conn) = self.players.get(&id).map(|p| p.conn) else {
            return;
        };
        out.extend(put_off_messages(text).map(|msg| Outbound { conn, msg }));
        self.orders.put_off.push(conn);
    }
}

/// `name` if it could be somebody's.
fn person(name: &str, usage: &str) -> Result<String, String> {
    if name.is_empty() {
        return Err(format!("Usage: {usage}"));
    }
    validate_name(name).map_err(|_| "That is nobody's name.".to_string())
}
