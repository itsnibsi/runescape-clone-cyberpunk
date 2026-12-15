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
        let at = match (words.next(), words.next()) {
            (None, _) => Some(player.pos),
            (Some(x), Some(y)) => x
                .parse()
                .ok()
                .zip(y.parse().ok())
                .map(|(x, y)| TileCoord::new(x, y, player.pos.plane)),
            _ => None,
        };
        let Some(at) = at else {
            return tell(player, "Usage: ::inspect [x y]", out);
        };
        for line in self.describe_tile(at) {
            tell(player, line, out);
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

    #[test]
    fn inspect_takes_a_tile_and_says_when_it_is_not_one() {
        let lines = said(&mut dev(), "::inspect 40 41");
        assert!(lines[0].starts_with("Tile 40, 41, level 0"), "{lines:?}");
        let lines = said(&mut dev(), "::inspect x");
        assert_eq!(lines, ["Usage: ::inspect [x y]"]);
    }
}
