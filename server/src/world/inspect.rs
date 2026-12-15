//! `::inspect [x y]`: what is on a tile, on a dev server. Collision, who stands there, which objects cover it.

use super::items::tell;
use super::player::PlayerId;
use super::{Outbound, World};
use shared::collision::CollisionFlags;
use shared::coords::TileCoord;
use shared::reach::Footprint;

const FLAGS: [(&str, CollisionFlags); 11] = [
    ("blocked", CollisionFlags::BLOCKED),
    ("wall n", CollisionFlags::WALL_N),
    ("wall e", CollisionFlags::WALL_E),
    ("wall s", CollisionFlags::WALL_S),
    ("wall w", CollisionFlags::WALL_W),
    ("corner ne", CollisionFlags::WALL_NE),
    ("corner se", CollisionFlags::WALL_SE),
    ("corner sw", CollisionFlags::WALL_SW),
    ("corner nw", CollisionFlags::WALL_NW),
    ("stops shots", CollisionFlags::BLOCK_PROJECTILE),
    ("water", CollisionFlags::WATER),
];

fn covers(footprint: &Footprint, at: TileCoord) -> bool {
    footprint.plane == at.plane
        && (footprint.x..footprint.x + footprint.width).contains(&at.x)
        && (footprint.y..footprint.y + footprint.length).contains(&at.y)
}

impl World {
    pub(super) fn inspect_command<'a>(
        &mut self,
        id: PlayerId,
        mut words: impl Iterator<Item = &'a str>,
        out: &mut Vec<Outbound>,
    ) {
        let Some(player) = self.players.get(&id) else {
            return;
        };
        let first = words.next();
        if let Some(kind @ ("npc" | "player")) = first {
            let lines = match words.next().and_then(|w| w.parse::<u32>().ok()) {
                Some(entity) => self.describe_entity(kind, entity),
                None => None,
            };
            let usage = "Usage: ::inspect [x y] | npc <id> | player <id>";
            let lines = match (lines, words.next()) {
                (Some(lines), None) => lines,
                _ => vec![usage.to_string()],
            };
            return self.tell_each(id, lines, out);
        }
        let at = match (first, words.next()) {
            (None, _) => Some(player.pos),
            (Some(x), Some(y)) => x
                .parse()
                .ok()
                .zip(y.parse().ok())
                .map(|(x, y)| TileCoord::new(x, y, player.pos.plane)),
            _ => None,
        };
        let Some(at) = at else {
            return tell(
                player,
                "Usage: ::inspect [x y] | npc <id> | player <id>",
                out,
            );
        };
        for line in self.describe_tile(at) {
            tell(player, line, out);
        }
    }

    fn tell_each(&self, id: PlayerId, lines: Vec<String>, out: &mut Vec<Outbound>) {
        if let Some(player) = self.players.get(&id) {
            for line in lines {
                tell(player, line, out);
            }
        }
    }

    /// What the server knows of an NPC or a player by entity id, a line each; `Some` of a "no such" line if absent.
    /// `None` for a kind that is neither.
    fn describe_entity(&self, kind: &str, entity: u32) -> Option<Vec<String>> {
        let missing = || Some(vec![format!("No {kind} #{entity}.")]);
        let tick = self.tick;
        let until = |t: u64| {
            if t > tick {
                format!("for {} more ticks", t - tick)
            } else {
                "no".to_string()
            }
        };
        match kind {
            "npc" => {
                let Some(npc) = self.npcs.get(&entity) else {
                    return missing();
                };
                let mut lines = vec![format!(
                    "npc #{entity} {} (content {}) at {}, {}, level {}, home {}, {}",
                    npc.scene.name,
                    npc.scene.npc,
                    npc.pos.x,
                    npc.pos.y,
                    npc.pos.plane,
                    npc.scene.pos.x,
                    npc.scene.pos.y
                )];
                let creature = &npc.creature;
                if let Some(fight) = &npc.scene.life.fight {
                    lines.push(format!(
                        "health {} of {}, combat level {}, leash {}, sight {}{}",
                        creature.health,
                        fight.health,
                        fight.level,
                        fight.leash,
                        fight.sight,
                        if fight.guard { ", guard" } else { "" }
                    ));
                }
                lines.push(match creature.target {
                    Some(target) => format!(
                        "target #{target}, next swing on tick {}",
                        creature.next_swing
                    ),
                    None => "no target".to_string(),
                });
                lines.push(format!(
                    "stunned: {}, bleeding: {}, path {} steps, busy {} ticks",
                    until(creature.stunned_until),
                    if creature.bleed.is_some() {
                        "yes"
                    } else {
                        "no"
                    },
                    npc.path.len(),
                    npc.busy
                ));
                Some(lines)
            }
            "player" => {
                let Some((_, player)) = self.players.iter().find(|(id, _)| id.0 == entity) else {
                    return missing();
                };
                let doing = match &player.work {
                    Some(work) => format!(
                        "working at {}, {} ({:?}, next turn in {} ticks)",
                        work.at.x, work.at.y, work.task, work.wait
                    ),
                    None => "idle".to_string(),
                };
                Some(vec![
                    format!(
                        "player #{entity} {} at {}, {}, level {}: {doing}",
                        player.name, player.pos.x, player.pos.y, player.pos.plane
                    ),
                    format!(
                        "health {}, run energy {}, {}, busy {} ticks, path {} steps, adrenaline {}",
                        player.creature.health,
                        player.run_energy,
                        if player.run { "running" } else { "walking" },
                        player.busy,
                        player.path.len(),
                        player.adrenaline
                    ),
                ])
            }
            _ => None,
        }
    }

    /// What is known of `at`, a line each.
    pub(super) fn describe_tile(&self, at: TileCoord) -> Vec<String> {
        let flags = self.collision.get(at);
        let names: Vec<&str> = FLAGS
            .iter()
            .filter(|(_, flag)| flags.contains(*flag))
            .map(|(name, _)| *name)
            .collect();
        let mut lines = vec![format!(
            "Tile {}, {}, level {}: {}",
            at.x,
            at.y,
            at.plane,
            if names.is_empty() {
                "open".to_string()
            } else {
                names.join(", ")
            }
        )];
        for (id, player) in &self.players {
            if player.pos == at {
                lines.push(format!("player #{} {}", id.0, player.name));
            }
        }
        for (id, npc) in &self.npcs {
            if covers(&npc.footprint(), at) {
                lines.push(format!(
                    "npc #{id} {}: health {}, target {:?}, home {}, {}, {} steps left",
                    npc.scene.name,
                    npc.creature.health,
                    npc.creature.target,
                    npc.scene.pos.x,
                    npc.scene.pos.y,
                    npc.path.len()
                ));
            }
        }
        for ((content, x, y, _), object) in &self.objects {
            if covers(&object.footprint, at) {
                lines.push(format!(
                    "object #{content} at {x}, {y}, turned {}{}: {}",
                    object.rot,
                    if object.standable { ", standable" } else { "" },
                    object.options.join(" / ")
                ));
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use crate::harness::TestWorld;
    use shared::protocol::{ClientMessage, ServerMessage};

    fn said(w: &mut TestWorld, text: &str) -> Vec<String> {
        let conn = w.join();
        w.step(1);
        w.send(conn, ClientMessage::Say { text: text.into() });
        w.step(2)
            .into_iter()
            .filter_map(|o| match o.msg {
                ServerMessage::GameMessage { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    }

    fn dev() -> TestWorld {
        let cfg = super::super::WorldConfig {
            dev: true,
            autosave_ticks: 0,
            ..super::super::WorldConfig::default()
        };
        TestWorld::with_map(cfg, super::super::demo::open_map())
    }

    #[test]
    fn inspect_names_the_tile_and_who_stands_on_it() {
        let lines = said(&mut dev(), "::inspect");
        assert!(
            lines[0].starts_with("Tile 32, 32, level 0: open"),
            "{lines:?}"
        );
        assert!(lines.iter().any(|l| l.starts_with("player #")), "{lines:?}");
    }

    /// A dev world with the combat tests' dog (entity 1, content 9, home 35, 32) and one player, who says `text`.
    fn with_dog(text: &str) -> Vec<String> {
        use super::super::combat_tests::{dog, scene};
        let cfg = super::super::WorldConfig {
            dev: true,
            autosave_ticks: 0,
            ..super::super::WorldConfig::default()
        };
        let mut w = TestWorld::with_scene(cfg, super::super::demo::open_map(), scene(dog()));
        let conn = w.join();
        w.step(1);
        w.send(conn, ClientMessage::Say { text: text.into() });
        w.step(2)
            .into_iter()
            .filter_map(|o| match o.msg {
                ServerMessage::GameMessage { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn inspect_npc_says_what_a_creature_is_and_how_it_fights() {
        let lines = with_dog("::inspect npc 1");
        let all = lines.join("\n");
        assert!(lines[0].starts_with("npc #1 Dog (content 9)"), "{all}");
        for want in [
            "at 35, 32",
            "health 20 of 20",
            "leash 6",
            "sight 0",
            "no target",
        ] {
            assert!(all.contains(want), "missing {want:?} in {all}");
        }
    }

    #[test]
    fn inspect_player_says_where_they_are_and_what_they_are_doing() {
        let me = with_dog("::inspect");
        let id: u32 = me
            .iter()
            .find_map(|l| l.strip_prefix("player #"))
            .and_then(|l| l.split(' ').next())
            .and_then(|n| n.parse().ok())
            .expect("the player's own id");
        let lines = with_dog(&format!("::inspect player {id}"));
        let all = lines.join("\n");
        assert!(lines[0].starts_with(&format!("player #{id} ")), "{all}");
        for want in ["at 32, 32", "run energy", "idle"] {
            assert!(all.contains(want), "missing {want:?} in {all}");
        }
    }

    #[test]
    fn inspect_says_when_there_is_no_such_entity() {
        assert_eq!(with_dog("::inspect npc 99"), ["No npc #99."]);
        assert_eq!(with_dog("::inspect player 99"), ["No player #99."]);
        assert_eq!(
            with_dog("::inspect npc x"),
            ["Usage: ::inspect [x y] | npc <id> | player <id>"]
        );
    }

    #[test]
    fn inspect_takes_a_tile_and_says_when_it_is_not_one() {
        let lines = said(&mut dev(), "::inspect 40 41");
        assert!(lines[0].starts_with("Tile 40, 41, level 0"), "{lines:?}");
        let lines = said(&mut dev(), "::inspect x");
        assert_eq!(lines, ["Usage: ::inspect [x y] | npc <id> | player <id>"]);
    }
}
