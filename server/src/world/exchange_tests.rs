#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small literals and slot indices"
)]
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::{ItemInfo, NpcLife, Scene, SceneNpc};
use super::*;
use crate::harness::TestWorld;
use crate::persist::offers::StoredExchange;
use shared::coords::TileCoord;
use shared::exchange::{Limit, Rules};
use shared::inventory::SlotItem;
use shared::protocol::{ClientMessage, ExchangeOffer, ServerMessage};
use std::collections::BTreeMap;

const SCRAP: u32 = 11;
const SCRIP: u32 = 12;
const KEEPSAKE: u32 = 13;
const FISH: u32 = 15;
/// The clerk is the only creature in the world.
const CLERK: u32 = 1;
const WINDOW_BEATS: u32 = 200;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn rules() -> Rules {
    Rules {
        slots: 3,
        tax_percent: 10,
        limit_window_beats: WINDOW_BEATS,
        price_trades: 5,
        limit: vec![Limit {
            up_to: None,
            count: 12,
        }],
    }
}

fn world_with(items: &[(u32, &str, bool, bool)], exchange: Option<Rules>) -> TestWorld {
    let info = |name: &str, stackable, tradeable| ItemInfo {
        name: name.into(),
        stackable,
        weight_g: 100,
        wear: None,
        value: 3,
        tradeable,
        gear: None,
        heal: 0,
        implant: None,
        charge: 0,
    };
    let scene = Scene {
        items: (items.iter())
            .map(|&(id, name, stacks, traded)| (id, info(name, stacks, traded)))
            .collect(),
        titles: (items.iter())
            .map(|&(id, name, ..)| (id, name.to_string()))
            .collect(),
        currency: SCRIP,
        npcs: vec![SceneNpc {
            when: None,
            npc: 7,
            name: "Clerk".into(),
            pos: t(32, 33),
            size: 1,
            options: vec!["Exchange".into()],
            life: NpcLife::default(),
        }],
        ..Scene::default()
    };
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        exchange,
        ..WorldConfig::default()
    };
    TestWorld::with_scene(cfg, open_map(), scene)
}

const ITEMS: [(u32, &str, bool, bool); 4] = [
    (SCRAP, "scrap", false, true),
    (SCRIP, "Scrip", true, true),
    (KEEPSAKE, "keepsake", false, false),
    (FISH, "fish", true, true),
];

fn world() -> TestWorld {
    world_with(&ITEMS, Some(rules()))
}

/// Someone beside the clerk, carrying `(slot, item, count)`.
fn person(w: &mut TestWorld, name: &str, x: i32, items: &[(u8, u32, u32)]) -> ConnId {
    let c = w.join_with(name, t(x, 32), |p| {
        p.inventory = items
            .iter()
            .map(|&(slot, item, count)| SlotItem { slot, item, count })
            .collect();
    });
    w.step(1);
    c
}

fn pid(w: &TestWorld, c: ConnId) -> PlayerId {
    w.world.player_for(c).expect("has a player")
}

fn send(w: &mut TestWorld, c: ConnId, msg: ClientMessage) -> Vec<Outbound> {
    w.send(c, msg);
    w.step(1)
}

fn talk(w: &mut TestWorld, c: ConnId) -> Vec<Outbound> {
    let msg = ClientMessage::InteractNpc {
        entity: CLERK,
        option: 0,
        run: false,
    };
    let mut out = send(w, c, msg);
    out.extend(w.beats(3));
    out
}

fn place(
    w: &mut TestWorld,
    c: ConnId,
    slot: u8,
    buying: bool,
    item: u32,
    amount: u32,
    price: u32,
) -> Vec<Outbound> {
    let msg = ClientMessage::ExchangePlace {
        slot,
        buying,
        item,
        amount,
        price,
    };
    send(w, c, msg)
}

fn collect(w: &mut TestWorld, c: ConnId, slot: u8) -> Vec<Outbound> {
    send(w, c, ClientMessage::ExchangeCollect { slot })
}

/// The offers `c` was last shown.
fn shown(out: &[Outbound], c: ConnId) -> Option<Vec<ExchangeOffer>> {
    let mine = out.iter().filter(|o| o.conn == c);
    mine.filter_map(|o| match &o.msg {
        ServerMessage::ExchangeOpened { offers, .. } | ServerMessage::Exchange { offers } => {
            Some(offers.clone())
        }
        _ => None,
    })
    .next_back()
}

fn closed(out: &[Outbound], c: ConnId) -> bool {
    out.iter()
        .any(|o| o.conn == c && o.msg == ServerMessage::ExchangeClosed)
}

fn told(out: &[Outbound], c: ConnId) -> String {
    out.iter()
        .filter(|o| o.conn == c)
        .filter_map(|o| match &o.msg {
            ServerMessage::GameMessage { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn inv(w: &TestWorld, c: ConnId) -> Vec<(u8, u32, u32)> {
    let items = w.world.inventory(pid(w, c));
    items.iter().map(|s| (s.slot, s.item, s.count)).collect()
}

/// Ann with 100 Scrip and Bo with five fish, both at the open window.
fn two() -> (TestWorld, ConnId, ConnId) {
    let mut w = world();
    let ann = person(&mut w, "Ann", 32, &[(0, SCRIP, 100)]);
    let bo = person(
        &mut w,
        "Bo",
        31,
        &[(0, FISH, 5), (1, SCRAP, 1), (2, KEEPSAKE, 1)],
    );
    for c in [ann, bo] {
        let out = talk(&mut w, c);
        assert_eq!(shown(&out, c), Some(Vec::new()), "the window opens");
    }
    w.world.drain_saves();
    w.world.drain_audit();
    (w, ann, bo)
}

#[test]
fn a_clerk_opens_the_exchange_and_someone_alone_is_told_so() {
    let mut w = world();
    let ann = person(&mut w, "Ann", 32, &[]);
    let out = talk(&mut w, ann);
    assert!(
        out.iter().any(|o| o.msg
            == ServerMessage::ExchangeOpened {
                slots: 3,
                offers: Vec::new()
            }),
        "{out:?}"
    );
    assert!(told(&out, ann).contains("only one trading"), "{out:?}");

    let mut w = world_with(&ITEMS, None);
    let ann = person(&mut w, "Ann", 32, &[]);
    let out = talk(&mut w, ann);
    assert_eq!(shown(&out, ann), None);
    assert!(told(&out, ann).contains("shut"), "{out:?}");
}

#[test]
fn every_intent_is_checked() {
    let (mut w, ann, bo) = two();
    let before = (inv(&w, ann), inv(&w, bo));
    for (who, slot, buying, item, amount, price) in [
        (ann, 0, true, SCRIP, 1, 1),
        (ann, 0, true, KEEPSAKE, 1, 1),
        (ann, 0, true, 999, 1, 1),
        (ann, 3, true, FISH, 1, 1),
        (ann, 0, true, FISH, 0, 1),
        (ann, 0, true, FISH, 1, 0),
        (ann, 0, true, FISH, u32::MAX, u32::MAX),
        (ann, 0, true, FISH, 11, 10),
        (bo, 0, false, FISH, 6, 1),
        (bo, 0, false, SCRAP, 2, 1),
        (bo, 0, false, KEEPSAKE, 1, 1),
    ] {
        let out = place(&mut w, who, slot, buying, item, amount, price);
        assert_eq!(shown(&out, who), None, "{item} x{amount} at {price}");
        assert!(!told(&out, who).is_empty(), "{item} x{amount} at {price}");
    }
    assert_eq!((inv(&w, ann), inv(&w, bo)), before);
    assert!(w.world.drain_saves().is_empty());

    place(&mut w, ann, 0, true, FISH, 1, 1);
    let out = place(&mut w, ann, 0, true, FISH, 1, 1);
    assert!(told(&out, ann).contains("taken"), "{out:?}");

    // Walking off shuts the window, and nothing more is heard from it.
    w.walk(ann, 40, 32, false);
    let out = w.beats(2);
    assert!(closed(&out, ann));
    let out = place(&mut w, ann, 1, true, FISH, 1, 1);
    assert_eq!(shown(&out, ann), None);
    assert_eq!(w.world.exchange_offer(1, 1), None);
}

#[test]
fn a_trade_and_the_exchange_are_not_open_together() {
    let (mut w, ann, bo) = two();
    let entity = pid(&w, bo).0;
    send(&mut w, ann, ClientMessage::TradeRequest { entity });
    let entity = pid(&w, ann).0;
    let out = send(&mut w, bo, ClientMessage::TradeRequest { entity });
    assert!(
        !out.iter()
            .any(|o| matches!(o.msg, ServerMessage::Trade { .. })),
        "{out:?}"
    );
}

#[test]
fn placing_takes_from_the_pack_and_a_match_fills_both() {
    let (mut w, ann, bo) = two();
    let out = place(&mut w, bo, 0, false, FISH, 4, 10);
    assert_eq!(inv(&w, bo), [(0, FISH, 1), (1, SCRAP, 1), (2, KEEPSAKE, 1)]);
    assert_eq!(shown(&out, bo).unwrap().len(), 1);
    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 1);
    assert!(saves[0].snapshot.is_some() && saves[0].offers.is_some());
    assert_eq!(saves[0].audit[0].reason, "exchange_place");
    assert_eq!(saves[0].audit[0].count, -4);

    // Ann bids 15; the older offer asked 10, so that is the price and 15 of the 45 comes back.
    let out = place(&mut w, ann, 0, true, FISH, 3, 15);
    assert_eq!(inv(&w, ann), [(0, SCRIP, 55)]);
    assert!(told(&out, ann).contains("bought 3 x fish. That offer is complete."));
    assert!(told(&out, bo).contains("sold 3 x fish."), "{out:?}");
    let hers = shown(&out, ann).unwrap()[0];
    assert_eq!((hers.items, hers.scrip, hers.traded), (3, 15, 3));
    let his = shown(&out, bo).unwrap()[0];
    assert_eq!((his.items, his.scrip, his.traded), (0, 27, 3));

    let saves = w.world.drain_saves();
    assert_eq!(saves.len(), 2);
    assert_eq!(saves[0].character_id, 1);
    assert_eq!(saves[1].with, Some(1), "bound to the one who placed");
    assert_eq!(saves[0].trades.len(), 1);
    assert!(saves[1].snapshot.is_none() && saves[1].offers.is_some());
    let taxed: Vec<i64> = (saves.iter().flat_map(|s| &s.audit))
        .filter(|a| a.reason == "exchange_tax")
        .map(|a| a.count)
        .collect();
    assert_eq!(taxed, [-3]);

    collect(&mut w, ann, 0);
    assert_eq!(inv(&w, ann), [(0, SCRIP, 70), (1, FISH, 3)]);
    assert_eq!(w.world.exchange_offer(1, 0), None, "over and empty");
    let save = w.world.drain_saves().remove(0);
    assert!(save.snapshot.is_some() && save.offers.is_some());
    assert!(save.audit.iter().all(|a| a.reason == "exchange_collect"));

    let out = send(&mut w, bo, ClientMessage::ExchangeCancel { slot: 0 });
    let his = shown(&out, bo).unwrap()[0];
    assert_eq!((his.items, his.scrip, his.off), (1, 27, true));
    collect(&mut w, bo, 0);
    assert_eq!(
        inv(&w, bo),
        [
            (0, FISH, 2),
            (1, SCRAP, 1),
            (2, KEEPSAKE, 1),
            (3, SCRIP, 27)
        ]
    );
}

#[test]
fn collecting_takes_as_much_as_fits() {
    let mut w = world();
    // Scrap does not stack, so Ann's pack stays full.
    let full: Vec<(u8, u32, u32)> = std::iter::once((0, SCRIP, 100))
        .chain((1..28).map(|slot| (slot, SCRAP, 1)))
        .collect();
    let ann = person(&mut w, "Ann", 32, &full);
    let bo = person(&mut w, "Bo", 31, &[(0, SCRAP, 1)]);
    talk(&mut w, ann);
    talk(&mut w, bo);
    place(&mut w, bo, 0, false, SCRAP, 1, 2);
    place(&mut w, ann, 0, true, SCRAP, 1, 2);
    let out = collect(&mut w, ann, 0);
    assert!(told(&out, ann).contains("no room"), "{out:?}");
    assert_eq!(w.world.exchange_offer(1, 0).map(|o| o.items), Some(1));
}

#[test]
fn what_was_stored_is_taken_up_again_with_its_limits_and_retired_items_come_back() {
    let (mut w, ann, bo) = two();
    place(&mut w, bo, 0, false, FISH, 5, 2);
    place(&mut w, ann, 0, true, FISH, 4, 2);
    place(&mut w, ann, 1, true, SCRAP, 2, 5);
    let saves = w.world.saves_for_all();
    let mut stored = StoredExchange::default();
    for save in saves {
        if let Some(offers) = save.offers {
            stored.offers.push((save.character_id, offers));
        }
    }
    assert_eq!(stored.offers.len(), 1, "Ann has a limit running");
    stored.offers = (w.world.drain_saves().into_iter())
        .filter_map(|s| Some((s.character_id, s.offers?)))
        .chain(stored.offers)
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .collect();
    stored.trades = vec![(FISH, 4, 2)];

    // The next run: scrap may no longer be traded.
    let mut items = ITEMS;
    items[0].3 = false;
    let mut next = world_with(&items, Some(rules()));
    next.world.load_exchange(&stored);
    assert_eq!(next.world.exchange_offer(1, 1).map(|o| o.off), Some(true));
    let ann = person(&mut next, "Ann", 32, &[(0, SCRIP, 100)]);
    let _bo = person(&mut next, "Bo", 31, &[]);
    talk(&mut next, ann);
    let out = send(&mut next, ann, ClientMessage::ExchangeAsk { item: FISH });
    assert!(
        out.iter().any(|o| o.msg
            == ServerMessage::ExchangePrices {
                item: FISH,
                guide: 2,
                last: Some(2),
                volume: 4,
                limit: 12,
                bought: 4,
            }),
        "{out:?}"
    );
    collect(&mut next, ann, 1);
    // The offer in scrap was called off, and what it held waits.
    assert_eq!(inv(&next, ann), [(0, SCRIP, 110)]);
}

#[test]
fn a_fill_while_the_seller_is_away_waits_for_them() {
    let (mut w, ann, bo) = two();
    place(&mut w, bo, 0, false, FISH, 5, 2);
    w.world.drain_saves();
    w.leave(bo);
    w.step(100);
    assert!(w.world.player_for(bo).is_none());
    w.world.drain_saves();
    place(&mut w, ann, 0, true, FISH, 5, 2);
    let saves = w.world.drain_saves();
    let his = saves.iter().find(|s| s.character_id == 2).expect("saved");
    assert!(his.snapshot.is_none());
    assert_eq!(his.with, Some(1));
    assert_eq!(his.offers.as_ref().unwrap().offers[0].1.scrip, 9);
}

mod crash {
    use super::*;
    use crate::persist::offers::OffersSnapshot;
    use crate::persist::snapshot::CharacterSnapshot;
    use crate::persist::{
        Account, AccountRepo, AuditEntry, CharacterRepo, ExchangeRepo, LoadedCharacter,
        PersistConfig, Persistence, SaveRequest, SqliteStore, StoreError,
    };
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    const PEOPLE: [&str; 3] = ["Ann", "Bo", "Cy"];

    /// A store that writes `left` more times and then fails at everything.
    struct Dies {
        inner: SqliteStore,
        left: Arc<AtomicUsize>,
    }

    impl Dies {
        fn write(&self) -> Result<(), StoreError> {
            let spent = self
                .left
                .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1));
            spent.map(drop).map_err(|_| StoreError::NoSuchCharacter(-1))
        }
    }

    crate::persist::moderation::forward_moderation!(Dies);

    impl AccountRepo for Dies {
        async fn find_or_create(
            &self,
            username: &str,
            key: &str,
            now: i64,
        ) -> Result<Account, StoreError> {
            self.inner.find_or_create(username, key, now).await
        }

        async fn password_hash(&self, key: &str) -> Result<Option<String>, StoreError> {
            self.inner.password_hash(key).await
        }

        async fn create_account(
            &self,
            username: &str,
            key: &str,
            hash: &str,
            now: i64,
        ) -> Result<bool, StoreError> {
            self.inner.create_account(username, key, hash, now).await
        }
    }

    impl CharacterRepo for Dies {
        async fn load_or_create(
            &self,
            account: &Account,
            name: &str,
            key: &str,
            now: i64,
            spawn: CharacterSnapshot,
        ) -> Result<LoadedCharacter, StoreError> {
            self.inner
                .load_or_create(account, name, key, now, spawn)
                .await
        }

        async fn save(
            &self,
            id: i64,
            snapshot: &CharacterSnapshot,
            audit: &[AuditEntry],
            now: i64,
        ) -> Result<(), StoreError> {
            self.write()?;
            self.inner.save(id, snapshot, audit, now).await
        }

        async fn save_all(&self, saves: &[SaveRequest], now: i64) -> Result<(), StoreError> {
            self.write()?;
            self.inner.save_all(saves, now).await
        }

        async fn record(&self, audit: &[AuditEntry], now: i64) -> Result<(), StoreError> {
            self.write()?;
            self.inner.record(audit, now).await
        }
    }

    /// What one run of the server gave the database, in order.
    #[derive(Default)]
    struct Run {
        start: Vec<CharacterSnapshot>,
        /// What a tick queued, and whether the database got to it before the next.
        ticks: Vec<(Vec<SaveRequest>, bool)>,
    }

    fn pack() -> Vec<(u8, u32, u32)> {
        let mut pack = vec![(0, SCRIP, 500), (1, FISH, 20)];
        pack.extend((2..8).map(|slot| (slot, SCRAP, 1)));
        pack
    }

    /// Three people place, call off and collect at random; one of them leaves half way.
    fn random_run(seed: u64) -> Run {
        let mut rng = Rng(seed);
        // More room than usual, so that offers left standing do not stop the trading.
        let roomy = Rules {
            slots: 8,
            ..rules()
        };
        let mut w = world_with(&ITEMS, Some(roomy));
        let conns: Vec<ConnId> = (PEOPLE.iter().zip([32, 31, 33]))
            .map(|(name, x)| person(&mut w, name, x, &pack()))
            .collect();
        for &c in &conns {
            talk(&mut w, c);
        }
        let mut run = Run {
            start: (w.world.saves_for_all().into_iter())
                .filter_map(|s| s.snapshot)
                .collect(),
            ticks: Vec::new(),
        };
        w.world.drain_saves();
        let steps = 300;
        for step in 0..steps {
            if step == steps / 2 {
                w.leave(conns[2]);
                w.step(100);
            }
            let here = if step < steps / 2 { 3 } else { 2 };
            let who = conns[rng.between(0, here - 1) as usize];
            let slot = rng.between(0, 7) as u8;
            let msg = match rng.between(0, 9) {
                0..=4 => ClientMessage::ExchangePlace {
                    slot,
                    buying: rng.between(0, 1) == 0,
                    item: if rng.between(0, 1) == 0 { FISH } else { SCRAP },
                    amount: rng.between(1, 4) as u32,
                    price: rng.between(8, 14) as u32,
                },
                5 | 6 => ClientMessage::ExchangeCancel { slot },
                _ => ClientMessage::ExchangeCollect { slot },
            };
            send(&mut w, who, msg);
            // Now and then the minutes pass and buying limits run out.
            if rng.between(0, 19) == 0 {
                w.step(700);
            }
            run.ticks
                .push((w.world.drain_saves(), rng.between(0, 4) < 2));
        }
        run
    }

    /// Feed the run to a database that dies after `writes` writes. Returns how many were left over.
    async fn play(run: &Run, path: &Path, writes: usize) -> usize {
        let left = Arc::new(AtomicUsize::new(writes));
        let store = Dies {
            inner: SqliteStore::open(path).await.unwrap(),
            left: left.clone(),
        };
        let cfg = PersistConfig {
            retry_interval: Duration::from_secs(3600),
            shutdown_attempts: 1,
            ..PersistConfig::default()
        };
        let (handle, persistence) = Persistence::start_with(store, cfg);
        for (name, start) in PEOPLE.iter().zip(&run.start) {
            handle.load((*name).into(), start.clone()).await.unwrap();
        }
        for (saves, flush) in &run.ticks {
            handle.try_save_all(saves.clone());
            if *flush && handle.flush().await.is_err() {
                break;
            }
        }
        persistence.shutdown().await;
        left.load(Ordering::SeqCst)
    }

    /// Every item and Scrip in the database: packs, offers, and what the tax destroyed.
    async fn counted(path: &Path) -> BTreeMap<u32, i64> {
        let store = SqliteStore::open(path).await.unwrap();
        let mut all: BTreeMap<u32, i64> = BTreeMap::new();
        let rows: Vec<(i64, String)> =
            sqlx::query_as("SELECT schema_version, data FROM characters")
                .fetch_all(store.pool())
                .await
                .unwrap();
        for (version, data) in rows {
            let version = u32::try_from(version).unwrap();
            let snapshot = CharacterSnapshot::from_stored(version, &data).unwrap();
            for s in snapshot.inventory.iter().chain(&snapshot.bank) {
                *all.entry(s.item).or_default() += i64::from(s.count);
            }
        }
        let offers: Vec<(i64, OffersSnapshot)> = store.load_exchange(5).await.unwrap().offers;
        for (_, offer) in offers.iter().flat_map(|(_, o)| &o.offers) {
            *all.entry(offer.item).or_default() += i64::from(offer.items);
            *all.entry(SCRIP).or_default() += i64::try_from(offer.scrip).unwrap();
            let (item, each) = if offer.buying {
                (SCRIP, i64::from(offer.price))
            } else {
                (offer.item, 1)
            };
            *all.entry(item).or_default() += each * i64::from(offer.left());
        }
        let tax: (Option<i64>,) =
            sqlx::query_as("SELECT SUM(count) FROM item_audit WHERE reason = 'exchange_tax'")
                .fetch_one(store.pool())
                .await
                .unwrap();
        *all.entry(SCRIP).or_default() -= tax.0.unwrap_or(0);
        all.retain(|_, n| *n != 0);
        store.pool().close().await;
        all
    }

    #[tokio::test]
    async fn a_crash_after_any_write_loses_and_makes_nothing() {
        let wanted: BTreeMap<u32, i64> = [(SCRIP, 1500), (FISH, 60), (SCRAP, 18)].into();
        let mut taxed = 0;
        for seed in 0..3 {
            let run = random_run(seed);
            let fills: usize = (run.ticks.iter().flat_map(|(s, _)| s))
                .map(|s| s.trades.len())
                .sum();
            assert!(fills > 10, "only {fills} trades: the test is not trying");
            taxed += (run.ticks.iter().flat_map(|(s, _)| s))
                .flat_map(|s| &s.audit)
                .filter(|a| a.reason == "exchange_tax")
                .count();
            for writes in 0.. {
                let dir = tempfile::tempdir().unwrap();
                let path = dir.path().join("game.db");
                let left = play(&run, &path, writes).await;
                assert_eq!(counted(&path).await, wanted, "seed {seed}, {writes} writes");
                if left > 0 {
                    assert!(writes > 20, "only {writes} writes");
                    break;
                }
            }
        }
        assert!(taxed > 0);
    }
}
