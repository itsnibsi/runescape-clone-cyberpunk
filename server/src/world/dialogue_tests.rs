//! Conversations, run against the shipped content and map so that ids and positions are the real ones.
#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals, slot indices and tick constants"
)]

use super::player::ConnId;
use super::scene::Scene;
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, ScriptSource, read_sources};
use shared::content::Content;
use shared::coords::TileCoord;
use shared::protocol::{ClientMessage, ServerMessage, UseTarget};
use std::path::PathBuf;

fn by_mara() -> TileCoord {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let map = shared::map::load_maps(&root, &content.defs).ok().unwrap();
    crate::find::beside(&map, "npc.dockhand_mara").unwrap()
}

#[derive(Debug, PartialEq)]
enum Heard {
    Say(u16, String),
    Options(u16, Vec<String>),
    Closed,
}

struct Town {
    w: TestWorld,
    content: Content,
    scene: Scene,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content")
}

impl Town {
    /// The shipped town running `sources`, or the shipped scripts.
    fn new(sources: Option<&str>) -> Town {
        let content = Content::load(&root()).unwrap();
        let map = shared::map::load_maps(&root(), &content.defs).ok().unwrap();
        let scene = Scene::new(&content, &map);
        let sources = match sources {
            Some(code) => vec![ScriptSource {
                name: "test.luau".into(),
                code: code.into(),
            }],
            None => read_sources(&root()).unwrap(),
        };
        let host = ScriptHost::load(&sources, &content).unwrap();
        let cfg = WorldConfig {
            dev: true,
            autosave_ticks: 0,
            spawn: by_mara(),
            ..WorldConfig::default()
        };
        let mut w = TestWorld::with_scene(cfg, map.collision, scene.clone());
        w.world.set_scripts(host);
        Town { w, content, scene }
    }

    fn id(&self, key: &str) -> u32 {
        self.content.ids.id(key).unwrap()
    }

    fn npc(&self, name: &str) -> u32 {
        let at = self.scene.npcs.iter().position(|n| n.name == name);
        at.unwrap() as u32 + 1
    }

    fn join(&mut self) -> ConnId {
        let c = self.w.join();
        self.w.step(1);
        c
    }

    fn command(&mut self, c: ConnId, text: &str) {
        self.w.send(c, ClientMessage::Say { text: text.into() });
        self.w.step(1);
    }

    fn talk(&mut self, c: ConnId) -> Vec<Heard> {
        let entity = self.npc("Mara");
        self.send(
            c,
            ClientMessage::InteractNpc {
                entity,
                option: 0,
                run: false,
            },
        )
    }

    fn send(&mut self, c: ConnId, msg: ClientMessage) -> Vec<Heard> {
        self.w.send(c, msg);
        heard(&self.w.step(2), c)
    }

    /// Continue past the line just heard.
    fn on(&mut self, c: ConnId, last: &[Heard]) -> Vec<Heard> {
        let seq = seq(last);
        self.send(c, ClientMessage::DialogueContinue { seq })
    }

    fn pick(&mut self, c: ConnId, last: &[Heard], option: u8) -> Vec<Heard> {
        let seq = seq(last);
        self.send(c, ClientMessage::DialogueChoose { seq, option })
    }

    fn var(&self, c: ConnId, key: &str) -> i32 {
        let id = self.id(key);
        let vars = self.w.world.vars(self.w.world.player_for(c).unwrap());
        vars.iter().find(|v| v.0 == id).map_or(0, |v| v.1)
    }

    fn carries(&self, c: ConnId) -> Vec<(u32, u32)> {
        let items = self.w.world.inventory(self.w.world.player_for(c).unwrap());
        items.iter().map(|s| (s.item, s.count)).collect()
    }
}

fn heard(out: &[Outbound], c: ConnId) -> Vec<Heard> {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match &o.msg {
            ServerMessage::DialogueSay { seq, text, .. } => Some(Heard::Say(*seq, text.clone())),
            ServerMessage::DialogueChoices { seq, options, .. } => Some(Heard::Options(
                *seq,
                options.iter().map(|o| o.text.clone()).collect(),
            )),
            ServerMessage::DialogueClosed => Some(Heard::Closed),
            _ => None,
        })
        .collect()
}

fn seq(heard: &[Heard]) -> u16 {
    match heard.last() {
        Some(Heard::Say(seq, _) | Heard::Options(seq, _)) => *seq,
        other => panic!("nothing to answer: {other:?}"),
    }
}

#[track_caller]
fn assert_line(heard: &[Heard], line: &str) {
    match heard {
        [Heard::Say(_, text)] => assert_eq!(text, line),
        other => panic!("expected {line:?}, got {other:?}"),
    }
}

#[track_caller]
fn assert_options(heard: &[Heard], expected: &[&str]) {
    match heard {
        [Heard::Options(_, options)] => assert_eq!(options, expected),
        other => panic!("expected {expected:?}, got {other:?}"),
    }
}

const OPENING: [&str; 3] = ["Forty-one what?", "Need a hand?", "I'll leave you to it."];
const QUESTION: &str = "Ostrik wants to hear forty-two. You're passing. What's the number?";

#[test]
fn the_errand_from_start_to_remembered_end() {
    for (answer, reply, later) in [
        (
            0,
            "Good. Somebody should.",
            "Forty-one. Ostrik's stopped asking me.",
        ),
        (
            1,
            "Hm. Ostrik will sleep, at least.",
            "Forty-one. Ostrik says forty-two. I let it stand.",
        ),
    ] {
        let mut t = Town::new(None);
        let c = t.join();
        let h = t.talk(c);
        assert_line(&h, "Forty-one. It was forty-one yesterday.");
        let h = t.on(c, &h);
        assert_options(&h, &OPENING);
        let h = t.pick(c, &h, 0);
        assert_line(&h, "Crates. Paid for. Not collected.");
        let h = t.on(c, &h);
        assert_options(&h, &OPENING);
        let h = t.pick(c, &h, 1);
        assert_line(&h, "Bottom one's sitting in a puddle. Find me a plank.");
        assert_eq!(t.on(c, &h), [Heard::Closed]);
        assert_eq!(t.var(c, "var.mara_errand"), 1);

        let h = t.talk(c);
        assert_line(&h, "A plank. Long, flat, not already under something.");
        t.on(c, &h);
        assert_eq!(t.carries(c), []);

        t.command(c, "::item plank");
        t.w.world.drain_saves();
        let h = t.talk(c);
        assert_line(&h, "There. Paid, against the cargo. Like the rest of us.");
        assert_eq!(t.carries(c), [(t.id("item.scrip"), 10)]);
        let saves = t.w.world.drain_saves();
        let audit: Vec<(u32, i64, &str)> = saves
            .iter()
            .flat_map(|s| &s.audit)
            .map(|a| (a.item, a.count, a.reason))
            .collect();
        let (plank, scrip) = (t.id("item.plank"), t.id("item.scrip"));
        assert_eq!(audit, [(plank, -1, "script"), (scrip, 10, "script")]);
        assert_eq!(
            saves.last().unwrap().snapshot().vars,
            [(t.id("var.mara_errand"), 2)]
        );
        let h = t.on(c, &h);
        assert_line(&h, QUESTION);
        let h = t.on(c, &h);
        assert_options(&h, &["Forty-one.", "Forty-two."]);
        let h = t.pick(c, &h, answer);
        assert_line(&h, reply);
        t.on(c, &h);
        assert_eq!(t.var(c, "var.mara_errand"), 3);

        // Logged out and back in, Mara still knows.
        t.w.world.drain_saves();
        t.w.leave(c);
        t.w.step(1);
        let saved =
            t.w.world
                .drain_saves()
                .pop()
                .unwrap()
                .snapshot
                .unwrap()
                .vars;
        let c = t.w.join_with_vars(&saved);
        t.w.step(1);
        assert_line(&t.talk(c), later);
    }
}

#[test]
fn walking_away_drops_the_conversation_and_the_question_comes_back() {
    let mut t = Town::new(None);
    let c = t.join();
    t.command(c, "::var mara_errand 2");
    let h = t.talk(c);
    assert_line(&h, QUESTION);
    let old = seq(&h);
    let start = by_mara();
    let walk = ClientMessage::WalkTo {
        x: start.x + 2,
        y: start.y,
        run: false,
    };
    assert_eq!(t.send(c, walk), [Heard::Closed]);
    assert_eq!(t.send(c, ClientMessage::DialogueContinue { seq: old }), []);
    t.w.beats(4);
    // Two tiles off now, so there is some walking before Mara answers.
    let mut h = t.talk(c);
    h.extend(heard(&t.w.beats(4), c));
    assert_line(&h, QUESTION);
}

#[test]
fn talking_again_mid_conversation_leaves_the_new_one_open() {
    let mut t = Town::new(None);
    let c = t.join();
    t.talk(c);
    let h = t.talk(c);
    assert!(
        matches!(h.as_slice(), [Heard::Closed, Heard::Say(..)]),
        "{h:?}"
    );
}

#[test]
fn only_the_awaited_answer_moves_things_on() {
    let mut t = Town::new(None);
    let c = t.join();
    let h = t.talk(c);
    let line = seq(&h);
    let wrong = line.wrapping_add(1);
    assert_eq!(
        t.send(c, ClientMessage::DialogueContinue { seq: wrong }),
        []
    );
    let choose = |seq, option| ClientMessage::DialogueChoose { seq, option };
    assert_eq!(t.send(c, choose(line, 0)), [], "a line is not a choice");
    // Space held down: the same continue twice advances once.
    t.w.send(c, ClientMessage::DialogueContinue { seq: line });
    let h = t.send(c, ClientMessage::DialogueContinue { seq: line });
    assert_options(&h, &OPENING);
    assert_eq!(t.send(c, ClientMessage::DialogueContinue { seq: line }), []);
    let choices = seq(&h);
    assert_eq!(
        t.send(c, ClientMessage::DialogueContinue { seq: choices }),
        []
    );
    assert_eq!(t.send(c, choose(choices, 3)), [], "there are three");
    // The first choice stands.
    t.w.send(c, choose(choices, 2));
    assert_line(&t.send(c, choose(choices, 1)), "Most do.");
}

#[test]
fn closing_it_ends_it() {
    let mut t = Town::new(None);
    let c = t.join();
    let h = t.talk(c);
    assert_eq!(t.send(c, ClientMessage::DialogueClose), []);
    assert_eq!(t.on(c, &h), []);
}

#[test]
fn each_player_has_their_own_conversation() {
    let mut t = Town::new(None);
    let a = t.join();
    let b = t.join();
    let first = t.talk(a);
    let other = t.talk(b);
    assert_ne!(seq(&first), seq(&other));
    assert_eq!(
        t.send(b, ClientMessage::DialogueContinue { seq: seq(&first) }),
        []
    );
    assert_options(&t.on(a, &first), &OPENING);
    assert_options(&t.on(b, &other), &OPENING);
    t.w.leave(a);
    t.w.step(1);
    assert!(t.w.world.talks.len() == 1);
}

#[test]
fn a_failing_script_closes_the_window_and_can_be_started_again() {
    let mut t = Town::new(Some(
        "on_npc('npc.dockhand_mara', 'Talk to', function() say('one') error('broke') end)",
    ));
    let c = t.join();
    for _ in 0..2 {
        let h = t.talk(c);
        assert_line(&h, "one");
        assert_eq!(t.on(c, &h), [Heard::Closed]);
    }
}

#[test]
fn a_script_that_never_stops_asking_is_ended() {
    let mut t = Town::new(Some(
        "on_npc('npc.dockhand_mara', 'Talk to', function() while true do has('item.plank') end end)",
    ));
    let c = t.join();
    assert_eq!(t.talk(c), [Heard::Closed]);
}

#[test]
fn an_exchange_happens_whole_or_not_at_all() {
    let mut t = Town::new(Some(
        r#"on_npc('npc.dockhand_mara', 'Talk to', function()
            local short = exchange{ take = { ['item.plank'] = 2 }, give = { ['item.scrip'] = 1 } }
            local full = exchange{ give = { ['item.hard_hat'] = 1 } }
            say(tostring(short) .. " " .. tostring(full))
        end)"#,
    ));
    let c = t.join();
    t.command(c, "::item plank");
    t.command(c, "::item rag 28");
    let before = t.carries(c);
    assert_eq!(before.len(), 28);
    t.w.world.drain_saves();
    assert_line(&t.talk(c), "false false");
    assert_eq!(t.carries(c), before);
    assert!(t.w.world.drain_saves().is_empty());
}

#[test]
fn using_an_item_on_a_scripted_person_does_nothing_special() {
    let mut t = Town::new(None);
    let c = t.join();
    t.command(c, "::item rag");
    let on = UseTarget::Npc(t.npc("Mara"));
    t.w.send(
        c,
        ClientMessage::UseItem {
            slot: 0,
            on,
            run: false,
        },
    );
    let out = t.w.step(2);
    assert_eq!(heard(&out, c), []);
    assert!(out.iter().any(|o| matches!(&o.msg,
        ServerMessage::GameMessage { text, .. } if text == "Nothing interesting happens.")));
}

#[test]
fn someone_being_talked_to_stays_put() {
    let mut t = Town::new(Some(
        "on_npc('npc.hauler', 'Talk to', function() say('Later.') end)",
    ));
    let hauler = t.npc("Hauler");
    let from = t.scene.npcs[hauler as usize - 1].pos;
    let c = t.w.join_as("Near", TileCoord::new(from.x, from.y - 1, 0));
    t.w.step(1);
    t.w.send(
        c,
        ClientMessage::InteractNpc {
            entity: hauler,
            option: 0,
            run: false,
        },
    );
    assert_line(&heard(&t.w.beats(10), c), "Later.");
    let at = t.w.world.npcs[&hauler].pos;
    t.w.beats(60);
    assert_eq!(t.w.world.npcs[&hauler].pos, at);
}

#[test]
fn the_same_conversation_leaves_the_same_world() {
    let run = || {
        let mut t = Town::new(None);
        let c = t.join();
        let h = t.talk(c);
        let mid = t.w.digest();
        let h = t.on(c, &h);
        t.pick(c, &h, 1);
        (mid, t.w.digest())
    };
    let (mid, end) = run();
    assert_eq!((mid, end), run());
    assert_ne!(mid, end);
}

fn messages(out: &[Outbound]) -> Vec<String> {
    out.iter()
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn new_scripts_wait_for_open_conversations_and_broken_ones_leave_the_old_running() {
    let mut t = Town::new(None);
    let c = t.join();
    t.talk(c);

    t.w.world.reload(Err(vec!["a.luau: oh".into()]));
    let out = t.w.step(1);
    assert_eq!(heard(&out, c), []);
    assert_eq!(messages(&out), ["Scripts not reloaded: a.luau: oh"]);
    assert_eq!(t.w.world.talks.len(), 1);

    let source = ScriptSource {
        name: "new.luau".into(),
        code: "on_npc('npc.dockhand_mara', 'Talk to', function() say('new') end)".into(),
    };
    let host = ScriptHost::load(&[source], &t.content);
    t.w.world.reload(host);
    // The conversation is not touched, and the new scripts are held back.
    let out = t.w.step(1);
    assert_eq!(heard(&out, c), []);
    assert_eq!(
        messages(&out),
        ["Scripts reload when open conversations end."]
    );
    assert_eq!(t.w.world.talks.len(), 1);

    // The swap follows once no conversation is open.
    let open = *t.w.world.talks.keys().next().unwrap();
    t.w.world.end_talk(open, "moved");
    let out = t.w.step(1);
    assert_eq!(messages(&out), ["Scripts reloaded."]);
    assert_line(&t.talk(c), "new");
}

#[test]
fn a_newer_reload_replaces_one_still_waiting() {
    let mut t = Town::new(None);
    let c = t.join();
    t.talk(c);
    let load = |text: &str| {
        let code = format!("on_npc('npc.dockhand_mara', 'Talk to', function() say('{text}') end)");
        ScriptHost::load(
            &[ScriptSource {
                name: "n.luau".into(),
                code,
            }],
            &t.content,
        )
    };
    let (one, two) = (load("one"), load("two"));
    t.w.world.reload(one);
    t.w.world.reload(two);
    let open = *t.w.world.talks.keys().next().unwrap();
    t.w.world.end_talk(open, "moved");
    t.w.step(1);
    assert_line(&t.talk(c), "two");
}

#[test]
fn only_a_dev_server_takes_the_reload_command() {
    let mut t = Town::new(None);
    let c = t.join();
    assert!(!t.w.world.take_reload_request());
    t.command(c, "::reload");
    assert!(t.w.world.take_reload_request());
    assert!(!t.w.world.take_reload_request());

    let mut w = TestWorld::new();
    let c = w.join();
    w.step(1);
    w.send(
        c,
        ClientMessage::Say {
            text: "::reload".into(),
        },
    );
    w.step(1);
    assert!(!w.world.take_reload_request());
}

#[test]
fn dr_lask_sells_fits_charges_and_takes_out_the_brace() {
    let mut t = Town::new(None);
    let c = t.join();
    let medic = t.npc("Dr. Lask");
    let at = t.scene.npcs[medic as usize - 1].pos;
    t.command(c, &format!("::tele {} {}", at.x, at.y - 1));
    let talk = |t: &mut Town| {
        t.w.send(
            c,
            ClientMessage::InteractNpc {
                entity: medic,
                option: 0,
                run: false,
            },
        );
        let mut h = heard(&t.w.beats(4), c);
        // Talking again ends whatever was still open.
        h.retain(|line| *line != Heard::Closed);
        assert!(!h.is_empty(), "Dr. Lask said nothing");
        h
    };
    let brace = t.id("item.grip_brace");
    let scrip = t.id("item.scrip");
    let player = |t: &Town| t.w.world.player_for(c).unwrap();
    let fitted = |t: &Town| t.w.world.players[&player(t)].implants.items().len();

    // Not enough money: nothing changes.
    let h = talk(&mut t);
    let h = t.on(c, &h);
    assert_options(&h, &["Fit me. (250 scrip)", "Not today."]);
    let h = t.pick(c, &h, 0);
    t.on(c, &h);
    assert_eq!((fitted(&t), t.carries(c)), (0, Vec::new()));

    t.command(c, "::item scrip 300");
    let h = talk(&mut t);
    let h = t.on(c, &h);
    let mut h = t.pick(c, &h, 0);
    while h != [Heard::Closed] {
        h = t.on(c, &h);
    }
    assert_eq!(fitted(&t), 1);
    assert_eq!(t.carries(c), [(scrip, 50)]);

    // Spent charge is bought back.
    let id = player(&t);
    t.w.world.players.get_mut(&id).unwrap().charge = 40;
    let h = talk(&mut t);
    assert_options(
        &h,
        &[
            "Charge the brace. (40 scrip)",
            "Take it out.",
            "Never mind.",
        ],
    );
    t.pick(c, &h, 0);
    assert_eq!(t.w.world.players[&id].charge, 100);
    assert_eq!(t.carries(c), [(scrip, 10)]);

    // Out it comes, and fitting it again is free.
    let h = talk(&mut t);
    t.pick(c, &h, 1);
    assert_eq!(fitted(&t), 0);
    assert!(t.carries(c).contains(&(brace, 1)));
    let h = talk(&mut t);
    assert_options(&h, &["Fit the brace.", "Never mind."]);
    t.pick(c, &h, 0);
    assert_eq!(fitted(&t), 1);
}

const LOCKED_SCRIPT: &str = r#"on_npc('npc.dockhand_mara', 'Talk to', function()
    local pick = options("Open", { text = "Shut", locked = "Needs a key." }, "Wait")
    say("picked " .. pick)
end)"#;

fn locked_flags(out: &[Outbound], c: ConnId) -> Vec<Option<String>> {
    let sent: Vec<_> = out
        .iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match &o.msg {
            ServerMessage::DialogueChoices { options, .. } => Some(options),
            _ => None,
        })
        .collect();
    assert_eq!(sent.len(), 1, "{sent:?}");
    sent[0].iter().map(|o| o.locked.clone()).collect()
}

#[test]
fn a_locked_option_is_shown_with_its_reason() {
    let mut t = Town::new(Some(LOCKED_SCRIPT));
    let c = t.join();
    let entity = t.npc("Mara");
    t.w.send(
        c,
        ClientMessage::InteractNpc {
            entity,
            option: 0,
            run: false,
        },
    );
    let out = t.w.step(2);
    assert_eq!(
        locked_flags(&out, c),
        [None, Some("Needs a key.".to_string()), None]
    );
    assert_options(&heard(&out, c), &["Open", "Shut", "Wait"]);
}

#[test]
fn a_locked_option_cannot_be_chosen_and_the_others_keep_their_numbers() {
    let mut t = Town::new(Some(LOCKED_SCRIPT));
    let c = t.join();
    let h = t.talk(c);
    // Even a client that sends it is ignored, and the conversation stays where it was.
    assert_eq!(t.pick(c, &h, 1), []);
    assert_line(&t.pick(c, &h, 2), "picked 3");
}

#[test]
fn a_refused_choice_does_not_use_up_the_answer() {
    let mut t = Town::new(Some(LOCKED_SCRIPT));
    let c = t.join();
    let h = t.talk(c);
    t.w.send(
        c,
        ClientMessage::DialogueChoose {
            seq: seq(&h),
            option: 1,
        },
    );
    assert_line(&t.pick(c, &h, 0), "picked 1");
}

#[test]
fn being_knocked_out_or_moved_ends_the_conversation() {
    for command in ["::die", "::tele 33 25"] {
        let mut t = Town::new(Some(
            r#"on_npc("npc.dockhand_mara", "Talk to", function()
                say("Wait for it.")
                exchange({ give = { ["item.plank"] = 1 } })
            end)"#,
        ));
        let c = t.join();
        let line = t.talk(c);
        assert_line(&line, "Wait for it.");
        t.w.send(
            c,
            ClientMessage::Say {
                text: command.into(),
            },
        );
        let out = heard(&t.w.step(2), c);
        assert!(
            out.contains(&Heard::Closed),
            "{command}: the window is closed"
        );
        t.on(c, &line);
        assert!(
            t.carries(c).is_empty(),
            "{command}: nobody pays from across town"
        );
    }
}

#[test]
fn the_service_tag_is_not_handed_out_twice_by_banking_it() {
    let mut t = Town::new(Some(
        r#"on_npc("npc.dockhand_mara", "Talk to", function()
            if owns("item.service_tag") then
                say("You have it.")
            else
                exchange({ give = { ["item.service_tag"] = 1 } })
                say("Here.")
            end
        end)"#,
    ));
    let c = t.join();
    let first = t.talk(c);
    assert_line(&first, "Here.");
    t.on(c, &first);
    let id = t.w.world.player_for(c).unwrap();
    let tag = t.id("item.service_tag");
    let player = t.w.world.players.get_mut(&id).unwrap();
    player.inventory.take(0);
    assert!(player.bank.add(tag, 1, true));
    let again = t.talk(c);
    assert_line(&again, "You have it.");
}

/// A script that pauses ten ticks between two lines (`wait_ticks`, ADR 0032).
const PAUSES: &str = "on_npc('npc.dockhand_mara', 'Talk to', function()
    message('one')
    wait_ticks(10)
    message('two')
    say('done')
end)";

fn touch_mara(t: &mut Town, c: ConnId) -> Vec<Outbound> {
    let entity = t.npc("Mara");
    t.w.send(
        c,
        ClientMessage::InteractNpc {
            entity,
            option: 0,
            run: false,
        },
    );
    t.w.step(1)
}

#[test]
fn wait_ticks_pauses_a_script_for_that_many_ticks_and_then_goes_on() {
    let mut t = Town::new(Some(PAUSES));
    let c = t.join();
    let first = touch_mara(&mut t, c);
    assert_eq!(messages(&first), ["one"]);
    let during = t.w.step(8);
    assert_eq!(messages(&during), [] as [String; 0]);
    assert_eq!(heard(&during, c), []);
    let after = t.w.step(4);
    assert_eq!(messages(&after), ["two"]);
    assert_eq!(heard(&after, c).len(), 1, "then the line is said");
}

#[test]
fn closing_the_window_during_a_wait_ends_the_script() {
    let mut t = Town::new(Some(PAUSES));
    let c = t.join();
    touch_mara(&mut t, c);
    t.w.send(c, ClientMessage::DialogueClose);
    let later = t.w.step(20);
    assert_eq!(messages(&later), [] as [String; 0]);
}

#[test]
fn walking_away_during_a_wait_ends_the_script() {
    let mut t = Town::new(Some(PAUSES));
    let c = t.join();
    touch_mara(&mut t, c);
    let start = by_mara();
    t.w.send(
        c,
        ClientMessage::WalkTo {
            x: start.x + 2,
            y: start.y,
            run: false,
        },
    );
    let later = t.w.step(20);
    assert_eq!(messages(&later), [] as [String; 0]);
}

#[test]
fn a_wait_must_be_a_whole_number_of_ticks_from_one_to_the_cap() {
    for bad in ["0", "-3", "1.5", "601", "'soon'"] {
        let code = format!(
            "on_npc('npc.dockhand_mara', 'Talk to', function() message('x') wait_ticks({bad}) message('y') end)"
        );
        let mut t = Town::new(Some(&code));
        let c = t.join();
        let out = touch_mara(&mut t, c);
        assert_eq!(messages(&out), ["x"], "{bad}");
        let later = t.w.step(20);
        assert_eq!(
            messages(&later),
            [] as [String; 0],
            "{bad} must end the script"
        );
    }
}

#[test]
fn the_world_with_a_waiting_script_replays_the_same() {
    let run = || {
        let mut t = Town::new(Some(PAUSES));
        let c = t.join();
        touch_mara(&mut t, c);
        t.w.step(5);
        t.w.world.digest()
    };
    assert_eq!(run(), run());
}

#[test]
fn a_script_can_exchange_with_the_bank_and_look_in_it() {
    let mut t = Town::new(Some(
        r#"on_npc('npc.dockhand_mara', 'Talk to', function()
            local put = exchange{ give = { ['item.plank'] = 3 }, container = 'container.bank' }
            local banked = has('item.plank', 3, 'container.bank')
            local carried = has('item.plank')
            local worn = has('item.plank', 1, 'container.equipment')
            say(tostring(put) .. " " .. tostring(banked) .. " " .. tostring(carried) .. " " .. tostring(worn))
        end)"#,
    ));
    let c = t.join();
    t.w.world.drain_saves();
    assert_line(&t.talk(c), "true true false false");
    assert!(
        t.carries(c).is_empty(),
        "the plank went to the bank, not the pack"
    );
    let saves = t.w.world.drain_saves();
    let bank = &saves.last().unwrap().snapshot().bank;
    assert_eq!(bank.iter().map(|s| s.count).sum::<u32>(), 3);
    let audited: i64 = saves.iter().flat_map(|s| &s.audit).map(|a| a.count).sum();
    assert_eq!(audited, 3, "an item that appears is in the audit log");
}

// ---- cut 2: `interrupt` and the per-tick script budget (ADR 0032) ----

/// `PAUSES` plus a handler that says why it was stopped.
const WATCHED: &str = "on_npc('npc.dockhand_mara', 'Talk to', function()
    message('one')
    wait_ticks(10)
    message('two')
end)
on_event('interrupt', function(e)
    message('stopped ' .. e.reason .. ' ' .. e.key)
end)";

#[test]
fn walking_away_runs_the_interrupt_handler_with_the_reason() {
    let mut t = Town::new(Some(WATCHED));
    let c = t.join();
    touch_mara(&mut t, c);
    let start = by_mara();
    t.w.send(
        c,
        ClientMessage::WalkTo {
            x: start.x + 2,
            y: start.y,
            run: false,
        },
    );
    let later = t.w.step(20);
    assert_eq!(
        messages(&later),
        ["stopped moved npc:npc.dockhand_mara:Talk to"]
    );
}

#[test]
fn closing_the_window_runs_the_interrupt_handler_once() {
    let mut t = Town::new(Some(WATCHED));
    let c = t.join();
    touch_mara(&mut t, c);
    t.w.send(c, ClientMessage::DialogueClose);
    let later = t.w.step(20);
    assert_eq!(
        messages(&later),
        ["stopped closed npc:npc.dockhand_mara:Talk to"]
    );
}

#[test]
fn a_script_that_finished_is_not_interrupted() {
    let code = "on_npc('npc.dockhand_mara', 'Talk to', function() message('hi') end)
on_event('interrupt', function(e) message('stopped') end)";
    let mut t = Town::new(Some(code));
    let c = t.join();
    assert_eq!(messages(&touch_mara(&mut t, c)), ["hi"]);
    t.w.send(c, ClientMessage::DialogueClose);
    assert_eq!(messages(&t.w.step(5)), [] as [String; 0]);
}

#[test]
fn an_interrupt_handler_that_waits_is_ended_and_the_world_goes_on() {
    let code = "on_npc('npc.dockhand_mara', 'Talk to', function() wait_ticks(10) end)
on_event('interrupt', function(e) message('a') wait_ticks(3) message('b') end)";
    let mut t = Town::new(Some(code));
    let c = t.join();
    touch_mara(&mut t, c);
    t.w.send(c, ClientMessage::DialogueClose);
    assert_eq!(messages(&t.w.step(10)), ["a"]);
}

#[test]
fn two_waiters_due_in_one_tick_with_no_budget_left_run_on_consecutive_ticks() {
    let mut t = Town::new(Some(PAUSES));
    let (a, b) = (t.join(), t.join());
    t.w.world.set_script_budget(0);
    let entity = t.npc("Mara");
    let touch = ClientMessage::InteractNpc {
        entity,
        option: 0,
        run: false,
    };
    t.w.send(a, touch.clone());
    t.w.send(b, touch);
    t.w.step(1);
    let mut per_tick = Vec::new();
    for _ in 0..16 {
        let out = t.w.step(1);
        per_tick.push(messages(&out).iter().filter(|m| *m == "two").count());
    }
    assert_eq!(per_tick.iter().sum::<usize>(), 2, "{per_tick:?}");
    assert!(per_tick.iter().all(|&n| n <= 1), "{per_tick:?}");
    assert!(t.w.world.script_deferred() >= 1);
}

#[test]
fn a_conversation_can_roll_dice_and_read_hit_points_and_heal() {
    let code = "on_npc('npc.dockhand_mara', 'Talk to', function(event)
    local roll = random(6)
    message(tostring(roll >= 1 and roll <= 6))
    message('hp ' .. hp.get(event.actor) .. '/' .. hp.max(event.actor))
    message('hurt ' .. hp.strike(event.actor, 15))
    message('healed ' .. hp.heal(event.actor, 100))
end)";
    let mut t = Town::new(Some(code));
    let c = t.join();
    let out = touch_mara(&mut t, c);
    assert_eq!(
        messages(&out),
        ["true", "hp 100/100", "hurt 15", "healed 15"],
        "any script may use the verbs on creatures"
    );
}

/// A tram carries you off: the conversation you left ends, so its answers cannot be given from down the line.
#[test]
fn riding_off_ends_the_conversation() {
    let mut t = Town::new(None);
    let c = t.join();
    t.talk(c);
    let at = by_mara();
    let far = at.x + 3;
    for (object, x) in [(1, at.x), (2, far)] {
        t.w.world.stops.push(scene::LineStop {
            object,
            board: (x, at.y, 0),
            rail: (x, at.y, 0),
            name: 0,
        });
    }
    t.w.world.stop_names = vec!["Away".into()];
    for x in at.x..=far {
        t.w.world.rails.insert((x, at.y, 0));
    }
    let id = t.w.world.player_for(c).unwrap();
    t.w.world
        .players
        .get_mut(&id)
        .unwrap()
        .known_stops
        .insert(2);
    let h = t.send(c, ClientMessage::Ride { stop: 2 });
    assert!(t.w.world.is_riding(id));
    assert_eq!(h, [Heard::Closed]);
    assert!(t.w.world.talks.is_empty());
}
