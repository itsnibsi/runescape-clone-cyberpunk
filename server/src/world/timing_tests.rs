//! What the short tick is for: things start at once and still take their full time.

use crate::harness::TestWorld;
use crate::world::player::ConnId;

fn joined() -> (TestWorld, ConnId) {
    let mut w = TestWorld::new();
    let c = w.join();
    w.step_one();
    (w, c)
}

#[test]
fn a_step_starts_on_the_next_tick_and_takes_a_whole_beat() {
    let (mut w, c) = joined();
    w.walk(c, 20, 32, false);
    w.step_one();
    assert_eq!(w.pos(c).x, 31);
    w.step(5);
    assert_eq!(w.pos(c).x, 31);
    w.step_one();
    assert_eq!(w.pos(c).x, 30);
}

#[test]
fn clicking_again_does_not_make_you_faster() {
    let (mut w, c) = joined();
    for _ in 0..6 {
        w.walk(c, 20, 32, false);
        w.step_one();
    }
    assert_eq!(w.pos(c).x, 31);
}

#[test]
fn turning_around_waits_for_the_step_under_way() {
    let (mut w, c) = joined();
    w.walk(c, 20, 32, false);
    w.step(2);
    w.walk(c, 40, 32, false);
    w.step(4);
    assert_eq!(w.pos(c).x, 31, "still finishing the first step");
    w.step_one();
    assert_eq!(w.pos(c).x, 32);
}
