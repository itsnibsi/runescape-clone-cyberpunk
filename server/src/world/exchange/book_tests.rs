#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "test fixtures cast small rolls and slot indices"
)]
use super::book::{BOUGHT_STEP_TICKS, Book, Fill, NewOffer, Prices, Refused, total};
use crate::persist::offers::{Offer, OffersSnapshot};
use crate::world::npc::Rng;
use shared::exchange::{Limit, Rules};
use shared::inventory::MAX_STACK;
use std::collections::BTreeMap;

const SCRAP: u32 = 1;
const WIRE: u32 = 2;
const RARE: u32 = 3;

fn rules() -> Rules {
    Rules {
        slots: 6,
        tax_percent: 1,
        limit_window_beats: 1000,
        price_trades: 4,
        limit: vec![
            Limit {
                up_to: Some(10),
                count: 1000,
            },
            Limit {
                up_to: None,
                count: 10,
            },
        ],
    }
}

/// Scrap and wire are cheap, the rare thing is not.
fn limit_of(item: u32) -> u32 {
    rules().limit_for(if item == RARE { 500 } else { 3 })
}

fn sell(slot: u8, item: u32, quantity: u32, price: u32) -> NewOffer {
    NewOffer {
        slot,
        buying: false,
        item,
        price,
        quantity,
    }
}

fn buy(slot: u8, item: u32, quantity: u32, price: u32) -> NewOffer {
    NewOffer {
        buying: true,
        ..sell(slot, item, quantity, price)
    }
}

fn place(book: &mut Book, owner: i64, new: NewOffer) -> Vec<Fill> {
    place_at(book, owner, new, 0)
}

fn place_at(book: &mut Book, owner: i64, new: NewOffer, now: u64) -> Vec<Fill> {
    book.place(owner, new, now, &rules(), &limit_of)
        .expect("placed")
}

fn offer(book: &Book, owner: i64, slot: u8) -> Offer {
    book.offer(owner, slot).expect("an offer")
}

/// `(seller, count, price)` of each fill.
fn told(fills: &[Fill]) -> Vec<(i64, u32, u32)> {
    fills.iter().map(|f| (f.seller, f.count, f.price)).collect()
}

#[test]
fn the_cheapest_goes_first_then_the_oldest_at_the_older_offers_price() {
    let mut book = Book::default();
    place(&mut book, 1, sell(0, SCRAP, 5, 4));
    place(&mut book, 2, sell(0, SCRAP, 5, 3));
    place(&mut book, 3, sell(0, SCRAP, 5, 3));
    place(&mut book, 4, sell(0, SCRAP, 5, 9));
    let fills = place(&mut book, 9, buy(0, SCRAP, 12, 5));
    assert_eq!(told(&fills), [(2, 5, 3), (3, 5, 3), (1, 2, 4)]);
    let mine = offer(&book, 9, 0);
    assert_eq!((mine.traded, mine.items, mine.open()), (12, 12, false));
    // Change on what was bid and not asked: 10 at 2 under, 2 at 1 under.
    assert_eq!(mine.scrip, 22);
}

#[test]
fn a_seller_gets_the_highest_bid_and_the_older_bid_sets_the_price() {
    let mut book = Book::default();
    place(&mut book, 1, buy(0, SCRAP, 2, 5));
    place(&mut book, 2, buy(0, SCRAP, 2, 7));
    place(&mut book, 3, buy(0, SCRAP, 2, 7));
    let fills = place(&mut book, 9, sell(0, SCRAP, 5, 4));
    let buyers: Vec<(i64, u32, u32)> = fills.iter().map(|f| (f.buyer, f.count, f.price)).collect();
    assert_eq!(buyers, [(2, 2, 7), (3, 2, 7), (1, 1, 5)]);
    assert_eq!(offer(&book, 2, 0).scrip, 0, "the bidder paid what was bid");
    // 33 Scrip in three trades, none big enough for a whole Scrip of tax.
    assert_eq!(offer(&book, 9, 0).scrip, 33);
}

#[test]
fn part_fills_wait_and_the_rest_keeps_looking() {
    let mut book = Book::default();
    place(&mut book, 1, sell(0, SCRAP, 10, 3));
    let fills = place(&mut book, 2, buy(0, SCRAP, 4, 3));
    assert_eq!(told(&fills), [(1, 4, 3)]);
    let theirs = offer(&book, 1, 0);
    assert_eq!((theirs.traded, theirs.scrip, theirs.open()), (4, 12, true));
    assert_eq!(told(&place(&mut book, 3, buy(0, SCRAP, 9, 3))), [(1, 6, 3)]);
    assert_eq!(offer(&book, 3, 0).left(), 3);
}

#[test]
fn nobody_trades_with_themself() {
    let mut book = Book::default();
    place(&mut book, 1, sell(0, SCRAP, 5, 3));
    assert!(place(&mut book, 1, buy(1, SCRAP, 5, 9)).is_empty());
    let fills = place(&mut book, 2, buy(0, SCRAP, 2, 9));
    assert_eq!(told(&fills), [(1, 2, 3)]);
    assert!(
        book.rematch(0, &rules(), &limit_of).is_empty(),
        "still only their own left"
    );
}

#[test]
fn the_tax_is_one_in_a_hundred_of_each_trade_rounded_down() {
    let mut book = Book::default();
    place(&mut book, 1, sell(0, SCRAP, 1000, 7));
    let fills = place(&mut book, 2, buy(0, SCRAP, 301, 7));
    assert_eq!(fills[0].tax, 21, "2107 / 100");
    assert_eq!(offer(&book, 1, 0).scrip, 2107 - 21);
}

#[test]
fn calling_off_puts_what_was_held_to_collect_and_an_empty_offer_is_gone() {
    let mut book = Book::default();
    place(&mut book, 1, sell(0, SCRAP, 10, 3));
    place(&mut book, 2, buy(0, SCRAP, 4, 3));
    place(&mut book, 2, buy(1, WIRE, 5, 6));
    assert!(book.cancel(1, 0));
    assert!(!book.cancel(1, 0), "only once");
    let mine = offer(&book, 1, 0);
    assert_eq!((mine.items, mine.scrip, mine.off), (6, 12, true));
    assert!(place(&mut book, 3, buy(0, SCRAP, 1, 3)).is_empty());
    assert!(book.cancel(2, 1));
    assert_eq!(offer(&book, 2, 1).scrip, 30);
    // A part at a time.
    assert_eq!(book.take(1, 0, 4, u64::MAX), (4, 12));
    assert_eq!(offer(&book, 1, 0).items, 2);
    assert_eq!(book.take(1, 0, 99, 99), (2, 0));
    assert_eq!(book.offer(1, 0), None);
    // An open one stays, however empty.
    book.take(3, 0, 9, 9);
    assert!(book.offer(3, 0).is_some());
}

#[test]
fn offers_are_refused_for_a_bad_slot_nothing_or_too_much() {
    let mut book = Book::default();
    let rules = rules();
    let mut refused = |owner, new| book.place(owner, new, 0, &rules, &limit_of).err();
    assert_eq!(refused(1, sell(6, SCRAP, 1, 1)), Some(Refused::NoSlot));
    assert_eq!(refused(1, sell(0, SCRAP, 0, 1)), Some(Refused::Nothing));
    assert_eq!(refused(1, sell(0, SCRAP, 1, 0)), Some(Refused::Nothing));
    assert_eq!(
        refused(1, buy(0, SCRAP, 2, MAX_STACK)),
        Some(Refused::TooDear)
    );
    assert_eq!(
        refused(1, buy(0, SCRAP, u32::MAX, u32::MAX)),
        Some(Refused::TooDear)
    );
    assert_eq!(refused(1, buy(0, SCRAP, 1, MAX_STACK)), None);
    assert_eq!(refused(1, sell(0, SCRAP, 1, 1)), Some(Refused::SlotTaken));
}

#[test]
fn the_biggest_amounts_do_not_overflow() {
    let mut book = Book::default();
    let mut rules = rules();
    rules.limit = vec![Limit {
        up_to: None,
        count: u32::MAX,
    }];
    rules.tax_percent = 100;
    let all = |_| u32::MAX;
    book.place(1, sell(0, SCRAP, MAX_STACK, 1), 0, &rules, &all)
        .unwrap();
    book.place(2, buy(0, SCRAP, MAX_STACK, 1), 0, &rules, &all)
        .unwrap();
    assert_eq!(offer(&book, 2, 0).items, MAX_STACK);
    book.place(3, buy(0, WIRE, 1, MAX_STACK), 0, &rules, &all)
        .unwrap();
    let fills = book
        .place(4, sell(0, WIRE, MAX_STACK, 1), 0, &rules, &all)
        .unwrap();
    assert_eq!(fills[0].tax, u64::from(MAX_STACK), "all of it");
    let mut prices = Prices::default();
    for _ in 0..1000 {
        prices.record(SCRAP, u32::MAX, u32::MAX, 1000);
    }
    assert_eq!(prices.going(SCRAP, 1).guide, u32::MAX);
}

#[test]
fn a_buying_limit_holds_for_its_window_and_then_the_offer_trades_again() {
    let mut book = Book::default();
    let rules = rules();
    let window = rules.window_ticks();
    place(&mut book, 1, sell(0, RARE, 30, 100));
    let fills = place_at(&mut book, 2, buy(0, RARE, 30, 100), 50);
    assert_eq!(told(&fills), [(1, 10, 100)], "ten, being dear");
    assert_eq!(book.bought(2, RARE, 50), 10);
    // Another offer of theirs buys none either, and a seller passes them by.
    assert!(place_at(&mut book, 2, buy(1, RARE, 1, 100), 60).is_empty());
    assert!(place_at(&mut book, 3, sell(0, RARE, 1, 90), 60).is_empty());
    assert!(book.rematch(window, &rules, &limit_of).is_empty());
    // Rounded up to a whole minute.
    let freed = (50 + window).div_ceil(BOUGHT_STEP_TICKS) * BOUGHT_STEP_TICKS;
    assert!(!book.expire(freed - 1));
    assert!(book.expire(freed));
    let fills = book.rematch(freed, &rules, &limit_of);
    // The oldest offer first: the seller's thirty, with the buyer's older bid before the newer.
    assert_eq!(told(&fills), [(1, 10, 100)]);
    assert_eq!(book.bought(2, RARE, freed), 10);
}

#[test]
fn a_limit_keeps_what_is_left_of_its_window_over_a_restart() {
    let mut book = Book::default();
    let window = rules().window_ticks();
    place(&mut book, 1, sell(0, RARE, 30, 100));
    place_at(&mut book, 2, buy(0, RARE, 30, 100), 1000);
    let now = 1000 + window / 2;
    let stored = book.snapshot(2, now);
    let left = stored.bought[0].left;
    assert!(left >= window / 2 && left < window / 2 + BOUGHT_STEP_TICKS);
    // The world's tick starts at none again.
    let mut again = Book::default();
    let json = stored.to_json();
    again.restore(2, &OffersSnapshot::from_stored(1, &json).unwrap(), 0);
    again.restore(1, &book.snapshot(1, now), 0);
    assert_eq!(again.bought(2, RARE, left - 1), 10);
    assert_eq!(again.bought(2, RARE, left + BOUGHT_STEP_TICKS), 0);
    assert!(place(&mut again, 3, sell(0, RARE, 1, 100)).is_empty());
    // A new offer is younger than the ones read back.
    assert!(offer(&again, 3, 0).order > offer(&again, 2, 0).order);
}

#[test]
fn an_offer_in_something_no_longer_traded_is_called_off() {
    let mut book = Book::default();
    place(&mut book, 1, sell(0, SCRAP, 3, 2));
    place(&mut book, 1, sell(1, WIRE, 3, 2));
    place(&mut book, 2, buy(0, SCRAP, 2, 1));
    let gone = book.retire(|item| item != SCRAP);
    assert_eq!(gone, [(1, 0), (2, 0)]);
    assert_eq!(offer(&book, 1, 0).items, 3);
    assert_eq!(offer(&book, 2, 0).scrip, 2);
    assert!(offer(&book, 1, 1).open());
}

#[test]
fn the_guide_price_is_the_average_of_the_last_trades_and_the_value_until_then() {
    let mut prices = Prices::default();
    let going = prices.going(SCRAP, 4);
    assert_eq!((going.guide, going.last, going.volume), (4, None, 0));
    prices.record(SCRAP, 1, 100, 2);
    prices.record(SCRAP, 3, 10, 2);
    prices.record(SCRAP, 1, 30, 2);
    let going = prices.going(SCRAP, 4);
    assert_eq!((going.guide, going.last, going.volume), (15, Some(30), 4));
}

/// Items by kind, and Scrip, that are anywhere: in hand, in an offer's escrow, waiting, or destroyed as tax.
#[derive(Debug, Default, PartialEq, Eq)]
struct Everything {
    items: BTreeMap<u32, u64>,
    scrip: u64,
}

const PEOPLE: i64 = 5;
const EACH_ITEMS: u64 = 3000;
const EACH_SCRIP: u64 = 100_000;

fn count(book: &Book, hands: &BTreeMap<(i64, u32), u64>, purses: &[u64], tax: u64) -> Everything {
    let mut all = Everything {
        scrip: purses.iter().sum::<u64>() + tax,
        ..Everything::default()
    };
    for (&(_, item), &n) in hands {
        *all.items.entry(item).or_default() += n;
    }
    for owner in 0..PEOPLE {
        for (_, o) in book.offers(owner) {
            all.scrip += o.scrip;
            *all.items.entry(o.item).or_default() += u64::from(o.items);
            if o.buying {
                all.scrip += total(o.price, o.left());
            } else {
                *all.items.entry(o.item).or_default() += u64::from(o.left());
            }
        }
    }
    all
}

#[test]
fn ten_thousand_random_steps_make_and_lose_nothing() {
    let rules = rules();
    let mut rng = Rng(7);
    let mut book = Book::default();
    let items = [SCRAP, WIRE, RARE];
    let mut hands: BTreeMap<(i64, u32), u64> = (0..PEOPLE)
        .flat_map(|p| items.map(|i| ((p, i), EACH_ITEMS)))
        .collect();
    let mut purses = vec![EACH_SCRIP; PEOPLE as usize];
    let (mut tax, mut now, mut trades) = (0u64, 0u64, 0usize);
    let start = count(&book, &hands, &purses, tax);
    for step in 0..10_000 {
        let who = rng.between(0, PEOPLE as u64 - 1) as i64;
        let slot = rng.between(0, 6) as u8;
        now += rng.between(0, 40);
        let mut fills = Vec::new();
        match rng.between(0, 9) {
            0..=4 => {
                let new = NewOffer {
                    slot,
                    buying: rng.between(0, 1) == 0,
                    item: items[rng.between(0, 2) as usize],
                    price: rng.between(0, 8) as u32,
                    quantity: rng.between(0, 60) as u32,
                };
                let cost = if new.buying {
                    total(new.price, new.quantity)
                } else {
                    u64::from(new.quantity)
                };
                let has = if new.buying {
                    purses[who as usize]
                } else {
                    hands[&(who, new.item)]
                };
                if cost <= has && book.check(who, new, &rules).is_ok() {
                    fills = book.place(who, new, now, &rules, &limit_of).unwrap();
                    if new.buying {
                        purses[who as usize] -= cost;
                    } else {
                        *hands.get_mut(&(who, new.item)).unwrap() -= cost;
                    }
                }
            }
            5 => {
                book.cancel(who, slot);
            }
            6 | 7 => {
                if let Some(o) = book.offer(who, slot) {
                    let (items, scrip) =
                        book.take(who, slot, rng.between(0, 80) as u32, rng.between(0, 2000));
                    *hands.get_mut(&(who, o.item)).unwrap() += u64::from(items);
                    purses[who as usize] += scrip;
                }
            }
            8 => {
                if book.expire(now) {
                    fills = book.rematch(now, &rules, &limit_of);
                }
            }
            _ if rng.between(0, 4) > 0 => {
                book.cancel(who, slot);
            }
            _ => {
                // A restart: everything is written out and read back into a new book, on tick none.
                let mut again = Book::default();
                for owner in 0..PEOPLE {
                    again.restore(owner, &book.snapshot(owner, now), 0);
                }
                book = again;
                now = 0;
            }
        }
        trades += fills.len();
        tax += fills.iter().map(|f| f.tax).sum::<u64>();
        assert!(fills.iter().all(|f| f.buyer != f.seller), "step {step}");
        assert_eq!(count(&book, &hands, &purses, tax), start, "step {step}");
    }
    assert!(trades > 150 && tax > 0, "{trades} trades, {tax} tax");
}
