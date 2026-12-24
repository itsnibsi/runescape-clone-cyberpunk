use super::WorldConfig;
use super::player::ConnId;
use crate::harness::TestWorld;
use shared::protocol::ClientMessage;

fn joined() -> (TestWorld, ConnId) {
    let mut w = TestWorld::with_map(WorldConfig::default(), super::demo::open_map());
    let c = w.join();
    w.beats(1);
    (w, c)
}

#[test]
fn a_run_never_tires() {
    let (mut w, c) = joined();
    for round in 0..10 {
        let to = if round % 2 == 0 { 50 } else { 32 };
        let from = w.pos(c).x;
        w.walk(c, to, 32, true);
        w.beat();
        assert_eq!((w.pos(c).x - from).abs(), 2, "round {round}");
        w.beats(9);
    }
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
