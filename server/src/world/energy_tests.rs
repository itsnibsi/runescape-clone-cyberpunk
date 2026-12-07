use super::player::ConnId;
use super::{Outbound, WorldConfig};
use crate::harness::TestWorld;
use shared::constants::{RUN_DRAIN_PER_BEAT, RUN_ENERGY_MAX, RUN_REGEN_PER_BEAT};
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
    w.beats(1);
    (w, c)
}

#[test]
fn the_numbers_are_the_designed_ones() {
    assert_eq!(
        (RUN_ENERGY_MAX, RUN_DRAIN_PER_BEAT, RUN_REGEN_PER_BEAT),
        (10_000, 67, 45)
    );
}

#[test]
fn energy_is_sent_on_joining_and_only_when_it_changes() {
    let mut w = TestWorld::new();
    let c = w.join();
    assert_eq!(energies(&w.beat(), c), [10_000]);
    assert_eq!(energies(&w.beats(3), c), [0u16; 0]);
}

#[test]
fn running_drains_and_anything_else_restores() {
    let (mut w, c) = joined();
    w.walk(c, 36, 32, true);
    assert_eq!(
        energies(&w.beats(2), c),
        [9_967, 9_933, 9_900, 9_866],
        "half a beat's cost per tile"
    );
    w.walk(c, 37, 32, false);
    assert_eq!(energies(&w.beat(), c), [9_911]);
    assert_eq!(
        energies(&w.beats(2), c),
        [9_956, 10_000],
        "standing, then capped"
    );
}

#[test]
fn a_single_running_tile_costs_half_a_beat() {
    let (mut w, c) = joined();
    w.walk(c, 33, 32, true);
    assert_eq!(energies(&w.beat(), c), [9_967]);
}

#[test]
fn out_of_energy_you_walk() {
    let (mut w, c) = joined();
    let id = w.world.player_for(c).unwrap();
    w.world.set_run_energy(id, 67);
    w.walk(c, 50, 32, true);
    w.beat();
    assert_eq!(w.pos(c).x, 34, "67 is two running tiles");
    w.beat();
    assert_eq!(w.pos(c).x, 35);
    w.beat();
    assert_eq!(
        w.pos(c).x,
        36,
        "the energy coming back does not restart the run"
    );
}

#[test]
fn energy_is_saved_and_a_saved_value_is_restored_and_clamped() {
    let (mut w, c) = joined();
    w.walk(c, 36, 32, true);
    w.beats(2);
    w.leave(c);
    w.beat();
    let saves = w.world.drain_saves();
    assert_eq!(saves.last().unwrap().snapshot.run_energy, 9_866);

    let tired = w.join_with_energy(120);
    assert_eq!(
        energies(&w.beat(), tired),
        [120, 165],
        "after a beat of rest"
    );
    let broken = w.join_with_energy(u16::MAX);
    assert_eq!(energies(&w.beat(), broken), [10_000]);
}

fn set_run(w: &mut TestWorld, c: ConnId, run: bool) {
    w.send(c, ClientMessage::SetRun { run });
}

#[test]
fn running_can_be_switched_on_and_off_on_the_way() {
    let (mut w, c) = joined();
    w.walk(c, 50, 32, false);
    w.beat();
    assert_eq!(w.pos(c).x, 33);
    set_run(&mut w, c, true);
    w.beat();
    assert_eq!(w.pos(c).x, 35);
    w.beat();
    assert_eq!(w.pos(c).x, 37, "it stays on");
    set_run(&mut w, c, false);
    w.beat();
    assert_eq!(w.pos(c).x, 38);
}

#[test]
fn a_switch_in_the_same_tick_as_a_click_is_not_lost() {
    let (mut w, c) = joined();
    w.walk(c, 50, 32, false);
    set_run(&mut w, c, true);
    w.beat();
    assert_eq!(w.pos(c).x, 34);
}
