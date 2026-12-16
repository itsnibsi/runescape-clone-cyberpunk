//! Script variables: kept with the character, only where they differ from their default.

use super::items::tell;
use super::player::PlayerId;
use super::{Outbound, World, save_of, vars_of};
use shared::constants::TICKS_PER_BEAT;
use shared::protocol::ServerMessage;

/// A minute of beats.
const MINUTE: u64 = 100 * TICKS_PER_BEAT;

impl World {
    /// A player's variables that differ from their default.
    pub fn vars(&self, id: PlayerId) -> Vec<(u32, i32)> {
        self.players.get(&id).map(vars_of).unwrap_or_default()
    }

    pub(super) fn var(&self, id: PlayerId, var: u32, default: i32) -> i32 {
        let held = self.players.get(&id).and_then(|p| p.vars.get(&var));
        held.copied().unwrap_or(default)
    }

    /// Set a variable and save at once: it records what an exchange has already paid for.
    pub fn set_var(&mut self, id: PlayerId, var: u32, value: i32, default: i32) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let old = if value == default {
            player.vars.remove(&var)
        } else {
            player.vars.insert(var, value)
        };
        if old.unwrap_or(default) != value {
            if self.var_info.get(&var).is_some_and(|v| v.sync) {
                player.vars_dirty.insert(var);
            }
            self.saves.push(save_of(player));
        }
    }

    /// One more on a line of `id`'s life record, if the content has that line.
    pub(super) fn tally(&mut self, id: PlayerId, var: Option<u32>) {
        if let Some(var) = var {
            let count = self.var(id, var, 0).saturating_add(1);
            self.set_var(id, var, count, 0);
        }
    }

    /// Stage 6: a minute more for everyone who has been here that long.
    pub(super) fn stage_playtime(&mut self) {
        let Some(var) = self.playtime else {
            return;
        };
        let mut due = Vec::new();
        for player in self.players.values_mut() {
            player.played += 1;
            if player.played == MINUTE {
                player.played = 0;
                due.push(player.id);
            }
        }
        for id in due {
            let minutes = self.var(id, var, 0).saturating_add(1);
            self.set_var(id, var, minutes, 0);
        }
    }

    /// The vars clients are told of.
    pub(super) fn synced_vars(&self) -> impl Iterator<Item = u32> + '_ {
        self.var_info
            .iter()
            .filter(|(_, v)| v.sync)
            .map(|(&id, _)| id)
    }

    /// Stage 8: each player's synced vars that changed.
    pub(super) fn stage_var_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            if player.vars_dirty.is_empty() {
                continue;
            }
            let values = std::mem::take(&mut player.vars_dirty)
                .into_iter()
                .map(|var| {
                    let default = self.var_info.get(&var).map_or(0, |v| v.default);
                    (var, player.vars.get(&var).copied().unwrap_or(default))
                })
                .collect();
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::Vars { values },
            });
        }
    }

    /// `::var <name> [value]`, on a dev server.
    pub(super) fn var_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let usage = "Usage: ::var <name> [value]";
        let name = words.next();
        let value = words.next().map(str::parse::<i32>);
        let found = name.map(|name| {
            let info = self.var_info.iter().find(|(_, v)| v.name == name);
            info.map(|(&var, v)| (var, v.default))
        });
        let answer = match (name, found, value) {
            (None, ..) | (_, _, Some(Err(_))) => usage.to_string(),
            (Some(name), Some(Some((var, default))), value) => {
                if let Some(Ok(value)) = value {
                    self.set_var(id, var, value, default);
                }
                format!("{name} = {}", self.var(id, var, default))
            }
            (Some(name), ..) => format!("No such var: {name}"),
        };
        if let Some(player) = self.players.get(&id) {
            tell(player, answer, out);
        }
    }
}
