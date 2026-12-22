//! The events and verbs a shop or a bank is scripted with (cut 6): `buy:` and `sell:` handlers, `trade`, `open_bank`
//! and `open_shop`.
use super::demo::open_map;
use super::player::{ConnId, PlayerId};
use super::scene::{ItemInfo, NpcLife, Scene, SceneNpc, SceneObject};
use super::work_fixture::id_of;
use super::*;
use crate::harness::TestWorld;
use crate::script::{ScriptHost, ScriptSource};
use shared::content::Content;
use shared::coords::TileCoord;
use shared::inventory::MAX_STACK;
use shared::protocol::{ClientMessage, LostStack, ServerMessage};
use shared::reach::Footprint;

const WINDOW: u32 = 90;
const BEL: u32 = 1;
const ALL: u32 = u32::MAX;

fn t(x: i32, y: i32) -> TileCoord {
    TileCoord::new(x, y, 0)
}

fn item(name: &str) -> u32 {
    id_of(&format!("item.{name}"))
}

fn stall() -> u32 {
    id_of("shop.junction_stall")
}

fn content() -> Content {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    Content::load(&root).unwrap()
}

fn scripts(code: &str) -> Result<ScriptHost, Vec<String>> {
    let source = ScriptSource {
        name: "test.luau".into(),
        code: code.into(),
    };
    ScriptHost::load(&[source], &content())
}

/// Opens the shop and the bank as the shipped scripts do, then `code`.
const OPENING: &str = r#"
on_npc("*", "Trade", function() open_shop() end)
on_object("*", "Bank", function() open_bank() end)
"#;

/// Says what `trade` answered at the item's value.
const PLAIN: &str = r#"
on_event("buy:*", function(e) message(trade(e.value, "item.scrip")) end)
on_event("sell:*", function(e) message(trade(math.max(e.value // 2, 1), "item.scrip")) end)
"#;

/// The pack, the shelf, and what has been audited since last asked.
type State = (
    Vec<(u32, u32)>,
    Vec<(u32, u32)>,
    Vec<(u32, i64, &'static str)>,
);

struct Stall {
    w: TestWorld,
    c: ConnId,
    id: PlayerId,
}

/// Bel west of the player keeping a stall of three hard hats, a window to the east, run by `code`.
fn stall_run_by(code: &str, given: &[&str]) -> Stall {
    let info = |name: &str, stackable, value, tradeable| {
        let info = ItemInfo {
            name: name.into(),
            stackable,
            weight_g: 100,
            wear: None,
            value,
            tradeable,
            gear: None,
            heal: 0,
            implant: None,
            charge: 0,
        };
        (item(name), info)
    };
    let scene = Scene {
        npcs: vec![SceneNpc {
            when: None,
            npc: 7,
            name: "Bel".into(),
            pos: t(32, 32),
            size: 1,
            options: vec!["Trade".into()],
            life: NpcLife {
                shop: Some(stall()),
                ..NpcLife::default()
            },
        }],
        objects: [(
            (WINDOW, 34, 32, 0),
            SceneObject {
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
            },
        )]
        .into(),
        items: [
            info("hard_hat", false, 14, true),
            info("scrap_steel", false, 4, true),
            info("scrip", true, 1, true),
            info("rag", false, 9, false),
        ]
        .into(),
        shops: [(stall(), vec![(item("hard_hat"), 3)])].into(),
        currency: item("scrip"),
        ..Scene::default()
    };
    let cfg = WorldConfig {
        dev: true,
        autosave_ticks: 0,
        ..WorldConfig::default()
    };
    let mut w = TestWorld::with_scene(cfg, open_map(), scene);
    let host = scripts(&format!("{OPENING}{code}")).unwrap();
    w.world.set_scripts_quietly(host, None);
    let c = w.join_as("Teller", t(33, 32));
    w.step(1);
    for what in given {
        let text = format!("::item {what}");
        w.send(c, ClientMessage::Say { text });
        w.step(1);
    }
    w.world.drain_saves();
    let id = w.world.player_for(c).unwrap();
    Stall { w, c, id }
}

impl Stall {
    fn send(&mut self, msg: ClientMessage) -> Vec<Outbound> {
        self.w.send(self.c, msg);
        self.w.step(1)
    }

    fn open(&mut self) -> Vec<Outbound> {
        let mut out = self.send(ClientMessage::InteractNpc {
            entity: BEL,
            option: 0,
            run: false,
        });
        out.extend(self.w.step(20));
        out
    }

    fn click_window(&mut self) -> Vec<Outbound> {
        let mut out = self.send(ClientMessage::InteractObject {
            object: WINDOW,
            x: 34,
            y: 32,
            option: 0,
            run: false,
        });
        out.extend(self.w.step(20));
        out
    }

    /// Buy from the first shelf slot.
    fn buy(&mut self, amount: u32) -> Vec<String> {
        let out = self.send(ClientMessage::Buy {
            slot: 0,
            item: item("hard_hat"),
            amount,
        });
        self.told(&out)
    }

    fn sell(&mut self, name: &str, amount: u32) -> Vec<String> {
        let held = self.w.world.inventory(self.id);
        let slot = held.iter().find(|s| s.item == item(name)).unwrap().slot;
        let out = self.send(ClientMessage::Sell {
            slot,
            item: item(name),
            amount,
        });
        self.told(&out)
    }

    fn told(&self, out: &[Outbound]) -> Vec<String> {
        out.iter()
            .filter(|o| o.conn == self.c)
            .filter_map(|o| match &o.msg {
                ServerMessage::GameMessage { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// The pack and the shelf, and how many saves and audit lines there have been since last asked.
    fn state(&mut self) -> State {
        let pack = self.w.world.inventory(self.id);
        let shelf = self.w.world.shelf(stall());
        let saves = self.w.world.drain_saves();
        (
            pack.iter().map(|s| (s.item, s.count)).collect(),
            shelf.iter().map(|s| (s.item, s.count)).collect(),
            saves
                .into_iter()
                .flat_map(|s| s.audit)
                .map(|a| (a.item, a.count, a.reason))
                .collect(),
        )
    }
}

#[test]
fn a_script_opens_the_shop_and_the_bank() {
    let mut s = stall_run_by("", &[]);
    let out = s.open();
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::ShopOpened { shop, .. } if shop == stall())),
        "{out:?}"
    );
    let out = s.click_window();
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::BankOpened { .. }))
    );
}

#[test]
fn a_shop_can_be_opened_by_its_key_from_anything() {
    let code = r#"
        on_object("*", "Bank", function() message(tostring(open_shop("shop.junction_stall"))) end)
    "#;
    let mut s = stall_run_by("", &[]);
    let host = scripts(code).unwrap();
    s.w.world.set_scripts_quietly(host, None);
    let out = s.click_window();
    assert!(
        out.iter()
            .any(|o| matches!(o.msg, ServerMessage::ShopOpened { .. })),
        "{out:?}"
    );
}

#[test]
fn a_trade_handler_is_told_what_was_asked() {
    let code = r#"
        local function tell(e)
            message(`{e.key} {e.keeper} {e.shop} {e.item} {e.amount} {e.value} {e.tradeable} {e.stock} {e.buy_back} {e.actor.name}`)
        end
        on_event("buy:*", tell)
        on_event("sell:shop.junction_stall", tell)
        on_event("sell:*", function() message("the general one") end)
    "#;
    let mut s = stall_run_by(code, &["rag"]);
    s.open();
    assert_eq!(
        s.buy(2),
        ["buy:shop.junction_stall Bel shop.junction_stall item.hard_hat 2 14 true 3 0 Teller"]
    );
    assert_eq!(
        s.sell("rag", ALL),
        ["sell:shop.junction_stall Bel shop.junction_stall item.rag nil 9 false 0 0 Teller"]
    );
}

#[test]
fn trade_does_as_many_as_fit_and_says_what_stopped_it() {
    let mut s = stall_run_by(PLAIN, &["scrip 30"]);
    s.open();
    assert_eq!(s.buy(5), ["money"]);
    let (pack, shelf, audit) = s.state();
    assert_eq!(
        pack,
        [
            (item("scrip"), 2),
            (item("hard_hat"), 1),
            (item("hard_hat"), 1)
        ]
    );
    assert_eq!(shelf, [(item("hard_hat"), 1)]);
    assert_eq!(
        audit,
        [
            (item("hard_hat"), 2, "shop_buy"),
            (item("scrip"), -28, "shop_buy")
        ]
    );
    let nearly = format!("::item scrip {}", MAX_STACK - 3);
    s.send(ClientMessage::Say { text: nearly });
    s.w.world.drain_saves();
    // Two scrip held and `MAX_STACK - 3` more: one more fits, and a hat fetches seven.
    assert_eq!(s.sell("hard_hat", ALL), ["purse"]);
    assert_eq!(s.state().2, []);
    assert_eq!(s.buy(2), ["stock"]);
}

#[test]
fn a_handler_that_refuses_changes_nothing() {
    let code = r#"on_event("buy:*", function() message("no") end)"#;
    let mut s = stall_run_by(code, &["scrip 100"]);
    s.open();
    let before = s.state();
    assert_eq!(s.buy(1), ["no"]);
    assert_eq!(s.state(), before);
}

#[test]
fn a_handler_that_fails_or_waits_changes_nothing() {
    for body in [
        "error('no') trade(1, 'item.scrip')",
        "wait_ticks(1) trade(1, 'item.scrip')",
        "say('hello') trade(1, 'item.scrip')",
        "trade(0, 'item.scrip')",
        "trade(1, 'item.nothing_of_the_kind')",
        "while true do end",
    ] {
        let code = format!("on_event('buy:*', function(e) if e.amount then {body} end end)");
        let mut s = stall_run_by("", &["scrip 100"]);
        s.open();
        // A key that does not exist is refused at load, so it is made up as the script runs.
        let code = code.replace("'item.nothing_of_the_kind'", "'item.' .. 'nothing'");
        let host = scripts(&format!("{OPENING}{code}")).unwrap();
        s.w.world.set_scripts_quietly(host, None);
        let before = s.state();
        assert_eq!(s.buy(1), [""; 0], "{body}");
        s.w.step(5);
        assert_eq!(s.state(), before, "{body}");
    }
}

#[test]
fn one_request_is_traded_once() {
    let code = r#"
        on_event("buy:*", function(e)
            message(trade(e.value, "item.scrip"))
            message(trade(e.value, "item.scrip"))
        end)
    "#;
    let mut s = stall_run_by(code, &["scrip 100"]);
    s.open();
    assert_eq!(s.buy(1), ["ok"]);
    assert_eq!(s.state().1, [(item("hard_hat"), 2)]);
}

#[test]
fn there_is_nothing_to_trade_outside_a_trade() {
    let code = r#"
        on_npc("*", "Trade", function() trade(1, "item.scrip") open_shop() end)
    "#;
    let mut s = stall_run_by("", &["scrip 100"]);
    let host = scripts(code).unwrap();
    s.w.world.set_scripts_quietly(host, None);
    let before = s.state();
    let out = s.open();
    assert!(
        !out.iter()
            .any(|o| matches!(o.msg, ServerMessage::ShopOpened { .. }))
    );
    assert_eq!(s.state(), before);
}

#[test]
fn the_money_is_never_traded_for_itself() {
    let mut s = stall_run_by(PLAIN, &["scrip 10"]);
    s.open();
    let before = s.state();
    assert_eq!(s.sell("scrip", ALL), ["shelf"]);
    assert_eq!(s.state(), before);
}

#[test]
fn a_counter_sells_back_what_is_held_and_takes_nothing() {
    let mut s = stall_run_by(PLAIN, &["scrip 100", "scrap_steel"]);
    let counter = stall();
    s.w.world.buy_backs.insert(counter, 3);
    s.w.world.players.get_mut(&s.id).unwrap().lost = vec![LostStack {
        item: item("hard_hat"),
        count: 2,
        ticks_left: 100_000,
    }];
    s.open();
    assert_eq!(s.buy(ALL), ["ok"]);
    assert!(s.w.world.players[&s.id].lost.is_empty());
    assert_eq!(s.sell("scrap_steel", 1), ["shelf"]);
}

#[test]
fn a_trade_event_names_a_shop_that_exists() {
    for code in [
        "on_event('buy:shop.gone', function() end)",
        "on_event('sell:npc.mara', function() end)",
    ] {
        assert!(scripts(code).is_err(), "{code}");
    }
}

/// The client shows prices from its own copy of the rule, which must say what the script charges.
#[test]
fn the_clients_prices_are_the_scripts() {
    use shared::shop::{buy_back_price, buy_price, sell_price};
    let sources = crate::script::read_sources(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../content"),
    )
    .unwrap();
    let host = ScriptHost::load(&sources, &content()).unwrap();
    let values = (0..300).chain([u32::MAX / 3, u32::MAX - 1, u32::MAX]);
    for value in values {
        let ask = |name: &str, args: &[i64]| host.formula(name, args).unwrap();
        let v = i64::from(value);
        assert_eq!(
            ask("buy_price", &[v]),
            i64::from(buy_price(value)),
            "{value}"
        );
        assert_eq!(
            ask("sell_price", &[v]),
            i64::from(sell_price(value)),
            "{value}"
        );
        for times in [1, 3, 7] {
            assert_eq!(
                ask("buy_back_price", &[v, i64::from(times)]),
                i64::from(buy_back_price(value, times)),
                "{value} x {times}"
            );
        }
    }
}

#[test]
fn money_has_to_stack() {
    let code = r#"on_event("sell:*", function() message(trade(1, "item.hard_hat")) end)"#;
    let mut s = stall_run_by(code, &["scrap_steel"]);
    s.open();
    let before = s.state();
    assert_eq!(s.sell("scrap_steel", 1), [""; 0]);
    assert_eq!(s.state(), before);
}

#[test]
fn a_trade_waits_its_turn_for_script_time() {
    let mut s = stall_run_by(PLAIN, &["scrip 100"]);
    s.open();
    s.w.world.set_script_budget(0);
    let before = s.w.world.script_deferred();
    let buy = ClientMessage::Buy {
        slot: 0,
        item: item("hard_hat"),
        amount: 1,
    };
    // One script always runs in a tick; the second request of the same tick finds the time spent.
    s.w.send(s.c, buy.clone());
    s.w.send(s.c, buy);
    let out = s.w.step(1);
    assert_eq!(s.told(&out), ["ok"]);
    assert_eq!(s.w.world.script_deferred(), before + 1);
    assert_eq!(s.state().1, [(item("hard_hat"), 2)]);
}
