use super::player::ConnId;
use super::{Outbound, WorldConfig};
use crate::harness::TestWorld;
use shared::constants::{RUN_DRAIN_PER_TICK, RUN_ENERGY_MAX, RUN_REGEN_PER_TICK};
use shared::protocol::{ClientMessage, ServerMessage};

fn energies(out: &[Outbound], conn: ConnId) -> Vec<u16> {
    out.iter()
        .filter(|o| o.conn == conn)
        .filter_map(|o| match o.msg {
            ServerMessage::RunEnergy { energy } => Some(energy),
            _ => None,
        })
        .collect()
}

fn joined() -> (TestWorld, ConnId) {
    let mut w = TestWorld::with_map(WorldConfig::default(), super::demo::open_map());
    let c = w.join();
    w.step(1);
    (w, c)
}

#[test]
fn the_numbers_are_the_designed_ones() {
    assert_eq!(
        (RUN_ENERGY_MAX, RUN_DRAIN_PER_TICK, RUN_REGEN_PER_TICK),
        (10_000, 67, 45)
    );
}

#[test]
fn energy_is_sent_on_joining_and_only_when_it_changes() {
    let mut w = TestWorld::new();
    let c = w.join();
    assert_eq!(energies(&w.step_one(), c), [10_000]);
    assert_eq!(energies(&w.step(3), c), [0u16; 0]);
}

#[test]
fn running_drains_and_anything_else_restores() {
    let (mut w, c) = joined();
    w.walk(c, 36, 32, true);
    assert_eq!(energies(&w.step(2), c), [9_933, 9_866]);
    w.walk(c, 37, 32, false);
    assert_eq!(energies(&w.step_one(), c), [9_911]);
    assert_eq!(
        energies(&w.step(2), c),
        [9_956, 10_000],
        "standing, then capped"
    );
}

#[test]
fn a_run_with_one_tile_left_costs_nothing() {
    let (mut w, c) = joined();
    w.walk(c, 33, 32, true);
    assert_eq!(energies(&w.step_one(), c), [0u16; 0]);
}

#[test]
fn out_of_energy_you_walk() {
    let (mut w, c) = joined();
    let id = w.world.player_for(c).unwrap();
    w.world.set_run_energy(id, 70);
    w.walk(c, 50, 32, true);
    w.step_one();
    assert_eq!(w.pos(c).x, 34, "70 is enough for one more running tick");
    w.step_one();
    assert_eq!(w.pos(c).x, 36, "and so is the last 3");
    w.step_one();
    assert_eq!(w.pos(c).x, 37);
    w.step_one();
    assert_eq!(
        w.pos(c).x,
        38,
        "the energy coming back does not restart the run"
    );
}

#[test]
fn energy_is_saved_and_a_saved_value_is_restored_and_clamped() {
    let (mut w, c) = joined();
    w.walk(c, 36, 32, true);
    w.step(2);
    w.leave(c);
    w.step_one();
    let saves = w.world.drain_saves();
    assert_eq!(saves.last().unwrap().snapshot.run_energy, 9_866);

    let tired = w.join_with_energy(120);
    // The join tick already counts as a resting tick.
    assert_eq!(energies(&w.step_one(), tired), [165]);
    let broken = w.join_with_energy(u16::MAX);
    assert_eq!(energies(&w.step_one(), broken), [10_000]);
}

fn set_run(w: &mut TestWorld, c: ConnId, run: bool) {
    w.send(c, ClientMessage::SetRun { run });
}

#[test]
fn running_can_be_switched_on_and_off_on_the_way() {
    let (mut w, c) = joined();
    w.walk(c, 50, 32, false);
    w.step_one();
    assert_eq!(w.pos(c).x, 33);
    set_run(&mut w, c, true);
    w.step_one();
    assert_eq!(w.pos(c).x, 35);
    w.step_one();
    assert_eq!(w.pos(c).x, 37, "it stays on");
    set_run(&mut w, c, false);
    w.step_one();
    assert_eq!(w.pos(c).x, 38);
}

#[test]
fn a_switch_in_the_same_tick_as_a_click_is_not_lost() {
    let (mut w, c) = joined();
    w.walk(c, 50, 32, false);
    set_run(&mut w, c, true);
    w.step_one();
    assert_eq!(w.pos(c).x, 34);
}
