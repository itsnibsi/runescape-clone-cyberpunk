//! Skills: XP, levels and what a level opens. How each skill does its work is in its own module.

mod cooking;
mod fabrication;
pub(super) mod fishing;
mod make;
mod salvaging;
mod work;

pub use work::{Task, Work};

use super::items::tell;
use super::player::PlayerId;
use super::{Outbound, World, save_of};
use shared::numeric::sat_u8;
use shared::protocol::ServerMessage;
use shared::skills::Skill;
use shared::xp::{MAX_LEVEL, clamp_xp, level_for_xp, xp_for_level};

/// "an eel", "a pry bar", "nails".
fn with_article(name: &str) -> String {
    if name.ends_with('s') {
        return name.into();
    }
    let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {name}")
}

/// What a level-up says it is for doing.
fn verb(skill: Skill) -> &'static str {
    match skill {
        Skill::Salvaging => "salvage",
        Skill::Fabrication => "make",
        Skill::Fishing => "catch",
        Skill::Cooking => "cook",
        // The combat skills open abilities.
        Skill::Attack | Skill::Strength | Skill::Defence | Skill::Constitution | Skill::Ranged => {
            "use"
        }
    }
}

impl World {
    pub fn level(&self, id: PlayerId, skill: Skill) -> u8 {
        let xp = self.players.get(&id).map(|p| p.skills[skill.index()]);
        level_for_xp(xp.unwrap_or(0))
    }

    /// Add XP, telling the player of the gain and of any level reached. The caller saves.
    pub(super) fn add_xp(
        &mut self,
        id: PlayerId,
        skill: Skill,
        amount: u32,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let held = &mut player.skills[skill.index()];
        let before = *held;
        *held = clamp_xp(u64::from(before) + u64::from(amount));
        let gained = *held - before;
        if gained == 0 {
            return;
        }
        player.skills_dirty = true;
        out.push(Outbound {
            conn: player.conn,
            msg: ServerMessage::XpGained {
                skill: sat_u8(skill.index()),
                amount: gained,
            },
        });
        let (was, now) = (level_for_xp(before), level_for_xp(*held));
        if now == was {
            return;
        }
        let mut text = format!("Your {} level is now {now}.", skill.name());
        let opened: Vec<String> = self
            .unlocks
            .iter()
            .filter(|u| u.skill == skill && u.level > was && u.level <= now)
            // What is made is counted one by one; the rest is stuff.
            .map(|u| match skill {
                Skill::Fabrication => with_article(&u.name),
                _ => u.name.clone(),
            })
            .collect();
        if !opened.is_empty() {
            text += &format!(" You can now {} {}.", verb(skill), opened.join(" and "));
        }
        tell(player, text, out);
    }

    /// Stage 8: each player's XP if it changed.
    pub(super) fn stage_skill_views(&mut self, out: &mut Vec<Outbound>) {
        for player in self.players.values_mut() {
            if std::mem::take(&mut player.skills_dirty) {
                out.push(Outbound {
                    conn: player.conn,
                    msg: ServerMessage::Skills {
                        xp: player.skills.to_vec(),
                    },
                });
            }
        }
    }

    /// `::xp <skill> <amount>`, on a dev server: XP the real way, with the gain event and any level-up.
    pub(super) fn xp_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let name = words.next();
        let amount = words.next().and_then(|w| w.parse::<u32>().ok());
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let (Some(name), Some(amount)) = (name, amount) else {
            return tell(player, "Usage: ::xp <skill> <amount>", out);
        };
        let Some(skill) = Skill::from_name(name) else {
            return tell(player, format!("No such skill: {name}"), out);
        };
        self.add_xp(id, skill, amount, out);
        if let Some(player) = self.players.get(&id) {
            self.saves.push(save_of(player));
        }
    }

    /// `::setlevel <skill> <level>`, on a dev server.
    pub(super) fn level_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let name = words.next();
        let level = words.next().and_then(|w| w.parse::<u8>().ok());
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let (Some(name), Some(level @ 1..=MAX_LEVEL)) = (name, level) else {
            return tell(player, "Usage: ::setlevel <skill|all> <level>", out);
        };
        let chosen: Vec<Skill> = if name == "all" {
            Skill::ALL.to_vec()
        } else if let Some(skill) = Skill::from_name(name) {
            vec![skill]
        } else {
            return tell(player, format!("No such skill: {name}"), out);
        };
        for skill in &chosen {
            player.skills[skill.index()] = xp_for_level(level);
        }
        player.skills_dirty = true;
        if chosen.contains(&Skill::Constitution) {
            player.creature.health = World::max_health_of(player);
            self.combat_events.push(super::combat::Event::Health {
                entity: id.0,
                current: player.creature.health,
                max: player.creature.health,
            });
        }
        let what = match chosen.as_slice() {
            [skill] => format!("{} is", skill.name()),
            _ => "Every skill is".to_string(),
        };
        tell(player, format!("{what} now level {level}."), out);
        self.saves.push(save_of(player));
    }
}
