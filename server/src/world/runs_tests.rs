//! Scripts the engine starts on its own (`attack`, `hit`), and the hit-point verbs they use (cut 4, step 2).
use super::combat_tests::{
    DOG, HOME, attack, dog, game_messages, health, joined, kinds, t, world_with,
};
use super::player::ConnId;
use super::scene::Fight;
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, ScriptSource};
use shared::content::Content;
use shared::protocol::HitKind;
use shared::stats::StatId;
use std::path::PathBuf;

fn host(code: &str) -> ScriptHost {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content");
    let content = Content::load(&root).unwrap();
    let sources = [ScriptSource {
        name: "test.luau".into(),
        code: code.into(),
    }];
    ScriptHost::load(&sources, &content).unwrap()
}

/// A dog with plenty of health, a player beside it with plenty too, and `code` running.
fn arena(code: &str, seed: u64) -> (TestWorld, ConnId, PlayerId) {
    let fight = Fight {
        health: 100_000,
        ..dog()
    };
    let mut w = world_with(fight, seed);
    let (c, id) = joined(&mut w);
    w.world.set_scripts(host(code));
    w.world.players.get_mut(&id).unwrap().creature.health = 100_000;
    w.tele(c, HOME.0 - 1, HOME.1);
    (w, c, id)
}

/// `(tick index, damage, kind)` of the hits `who` landed, stepping a tick at a time.
fn hits_by(w: &mut TestWorld, c: ConnId, who: u32, ticks: u32) -> Vec<(u32, u32, HitKind)> {
    let mut found = Vec::new();
    for i in 0..ticks {
        for (attacker, _, damage, kind) in kinds(&w.step(1), c) {
            if attacker == who {
                found.push((i, damage, kind));
            }
        }
    }
    found
}

const PLAYER_HITS_SEVEN: &str = "on_event('attack:player', function(e) hp.strike(e.target, 7) end)";

#[test]
fn a_swing_handler_decides_the_blow_instead_of_the_formulas() {
    let (mut w, c, id) = arena(PLAYER_HITS_SEVEN, 1);
    attack(&mut w, c);
    let mine = hits_by(&mut w, c, id.0, 200);
    assert!(mine.len() >= 5, "{mine:?}");
    assert!(
        mine.iter().all(|&(_, d, k)| d == 7 && k == HitKind::Hit),
        "every blow is the script's: {mine:?}"
    );
    let dealt: u32 = mine.iter().map(|m| m.1).sum();
    assert_eq!(w.world.npcs[&DOG].creature.health, 100_000 - dealt);
    // What a blow teaches is a `deal` script's, and this world's scripts have none.
    assert_eq!(w.world.players[&id].skills[StatId::ATTACK.index()], 0);
}

#[test]
fn a_creature_swings_through_a_handler_too() {
    let (mut w, c, id) = arena(
        "on_event('attack:*', function(e) hp.strike(e.target, 3) end)",
        1,
    );
    attack(&mut w, c);
    let all = hits_by(&mut w, c, DOG, 200);
    assert!(all.len() >= 3, "{all:?}");
    assert!(all.iter().all(|m| m.1 == 3), "{all:?}");
    let mine = hits_by(&mut w, c, id.0, 100);
    assert!(
        mine.iter().all(|m| m.1 == 3),
        "`*` takes the player's swings too: {mine:?}"
    );
}

#[test]
fn a_swing_can_wind_up_and_the_blow_lands_later() {
    let first = |code: &str| {
        let (mut w, c, id) = arena(code, 1);
        attack(&mut w, c);
        hits_by(&mut w, c, id.0, 120)[0].0
    };
    let at_once = first(PLAYER_HITS_SEVEN);
    let wound_up =
        first("on_event('attack:player', function(e) wait_ticks(10) hp.strike(e.target, 7) end)");
    assert_eq!(wound_up, at_once + 10);
}

#[test]
fn a_swing_cannot_start_while_the_last_is_still_winding_up() {
    // Winds up for 60 ticks, longer than the 24 an unarmed swing takes.
    let code = "on_event('attack:player', function(e) wait_ticks(60) hp.strike(e.target, 7) end)";
    let (mut w, c, id) = arena(code, 1);
    attack(&mut w, c);
    let mine = hits_by(&mut w, c, id.0, 400);
    assert!(mine.len() >= 4, "{mine:?}");
    for pair in mine.windows(2) {
        assert!(pair[1].0 - pair[0].0 >= 60, "{mine:?}");
    }
}

const WATCHED: &str = "
on_event('attack:player', function(e) wait_ticks(50) hp.strike(e.target, 7) end)
on_event('interrupt', function(e) message('ended ' .. e.reason .. ' ' .. e.key) end)";

#[test]
fn walking_away_during_a_wind_up_ends_it_and_says_why() {
    let (mut w, c, id) = arena(WATCHED, 1);
    attack(&mut w, c);
    w.step(8);
    w.walk(c, 20, 32, true);
    let out = w.step(100);
    assert_eq!(game_messages(&out, c), ["ended target_lost attack:player"]);
    assert!(kinds(&out, c).iter().all(|k| k.0 != id.0), "no blow lands");
    assert!(w.world.runs.is_empty());
}

#[test]
fn being_stunned_during_a_wind_up_ends_it() {
    let (mut w, c, id) = arena(WATCHED, 1);
    attack(&mut w, c);
    w.step(8);
    let until = w.world.tick + 200;
    w.world.players.get_mut(&id).unwrap().creature.stunned_until = until;
    let out = w.step(100);
    assert_eq!(game_messages(&out, c), ["ended stunned attack:player"]);
    assert!(kinds(&out, c).iter().all(|k| k.0 != id.0));
}

#[test]
fn the_script_rolls_from_the_worlds_seed() {
    let code = "on_event('attack:player', function(e) hp.strike(e.target, random(1, 20)) end)";
    let run = |seed| {
        let (mut w, c, id) = arena(code, seed);
        attack(&mut w, c);
        let mine = hits_by(&mut w, c, id.0, 300);
        (mine, w.world.digest())
    };
    let (a, digest) = run(5);
    assert!(
        a.len() >= 6 && a.iter().all(|m| (1..=20).contains(&m.1)),
        "{a:?}"
    );
    assert!(a.iter().any(|m| m.1 != a[0].1), "it rolls: {a:?}");
    assert_eq!((a.clone(), digest), run(5), "the same seed replays");
    assert_ne!(a, run(6).0);
}

#[test]
fn a_hit_event_runs_for_the_one_hit_while_it_stands() {
    let code = "
on_event('attack:player', function(e) hp.strike(e.target, 7) end)
on_event('hit:*', function(e) hp.heal(e.target, 2) end)";
    let (mut w, c, id) = arena(code, 1);
    w.world.npcs.get_mut(&DOG).unwrap().creature.health = 1000;
    attack(&mut w, c);
    let mine = hits_by(&mut w, c, id.0, 100);
    let dealt: u32 = mine.iter().map(|m| m.1).sum();
    assert!(mine.len() >= 3);
    let healed = 2 * u32::try_from(mine.len()).unwrap();
    // Healed by each hit it stood through, so it lost 5 a hit; the dog's own hits on the player heal the player.
    assert_eq!(w.world.npcs[&DOG].creature.health, 1000 - dealt + healed);
}

#[test]
fn a_blow_that_kills_raises_no_hit_event() {
    // If the dog's hit handler ran for the blow that kills it, the player would lose 10,000.
    let code = "
on_event('attack:player', function(e) hp.strike(e.target, 7) end)
on_event('hit:*', function(e) if e.target.kind == 'npc' then hp.strike(e.source, 10000) end end)";
    let (mut w, c, id) = arena(code, 1);
    w.world.npcs.get_mut(&DOG).unwrap().creature.health = 7;
    attack(&mut w, c);
    // Looked at before the dog respawns, ten beats on.
    w.step(40);
    assert!(!w.world.npcs.contains_key(&DOG), "the dog fell");
    assert!(health(&w, id) > 99_000, "{}", health(&w, id));
}

#[test]
fn a_blow_that_leaves_it_standing_raises_a_hit_event_for_it() {
    let code = "
on_event('attack:player', function(e) hp.strike(e.target, 7) end)
on_event('hit:*', function(e) if e.target.kind == 'npc' then hp.strike(e.source, 10000) end end)";
    let (mut w, c, id) = arena(code, 1);
    attack(&mut w, c);
    w.step(60);
    assert!(
        health(&w, id) < 90_001,
        "the dog answered: {}",
        health(&w, id)
    );
}

#[test]
fn hit_events_that_keep_answering_each_other_stop_at_the_chain_cap() {
    let code = "
on_event('attack:player', function(e) hp.strike(e.target, 1) end)
on_event('hit:*', function(e) hp.strike(e.source, 1) end)";
    let (mut w, c, _) = arena(code, 1);
    attack(&mut w, c);
    w.step(60);
    assert!(w.world.script_chain_dropped() > 0, "the cap was hit");
    // And the world is fine: it keeps ticking and replays.
    assert!(w.world.npcs.contains_key(&DOG));
}

#[test]
fn a_creatures_script_cannot_use_what_needs_a_player() {
    let code = "on_event('attack:*', function(e) message('hello') hp.strike(e.target, 50) end)";
    let (mut w, c, id) = arena(code, 1);
    attack(&mut w, c);
    let out = w.step(120);
    assert!(
        kinds(&out, c).iter().all(|k| k.0 != DOG),
        "the dog's script stopped at `message`, so it never struck"
    );
    assert_eq!(health(&w, id), 100_000);
}

#[test]
fn replacing_the_scripts_drops_what_was_winding_up() {
    let (mut w, c, id) = arena(
        PLAYER_HITS_SEVEN
            .replace(
                "hp.strike(e.target, 7)",
                "wait_ticks(60) hp.strike(e.target, 7)",
            )
            .as_str(),
        1,
    );
    attack(&mut w, c);
    w.step(8);
    assert!(!w.world.runs.is_empty());
    w.world
        .set_scripts(host("on_event('attack:player', function(e) end)"));
    assert!(w.world.runs.is_empty());
    let out = w.step(100);
    assert!(
        kinds(&out, c).iter().all(|k| k.0 != id.0),
        "nothing lands from the old script"
    );
}

#[test]
fn when_the_budget_is_spent_the_rest_swing_next_tick_and_nobody_is_dropped() {
    let swings = |budget: Option<u32>| {
        let fight = Fight {
            health: 1_000_000,
            leash: 30,
            attack: 0,
            strength: 0,
            ..dog()
        };
        let mut w = world_with(fight, 1);
        let conns: Vec<ConnId> = (0..4).map(|_| joined(&mut w).0).collect();
        w.world.set_scripts(host(
            "on_event('attack:player', function(e) hp.strike(e.target, 1) end)",
        ));
        if let Some(budget) = budget {
            w.world.set_script_budget(budget);
        }
        for &c in &conns {
            w.tele(c, HOME.0 - 1, HOME.1);
            attack(&mut w, c);
        }
        let mut per_player = vec![0usize; conns.len()];
        let mut worst = 0;
        for _ in 0..240 {
            let out = w.step(1);
            let mut this_tick = 0;
            for (n, &c) in conns.iter().enumerate() {
                let mine = kinds(&out, conns[0])
                    .into_iter()
                    .filter(|k| k.0 == w.world.player_for(c).unwrap().0)
                    .count();
                per_player[n] += mine;
                this_tick += mine;
            }
            worst = worst.max(this_tick);
        }
        (per_player, worst, w.world.script_deferred())
    };
    let (normal, _, deferred) = swings(None);
    assert_eq!(deferred, 0);
    assert!(normal.iter().all(|&n| n >= 5), "{normal:?}");
    let (starved, worst, deferred) = swings(Some(0));
    assert!(deferred > 0);
    assert_eq!(worst, 1, "one script a tick");
    assert!(
        starved.iter().all(|&n| n >= 3),
        "everyone still swings: {starved:?}"
    );
}

#[test]
fn the_hit_point_verbs_read_heal_and_report() {
    let code = "
on_event('attack:player', function(e)
    message(hp.get(e.target) .. '/' .. hp.max(e.target))
    message('struck ' .. hp.strike(e.target, 30))
    message(hp.get(e.target) .. ' left, healed ' .. hp.heal(e.target, 100))
    message('now ' .. hp.get(e.target))
    message('gone ' .. hp.get(9999) .. ' ' .. hp.strike(9999, 5) .. ' ' .. hp.heal(9999, 5))
end)";
    let (mut w, c, _) = arena(code, 1);
    w.world.npcs.get_mut(&DOG).unwrap().creature.health = 60;
    // `max` for the test dog is its fight's health, 100_000; use a smaller cap by setting both ends.
    attack(&mut w, c);
    let out = w.step(60);
    let said = game_messages(&out, c);
    assert_eq!(
        &said[..5],
        [
            "60/100000",
            "struck 30",
            "30 left, healed 100",
            "now 130",
            "gone 0 0 0"
        ]
    );
}

#[test]
fn add_xp_gives_the_owner_experience() {
    let code = "on_event('attack:player', function(e) add_xp('stat.strength', 25) end)";
    let (mut w, c, id) = arena(code, 1);
    let before = w.world.players[&id].skills[StatId::STRENGTH.index()];
    attack(&mut w, c);
    w.step(10);
    let gained = w.world.players[&id].skills[StatId::STRENGTH.index()] - before;
    assert!(gained >= 25 && gained % 25 == 0, "{gained}");
    let _ = t(0, 0);
}

// -- `fell`: a creature went down, for the player its drops are for.

const SAYS_WHO_FELL: &str = "
on_event('attack:player', function(e) hp.strike(e.target, 7) end)
on_event('fell:*', function(e) message('felled ' .. e.target.name .. ' ' .. e.key) end)";

/// A world with the ordinary dog of 20 health and a player beside it, and `code` running.
fn hunt(code: &str) -> (TestWorld, ConnId, PlayerId) {
    let mut w = world_with(dog(), 1);
    let (c, id) = joined(&mut w);
    w.world.set_scripts(host(code));
    w.tele(c, HOME.0 - 1, HOME.1);
    (w, c, id)
}

/// How many times `c` was told of a kill in `out`.
fn told_of_kills(out: &[Outbound], c: ConnId) -> usize {
    let said = game_messages(out, c);
    said.iter().filter(|m| m.starts_with("felled Dog")).count()
}

#[test]
fn a_kill_is_raised_once_for_whoever_made_it() {
    let (mut w, c, _) = hunt(SAYS_WHO_FELL);
    let stranger = w.join();
    w.step(1);
    attack(&mut w, c);
    let mut out = Vec::new();
    while w.world.npcs.contains_key(&DOG) {
        out.extend(w.step(1));
        assert!(w.world.tick < 1000, "the dog never fell");
    }
    out.extend(w.step(5));
    assert_eq!(told_of_kills(&out, c), 1, "{:?}", game_messages(&out, c));
    assert_eq!(told_of_kills(&out, stranger), 0);
}

#[test]
fn a_kill_a_guard_finished_is_the_players_only_if_they_did_the_most() {
    let told = |mine: u32, guards: u32| {
        let (mut w, c, id) = hunt(SAYS_WHO_FELL);
        let dog = &mut w.world.npcs.get_mut(&DOG).unwrap().creature;
        dog.last_player = Some(id.0);
        dog.from_players = mine;
        dog.from_guards = guards;
        // Somebody who is no player lands the last blow.
        w.world.fell(u32::MAX, DOG);
        told_of_kills(&w.step(1), c)
    };
    assert_eq!(told(15, 5), 1);
    assert_eq!(told(5, 15), 0);
}

#[test]
fn a_kill_nobody_here_made_is_told_to_nobody() {
    let (mut w, c, id) = hunt(SAYS_WHO_FELL);
    let stranger = w.join();
    w.step(1);
    let dog = &mut w.world.npcs.get_mut(&DOG).unwrap().creature;
    dog.last_player = Some(id.0);
    dog.from_players = 20;
    w.leave(c);
    w.step(1);
    assert!(w.world.player_for(c).is_none(), "gone from the world");
    w.world.fell(u32::MAX, DOG);
    assert_eq!(told_of_kills(&w.step(1), stranger), 0);
}

#[test]
fn being_knocked_out_is_no_kill() {
    let (mut w, c, id) = hunt(SAYS_WHO_FELL);
    w.world.fell(DOG, id.0);
    let said = game_messages(&w.step(1), c);
    assert!(said.iter().all(|m| !m.starts_with("felled")), "{said:?}");
}

#[test]
fn what_a_kill_changes_is_saved_at_once() {
    let code = "
on_event('attack:player', function(e) hp.strike(e.target, 99) end)
on_event('fell:*', function(e) add_xp('stat.salvaging', 40) end)";
    let (mut w, c, _) = hunt(code);
    w.world.drain_saves();
    attack(&mut w, c);
    while w.world.npcs.contains_key(&DOG) {
        w.step(1);
        assert!(w.world.tick < 1000, "the dog never fell");
    }
    let saved = w
        .world
        .drain_saves()
        .pop()
        .unwrap()
        .snapshot
        .unwrap()
        .skills;
    let salvaging = u8::try_from(StatId::SALVAGING.index()).unwrap();
    assert!(saved.contains(&(salvaging, 40)), "{saved:?}");
}
