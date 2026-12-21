//! The level crossing quest (`scripts/server/quests/crossing.luau`), run against the shipped content, scripts
//! and map.
#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]

use super::player::ConnId;
use super::scene::Scene;
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, read_sources};
use shared::content::Content;
use shared::protocol::{ClientMessage, ServerMessage};
use std::path::PathBuf;

const STATE: &str = "var.crossing";

struct Estate {
    w: TestWorld,
    content: Content,
    scene: Scene,
}

fn estate(spawn: TileCoord) -> Estate {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
    let scene = Scene::new(&content, &map);
    let host = ScriptHost::load(&read_sources(&root).unwrap(), &content).unwrap();
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        spawn,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, map.collision, scene.clone());
    w.world.set_scripts(host);
    Estate { w, content, scene }
}

/// Beside Marjorie, and upstairs in front of a filing cabinet.
fn by_marjorie() -> TileCoord {
    TileCoord::new(476, 17, 0)
}

fn in_the_archive() -> TileCoord {
    TileCoord::new(478, 10, 1)
}

impl Estate {
    fn id(&self, key: &str) -> u32 {
        self.content.ids.id(key).unwrap()
    }

    /// Send and collect every line, notice and offered choice until things settle.
    fn send(&mut self, c: ConnId, msg: ClientMessage) -> Vec<ServerMessage> {
        self.w.send(c, msg);
        let out = self.w.step(12);
        out.into_iter()
            .filter(|o| o.conn == c)
            .map(|o| o.msg)
            .collect()
    }

    /// Talk to Marjorie, continuing past lines and answering each choice with the next of `picks`. Returns the lines.
    fn talk(&mut self, c: ConnId, picks: &[u8]) -> Vec<String> {
        self.talk_to("Marjorie", c, picks)
    }

    /// The same with any NPC, by name.
    fn talk_to(&mut self, name: &str, c: ConnId, picks: &[u8]) -> Vec<String> {
        let entity = self.scene.npcs.iter().position(|n| n.name == name);
        let mut picks = picks.iter();
        let mut lines = Vec::new();
        let mut next = ClientMessage::InteractNpc {
            entity: entity.unwrap() as u32 + 1,
            option: 0,
            run: false,
        };
        loop {
            let heard = self.send(c, next);
            let answer = heard.iter().rev().find_map(|m| match m {
                ServerMessage::DialogueSay { seq, text, .. } => {
                    lines.push(text.clone());
                    Some(ClientMessage::DialogueContinue { seq: *seq })
                }
                ServerMessage::DialogueChoices { seq, .. } => Some(ClientMessage::DialogueChoose {
                    seq: *seq,
                    option: *picks.next().expect("an unexpected choice"),
                }),
                _ => None,
            });
            match answer {
                Some(answer) => next = answer,
                None => break,
            }
        }
        assert_eq!(picks.next(), None, "a choice was never offered: {lines:?}");
        lines
    }

    fn search(&mut self, c: ConnId) {
        let object = self.id("object.filing_cabinet");
        self.send(
            c,
            ClientMessage::InteractObject {
                object,
                x: 478,
                y: 11,
                option: 0,
                run: false,
            },
        );
    }

    fn set_state(&mut self, c: ConnId, var: u32, value: i32) {
        let player = self.w.world.player_for(c).unwrap();
        self.w.world.set_var(player, var, value, 0);
    }

    fn state(&self, c: ConnId) -> i32 {
        let id = self.id(STATE);
        let vars = self.w.world.vars(self.w.world.player_for(c).unwrap());
        vars.iter().find(|v| v.0 == id).map_or(0, |v| v.1)
    }

    fn count(&self, c: ConnId, key: &str) -> u32 {
        let id = self.id(key);
        let items = self.w.world.inventory(self.w.world.player_for(c).unwrap());
        items.iter().filter(|s| s.item == id).map(|s| s.count).sum()
    }
}

#[test]
fn appealing_the_notice_opens_the_appeal() {
    let mut e = estate(by_marjorie());
    let c = e.w.join();
    e.w.step(1);
    // The answer is the second option; options count from the protocol's base.
    e.talk(c, &[1]);
    assert_eq!(e.state(c), 2);
    assert_eq!(e.count(c, "item.violation_notice"), 1);
}

#[test]
fn the_drawer_wants_salvaging_five() {
    for (xp, state) in [(0, 2), (5_000, 3)] {
        let mut e = estate(in_the_archive());
        let var = e.id(STATE);
        let c = e.w.join_with_skills(&[(0, xp)]);
        e.w.step(1);
        e.set_state(c, var, 2);
        e.search(c);
        assert_eq!(e.state(c), state, "with {xp} xp");
    }
}

#[test]
fn the_deed_can_be_handed_over_or_kept() {
    for (pick, state, scrip, deeds) in [(0, 4, 120, 0), (1, 5, 0, 1)] {
        let mut e = estate(by_marjorie());
        let deed = e.id("item.crossing_deed");
        let var = e.id(STATE);
        let c = e.w.join_carrying(by_marjorie(), &[(0, deed, 1)]);
        e.w.step(1);
        e.set_state(c, var, 3);
        e.talk(c, &[pick]);
        assert_eq!(e.state(c), state);
        assert_eq!(e.count(c, "item.scrip"), scrip);
        assert_eq!(e.count(c, "item.crossing_deed"), deeds);
    }
}

#[test]
fn the_client_is_told_of_the_quest_on_arrival_and_as_it_moves() {
    let mut e = estate(by_marjorie());
    let var = e.id(STATE);
    let told = |out: Vec<Outbound>| {
        let vars = out.into_iter().filter_map(|o| match o.msg {
            ServerMessage::Vars { values } => Some(values),
            _ => None,
        });
        vars.flatten().filter(|v| v.0 == var).collect::<Vec<_>>()
    };
    let c = e.w.join();
    assert_eq!(told(e.w.step(2)), [(var, 0)], "on arrival");
    e.set_state(c, var, 2);
    assert_eq!(told(e.w.step(2)), [(var, 2)]);
    assert_eq!(told(e.w.step(5)), [], "only once");
    e.set_state(c, var, 0);
    assert_eq!(
        told(e.w.step(2)),
        [(var, 0)],
        "back to the start is news too"
    );
}

const FABRICATION: u8 = 1;

fn at_the_foreman() -> TileCoord {
    TileCoord::new(275, 40, 0)
}

#[test]
fn the_foreman_pays_for_a_slag_run_and_can_be_asked_again() {
    let mut e = estate(at_the_foreman());
    let steel = e.id("item.scrap_steel");
    let c = e.w.join_carrying(at_the_foreman(), &[(0, steel, 10)]);
    e.w.step(1);
    // Two slag runs (option 0), then "Not today" (option 3).
    e.talk_to("Foreman Odum", c, &[0, 0, 3]);
    assert_eq!(e.count(c, "item.scrap_steel"), 0);
    assert_eq!(e.count(c, "item.scrip"), 60);
}

#[test]
fn the_foreman_wants_all_of_a_job_and_pipe_runs_need_fabrication() {
    let mut e = estate(at_the_foreman());
    let steel = e.id("item.scrap_steel");
    let c = e.w.join_carrying(at_the_foreman(), &[(0, steel, 4)]);
    e.w.step(1);
    e.talk_to("Foreman Odum", c, &[0, 3]);
    assert_eq!(e.count(c, "item.scrap_steel"), 4, "four is not five");
    assert_eq!(e.count(c, "item.scrip"), 0);

    let mut e = estate(at_the_foreman());
    let pipe = e.id("item.pipe_length");
    let c = e.w.join_carrying(at_the_foreman(), &[(0, pipe, 3)]);
    e.w.step(1);
    // The pipe run is locked at Fabrication 1, so it cannot be picked; "Not today" still can.
    e.talk_to("Foreman Odum", c, &[3]);
    assert_eq!(e.count(c, "item.pipe_length"), 3);

    let mut e = estate(at_the_foreman());
    let pipe = e.id("item.pipe_length");
    let c =
        e.w.join_carrying_with_skills(at_the_foreman(), &[(0, pipe, 3)], &[(FABRICATION, 5_000)]);
    e.w.step(1);
    e.talk_to("Foreman Odum", c, &[2, 3]);
    assert_eq!(e.count(c, "item.pipe_length"), 0);
    assert_eq!(e.count(c, "item.scrip"), 66);
}

fn by_the_hostess() -> TileCoord {
    TileCoord::new(493, 18, 0)
}

fn by_gus() -> TileCoord {
    TileCoord::new(477, 31, 0)
}

#[test]
fn the_model_home_runs_from_gus_to_the_hostess_and_back() {
    let var = "var.model_home";
    let mut e = estate(by_gus());
    let c =
        e.w.join_carrying_with_skills(by_gus(), &[], &[(FABRICATION, 5_000)]);
    e.w.step(1);
    let id = e.id(var);
    let state = |e: &Estate| {
        let vars = e.w.world.vars(e.w.world.player_for(c).unwrap());
        vars.iter().find(|v| v.0 == id).map_or(0, |v| v.1)
    };
    e.talk_to("Gus", c, &[0]);
    assert_eq!(state(&e), 1);

    // Meet the Hostess, then open her panel (the third choice).
    let player = e.w.world.player_for(c).unwrap();
    e.w.world.teleport(player, by_the_hostess());
    e.w.step(2);
    e.talk_to("Hostess", c, &[2]);
    assert_eq!(state(&e), 3);
    assert_eq!(e.count(c, "item.service_tag"), 1);

    e.w.world.teleport(player, by_gus());
    e.w.step(2);
    e.talk_to("Gus", c, &[0]);
    assert_eq!(state(&e), 4);
    assert_eq!(e.count(c, "item.service_tag"), 0);
    assert_eq!(e.count(c, "item.scrip"), 50);
}
