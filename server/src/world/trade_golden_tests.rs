//! Golden transcripts for shops, buy-back counters, the bank and wearing things (cut 6): every message, container,
//! shelf and audit line, tick by tick, as the Rust rules produced them. They must stay true while the containers are
//! made generic and the rules move to scripts; change a number here only on purpose.
#![expect(
    clippy::cast_possible_truncation,
    reason = "test fixtures cast small slot indices"
)]
use super::demo::open_map;
use super::player::ConnId;
use super::scene::{ItemInfo, NpcLife, Scene, SceneNpc, SceneObject};
use super::work_fixture::{fingerprint, id_of};
use super::*;
use crate::harness::{TestWorld, gear_slot};
use shared::collision::CollisionFlags;
use shared::coords::TileCoord;
use shared::inventory::MAX_STACK;
use shared::protocol::{ClientMessage, LostStack, ServerMessage};
use shared::reach::Footprint;
use std::fmt::Write as _;

const STALL: u32 = 1;
const COUNTER: u32 = 2;
const WINDOW: u32 = 90;
/// Entity ids of the two keepers, in scene order.
const BEL: u32 = 1;
const RUTH: u32 = 2;
const ALL: u32 = u32::MAX;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn item(name: &str) -> u32 {
    id_of(&format!("item.{name}"))
}

/// Bel keeping a stall west of the player, Ruth a buy-back counter north of them, a bank window to the east.
fn world() -> TestWorld {
    let info = |name: &str, stackable, value, tradeable, wear: Option<&str>| {
        let info = ItemInfo {
            name: name.into(),
            stackable,
            weight_g: 100,
            wear: wear.map(gear_slot),
            value,
            tradeable,
            gear: None,
            heal: 0,
            implant: None,
            charge: 0,
        };
        (item(name), info)
    };
    let keeper = |name: &str, shop, x, y| SceneNpc {
        when: None,
        npc: 7,
        name: name.into(),
        pos: t(x, y),
        size: 1,
        options: vec!["Trade".into()],
        life: NpcLife {
            shop: Some(shop),
            ..NpcLife::default()
        },
    };
    let window = SceneObject {
        when: None,
        also: Vec::new(),
        work: None,
        footprint: Footprint {
            x: 34,
            y: 32,
            width: 1,
            length: 1,
            plane: 0,
        },
        rot: 0,
        standable: false,
        options: vec!["Bank".into()],
    };
    let scene = Scene {
        npcs: vec![
            keeper("Bel", STALL, 32, 32),
            keeper("Ruth", COUNTER, 33, 33),
        ],
        objects: [((WINDOW, 34, 32, 0), window)].into(),
        items: [
            info("scrap_steel", false, 4, true, None),
            info("scrip", true, 1, true, None),
            info("hard_hat", false, 14, true, Some("head")),
            info("canvas_pack", false, 6, true, Some("head")),
            info("ration_bar", false, 5, true, None),
            info("empty_tin", false, 1, true, None),
            info("rag", false, 9, false, None),
            info("copper_wire", true, 2, true, None),
            info("pipe_wrench", false, 20, true, Some("main_hand")),
            info("pry_bar", false, 12, true, Some("main_hand")),
            info("nails", true, 1, true, Some("ammo")),
        ]
        .into(),
        shops: [
            (STALL, vec![(item("hard_hat"), 3), (item("ration_bar"), 10)]),
            (COUNTER, Vec::new()),
        ]
        .into(),
        buy_backs: [(COUNTER, 3)].into(),
        currency: item("scrip"),
        ..Scene::default()
    };
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut map = open_map();
    map.add(t(34, 32), CollisionFlags::BLOCKED);
    TestWorld::with_scene(cfg, map, scene)
}

/// A world, the player in it, and everything that has happened to them.
struct Story {
    w: TestWorld,
    c: ConnId,
    log: String,
    held: String,
}

impl Story {
    fn new() -> Story {
        let mut w = world();
        let c = w.join_as("Teller", t(33, 32));
        w.step(1);
        Story {
            w,
            c,
            log: String::new(),
            held: String::new(),
        }
    }

    /// `::item` for each, without writing any of it down.
    fn given(&mut self, things: &[&str]) {
        for what in things {
            let text = format!("::item {what}");
            self.w.send(self.c, ClientMessage::Say { text });
            self.w.step(1);
        }
        self.w.world.drain_saves();
        self.w.world.drain_audit();
    }

    /// One tick: what was said and shown, what was audited, and the containers and shelves if they changed.
    fn tick(&mut self) {
        let out = self.w.step(1);
        let tick = self.w.world.tick;
        for o in out.iter().filter(|o| o.conn == self.c) {
            // A script's conversation says it is over; the built-in reply never began one.
            if !matches!(o.msg, ServerMessage::DialogueClosed) {
                writeln!(self.log, "{tick} {:?}", o.msg).unwrap();
            }
        }
        for save in self.w.world.drain_saves() {
            for a in save.audit {
                writeln!(self.log, "{tick} {} {} {}", a.item, a.count, a.reason).unwrap();
            }
        }
        for a in self.w.world.drain_audit() {
            writeln!(self.log, "{tick} world {} {} {}", a.item, a.count, a.reason).unwrap();
        }
        let id = self.w.world.player_for(self.c).unwrap();
        let held = format!(
            "pack {:?} worn {:?} bank {:?} held for them {:?} shelf {:?}",
            self.w.world.inventory(id),
            self.w.world.equipment(id),
            self.w.world.bank(id),
            self.w.world.players[&id]
                .lost
                .iter()
                .map(|s| (s.item, s.count))
                .collect::<Vec<_>>(),
            self.w.world.shelf(STALL),
        );
        if held != self.held {
            writeln!(self.log, "{tick} {held}").unwrap();
            self.held = held;
        }
    }

    fn send(&mut self, msg: ClientMessage) {
        writeln!(self.log, "> {msg:?}").unwrap();
        self.w.send(self.c, msg);
        self.tick();
        self.tick();
    }

    fn wait(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.tick();
        }
    }

    fn talk(&mut self, npc: u32) {
        self.send(ClientMessage::InteractNpc {
            entity: npc,
            option: 0,
            run: false,
        });
        self.wait(20);
    }

    fn bank(&mut self) {
        self.send(ClientMessage::InteractObject {
            object: WINDOW,
            x: 34,
            y: 32,
            option: 0,
            run: false,
        });
        self.wait(20);
    }

    /// The slot of the pack holding this item.
    fn slot(&self, name: &str) -> u8 {
        let id = self.w.world.player_for(self.c).unwrap();
        let held = self.w.world.inventory(id);
        held.iter().find(|s| s.item == item(name)).unwrap().slot
    }

    fn shelf_slot(&self, name: &str) -> u8 {
        let shelf = self.w.world.shelf(STALL);
        shelf.iter().find(|s| s.item == item(name)).unwrap().slot
    }

    fn bank_slot(&self, name: &str) -> u8 {
        let id = self.w.world.player_for(self.c).unwrap();
        let bank = self.w.world.bank(id);
        bank.iter().find(|s| s.item == item(name)).unwrap().slot
    }

    fn buy(&mut self, name: &str, amount: u32) {
        let slot = self.shelf_slot(name);
        let item = item(name);
        self.send(ClientMessage::Buy { slot, item, amount });
    }

    fn sell(&mut self, name: &str, amount: u32) {
        let slot = self.slot(name);
        let item = item(name);
        self.send(ClientMessage::Sell { slot, item, amount });
    }

    fn check(&self, recorded: u64) {
        let got = fingerprint(&self.log);
        assert_eq!(got, recorded, "the story changed:\n{}", self.log);
    }
}

#[test]
fn buying_selling_and_restocking() {
    let mut s = Story::new();
    s.given(&[
        "scrip 70",
        "scrap_steel 5",
        "copper_wire 10",
        "rag",
        "empty_tin",
    ]);
    s.talk(BEL);
    s.buy("hard_hat", 1);
    s.buy("hard_hat", 5);
    s.buy("hard_hat", 1);
    s.buy("ration_bar", 0);
    s.buy("ration_bar", ALL);
    s.sell("scrap_steel", ALL);
    s.sell("rag", 1);
    s.sell("scrip", 1);
    s.sell("empty_tin", 1);
    s.sell("copper_wire", 4);
    s.buy("copper_wire", 3);
    s.buy("scrap_steel", 2);
    // Its own lines come back one at a time, and the rest is cleared away.
    s.wait(3000);
    s.given(&["rag 10", "scrip 500"]);
    s.buy("ration_bar", ALL);
    s.buy("ration_bar", 1);
    s.send(ClientMessage::ShopClose);
    let slot = s.slot("copper_wire");
    s.send(ClientMessage::Sell {
        slot,
        item: item("copper_wire"),
        amount: 1,
    });
    s.check(1_806_710_995_248_729_121);
}

#[test]
fn pockets_that_can_hold_no_more_money() {
    let mut s = Story::new();
    let nearly = format!("scrip {}", MAX_STACK - 5);
    s.given(&[&nearly, "scrap_steel 5"]);
    s.talk(BEL);
    s.sell("scrap_steel", ALL);
    s.sell("scrap_steel", ALL);
    s.check(17_824_493_494_371_713_322);
}

#[test]
fn buying_back_what_is_held() {
    let mut s = Story::new();
    s.given(&["scrip 100"]);
    let id = s.w.world.player_for(s.c).unwrap();
    s.w.world.players.get_mut(&id).unwrap().lost = [("hard_hat", 2), ("copper_wire", 30)]
        .map(|(name, count)| LostStack {
            item: item(name),
            count,
            ticks_left: 100_000,
        })
        .into();
    s.talk(RUTH);
    let hat = item("hard_hat");
    let wire = item("copper_wire");
    s.send(ClientMessage::Buy {
        slot: 0,
        item: hat,
        amount: 1,
    });
    s.send(ClientMessage::Sell {
        slot: 0,
        item: item("scrip"),
        amount: 1,
    });
    s.send(ClientMessage::Buy {
        slot: 1,
        item: wire,
        amount: ALL,
    });
    s.send(ClientMessage::Buy {
        slot: 0,
        item: hat,
        amount: ALL,
    });
    s.send(ClientMessage::Buy {
        slot: 0,
        item: wire,
        amount: 1,
    });
    s.check(741_280_541_970_848_096);
}

#[test]
fn putting_in_and_taking_out() {
    let mut s = Story::new();
    s.given(&[
        "scrip 100",
        "scrap_steel 8",
        "hard_hat",
        "canvas_pack",
        "pipe_wrench",
        "nails 50",
    ]);
    s.send(ClientMessage::Equip {
        slot: s.slot("pipe_wrench"),
    });
    s.bank();
    let scrap = item("scrap_steel");
    s.send(ClientMessage::Deposit {
        slot: s.slot("scrap_steel"),
        amount: 3,
    });
    s.send(ClientMessage::Deposit {
        slot: s.slot("scrip"),
        amount: 40,
    });
    s.send(ClientMessage::DepositAll { worn: false });
    s.send(ClientMessage::DepositWorn {
        slot: gear_slot("main_hand") as u8,
    });
    for amount in [2, ALL] {
        let slot = s.bank_slot("scrap_steel");
        s.send(ClientMessage::Withdraw {
            slot,
            item: scrap,
            amount,
        });
    }
    for name in ["hard_hat", "canvas_pack", "nails"] {
        let slot = s.bank_slot(name);
        s.send(ClientMessage::BankEquip {
            slot,
            item: item(name),
        });
    }
    let from = s.bank_slot("hard_hat");
    s.send(ClientMessage::BankMove {
        from,
        to: 0,
        item: item("hard_hat"),
    });
    s.send(ClientMessage::DepositAll { worn: true });
    s.given(&["rag 28"]);
    let slot = s.bank_slot("scrip");
    s.send(ClientMessage::Withdraw {
        slot,
        item: item("scrip"),
        amount: 1,
    });
    s.send(ClientMessage::BankClose);
    s.send(ClientMessage::Deposit { slot: 0, amount: 1 });
    s.check(8_238_081_514_869_192_391);
}

#[test]
fn wearing_and_taking_off() {
    let mut s = Story::new();
    s.given(&["pipe_wrench", "pry_bar", "nails 50", "hard_hat"]);
    for name in ["pipe_wrench", "pry_bar", "nails", "hard_hat"] {
        let slot = s.slot(name);
        s.send(ClientMessage::Equip { slot });
    }
    s.given(&["nails 7"]);
    let slot = s.slot("nails");
    s.send(ClientMessage::Equip { slot });
    s.given(&["rag 28"]);
    s.send(ClientMessage::Unequip {
        slot: gear_slot("ammo") as u8,
    });
    s.send(ClientMessage::Unequip {
        slot: gear_slot("head") as u8,
    });
    s.check(9_310_055_662_371_226_397);
}
