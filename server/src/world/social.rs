//! People who are not beside each other: whispers, the world channel, parties and who is ignored. Words are read by
//! `shared::social`. A party lasts as long as its members are online; whom a character ignores is saved with it.

use super::player::{ConnId, Player, PlayerId};
use super::{Outbound, World};
use crate::persist::moderation::Rank;
use shared::chat::{CHAT_GAP_TICKS, clean};
use shared::names::{canonical_key, validate_name};
use shared::protocol::{Channel, ServerMessage};
use shared::social::{
    Command, HELP, HELP_MODERATOR, HELP_OPERATOR, HELP_REALM, IGNORED_MAX, INVITE_TICKS, PARTY_MAX,
    WHO_MAX, WORLD_GAP_TICKS, longest_name, parse,
};
use std::collections::BTreeMap;

pub(super) const NO_SUCH_COMMAND: &str = "No such command. /help lists them.";

#[derive(Debug, Default)]
pub(super) struct Social {
    /// Who is online, by canonical name.
    names: BTreeMap<String, PlayerId>,
    /// By party number. The first member leads.
    parties: BTreeMap<u32, Vec<PlayerId>>,
    party_of: BTreeMap<PlayerId, u32>,
    next_party: u32,
    /// How many drops each party has had, for whose turn it is.
    turns: BTreeMap<u32, u32>,
    /// Who was asked, by whom, and the tick it lapses.
    invites: BTreeMap<PlayerId, (PlayerId, u64)>,
}

impl Social {
    /// The longest name at the start of `text` that is somebody online, and what follows it.
    fn person<'a>(&self, text: &'a str) -> Option<(PlayerId, &'a str)> {
        let (name, rest) = longest_name(text, |key| self.names.contains_key(key))?;
        Some((*self.names.get(&canonical_key(name))?, rest))
    }

    /// The members of this player's party, themselves included; empty without one.
    fn party(&self, id: PlayerId) -> &[PlayerId] {
        let party = self.party_of.get(&id).and_then(|n| self.parties.get(n));
        party.map_or(&[], Vec::as_slice)
    }

    /// Take `id` out of their party. One person is not a party. Returns who was in it with them.
    fn part(&mut self, id: PlayerId) -> Vec<PlayerId> {
        let Some(number) = self.party_of.remove(&id) else {
            return Vec::new();
        };
        let Some(members) = self.parties.get_mut(&number) else {
            return Vec::new();
        };
        members.retain(|&m| m != id);
        let left = members.clone();
        if left.len() < 2 {
            self.parties.remove(&number);
            self.turns.remove(&number);
            for m in &left {
                self.party_of.remove(m);
            }
        }
        left
    }
}

fn ignores(player: &Player, name: &str) -> bool {
    !player.ignored.is_empty() && player.ignored.contains(&canonical_key(name))
}

impl World {
    /// Everyone in this player's party, themselves included; empty without one.
    pub(super) fn party_with(&self, id: PlayerId) -> &[PlayerId] {
        self.social.party(id)
    }

    /// Who of one group a drop goes to: each in turn, as their party has had them.
    pub(super) fn whose_turn(&mut self, group: &[u32]) -> Option<u32> {
        let &first = group.first()?;
        let Some(party) = self.social.party_of.get(&PlayerId(first)) else {
            return Some(first);
        };
        let had = self.social.turns.entry(*party).or_default();
        let next = *had as usize % group.len();
        *had = had.wrapping_add(1);
        group.get(next).copied()
    }

    pub(super) fn in_party_with(&self, id: PlayerId, other: u32) -> bool {
        self.social.party(id).contains(&PlayerId(other))
    }

    /// Who is in the world under this canonical name.
    pub(super) fn social_find(&self, key: &str) -> Option<PlayerId> {
        self.social.names.get(key).copied()
    }

    pub(super) fn social_joined(&mut self, id: PlayerId, name: &str) {
        self.social.names.insert(canonical_key(name), id);
    }

    pub(super) fn social_left(&mut self, id: PlayerId, name: &str, out: &mut Vec<Outbound>) {
        let key = canonical_key(name);
        if self.social.names.get(&key) == Some(&id) {
            self.social.names.remove(&key);
        }
        self.social.invites.remove(&id);
        self.leave_party(id, &format!("{name} has left the party."), out);
        self.orders_left(name);
    }

    pub(super) fn tell_player(
        &self,
        id: PlayerId,
        text: impl Into<String>,
        out: &mut Vec<Outbound>,
    ) {
        if let Some(player) = self.players.get(&id) {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text: text.into(),
                    speaker: None,
                },
            });
        }
    }

    fn name_of(&self, id: PlayerId) -> String {
        self.players
            .get(&id)
            .map_or_else(String::new, |p| p.name.clone())
    }

    fn on_channel(
        &self,
        to: PlayerId,
        channel: Channel,
        name: &str,
        text: &str,
        out: &mut Vec<Outbound>,
    ) {
        if let Some(player) = self.players.get(&to) {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::ChannelChat {
                    channel,
                    name: name.to_string(),
                    text: text.to_string(),
                },
            });
        }
    }

    /// A line that starts with `/`.
    pub(super) fn social(&mut self, id: PlayerId, line: &str, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        // One pace for everything typed, so no command is a way round the limit on talking.
        if self.tick < player.chat_ready {
            return self.tell_player(id, super::chat::SLOW_DOWN, out);
        }
        player.chat_ready = self.tick + CHAT_GAP_TICKS;
        // Cleaned whole: a name in it cannot hold what cleaning takes away.
        let Some(line) = clean(line) else {
            return;
        };
        let Some(command) = parse(&line) else {
            return self.tell_player(id, NO_SUCH_COMMAND, out);
        };
        match command {
            Command::Help => {
                let rank = self.players.get(&id).map_or(Rank::Player, |p| p.rank);
                let shown = |wanted: bool, lines: &'static [&'static str]| {
                    if wanted && self.cfg.orders {
                        lines
                    } else {
                        &[]
                    }
                };
                let lines = HELP
                    .iter()
                    .chain(shown(true, HELP_REALM))
                    .chain(shown(rank >= Rank::Moderator, HELP_MODERATOR))
                    .chain(shown(rank >= Rank::Operator, HELP_OPERATOR));
                for line in lines {
                    // Angle brackets would read as formatting.
                    self.tell_player(id, line.replace('<', "[").replace('>', "]"), out);
                }
            }
            Command::Whisper(rest) => match self.social.person(rest) {
                Some((to, text)) => self.whisper(id, to, text, out),
                None => self.tell_player(id, "Nobody of that name is online.", out),
            },
            Command::Reply(text) => {
                let last = self.players.get(&id).and_then(|p| p.whispered_by.clone());
                match last.and_then(|key| self.social.names.get(&key).copied()) {
                    Some(to) => self.whisper(id, to, text, out),
                    None => self.tell_player(id, "There is nobody to answer.", out),
                }
            }
            Command::World(text) => self.say_to_world(id, text, out),
            Command::PartySay(_) if self.muted(id, out) => {}
            Command::PartySay(text) => {
                let party = self.social.party(id);
                if party.is_empty() {
                    self.tell_player(id, "You are not in a party.", out);
                } else if !text.is_empty() {
                    let name = self.name_of(id);
                    for &to in party {
                        self.on_channel(to, Channel::Party, &name, text, out);
                    }
                }
            }
            Command::Invite(name) => self.invite(id, name, out),
            // A party's invitation comes first; a request to trade is answered by the same words.
            Command::Accept if !self.social.invites.contains_key(&id) && self.trade_asked(id) => {
                self.trade_answer(id, out);
            }
            Command::Accept => self.accept(id, out),
            Command::Decline
                if !self.social.invites.contains_key(&id) && self.trade_decline(id, out) => {}
            Command::Decline => match self.social.invites.remove(&id) {
                Some((by, _)) => {
                    let name = self.name_of(id);
                    self.tell_player(by, format!("{name} would rather not."), out);
                    self.tell_player(id, "You decline.", out);
                }
                None => self.tell_player(id, "Nobody has invited you.", out),
            },
            Command::Leave => {
                if self.social.party(id).is_empty() {
                    self.tell_player(id, "You are not in a party.", out);
                } else {
                    let name = self.name_of(id);
                    self.tell_player(id, "You leave the party.", out);
                    self.leave_party(id, &format!("{name} has left the party."), out);
                }
            }
            Command::Kick(name) => {
                let party = self.social.party(id);
                let whom = self.social.person(name).map(|p| p.0);
                match whom.filter(|w| party.contains(w) && *w != id) {
                    _ if party.first() != Some(&id) => {
                        self.tell_player(id, "Only a party's leader can do that.", out);
                    }
                    None => self.tell_player(id, "Nobody of that name is in your party.", out),
                    Some(whom) => {
                        let name = self.name_of(whom);
                        self.tell_player(whom, "You were put out of the party.", out);
                        self.leave_party(whom, &format!("{name} was put out of the party."), out);
                    }
                }
            }
            Command::Party => {
                let names: Vec<String> = self
                    .social
                    .party(id)
                    .iter()
                    .map(|&m| self.name_of(m))
                    .collect();
                let text = match names.split_first() {
                    None => "You are not in a party.".to_string(),
                    Some((leader, others)) => {
                        format!("Party: {leader} (leader), {}.", others.join(", "))
                    }
                };
                self.tell_player(id, text, out);
            }
            Command::Who => {
                let names: Vec<&str> = self.players.values().map(|p| p.name.as_str()).collect();
                let more = names.len().saturating_sub(WHO_MAX);
                let mut text = format!("{} online: ", names.len());
                text += &names[..names.len() - more].join(", ");
                text += &(if more > 0 {
                    format!(" and {more} more.")
                } else {
                    ".".to_string()
                });
                self.tell_player(id, text, out);
            }
            Command::Ignore(name) => self.ignore(id, name, out),
            word @ (Command::Report(_)
            | Command::Eject(_)
            | Command::Mute(_)
            | Command::Unmute(_)
            | Command::Ban(_)
            | Command::Unban(_)
            | Command::Announce(_)
            | Command::Look(_)
            | Command::Reports
            | Command::Close(_)
            | Command::Save) => self.order_word(id, word, out),
            Command::Unignore(name) => {
                let found = self
                    .players
                    .get_mut(&id)
                    .is_some_and(|p| p.ignored.remove(&canonical_key(name)));
                let text = if found {
                    format!("You hear {name} again.")
                } else {
                    "You were not ignoring anybody of that name.".to_string()
                };
                self.tell_player(id, text, out);
            }
        }
    }

    fn whisper(&mut self, from: PlayerId, to: PlayerId, text: &str, out: &mut Vec<Outbound>) {
        if self.muted(from, out) {
            return;
        }
        if from == to {
            return self.tell_player(from, "You mutter to yourself.", out);
        }
        if text.is_empty() {
            return self.tell_player(from, "Say what? /w [name] [text]", out);
        }
        let (my_name, their_name) = (self.name_of(from), self.name_of(to));
        self.heard(&my_name, Some(&their_name), "whisper", text);
        // Somebody ignored is not told: that would only send them to another account.
        if let Some(them) = self.players.get_mut(&to)
            && !ignores(them, &my_name)
        {
            them.whispered_by = Some(canonical_key(&my_name));
            self.on_channel(to, Channel::WhisperFrom, &my_name, text, out);
        }
        self.on_channel(from, Channel::WhisperTo, &their_name, text, out);
    }

    fn say_to_world(&mut self, id: PlayerId, text: &str, out: &mut Vec<Outbound>) {
        if self.muted(id, out) {
            return;
        }
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        if text.is_empty() {
            return;
        }
        if self.tick < player.world_ready {
            return self.tell_player(id, "One line to everyone every five seconds.", out);
        }
        player.world_ready = self.tick + WORLD_GAP_TICKS;
        let name = player.name.clone();
        self.heard(&name, None, "world", text);
        for (&to, them) in &self.players {
            if !ignores(them, &name) {
                self.on_channel(to, Channel::World, &name, text, out);
            }
        }
    }

    fn invite(&mut self, id: PlayerId, name: &str, out: &mut Vec<Outbound>) {
        let Some((whom, _)) = self.social.person(name) else {
            return self.tell_player(id, "Nobody of that name is online.", out);
        };
        let party = self.social.party(id);
        let refusal = if whom == id {
            Some("You are already with yourself.")
        } else if party.first().is_some_and(|&leader| leader != id) {
            Some("Only a party's leader can do that.")
        } else if party.len() >= PARTY_MAX {
            Some("The party is full.")
        } else if self.social.party_of.contains_key(&whom) {
            Some("They are in a party already.")
        } else if (self.social.invites.get(&whom)).is_some_and(|&(_, until)| self.tick < until) {
            Some("They are thinking about an invitation already.")
        } else {
            None
        };
        if let Some(why) = refusal {
            return self.tell_player(id, why, out);
        }
        let (mine, theirs) = (self.name_of(id), self.name_of(whom));
        self.tell_player(id, format!("You invite {theirs} to your party."), out);
        if self.players.get(&whom).is_some_and(|p| ignores(p, &mine)) {
            return;
        }
        self.social
            .invites
            .insert(whom, (id, self.tick + INVITE_TICKS));
        let text = format!("{mine} invites you to a party: /accept or /decline.");
        self.tell_player(whom, text, out);
    }

    fn accept(&mut self, id: PlayerId, out: &mut Vec<Outbound>) {
        let invite = self.social.invites.remove(&id);
        let Some((by, _)) = invite.filter(|&(_, until)| self.tick < until) else {
            return self.tell_player(id, "Nobody has invited you.", out);
        };
        // Things may have changed since they asked.
        let party = self.social.party(by);
        let why_not = if !self.players.contains_key(&by) {
            Some("They have gone.")
        } else if self.social.party_of.contains_key(&id) {
            Some("You are in a party already.")
        } else if party.first().is_some_and(|&leader| leader != by) || party.len() >= PARTY_MAX {
            Some("There is no place for you in it any more.")
        } else {
            None
        };
        if let Some(why) = why_not {
            return self.tell_player(id, why, out);
        }
        let number = match self.social.party_of.get(&by) {
            Some(&number) => number,
            None => {
                let number = self.social.next_party;
                self.social.next_party += 1;
                self.social.parties.insert(number, vec![by]);
                self.social.party_of.insert(by, number);
                number
            }
        };
        self.social.party_of.insert(id, number);
        self.social.parties.entry(number).or_default().push(id);
        let text = format!("{} has joined the party.", self.name_of(id));
        for &member in self.social.party(id) {
            self.tell_player(member, text.as_str(), out);
        }
    }

    /// Out of the party, telling the others `news`, and who leads now if that changed.
    fn leave_party(&mut self, id: PlayerId, news: &str, out: &mut Vec<Outbound>) {
        let led = self.social.party(id).first() == Some(&id);
        let left = self.social.part(id);
        for &member in &left {
            self.tell_player(member, news, out);
            if left.len() < 2 {
                self.tell_player(member, "The party is over.", out);
            }
        }
        if led && let [leader, _, ..] = left[..] {
            let text = format!("{} leads the party now.", self.name_of(leader));
            for &member in &left {
                self.tell_player(member, text.as_str(), out);
            }
        }
    }

    fn ignore(&mut self, id: PlayerId, name: &str, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let text = if name.is_empty() {
            let names: Vec<&str> = player.ignored.iter().map(String::as_str).collect();
            if names.is_empty() {
                "You ignore nobody.".to_string()
            } else {
                format!("You ignore: {}.", names.join(", "))
            }
        } else {
            // They need not be online, or exist.
            match validate_name(name) {
                Err(_) => "That is nobody's name.".to_string(),
                Ok(name) if canonical_key(&name) == canonical_key(&player.name) => {
                    "If only.".to_string()
                }
                Ok(_) if player.ignored.len() >= IGNORED_MAX => {
                    "You ignore too many people already.".to_string()
                }
                Ok(name) => {
                    player.ignored.insert(canonical_key(&name));
                    format!("You no longer hear {name}.")
                }
            }
        };
        self.tell_player(id, text, out);
    }

    /// Whether `player` has asked not to hear `name`.
    pub(super) fn is_ignoring(player: &Player, name: &str) -> bool {
        ignores(player, name)
    }

    /// Apply a realm-gate party mirror (leader first). Only local members matter.
    pub(super) fn apply_party_sync(&mut self, id: PlayerId, members: Vec<u64>) {
        let members: Vec<PlayerId> = members
            .into_iter()
            .filter_map(|m| self.by_conn.get(&ConnId(m)).copied())
            .filter(|m| self.players.contains_key(m))
            .collect();
        let current = self.social.party(id).to_vec();
        if current == members {
            return;
        }
        // Remove these members from any existing local party.
        for &m in &members {
            self.social.part(m);
        }
        self.social.part(id);
        if members.len() < 2 || !members.contains(&id) {
            return;
        }
        self.social.parties.retain(|_, v| v.len() >= 2);
        let alive: std::collections::BTreeSet<u32> = self.social.parties.keys().copied().collect();
        self.social.party_of.retain(|_, n| alive.contains(n));
        let number = self.social.next_party.max(1);
        self.social.next_party = number.wrapping_add(1);
        for &m in &members {
            self.social.party_of.insert(m, number);
        }
        self.social.parties.insert(number, members);
    }
}
