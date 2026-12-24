//! Bounty Hunting's contracts (`content/scripts/server/{npcs/fixer,skills/bounty}.luau`), on the shipped content.
use super::gather_tests::texts;
use super::player::{ConnId, PlayerId};
use super::scene::Scene;
use super::*;
use crate::harness::TestWorld;
use crate::persist::snapshot::CharacterSnapshot;
use crate::script::{ScriptHost, read_sources};
use shared::content::Content;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::stats::StatId;
use shared::xp::xp_for_level;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::LazyLock;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content")
}

static CONTENT: LazyLock<Content> = LazyLock::new(|| Content::load(&root()).unwrap());

fn id(key: &str) -> u32 {
    CONTENT.ids.id(key).unwrap()
}

const FIXER: &str = "npc.fixer_halka";
const MARKER: &str = "item.marker";
const SCRIP: &str = "item.scrip";
const STAT: &str = "stat.bounty_hunting";
const CONTRACT: &str = "var.bounty_contract";
const DONE: &str = "var.bounty_done";

/// The table of `shared/contracts.luau`, as the tests read it: level, creature, count, XP a kill, scrip, markers.
const CONTRACTS: [(u8, &str, i32, u32, u32, u32); 5] = [
    (1, "npc.slag_rat", 8, 20, 30, 2),
    (1, "npc.feral_dog", 8, 22, 30, 2),
    (5, "npc.feral_dog", 15, 30, 80, 4),
    (10, "npc.scavenger", 6, 70, 70, 4),
    (15, "npc.yard_shunter", 1, 500, 80, 6),
];

const RATS: i32 = 1;
const DOGS: i32 = 2;

/// The shipped world with only the fixer and what can be hunted left in it, and someone beside the fixer.
struct Hunt {
    w: TestWorld,
    c: ConnId,
    player: PlayerId,
    at: TileCoord,
}

impl Hunt {
    fn new(items: &[(&str, u32)]) -> Self {
        Self::seeded(1, items)
    }

    fn seeded(seed: u64, items: &[(&str, u32)]) -> Self {
        let slots: Vec<(u8, u32, u32)> = (0..)
            .zip(items)
            .map(|(slot, &(key, n))| (slot, id(key), n))
            .collect();
        Self::build(seed, |w, at| w.join_carrying(at, &slots))
    }

    /// The same world with a character as they were saved: what a relog brings back.
    fn saved(snapshot: CharacterSnapshot) -> Self {
        Self::build(1, |w, at| {
            w.join_with("Again", at, |profile| {
                profile.inventory = snapshot.inventory;
                profile.bank = snapshot.bank;
                profile.vars = snapshot.vars;
                profile.skills = snapshot.skills;
            })
        })
    }

    fn build(seed: u64, join: impl FnOnce(&mut TestWorld, TileCoord) -> ConnId) -> Self {
        let map = shared::map::load_maps(&root(), &CONTENT.defs).ok().unwrap();
        let mut scene = Scene::new(&CONTENT, &map);
        let mut kept = vec![id(FIXER)];
        kept.extend(CONTRACTS.iter().map(|c| id(c.1)));
        scene.npcs.retain(|n| kept.contains(&n.npc));
        let cfg = WorldConfig {
            autosave_ticks: 0,
            spawn: map.spawn,
            seed,
            ..WorldConfig::default()
        };
        let mut w = TestWorld::with_scene(cfg, map.collision, scene);
        let host = ScriptHost::load(&read_sources(&root()).unwrap(), &CONTENT).unwrap();
        w.world.set_scripts_quietly(host, None);
        let placed = map.npcs.iter().find(|n| n.key == FIXER).unwrap();
        let at = TileCoord::new(placed.x, placed.y + 1, 0);
        let c = join(&mut w, at);
        w.step(1);
        let player = w.world.player_for(c).unwrap();
        Self { w, c, player, at }
    }

    fn var(&self, key: &str) -> i32 {
        self.w.world.var(self.player, id(key), 0)
    }

    fn count(&self, key: &str) -> u32 {
        let stacks = self.w.world.inventory(self.player);
        let of = stacks.iter().filter(|s| s.item == id(key));
        of.map(|s| s.count).sum()
    }

    fn stat(&self) -> StatId {
        self.w.world.stats.id(STAT).unwrap()
    }

    fn xp(&self) -> u32 {
        self.w.world.players[&self.player].skills[self.stat().index()]
    }

    fn set_level(&mut self, level: u8) {
        let stat = self.stat();
        let player = self.w.world.players.get_mut(&self.player).unwrap();
        player.skills[stat.index()] = xp_for_level(level);
    }

    /// Talks to the fixer, picking the choice that starts with each of `picks` in turn and going on past every line.
    /// Returns the messages heard and the choices offered last.
    fn talk(&mut self, picks: &[&str]) -> (Vec<String>, Vec<String>) {
        let fixer = id(FIXER);
        let npcs = &self.w.world.npcs;
        let entity = *npcs.iter().find(|(_, n)| n.scene.npc == fixer).unwrap().0;
        self.w.tele(self.c, self.at.x, self.at.y);
        self.w.send(
            self.c,
            ClientMessage::InteractNpc {
                entity,
                option: 0,
                run: false,
            },
        );
        let mut picks = picks.iter();
        let (mut said, mut offered) = (Vec::new(), Vec::new());
        // Asking again closes a conversation left open; that closing is not this one's.
        let mut open = false;
        for _ in 0..30 {
            let out = self.w.step(3);
            said.extend(texts(&out, self.c));
            for msg in out.into_iter().filter(|o| o.conn == self.c).map(|o| o.msg) {
                match msg {
                    ServerMessage::DialogueSay { seq, .. } => {
                        open = true;
                        self.w.send(self.c, ClientMessage::DialogueContinue { seq });
                    }
                    ServerMessage::DialogueChoices { seq, options, .. } => {
                        open = true;
                        offered = options.iter().map(|o| o.text.clone()).collect();
                        let Some(pick) = picks.next() else {
                            return (said, offered);
                        };
                        let at = offered.iter().position(|o| o.starts_with(pick));
                        let at = at.unwrap_or_else(|| panic!("no {pick:?} in {offered:?}"));
                        let option = u8::try_from(at).unwrap();
                        self.w
                            .send(self.c, ClientMessage::DialogueChoose { seq, option });
                    }
                    ServerMessage::DialogueClosed if open => {
                        assert_eq!(picks.len(), 0, "closed before every choice was made");
                        return (said, offered);
                    }
                    _ => {}
                }
            }
        }
        panic!("the conversation never ended: {said:?}");
    }

    /// Takes contracts, dropping the unwanted ones (free without markers), until row `wanted` is running.
    fn take(&mut self, wanted: i32) {
        for _ in 0..60 {
            self.talk(&["Give me a contract"]);
            if self.var(CONTRACT) == wanted {
                return;
            }
            self.talk(&["I want out", "Drop it"]);
        }
        panic!("row {wanted} never came");
    }

    /// Fells one `key` as though `by` had done all of the work, once one is standing. Returns what `by` was told.
    fn fell_by(&mut self, by: ConnId, key: &str, guards: u32) -> Vec<String> {
        let npc = id(key);
        let killer = self.w.world.player_for(by).unwrap();
        for _ in 0..2000 {
            let standing = self.w.world.npcs.iter().find(|(_, n)| n.scene.npc == npc);
            if let Some((&entity, _)) = standing {
                let creature = &mut self.w.world.npcs.get_mut(&entity).unwrap().creature;
                creature.last_player = Some(killer.0);
                creature.from_players = 10;
                creature.from_guards = guards;
                self.w.world.fell(killer.0, entity);
                return texts(&self.w.step(1), by);
            }
            self.w.step(1);
        }
        panic!("no {key} came back");
    }

    fn kill(&mut self, key: &str) -> Vec<String> {
        self.fell_by(self.c, key, 0)
    }

    fn last_save(&mut self) -> CharacterSnapshot {
        self.w.world.drain_saves().pop().unwrap().snapshot.unwrap()
    }

    /// A finished rat contract, waiting to be paid.
    fn finish_rats(&mut self) {
        self.take(RATS);
        for _ in 0..8 {
            self.kill("npc.slag_rat");
        }
        assert_eq!(self.var(DONE), 8);
    }
}

/// Every creature a contract names is on the maps in the world above ground or below, and can be fought.
#[test]
fn every_contract_names_a_placed_creature_that_fights() {
    let map = shared::map::load_maps(&root(), &CONTENT.defs).ok().unwrap();
    let scene = Scene::new(&CONTENT, &map);
    for (_, key, ..) in CONTRACTS {
        let placed = scene.npcs.iter().filter(|n| n.npc == id(key));
        assert!(placed.clone().count() > 0, "{key} is nowhere");
        assert!(
            placed.clone().all(|n| n.life.fight.is_some()),
            "{key} cannot be fought"
        );
    }
}

#[test]
fn only_the_contracts_creature_counts_and_only_for_the_hunter() {
    let mut hunt = Hunt::new(&[]);
    hunt.take(RATS);
    assert!(hunt.kill("npc.feral_dog").is_empty());
    assert_eq!((hunt.var(DONE), hunt.xp()), (0, 0));

    let said = hunt.kill("npc.slag_rat");
    assert_eq!(said, ["Contract: 1 of 8 slag rats."]);
    assert_eq!((hunt.var(DONE), hunt.xp()), (1, 20));

    // Somebody else's kill, however close, and one that guards did most of.
    let stranger = hunt.w.join();
    hunt.w.step(1);
    hunt.fell_by(stranger, "npc.slag_rat", 0);
    let mine = hunt.c;
    hunt.fell_by(mine, "npc.slag_rat", 50);
    assert_eq!((hunt.var(DONE), hunt.xp()), (1, 20));
}

#[test]
fn a_blow_that_fells_the_rat_is_counted() {
    let mut hunt = Hunt::new(&[]);
    hunt.take(RATS);
    let rat = id("npc.slag_rat");
    let (&entity, npc) = hunt
        .w
        .world
        .npcs
        .iter()
        .find(|(_, n)| n.scene.npc == rat && n.pos.plane == 0)
        .unwrap();
    let pos = npc.pos;
    hunt.w.world.npcs.get_mut(&entity).unwrap().creature.health = 1;
    hunt.w.tele(hunt.c, pos.x, pos.y - 1);
    hunt.w.step(1);
    hunt.w.send(
        hunt.c,
        ClientMessage::InteractNpc {
            entity,
            option: 0,
            run: false,
        },
    );
    for _ in 0..400 {
        hunt.w.step(1);
        if hunt.var(DONE) > 0 {
            break;
        }
    }
    assert_eq!(
        hunt.var(DONE),
        1,
        "{:?}",
        hunt.w.world.players[&hunt.player].pos
    );
}

#[test]
fn the_contract_is_said_done_once_and_counts_no_further() {
    let mut hunt = Hunt::new(&[]);
    hunt.take(RATS);
    let mut said = Vec::new();
    for _ in 0..9 {
        said.extend(hunt.kill("npc.slag_rat"));
    }
    let done = said.iter().filter(|t| t.starts_with("Contract done"));
    assert_eq!(done.count(), 1, "{said:?}");
    assert_eq!(
        (hunt.var(DONE), hunt.xp()),
        (8, 160),
        "the ninth is nothing"
    );
}

#[test]
fn the_fixer_says_how_it_stands() {
    let mut hunt = Hunt::new(&[]);
    hunt.take(DOGS);
    hunt.kill("npc.feral_dog");
    let (said, _) = hunt.talk(&["How does it stand"]);
    assert_eq!(said, ["Contract: 1 of 8 feral dogs."]);
}

#[test]
fn a_contract_survives_a_relog() {
    let mut hunt = Hunt::new(&[]);
    hunt.take(DOGS);
    for _ in 0..3 {
        hunt.kill("npc.feral_dog");
    }
    let saved = hunt.last_save();
    let mut again = Hunt::saved(saved);
    assert_eq!((again.var(CONTRACT), again.var(DONE)), (DOGS, 3));
    assert_eq!(again.xp(), 66);
    let said = again.kill("npc.feral_dog");
    assert!(said.contains(&"Contract: 4 of 8 feral dogs.".to_string()));
}

#[test]
fn a_finished_contract_pays_exactly_once() {
    let mut hunt = Hunt::new(&[]);
    hunt.finish_rats();
    hunt.talk(&["Later"]);
    assert_eq!(hunt.count(SCRIP), 0, "not paid for looking");
    hunt.w.world.drain_saves();
    hunt.talk(&["Take the pay"]);
    assert_eq!((hunt.count(SCRIP), hunt.count(MARKER)), (30, 2));
    assert_eq!(hunt.var(CONTRACT), 0);
    // What was saved holds the pay and no contract, so a relog cannot be paid again.
    let mut again = Hunt::saved(hunt.last_save());
    assert_eq!((again.count(SCRIP), again.count(MARKER)), (30, 2));
    assert_eq!(again.var(CONTRACT), 0);
    let (_, offered) = again.talk(&[]);
    assert_eq!(offered[0], "Give me a contract.");
}

#[test]
fn a_full_pack_loses_nothing_and_is_paid_later() {
    // Twenty-seven things that do not stack, and one that will make the second space.
    let mut items = vec![("item.shiv", 1); 27];
    items.push(("item.rag", 1));
    let mut hunt = Hunt::new(&items);
    hunt.finish_rats();
    hunt.talk(&["Take the pay"]);
    assert_eq!((hunt.count(SCRIP), hunt.count(MARKER)), (0, 0));
    assert_eq!((hunt.var(CONTRACT), hunt.var(DONE)), (RATS, 8));

    // Two spaces: one for the scrip, one for the markers.
    let player = hunt.w.world.players.get_mut(&hunt.player).unwrap();
    player.inventory.remove(0, 1);
    player.inventory.remove(1, 1);
    hunt.talk(&["Take the pay"]);
    assert_eq!((hunt.count(SCRIP), hunt.count(MARKER)), (30, 2));
    assert_eq!(hunt.var(CONTRACT), 0);
}

#[test]
fn dropping_costs_a_marker_from_the_pack_or_the_bank_or_nothing() {
    let mut hunt = Hunt::new(&[(MARKER, 3)]);
    hunt.talk(&["Give me a contract"]);
    hunt.talk(&["I want out", "No."]);
    assert_ne!(hunt.var(CONTRACT), 0, "changing your mind costs nothing");
    assert_eq!(hunt.count(MARKER), 3);
    let (_, offered) = hunt.talk(&["I want out"]);
    assert_eq!(offered[0], "Drop it. (1 marker)");
    hunt.talk(&["I want out", "Drop it"]);
    assert_eq!((hunt.var(CONTRACT), hunt.count(MARKER)), (0, 2));

    // Banking the markers does not make it free.
    let mut hunt = Hunt::new(&[]);
    let bank = vec![(0, id(MARKER), 2)];
    let banking = hunt.w.join_banking(hunt.at, &bank);
    hunt.w.step(1);
    hunt.c = banking;
    hunt.player = hunt.w.world.player_for(banking).unwrap();
    hunt.talk(&["Give me a contract"]);
    hunt.talk(&["I want out", "Drop it"]);
    assert_eq!(hunt.var(CONTRACT), 0);
    let left = hunt.w.world.bank(hunt.player);
    assert_eq!(left[0].count, 1);

    let mut hunt = Hunt::new(&[]);
    hunt.talk(&["Give me a contract"]);
    let (_, offered) = hunt.talk(&["I want out"]);
    assert_eq!(offered[0], "Drop it. (free, you have none)");
    hunt.talk(&["I want out", "Drop it"]);
    assert_eq!(hunt.var(CONTRACT), 0);
}

#[test]
fn a_dropped_contract_starts_again_from_nothing() {
    let mut hunt = Hunt::new(&[]);
    hunt.take(RATS);
    hunt.kill("npc.slag_rat");
    hunt.talk(&["I want out", "Drop it"]);
    assert!(hunt.kill("npc.slag_rat").is_empty());
    hunt.take(RATS);
    assert_eq!(hunt.var(DONE), 0);
}

fn contracts_given(level: u8) -> BTreeSet<i32> {
    let mut hunt = Hunt::new(&[]);
    hunt.set_level(level);
    let mut seen = BTreeSet::new();
    for _ in 0..60 {
        hunt.talk(&["Give me a contract"]);
        seen.insert(hunt.var(CONTRACT));
        hunt.talk(&["I want out", "Drop it"]);
    }
    seen
}

#[test]
fn a_contract_is_only_given_from_its_level() {
    for level in [1, 4, 5, 9, 10, 14, 15] {
        let open: BTreeSet<i32> = (1..)
            .zip(CONTRACTS)
            .filter(|(_, c)| c.0 <= level)
            .map(|(row, _)| row)
            .collect();
        assert_eq!(contracts_given(level), open, "level {level}");
    }
}

#[test]
fn the_same_seed_gives_the_same_contracts() {
    let run = |seed| {
        let mut hunt = Hunt::seeded(seed, &[]);
        hunt.set_level(15);
        let mut given = Vec::new();
        for _ in 0..8 {
            hunt.talk(&["Give me a contract"]);
            given.push(hunt.var(CONTRACT));
            hunt.talk(&["I want out", "Drop it"]);
        }
        given
    };
    assert_eq!(run(7), run(7));
    assert_ne!(run(7), run(8));
}

#[test]
fn every_row_of_the_table_pays_what_it_says() {
    for (row, (level, key, count, xp, scrip, markers)) in (1..).zip(CONTRACTS) {
        let mut hunt = Hunt::new(&[]);
        hunt.set_level(level);
        hunt.take(row);
        let before = hunt.xp();
        for _ in 0..count {
            hunt.kill(key);
        }
        assert_eq!(hunt.xp() - before, xp * count.unsigned_abs(), "row {row}");
        hunt.talk(&["Take the pay"]);
        assert_eq!(
            (hunt.count(SCRIP), hunt.count(MARKER)),
            (scrip, markers),
            "row {row}"
        );
    }
}

#[test]
fn markers_buy_only_with_enough_and_with_room() {
    let mut hunt = Hunt::new(&[(MARKER, 11)]);
    hunt.talk(&["What do markers buy", "Handler's gauntlets"]);
    assert_eq!(hunt.count(MARKER), 11, "they cost 12");
    hunt.talk(&["What do markers buy", "Jerky"]);
    assert_eq!((hunt.count(MARKER), hunt.count("item.jerky")), (9, 5));

    let mut items = vec![(MARKER, 40)];
    items.extend([("item.shiv", 1); 27]);
    let mut hunt = Hunt::new(&items);
    hunt.talk(&["What do markers buy", "Hunter's mask"]);
    assert_eq!(hunt.count(MARKER), 40, "nothing taken without room");

    let mut hunt = Hunt::new(&[(MARKER, 33)]);
    hunt.talk(&["What do markers buy", "Handler's gauntlets"]);
    hunt.talk(&["What do markers buy", "Hunter's mask"]);
    assert_eq!(hunt.count("item.handler_gauntlets"), 1);
    assert_eq!(hunt.count("item.hunters_mask"), 1);
    assert_eq!(hunt.count(MARKER), 1);
}

/// Markers and what they buy can be turned into no money.
#[test]
fn what_markers_touch_cannot_be_sold() {
    for key in [
        MARKER,
        "item.jerky",
        "item.handler_gauntlets",
        "item.hunters_mask",
    ] {
        let item = &CONTENT.defs.items[key];
        assert_eq!((item.value, item.tradeable), (0, false), "{key}");
    }
}
