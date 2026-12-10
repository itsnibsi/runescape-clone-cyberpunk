//! The chat commands the help window lists.

use super::*;
use crate::harness::TestWorld;
use shared::commands::COMMANDS;
use shared::protocol::{ClientMessage, ServerMessage};

#[test]
fn every_listed_command_is_known_to_the_server() {
    for (name, ..) in COMMANDS {
        let cfg = WorldConfig {
            dev: true,
            autosave_ticks: 0,
            ..WorldConfig::default()
        };
        let mut w = TestWorld::with_map(cfg, super::demo::open_map());
        let c = w.join();
        w.step(1);
        w.send(c, ClientMessage::Say { text: name.into() });
        let unknown = w.step(2).iter().any(|o| {
            matches!(&o.msg, ServerMessage::GameMessage { text, .. } if text == "Unknown command.")
        });
        assert!(!unknown, "{name}");
    }
}
