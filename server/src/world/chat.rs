//! What players say: checked as it arrives, delivered once this tick's views are settled.

use super::player::PlayerId;
use super::{Outbound, World};
use shared::chat::{CHAT_GAP_TICKS, clean};
use shared::protocol::ServerMessage;

pub(super) const SLOW_DOWN: &str = "You're talking too fast. That was not sent.";

/// An accepted message waiting for the end of the tick.
pub(super) struct Said {
    speaker: u32,
    name: String,
    text: String,
}

impl World {
    pub(super) fn say(&mut self, id: PlayerId, text: &str, out: &mut Vec<Outbound>) {
        let Some(player) = self.players.get_mut(&id) else {
            return;
        };
        let Some(text) = clean(text) else {
            return;
        };
        if self.tick < player.chat_ready {
            out.push(Outbound {
                conn: player.conn,
                msg: ServerMessage::GameMessage {
                    text: SLOW_DOWN.into(),
                    speaker: None,
                },
            });
            return;
        }
        player.chat_ready = self.tick + CHAT_GAP_TICKS;
        let name = player.name.clone();
        if self.muted(id, out) {
            return;
        }
        self.heard(&name, None, "say", &text);
        self.said.push(Said {
            speaker: id.0,
            name,
            text,
        });
    }

    /// To the speaker and everyone who can see them. Runs after the views, so a client always knows who is talking.
    pub(super) fn stage_chat(&mut self, out: &mut Vec<Outbound>) {
        for said in std::mem::take(&mut self.said) {
            for (id, player) in &self.players {
                if id.0 == said.speaker
                    || player.known.contains(&said.speaker)
                        && !World::is_ignoring(player, &said.name)
                {
                    out.push(Outbound {
                        conn: player.conn,
                        msg: ServerMessage::Chat {
                            speaker: said.speaker,
                            name: said.name.clone(),
                            text: said.text.clone(),
                        },
                    });
                }
            }
        }
    }
}
