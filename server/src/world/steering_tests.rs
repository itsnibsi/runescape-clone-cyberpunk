//! Players who steer themselves (`steering.rs`): what is believed, what is put back, and what it ends.

use super::combat_tests::{DOG, HOME, attack, dog, scene, t};
use super::demo::open_map;
use super::player::ConnId;
use super::scene::Fight;
use super::*;
use crate::harness::TestWorld;
use shared::protocol::Stride;
use shared::steer::{BUDGET_MOST, Spot, spot_of};

fn spot(x: f32, y: f32) -> Spot {
    spot_of((x, y)).unwrap()
}

fn steer(w: &mut TestWorld, c: ConnId, turn: u32, x: f32, y: f32) -> Vec<Outbound> {
    let msg = ClientMessage::Steer {
        seq: 7,
        turn,
        to: spot(x, y),
        facing: 64,
    };
    w.send(c, msg);
    w.step(1)
}

fn told(out: &[Outbound], conn: ConnId) -> Vec<ServerMessage> {
    let own = out.iter().filter(|o| o.conn == conn);
    own.map(|o| o.msg.clone()).collect()
}

fn put_back(out: &[Outbound], conn: ConnId) -> Option<Spot> {
    told(out, conn).into_iter().find_map(|m| match m {
        ServerMessage::PutBack { to } => Some(to),
        _ => None,
    })
}

/// Someone at (32, 32) in an open field, in the world.
fn field() -> (TestWorld, ConnId) {
    let mut w = TestWorld::new();
    let c = w.join();
    w.step(1);
    (w, c)
}

#[test]
fn a_step_is_believed_answered_and_moves_the_tile() {
    let (mut w, c) = field();
    let out = steer(&mut w, c, 0, 33.1, 32.5);
    assert_eq!(put_back(&out, c), None);
    assert!(told(&out, c).contains(&ServerMessage::Steered { seq: 7 }));
    assert_eq!(w.pos(c), t(33, 32));
}

#[test]
fn running_on_and_on_is_believed_and_twice_the_speed_is_not() {
    for (tiles_a_tick, honest) in [(0.5, true), (1.0, false)] {
        let (mut w, c) = field();
        let mut refused = 0;
        let (mut x, mut turn) = (32.5, 0);
        for _ in 0..25 {
            x += tiles_a_tick;
            if let Some(at) = put_back(&steer(&mut w, c, turn, x, 32.5), c) {
                (refused, turn) = (refused + 1, turn + 1);
                x = shared::steer::tiles_of(at).0;
            }
        }
        assert_eq!(refused == 0, honest, "{tiles_a_tick} a tick");
        assert!(x < 32.5 + 25.0 * 0.56 + 7.0, "got to {x}");
    }
}

#[test]
fn dodges_carry_further_and_run_out() {
    let (mut w, c) = field();
    // Use up what standing still saved.
    let mut x = 32.5;
    let mut run = |w: &mut TestWorld, by: f32| {
        x += by;
        put_back(&steer(w, c, 0, x, 32.5), c)
    };
    for by in [3.0, 3.0, 0.5] {
        assert_eq!(run(&mut w, by), None);
    }
    for _ in 0..2 {
        w.send(c, ClientMessage::Dodge);
        assert_eq!(run(&mut w, 3.9), None);
    }
    w.send(c, ClientMessage::Dodge);
    assert!(run(&mut w, 3.5).is_some(), "a third has nothing to spend");
}

#[test]
fn a_late_bunch_of_steps_is_believed_all_the_same() {
    let (mut w, c) = field();
    for i in 1..=10_u8 {
        let msg = ClientMessage::Steer {
            seq: u32::from(i),
            turn: 0,
            to: spot(32.5 + f32::from(i) * 0.5, 32.5),
            facing: 64,
        };
        w.send(c, msg);
    }
    let out = w.step(1);
    assert_eq!(put_back(&out, c), None);
    assert!(told(&out, c).contains(&ServerMessage::Steered { seq: 10 }));
    assert_eq!(w.pos(c), t(37, 32));
}

#[test]
fn a_wall_puts_back_and_steps_made_before_hearing_of_it_are_ignored() {
    let mut map = open_map();
    map.add(t(32, 32), CollisionFlags::WALL_E);
    let mut w = TestWorld::with_map(WorldConfig::default(), map);
    let c = w.join();
    w.step(1);
    let out = steer(&mut w, c, 0, 33.4, 32.5);
    assert_eq!(put_back(&out, c), Some(spot(32.5, 32.5)));
    // On the way already: neither believed nor put back again.
    let out = steer(&mut w, c, 0, 33.9, 32.5);
    assert_eq!(told(&out, c), vec![]);
    assert_eq!(w.pos(c), t(32, 32));
    steer(&mut w, c, 1, 32.5, 33.4);
    assert_eq!(w.pos(c), t(32, 33));
}

#[test]
fn a_teleport_voids_what_was_steered_before_it() {
    let mut w = TestWorld::new();
    let c = w.join();
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    assert!(w.world.move_player(id, t(50, 50), &mut Vec::new()));
    assert_eq!(put_back(&steer(&mut w, c, 0, 33.0, 32.5), c), None);
    assert_eq!(w.pos(c), t(50, 50));
    steer(&mut w, c, 1, 51.2, 50.5);
    assert_eq!(w.pos(c), t(51, 50));
}

#[test]
fn a_place_off_every_map_is_refused_without_harm() {
    let (mut w, c) = field();
    for (turn, x) in [(0, i32::MIN), (1, i32::MAX)] {
        let to = Spot { x, y: x };
        let msg = ClientMessage::Steer {
            seq: 1,
            turn,
            to,
            facing: 0,
        };
        w.send(c, msg);
        assert!(put_back(&w.step(1), c).is_some());
    }
    assert_eq!(w.pos(c), t(32, 32));
    const { assert!(BUDGET_MOST < 256 * 8) };
}

#[test]
fn steering_off_ends_a_walk_and_an_order_takes_over_again() {
    let (mut w, c) = field();
    w.walk(c, 40, 32, false);
    w.step(3);
    assert_eq!(w.pos(c), t(33, 32));
    steer(&mut w, c, 0, 33.2, 32.9);
    w.beats(3);
    assert_eq!(w.pos(c), t(33, 32), "the walk is over");
    w.walk(c, 36, 32, false);
    w.beats(4);
    assert_eq!(w.pos(c), t(36, 32));
}

/// Turning on the spot reaches the server after an order has begun to walk them: it is no wish to stand still.
#[test]
fn a_turn_that_crosses_an_order_does_not_call_it_off() {
    let (mut w, c) = field();
    steer(&mut w, c, 0, 32.7, 32.4);
    w.send(
        c,
        ClientMessage::WalkTo {
            x: 40,
            y: 32,
            run: true,
        },
    );
    w.step(3);
    assert_ne!(w.pos(c), t(32, 32), "under way");
    // From where they stood when they asked, before they heard of the walk.
    let out = steer(&mut w, c, 0, 32.7, 32.4);
    assert_eq!(put_back(&out, c), None);
    assert!(told(&out, c).contains(&ServerMessage::Steered { seq: 7 }));
    w.step(40);
    assert_eq!(w.pos(c), t(40, 32));
    // Late enough to come after the walk is over, it changes nothing either.
    steer(&mut w, c, 0, 32.7, 32.4);
    assert_eq!(w.pos(c), t(40, 32));
    // Steering off is heard as ever.
    steer(&mut w, c, 0, 40.9, 32.5);
    w.step(1);
    let out = steer(&mut w, c, 0, 41.3, 32.5);
    assert_eq!(put_back(&out, c), None);
    assert_eq!(w.pos(c), t(41, 32));
}

#[test]
fn onlookers_are_told_where_and_which_way_and_oneself_is_not() {
    let (mut w, c) = field();
    let other = w.join();
    w.step(1);
    let id = w.world.player_for(c).unwrap().0;
    let out = steer(&mut w, c, 0, 32.9, 32.5);
    let strides = |out: &[Outbound], conn| -> Vec<Stride> {
        let all = told(out, conn).into_iter().filter_map(|m| match m {
            ServerMessage::Strides { strides, .. } => Some(strides),
            _ => None,
        });
        all.flatten().collect()
    };
    let to = spot(32.9, 32.5);
    let seen = Stride { id, to, facing: 64 };
    assert_eq!(strides(&out, other), vec![seen]);
    assert_eq!(strides(&out, c), vec![]);
    assert_eq!(
        strides(&w.step(5), other),
        vec![],
        "standing still is silent"
    );
    // Whoever arrives later is told where in the tile they stand.
    let late = w.join();
    assert_eq!(strides(&w.step(1), late), vec![seen]);
}

/// Next to nothing between them but a corner: one who walks goes round to a side, one who steers fights from there.
#[test]
fn a_fight_goes_on_while_steering_and_nobody_is_dragged_along() {
    let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), scene(dog()));
    let c = w.join_as("Me", t(HOME.0 - 3, HOME.1));
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    let target = |w: &TestWorld| w.world.players[&id].creature.target;
    attack(&mut w, c);
    // On the way there: steering keeps the attack.
    steer(&mut w, c, 0, 32.9, 32.5);
    assert_eq!(target(&w), Some(DOG));
    let at = w.pos(c);
    w.beats(4);
    assert_eq!(w.pos(c), at, "not walked to it");
    // Beside a corner of it is near enough.
    let dog_at = w.world.npc_pos(DOG).unwrap();
    w.world.npcs.get_mut(&DOG).unwrap().creature.stunned_until = u64::MAX;
    #[expect(clippy::cast_precision_loss, reason = "a small map")]
    let (x, y) = (dog_at.x as f32 - 0.2, dog_at.y as f32 - 0.2);
    let mut out = steer(&mut w, c, 0, x, y);
    out.extend(w.beats(8));
    let swings = |o: &Outbound| matches!(o.msg, ServerMessage::HitKinded { attacker, .. } if attacker == id.0);
    assert!(out.iter().any(swings), "swings from the corner");
}

/// How far the dog is behind someone who sets off west from beside it, or `ahead` tiles further, and runs as fast as
/// steering goes for `ticks`; and how much health that cost.
fn hunted(ahead: i32, ticks: u16) -> (i32, u32) {
    let fight = Fight {
        health: 100_000,
        leash: 20,
        attack: 60,
        strength: 20,
        ..dog()
    };
    let mut w = TestWorld::with_scene(WorldConfig::default(), open_map(), scene(fight));
    let c = w.join_as("Me", t(HOME.0 - 1 - ahead, HOME.1));
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    w.world.players.get_mut(&id).unwrap().creature.health = 10_000;
    w.world.npcs.get_mut(&DOG).unwrap().creature.target = Some(id.0);
    let (mut x, y) = shared::steer::tiles_of(Spot::middle(w.pos(c)).unwrap());
    for _ in 0..ticks {
        x -= 0.5;
        assert_eq!(put_back(&steer(&mut w, c, 0, x, y), c), None);
    }
    let left = w.world.players[&id].creature.health;
    (w.world.npcs[&DOG].pos.x - w.pos(c).x, 10_000 - left)
}

#[test]
fn a_creature_keeps_up_with_a_runner_and_bites() {
    let (behind, hurt) = hunted(0, 50);
    assert!(behind <= 2, "it fell {behind} behind");
    assert!(hurt > 0, "it never got a bite in");
}

#[test]
fn a_creature_that_starts_behind_closes_in() {
    let (behind, hurt) = hunted(6, 50);
    assert!(behind <= 2, "it is still {behind} behind");
    assert!(hurt > 0, "it never got a bite in");
}

/// Someone beside a creature who sways across the edge of a tile, a hand's width each way: how often it takes a step.
#[expect(clippy::cast_precision_loss, reason = "a small map")]
fn swaying(along: bool) -> u32 {
    let mut w = TestWorld::with_scene(
        WorldConfig {
            autosave_ticks: 0,
            ..WorldConfig::default()
        },
        open_map(),
        scene(Fight {
            health: 100_000,
            leash: 30,
            ..dog()
        }),
    );
    let c = w.join_as("Me", t(HOME.0 - 1, HOME.1));
    w.step(1);
    let id = w.world.player_for(c).unwrap();
    attack(&mut w, c);
    w.step(3);
    let edge = HOME.1 as f32;
    let mut turns = 0;
    let mut steps = 0;
    let mut was = w.world.npcs[&DOG].pos;
    for tick in 0..100_u32 {
        let creature = &mut w.world.players.get_mut(&id).unwrap().creature;
        creature.health = 100;
        let sway = if tick % 4 < 2 { 0.1 } else { -0.1 };
        let (x, y) = if along {
            (HOME.0 as f32 - 0.4, edge + sway)
        } else {
            (HOME.0 as f32 - 1.0 + sway, edge + 0.5)
        };
        if put_back(&steer(&mut w, c, turns, x, y), c).is_some() {
            turns += 1;
        }
        let now = w.world.npcs[&DOG].pos;
        steps += u32::from(now != was);
        was = now;
    }
    steps
}

#[test]
fn swaying_across_an_edge_does_not_make_a_creature_dance() {
    for along in [true, false] {
        let steps = swaying(along);
        assert!(steps <= 2, "{steps} steps, along {along}");
    }
}
