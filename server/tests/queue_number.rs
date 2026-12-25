//! The line of a full server shows on the numbers page. A test binary of its own: the numbers belong to the whole
//! process, and other tests stand in lines too.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use server::numbers::NUMBERS;
use server::online::OnlineSet;

fn shown() -> String {
    let page = NUMBERS.page(0);
    let line = page
        .lines()
        .find_map(|l| l.strip_prefix("last_neon_login_queue "));
    line.unwrap().to_string()
}

#[test]
fn the_queue_on_the_page_follows_the_line() {
    let set = OnlineSet::default();
    let bob = set.claim_one_of("bob", 1).unwrap();
    let (al, cy) = (set.wait("al"), set.wait("cy"));
    assert_eq!(shown(), "2");
    drop(bob);
    let al_in = al.claim(1).unwrap();
    assert_eq!(shown(), "1");
    drop(cy);
    assert_eq!(shown(), "0");
    drop(al_in);
}
