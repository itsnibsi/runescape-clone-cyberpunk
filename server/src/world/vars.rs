//! Script variables: kept with the character, only where they differ from their default.

use super::items::tell;
use super::player::PlayerId;
use super::{Outbound, World, save_of, vars_of};
use shared::protocol::ServerMessage;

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
    pub(super) fn set_var(&mut self, id: PlayerId, var: u32, value: i32, default: i32) {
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
