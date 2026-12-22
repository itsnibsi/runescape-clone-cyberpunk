#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]
use shared::content::{ContentError, Defs, VarValue, VarbitDef, gather_of, load_defs, make_of};
use std::fs;
use tempfile::TempDir;

fn content(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("data")).unwrap();
    for (name, text) in files {
        let path = dir.path().join("data").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

fn load(files: &[(&str, &str)]) -> Result<Defs, Vec<ContentError>> {
    load_defs(content(files).path())
}

fn errors(text: &str) -> Vec<String> {
    load(&[("a.toml", text)])
        .expect_err(text)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Exactly one error, naming the file, a line, the key and containing `needle`.
fn assert_one_error(text: &str, key: &str, needle: &str) {
    let found = errors(text);
    assert_eq!(found.len(), 1, "{text}\n{found:?}");
    let after = found[0].strip_prefix("data/a.toml:").expect(&found[0]);
    let (line, rest) = after.split_once(": ").expect(&found[0]);
    assert!(line.parse::<u32>().is_ok(), "{found:?}");
    assert!(rest.starts_with(&format!("{key}: ")), "{found:?}");
    assert!(found[0].contains(needle), "{needle:?} not in {found:?}");
}

const NAMED: &str = "name = \"N\"\nexamine = \"E\"\n";
const NPC: &str = "name = \"N\"\nexamine = \"E\"\nmodel = \"n.tscn\"\n";

#[test]
fn each_kind_parses_with_its_defaults() {
    let text = format!(
        "[item.a]\n{NAMED}\n[npc.b]\n{NPC}\n[object.c]\n{NAMED}model = \"c.tscn\"\n\
         [var.d]\ntype = \"int\"\n[var.e]\ntype = \"bool\"\n[varbit.f]\nvar = \"var.d\"\nlsb = 0\nmsb = 3\n"
    );
    let defs = load(&[("a.toml", &text)]).unwrap();
    let item = &defs.items["item.a"];
    assert_eq!(
        (item.value, item.weight_g, item.stackable, item.tradeable),
        (0, 0, false, false)
    );
    assert!(item.actions.is_empty());
    let npc = &defs.npcs["npc.b"];
    assert_eq!((npc.combat_level, npc.size), (None, 1));
    let object = &defs.objects["object.c"];
    assert_eq!((object.width, object.length), (1, 1));
    assert_eq!(object.category, "misc");
    assert_eq!(
        (object.blocks_walk, object.blocks_projectiles),
        (true, false)
    );
    assert_eq!(defs.vars["var.d"].default, VarValue::Int(0));
    assert_eq!(defs.vars["var.e"].default, VarValue::Bool(false));
    assert!(!defs.vars["var.d"].sync);
    assert_eq!(defs.varbits["varbit.f"].var, "var.d");
}

#[test]
fn stated_values_are_read() {
    let text = format!(
        "[item.a]\n{NAMED}value = 4\nweight_g = 900\nstackable = true\ntradeable = true\n\
         [var.d]\ntype = \"int\"\ndefault = -3\nsync = true\n[var.e]\ntype = \"bool\"\ndefault = true\n"
    );
    let defs = load(&[("a.toml", &text)]).unwrap();
    let item = &defs.items["item.a"];
    assert_eq!((item.value, item.weight_g), (4, 900));
    assert_eq!(defs.vars["var.d"].default, VarValue::Int(-3));
    assert!(defs.vars["var.d"].sync);
    assert_eq!(defs.vars["var.e"].default, VarValue::Bool(true));
}

#[test]
fn files_in_subfolders_are_read_and_other_files_ignored() {
    let defs = load(&[
        ("junction/people.toml", &format!("[npc.b]\n{NPC}")),
        ("a.toml", &format!("\u{feff}[item.a]\n{NAMED}")),
        ("notes.txt", "not toml ["),
    ])
    .unwrap();
    assert_eq!((defs.items.len(), defs.npcs.len()), (1, 1));
}

#[test]
fn typos_are_rejected_with_file_and_key() {
    assert_one_error(
        &format!("[item.a]\n{NAMED}stakable = true\n"),
        "item.a",
        "stakable",
    );
    assert_one_error("[item.a]\nname = \"N\"\n", "item.a", "examine");
    assert_one_error(&format!("[item.a]\n{NAMED}value = -1\n"), "item.a", "value");
    assert_one_error(
        &format!("[item.a]\n{NAMED}value = 1.5\n"),
        "item.a",
        "value",
    );
    for bad in ["Scrap Steel", "Scrap", "1st", "_x", "a-b", "é"] {
        let key = format!("item.{bad}");
        assert_one_error(&format!("[item.\"{bad}\"]\n{NAMED}"), &key, "key");
    }
}

#[test]
fn unknown_kinds_and_stray_values_are_rejected() {
    assert_one_error(&format!("[itme.a]\n{NAMED}"), "itme", "unknown kind");
    assert_one_error("stackable = true\n", "stackable", "unknown kind");
    assert_one_error("item = 3\n", "item", "table");
    assert_one_error("[item]\na = 3\n", "item.a", "table");
}

#[test]
fn field_rules_are_enforced() {
    assert_one_error(
        "[item.a]\nname = \" \"\nexamine = \"E\"\n",
        "item.a",
        "name",
    );
    assert_one_error(
        "[item.a]\nname = \"N\"\nexamine = \"\"\n",
        "item.a",
        "examine",
    );
    assert_one_error(&format!("[npc.a]\n{NPC}size = 0\n"), "npc.a", "size");
    assert_one_error(
        &format!("[object.a]\n{NAMED}model = \"a.tscn\"\nwidth = 0\n"),
        "object.a",
        "width",
    );
    assert_one_error(
        &format!("[object.a]\n{NAMED}model = \"a.tscn\"\nlength = 0\n"),
        "object.a",
        "length",
    );
    assert_one_error(
        &format!("[object.a]\n{NAMED}model = \"a.tscn\"\noptions = [\"\"]\n"),
        "object.a",
        "empty",
    );
    assert_one_error(
        &format!("[npc.a]\n{NPC}options = [\"Talk\", \"Talk\"]\n"),
        "npc.a",
        "twice",
    );
    for reserved in ["Examine", "Walk here", "cancel"] {
        assert_one_error(
            &format!("[item.a]\n{NAMED}actions = [\"{reserved}\"]\n"),
            "item.a",
            "added by the client",
        );
    }
}

#[test]
fn wearable_items_say_where_they_go() {
    let hat = format!(
        "[item.a]\n{NAMED}actions = [\"Wear\"]\nwear = {{ slot = \"head\", model = \"worn/a.tscn\" }}\n"
    );
    let defs = load(&[("a.toml", &hat)]).unwrap();
    let wear = defs.items["item.a"].wear.as_ref().unwrap();
    assert_eq!(
        (wear.slot.as_str(), wear.model.as_str()),
        ("head", "worn/a.tscn")
    );
    let gloves = format!("[item.a]\n{NAMED}actions = [\"Wear\"]\nwear = {{ slot = \"hands\" }}\n");
    assert!(load(&[("a.toml", &gloves)]).is_ok(), "gloves do not show");
}

#[test]
fn wear_rules_are_enforced() {
    let gloves = "wear = { slot = \"hands\" }\n";
    for (fields, needle) in [
        (gloves.to_string(), "Wear or Equip"),
        (format!("actions = [\"Sip\"]\n{gloves}"), "Wear or Equip"),
        (
            format!("actions = [\"Wear\"]\nstackable = true\n{gloves}"),
            "stack",
        ),
        (
            "actions = [\"Wear\"]\nwear = { slot = \"head\" }\n".into(),
            "model",
        ),
        (
            "actions = [\"Wear\"]\nwear = { slot = \"hat\" }\n".into(),
            "hat",
        ),
        ("actions = [\"Sip\"]\n".into(), "nothing handles"),
        ("actions = [\"Drop\"]\n".into(), "added by the client"),
        ("actions = [\"Use\"]\n".into(), "added by the client"),
    ] {
        assert_one_error(&format!("[item.a]\n{NAMED}{fields}"), "item.a", needle);
    }
}

#[test]
fn var_rules_are_enforced() {
    assert_one_error("[var.a]\ntype = \"float\"\n", "var.a", "float");
    assert_one_error(
        "[var.a]\ntype = \"int\"\ndefault = true\n",
        "var.a",
        "default",
    );
    assert_one_error(
        "[var.a]\ntype = \"bool\"\ndefault = 1\n",
        "var.a",
        "default",
    );
    assert_one_error(
        "[var.a]\ntype = \"int\"\ndefault = 3000000000\n",
        "var.a",
        "default",
    );
    assert_one_error("[var.a]\ntype = \"int\"\nsnyc = true\n", "var.a", "snyc");
}

#[test]
fn varbit_rules_are_enforced() {
    let bit = |var: &str, lsb: u8, msb: u8| format!("var = \"{var}\"\nlsb = {lsb}\nmsb = {msb}\n");
    let base = "[var.i]\ntype = \"int\"\n[var.b]\ntype = \"bool\"\n";
    let one = |body: String| format!("{base}[varbit.x]\n{body}");
    assert_one_error(&one(bit("var.nope", 0, 1)), "varbit.x", "var.nope");
    assert_one_error(&one(bit("var.b", 0, 1)), "varbit.x", "int");
    assert_one_error(&one(bit("var.i", 4, 3)), "varbit.x", "msb");
    assert_one_error(&one(bit("var.i", 0, 32)), "varbit.x", "31");
    let overlap = format!(
        "{base}[varbit.x]\n{}[varbit.y]\n{}",
        bit("var.i", 0, 3),
        bit("var.i", 3, 5)
    );
    assert_one_error(&overlap, "varbit.y", "varbit.x");
}

#[test]
fn the_same_key_in_two_files_names_both() {
    let item = format!("[item.a]\n{NAMED}");
    let found = load(&[("a.toml", &item), ("b.toml", &item)]).unwrap_err();
    assert_eq!(found.len(), 1);
    let text = found[0].to_string();
    assert!(text.starts_with("data/b.toml:1: item.a: "), "{text}");
    assert!(text.contains("data/a.toml"), "{text}");
}

#[test]
fn every_problem_is_reported_in_one_run() {
    let found = load(&[
        (
            "a.toml",
            "[item.a]\nname = \"N\"\n[item.b]\nexamine = \"E\"\n",
        ),
        ("b.toml", "this is not toml ["),
        ("c.toml", "[npc.c]\nname = \"N\"\n"),
    ])
    .unwrap_err();
    let files: Vec<&str> = found.iter().map(|e| e.file.as_str()).collect();
    assert_eq!(
        files,
        ["data/a.toml", "data/a.toml", "data/b.toml", "data/c.toml"],
        "{found:?}"
    );
}

#[test]
fn a_missing_data_directory_is_an_error_and_an_empty_one_is_not() {
    let nothing = TempDir::new().unwrap();
    let found = load_defs(nothing.path()).unwrap_err();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file, "data");
    assert_eq!(load(&[]).unwrap(), Defs::default());
}

#[test]
fn varbits_read_and_write_only_their_own_bits() {
    let bits = |lsb, msb| VarbitDef {
        var: "var.i".into(),
        lsb,
        msb,
    };
    let low = bits(0, 0);
    assert_eq!(low.write(0, 1), Some(1));
    assert_eq!(low.read(-2), 0);
    let high = bits(31, 31);
    assert_eq!(high.write(0, 1), Some(i32::MIN));
    assert_eq!(high.read(-1), 1);
    let whole = bits(0, 31);
    assert_eq!(whole.write(7, u32::MAX), Some(-1));
    assert_eq!(whole.read(-1), u32::MAX);
    let middle = bits(4, 7);
    assert_eq!(middle.write(-1, 0), Some(!0xF0));
    assert_eq!(middle.write(0x0F, 0xA), Some(0xAF));
    assert_eq!(middle.read(0x1AF), 0xA);
    assert_eq!(middle.write(0, 16), None);
}

#[test]
fn npc_lines_are_read_and_checked() {
    let defs = load(&[(
        "n.toml",
        &format!(
            "[npc.a]
{NPC}says = [\"Late.\"]
"
        ),
    )])
    .unwrap();
    assert_eq!(defs.npcs["npc.a"].says, ["Late."]);
    assert_one_error(
        &format!(
            "[npc.a]
{NPC}says = [\" \"]
"
        ),
        "npc.a",
        "empty line of speech",
    );
}

const WARES: &str = r#"
[item.scrip]
name = "Scrip"
examine = "Soft."
value = 1
stackable = true
tradeable = true

[item.hat]
name = "Hat"
examine = "Hard."
value = 14
tradeable = true

[item.keepsake]
name = "Keepsake"
examine = "Yours."
value = 9

[item.fluff]
name = "Fluff"
examine = "Free."
tradeable = true
"#;

fn keeper(options: &str, shop: &str) -> String {
    format!(
        "[npc.bel]\nname = \"Bel\"\nexamine = \"Weighing.\"\nmodel = \"a.tscn\"\noptions = {options}\n{shop}\n"
    )
}

#[test]
fn a_shop_and_its_keeper_load() {
    let shop = r#"
[shop.stall]
name = "Bel's stall"
stock = [{ item = "item.hat", count = 3 }]
"#;
    let npc = keeper("[\"Trade\", \"Talk to\"]", "shop = \"shop.stall\"");
    let defs = load(&[("data/a.toml", &format!("{WARES}{shop}{npc}"))]).unwrap();
    let stall = &defs.shops["shop.stall"];
    assert_eq!(stall.name, "Bel's stall");
    assert_eq!(
        (stall.stock[0].item.as_str(), stall.stock[0].count),
        ("item.hat", 3)
    );
    assert_eq!(defs.npcs["npc.bel"].shop.as_deref(), Some("shop.stall"));
}

#[test]
fn shop_stock_is_checked() {
    let line = |item: &str, count: u32| format!("{{ item = \"{item}\", count = {count} }}");
    let twice = format!("{}, {}", line("item.hat", 1), line("item.hat", 2));
    for (stock, needle) in [
        (line("item.nothing", 1), "no such item"),
        (line("item.keepsake", 1), "cannot be traded"),
        (line("item.scrip", 1), "money"),
        (line("item.fluff", 1), "worth nothing"),
        (line("item.hat", 0), "at least 1"),
        (twice, "twice"),
    ] {
        let text = format!("{WARES}\n[shop.stall]\nname = \"Stall\"\nstock = [{stock}]\n");
        assert_one_error(&text, "shop.stall", needle);
    }
}

#[test]
fn a_shop_says_how_fast_its_shelf_restocks_and_clears() {
    let text = "[shop.usual]\nname = \"A\"\n[shop.own]\nname = \"B\"\nrestock_beats = 5\nclear_beats = 7\n";
    let defs = load(&[("a.toml", text)]).unwrap();
    let times = |key: &str| {
        let shop = &defs.shops[key];
        (shop.restock_beats, shop.clear_beats)
    };
    assert_eq!(times("shop.usual"), (50, 100));
    assert_eq!(times("shop.own"), (5, 7));
    for field in ["restock_beats", "clear_beats"] {
        let text = format!("[shop.stall]\nname = \"S\"\n{field} = 0\n");
        assert_one_error(&text, "shop.stall", "at least 1");
    }
}

#[test]
fn a_shop_has_no_more_lines_than_it_has_shelves() {
    let mut text = String::new();
    let mut stock = Vec::new();
    for n in 0..41 {
        text +=
            &format!("[item.n{n}]\nname = \"N\"\nexamine = \"N\"\nvalue = 2\ntradeable = true\n");
        stock.push(format!("{{ item = \"item.n{n}\", count = 1 }}"));
    }
    text += &format!(
        "[shop.stall]\nname = \"Stall\"\nstock = [{}]\n",
        stock.join(", ")
    );
    assert_one_error(&text, "shop.stall", "40");
}

#[test]
fn trade_and_a_shop_come_together() {
    let shop = "[shop.stall]\nname = \"Stall\"\nstock = []\n";
    for (npc, needle) in [
        (keeper("[\"Trade\"]", ""), "Trade"),
        (keeper("[\"Talk to\"]", "shop = \"shop.stall\""), "Trade"),
        (
            keeper("[\"Trade\"]", "shop = \"shop.gone\""),
            "no such shop",
        ),
        // Something that exists but is not a shop.
        (keeper("[\"Trade\"]", "shop = \"npc.bel\""), "no such shop"),
    ] {
        assert_one_error(&format!("{shop}{npc}"), "npc.bel", needle);
    }
}

/// An item to gather, a tool for it, and an object that gives it with `gather` as written.
/// The work stats, as `content/data/core/stats.toml` declares them.
const WORK_STATS: &str = "[stat.salvaging]\nname = \"S\"\norder = 0\ndata = { gather = \"Salvage\" }\n\
    [stat.fabrication]\nname = \"F\"\norder = 1\ndata = { make = \"Fabricate\" }\n\
    [stat.cooking]\nname = \"C\"\norder = 2\ndata = { make = \"Cook\" }\n\
    [stat.fishing]\nname = \"Fi\"\norder = 3\ndata = { gather = \"Fish\" }\n";

fn gathering(gather: &str, option: &str) -> String {
    format!(
        "{WORK_STATS}[item.scrap]\n{NAMED}\n[item.bar]\n{NAMED}\n[object.heap]\n{NAMED}model = \"h.tscn\"\n\
         options = [\"{option}\"]\ndata.gather = {{ {gather} }}\n"
    )
}

const HEAP: &str = "stat = \"stat.salvaging\", level = 5, xp = 20, item = \"item.scrap\", \
                    tool = \"item.bar\", chance = [45, 85]";

#[test]
fn what_can_be_gathered_is_read_from_objects_and_npcs() {
    let defs = load(&[("a.toml", &gathering(HEAP, "Salvage"))]).unwrap();
    let gather = gather_of(&defs.objects["object.heap"].data)
        .unwrap()
        .unwrap();
    assert_eq!(
        (gather.stat.as_str(), gather.level, gather.xp),
        ("stat.salvaging", 5, 20)
    );
    assert_eq!(gather.item, "item.scrap");
    assert_eq!(gather.tool.as_deref(), Some("item.bar"));
    assert_eq!(gather.chance, [45, 85]);

    let spot = format!(
        "{WORK_STATS}[item.fish]\n{NAMED}\n[npc.spot]\n{NPC}options = [\"Fish\"]\nin_water = true\n\
         data.gather = {{ stat = \"stat.fishing\", level = 1, xp = 15, item = \"item.fish\", chance = [50, 90] }}\n"
    );
    let defs = load(&[("a.toml", &spot)]).unwrap();
    let npc = &defs.npcs["npc.spot"];
    assert!(npc.in_water);
    assert_eq!(gather_of(&npc.data).unwrap().unwrap().tool, None);
}

#[test]
fn gathering_rules_are_enforced() {
    let wrong = |from: &str, to: &str, needle: &str| {
        let text = gathering(&HEAP.replace(from, to), "Salvage");
        assert_one_error(&text, "object.heap", needle);
    };
    wrong("item.scrap", "item.gold", "no such item");
    wrong("item.bar", "item.drill", "no such item");
    wrong("level = 5", "level = 0", "level");
    wrong("level = 5", "level = 100", "level");
    wrong("xp = 20", "xp = 0", "xp");
    wrong("[45, 85]", "[45, 101]", "chance");
    wrong("[45, 85]", "[85, 45]", "chance");
    wrong("[45, 85]", "[0, 45]", "chance");
    wrong("stat.salvaging", "stat.cooking", "gathered");
    assert_one_error(&gathering(HEAP, "Search"), "object.heap", "Salvage");
}

/// A bench and a recipe made at it, with `recipe` as written.
fn making(recipe: &str, option: &str) -> String {
    format!(
        "{WORK_STATS}[item.scrap]\n{NAMED}\n[item.knife]\n{NAMED}\n[item.ash]\n{NAMED}\n[object.bench]\n{NAMED}\
         model = \"b.tscn\"\noptions = [\"{option}\"]\n[recipe.knife.data]\n{recipe}\n"
    )
}

const KNIFE: &str = "stat = \"stat.fabrication\"\nlevel = 5\nxp = 20\nstation = \"object.bench\"\n\
                     inputs = { \"item.scrap\" = 2 }\noutput = \"item.knife\"";

#[test]
fn recipes_are_read() {
    let defs = load(&[("a.toml", &making(KNIFE, "Fabricate"))]).unwrap();
    let recipe = make_of(&defs.recipes["recipe.knife"].data).unwrap();
    assert_eq!(
        (recipe.stat.as_str(), recipe.level, recipe.xp),
        ("stat.fabrication", 5, 20)
    );
    assert_eq!(recipe.inputs["item.scrap"], 2);
    assert_eq!(
        (recipe.station.as_str(), recipe.output.as_str()),
        ("object.bench", "item.knife")
    );
    assert!(recipe.burns.is_none());

    let meal = KNIFE.replace("fabrication", "cooking")
        + "\nburns = { item = \"item.ash\", chance = 40, stops = 15 }";
    let defs = load(&[("a.toml", &making(&meal, "Cook"))]).unwrap();
    let recipe = make_of(&defs.recipes["recipe.knife"].data).unwrap();
    let burns = recipe.burns.as_ref().unwrap();
    assert_eq!(
        (burns.item.as_str(), burns.chance, burns.stops),
        ("item.ash", 40, 15)
    );
}

#[test]
fn recipe_rules_are_enforced() {
    let wrong = |from: &str, to: &str, needle: &str| {
        let text = making(&KNIFE.replace(from, to), "Fabricate");
        assert_one_error(&text, "recipe.knife", needle);
    };
    wrong("object.bench", "object.anvil", "no such object");
    wrong("\"item.scrap\" = 2", "\"item.gold\" = 2", "no such item");
    wrong("\"item.knife\"", "\"item.sword\"", "no such item");
    wrong("\"item.scrap\" = 2", "\"item.scrap\" = 0", "count");
    wrong("{ \"item.scrap\" = 2 }", "{}", "needs something");
    wrong("level = 5", "level = 100", "level");
    wrong("xp = 20", "xp = 0", "xp");
    wrong("stat.fabrication", "stat.fishing", "not made");
    assert_one_error(&making(KNIFE, "Search"), "recipe.knife", "Fabricate");
    let burnt = format!("{KNIFE}\nburns = {{ item = \"item.ash\", chance = 40, stops = 15 }}");
    let meal = burnt.replace("fabrication", "cooking");
    for (from, to, needle) in [
        ("item.ash", "item.soot", "no such item"),
        ("chance = 40", "chance = 0", "chance"),
        ("stops = 15", "stops = 5", "stops"),
    ] {
        let text = making(&meal.replace(from, to), "Cook");
        assert_one_error(&text, "recipe.knife", needle);
    }
}

/// A dog with the fight `fight` and the items its drops can name.
fn fighter(fight: &str, options: &str) -> String {
    format!(
        "[item.bone]\n{NAMED}\n[item.meat]\n{NAMED}\n[npc.dog]\n{NPC}options = [{options}]\nfight = {{ {fight} }}\n"
    )
}

const DOG: &str = "health = 30, attack = 3, strength = 3, defence = 2, speed = 4, leash = 8, respawn = 20, \
    drops = { always = [{ item = \"item.bone\" }], main = [{ item = \"item.meat\", count = [1, 3], weight = 5 }], nothing = 5 }";

#[test]
fn a_fighting_npc_is_read_with_its_drops() {
    let defs = load(&[("a.toml", &fighter(DOG, "\"Attack\""))]).unwrap();
    let fight = defs.npcs["npc.dog"].fight.as_ref().unwrap();
    assert_eq!((fight.health, fight.speed, fight.leash), (30, 4, 8));
    assert_eq!((fight.accuracy, fight.armour), (0, 0));
    assert_eq!(fight.drops.always[0].count, [1, 1]);
    assert_eq!(fight.drops.main[0].count, [1, 3]);
    assert_eq!(fight.drops.nothing, 5);
}

#[test]
fn a_fighting_npc_needs_the_attack_option_and_sane_numbers() {
    assert_one_error(&fighter(DOG, "\"Talk to\""), "npc.dog", "Attack");
    let zero = DOG.replace("health = 30", "health = 0");
    assert_one_error(&fighter(&zero, "\"Attack\""), "npc.dog", "health");
    let slow = DOG.replace("speed = 4", "speed = 0");
    assert_one_error(&fighter(&slow, "\"Attack\""), "npc.dog", "speed");
}

#[test]
fn a_guard_is_not_attackable_and_a_creature_that_watches_states_its_level() {
    let guard = format!("{DOG}, sight = 5, guard = true");
    let defs = load(&[("a.toml", &fighter(&guard, "\"Talk to\""))]).unwrap();
    assert!(defs.npcs["npc.dog"].fight.as_ref().unwrap().guard);
    assert_one_error(&fighter(&guard, "\"Attack\""), "npc.dog", "Attack");
    let blind = format!("{DOG}, guard = true");
    assert_one_error(&fighter(&blind, "\"Talk to\""), "npc.dog", "sight");
    // `NPC` states no combat level.
    let hunter = format!("{DOG}, sight = 4");
    assert_one_error(&fighter(&hunter, "\"Attack\""), "npc.dog", "combat_level");
}

#[test]
fn a_bad_drop_table_is_rejected() {
    let missing = DOG.replace("item.meat", "item.nothing_here");
    assert_one_error(
        &fighter(&missing, "\"Attack\""),
        "npc.dog",
        "item.nothing_here",
    );
    let backwards = DOG.replace("[1, 3]", "[3, 1]");
    assert_one_error(&fighter(&backwards, "\"Attack\""), "npc.dog", "count");
    let weightless = DOG.replace("weight = 5", "weight = 0");
    assert_one_error(&fighter(&weightless, "\"Attack\""), "npc.dog", "weight");
}

#[test]
fn gear_stats_and_food_are_read() {
    let text = "[item.club]\nname = \"C\"\nexamine = \"E\"\nactions = [\"Equip\"]\n\
        wear = { slot = \"main_hand\", model = \"w.tscn\" }\ngear = { accuracy = 4, damage = 6, speed = 5 }\n\
        [item.stew]\nname = \"S\"\nexamine = \"E\"\nheal = 120
actions = [\"Eat\"]\n";
    let defs = load(&[("a.toml", text)]).unwrap();
    let gear = defs.items["item.club"].gear.unwrap();
    assert_eq!(
        (gear.accuracy, gear.damage, gear.armour, gear.speed),
        (4, 6, 0, 5)
    );
    assert_eq!(defs.items["item.stew"].heal, 120);
}

#[test]
fn gear_must_be_worn_and_a_speed_belongs_to_a_weapon() {
    let loose = "[item.club]\nname = \"C\"\nexamine = \"E\"\ngear = { damage = 6 }\n";
    assert_one_error(loose, "item.club", "worn");
    let hat = "[item.hat]\nname = \"C\"\nexamine = \"E\"\nactions = [\"Wear\"]\nwear = { slot = \"head\", model = \"w.tscn\" }\n\
        gear = { armour = 3, speed = 4 }\n";
    assert_one_error(hat, "item.hat", "speed");
}

#[test]
fn implants_and_charge_cells_are_whole() {
    let cell = format!("[item.cell]\n{NAMED}charge = 50\n");
    assert_one_error(&cell, "item.cell", "Charge");
    let implant = |rest: &str| format!("[item.arm]\n{NAMED}{rest}\n");
    let weightless = implant("implant = { slot = \"arms\", load = 0 }");
    assert_one_error(&weightless, "item.arm", "load");
    let stacked = implant("stackable = true\nimplant = { slot = \"arms\", load = 1 }");
    assert_one_error(&stacked, "item.arm", "stack");
    let lost = implant("implant = { slot = \"arms\", load = 1, ability = \"ability.none\" }");
    assert_one_error(&lost, "item.arm", "ability.none");
}

#[test]
fn only_food_is_eaten_and_food_is_eaten() {
    let bare = "[item.pie]
name = \"P\"
examine = \"E\"
actions = [\"Eat\"]
";
    assert_one_error(bare, "item.pie", "heal");
    let silent = "[item.pie]
name = \"P\"
examine = \"E\"
heal = 10
";
    assert_one_error(silent, "item.pie", "Eat");
}

#[test]
fn a_quest_ending_lists_its_rewards_and_is_not_a_step() {
    let quest = |done: &str| {
        format!(
            "[var.q]\ntype = \"int\"\nsync = true\n[quest.q]\nname = \"Q\"\nvar = \"var.q\"\n\
             [[quest.q.steps]]\nat = [1, 2]\ntext = \"Go\"\nplaces = [[1, 1, 0]]\n{done}"
        )
    };
    let defs = load(&[(
        "a.toml",
        &quest("[[quest.q.done]]\nat = [3]\nrewards = [\"120 Scrip\", \"A plank\"]\n"),
    )])
    .unwrap();
    let done = &defs.quests["quest.q"].done;
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].at, [3]);
    assert_eq!(done[0].rewards, ["120 Scrip", "A plank"]);
    // No ending is fine; the list is optional.
    assert!(load(&[("a.toml", &quest(""))]).is_ok());
    // A value that still has a step is not an ending.
    assert_one_error(
        &quest("[[quest.q.done]]\nat = [2]\nrewards = [\"x\"]\n"),
        "quest.q",
        "step",
    );
    assert_one_error(
        &quest("[[quest.q.done]]\nat = [0]\nrewards = [\"x\"]\n"),
        "quest.q",
        "at",
    );
}

#[test]
fn a_quest_and_its_steps_can_name_the_npc_to_see() {
    let npc = "[npc.mara]\nname = \"Mara\"\nexamine = \"Counting.\"\nmodel = \"a.tscn\"\nrole = \"Cargo\"\n";
    let quest = |giver: &str, step: &str| {
        format!(
            "{npc}[quest.q]\nname = \"Q\"\nnpc = \"{giver}\"\n[[quest.q.steps]]\nat = [1]\ntext = \"Go\"\n\
             places = [[1, 1, 0]]\nnpc = \"{step}\"\n"
        )
    };
    let defs = load(&[("a.toml", &quest("npc.mara", "npc.mara"))]).unwrap();
    assert_eq!(defs.npcs["npc.mara"].role, "Cargo");
    assert_eq!(defs.quests["quest.q"].npc.as_deref(), Some("npc.mara"));
    assert_eq!(
        defs.quests["quest.q"].steps[0].npc.as_deref(),
        Some("npc.mara")
    );
    assert_one_error(&quest("npc.nobody", "npc.mara"), "quest.q", "no such npc");
    assert_one_error(&quest("npc.mara", "npc.nobody"), "quest.q", "no such npc");
}

fn first_error(text: &str) -> ContentError {
    load(&[("a.toml", text)]).expect_err(text).remove(0)
}

#[test]
fn errors_carry_a_category_and_a_line() {
    use shared::content::ErrorKind;
    // A syntax error knows its line from the parser.
    let syntax = first_error("[item.a]\nname = \n");
    assert_eq!((syntax.kind, syntax.line), (ErrorKind::Syntax, Some(2)));
    // A broken definition is found by its header, also when it is not the first.
    let broken = first_error(&format!("[item.a]\n{NAMED}\n[npc.b]\nexamine = \"E\"\n"));
    assert_eq!((broken.kind, broken.line), (ErrorKind::Definition, Some(5)));
    // Duplicates and bad keys are about the key.
    let bad_key = first_error(&format!("[item.Bad]\n{NAMED}"));
    assert_eq!((bad_key.kind, bad_key.line), (ErrorKind::Key, Some(1)));
    // An unknown kind has no definition of its own, so no header to find.
    assert_eq!(first_error("[wat.a]\nx = 1\n").kind, ErrorKind::Definition);
    // A reference to something that is not there is found after every file is in.
    let text = format!(
        "[item.a]\n{NAMED}\n[shop.s]\nname = \"S\"\nstock = [{{ item = \"item.zzz\", count = 1 }}]\n"
    );
    let dangling = first_error(&text);
    assert_eq!(
        (dangling.kind, dangling.line),
        (ErrorKind::Reference, Some(7))
    );
}

const Q_STEPS: &str = "[[quest.q.steps]]\nat = [1]\ntext = \"Go\"\nplaces = [[1, 1, 0]]\n";

#[test]
fn a_quest_without_a_var_gets_a_synced_int_var_of_its_own_name() {
    let text = format!("[quest.q]\nname = \"Q\"\n{Q_STEPS}");
    let defs = load(&[("a.toml", &text)]).unwrap();
    assert_eq!(defs.quests["quest.q"].var, "var.q");
    let var = &defs.vars["var.q"];
    assert!(var.sync && var.default == VarValue::Int(0));
}

#[test]
fn a_quest_names_its_stages_and_its_metadata() {
    let text = format!(
        "[quest.q]\nname = \"Q\"\nregion = \"Acres\"\ndifficulty = \"novice\"\nlength = \"short\"\n\
         requires = [\"Salvaging 5\"]\n[quest.q.stages]\nnot_started = 0\nasked = 1\nended = 2\n{Q_STEPS}\
         [[quest.q.done]]\nat = [2]\n"
    );
    let quest = &load(&[("a.toml", &text)]).unwrap().quests["quest.q"];
    assert_eq!(quest.stages["asked"], 1);
    assert_eq!(quest.region, "Acres");
    assert_eq!(quest.requires, ["Salvaging 5"]);
}

#[test]
fn a_quest_value_without_a_declared_stage_is_an_error() {
    let text = format!(
        "[quest.q]\nname = \"Q\"\n[quest.q.stages]\nasked = 1\n{Q_STEPS}[[quest.q.done]]\nat = [2]\n"
    );
    assert_one_error(&text, "quest.q", "no stage named for 2");
}

#[test]
fn a_stage_name_is_a_plain_identifier_and_values_are_not_shared() {
    let text = format!("[quest.q]\nname = \"Q\"\n[quest.q.stages]\n\"Not Ok\" = 1\n{Q_STEPS}");
    assert_one_error(&text, "quest.q", "stage name");
    let text = format!("[quest.q]\nname = \"Q\"\n[quest.q.stages]\na = 1\nb = 1\n{Q_STEPS}");
    assert_one_error(&text, "quest.q", "share");
}

#[test]
fn a_stat_has_defaults_and_a_container_is_sized_or_named() {
    let defs = load(&[(
        "a.toml",
        "[stat.fishing]\nname = \"Fishing\"\norder = 0\n\
         [stat.vigour]\nname = \"Vigour\"\norder = 1\nstart_level = 10\npool = true\nshown = false\ngroup = \"combat\"\n\
         [container.pack]\nsize = 28\n\
         [container.vault]\nsize = 240\nstacking = \"all\"\n\
         [container.worn]\nslots = [\"head\", \"main_hand\"]\nshown = [\"head\"]\n",
    )])
    .unwrap();
    let fishing = &defs.stats["stat.fishing"];
    assert_eq!(
        (
            fishing.start_level,
            fishing.pool,
            fishing.shown,
            fishing.group.as_str()
        ),
        (1, false, true, "")
    );
    let vigour = &defs.stats["stat.vigour"];
    assert_eq!(
        (
            vigour.start_level,
            vigour.pool,
            vigour.shown,
            vigour.group.as_str()
        ),
        (10, true, false, "combat")
    );
    let pack = &defs.containers["container.pack"];
    assert_eq!(
        (pack.slot_count(), pack.stacking),
        (28, shared::content::Stacking::ByItem)
    );
    assert_eq!(
        defs.containers["container.vault"].stacking,
        shared::content::Stacking::All
    );
    let worn = &defs.containers["container.worn"];
    assert_eq!(worn.slot_count(), 2);
    assert_eq!(worn.slot_named("main_hand"), Some(1));
    assert_eq!(worn.slot_named("tail"), None);
    assert!(worn.slot_shown(0) && !worn.slot_shown(1));
}

#[test]
fn bad_stats_and_containers_are_refused() {
    let named = |field: &str| format!("[container.a]\nslots = [\"x\"]\n{field}\n");
    assert_one_error(&named("piles = [\"y\"]"), "container.a", "piles names y");
    assert_one_error(
        &named("closes_gaps = true"),
        "container.a",
        "closes_gaps is for plain slots",
    );
    assert_one_error(
        "[container.a]\nsize = 3\npiles = [\"x\"]\n",
        "container.a",
        "piles",
    );
    // The bank is one stack for each kind of thing: the moves in and out of it count on that.
    assert_one_error("[container.bank]\nsize = 3\n", "container.bank", "stacking");
    assert_one_error(
        "[stat.a]\nname = \"A\"\norder = 0\nstart_level = 0\n",
        "stat.a",
        "start_level",
    );
    assert_one_error(
        "[stat.a]\nname = \"A\"\norder = 0\nstart_level = 100\n",
        "stat.a",
        "start_level",
    );
    assert_one_error("[stat.a]\nname = \" \"\norder = 0\n", "stat.a", "name");
    assert_one_error(
        "[stat.a]\nname = \"A\"\norder = 0\ncolour = 1\n",
        "stat.a",
        "colour",
    );
    assert_one_error("[container.a]\n", "container.a", "size or slots");
    assert_one_error(
        "[container.a]\nsize = 4\nslots = [\"x\"]\n",
        "container.a",
        "size or slots",
    );
    assert_one_error("[container.a]\nsize = 0\n", "container.a", "size");
    assert_one_error("[container.a]\nslots = []\n", "container.a", "slots");
    assert_one_error(
        "[container.a]\nslots = [\"x\", \"x\"]\n",
        "container.a",
        "twice",
    );
    assert_one_error(
        "[container.a]\nslots = [\"Bad\"]\n",
        "container.a",
        "slot name",
    );
    assert_one_error(
        "[container.a]\nslots = [\"x\"]\nshown = [\"y\"]\n",
        "container.a",
        "shown",
    );
    assert_one_error(
        "[container.a]\nsize = 3\nshown = [\"x\"]\n",
        "container.a",
        "shown",
    );
}

#[test]
fn data_holds_whole_numbers_text_lists_and_tables_and_nothing_else() {
    let defs = load(&[(
        "a.toml",
        "[item.a]\nname = \"A\"\nexamine = \"E\"\n[item.a.data]\nreach = 3\nwet = false\nkind = \"blade\"\n\
         tags = [\"x\", \"y\"]\ngrip = { hands = 2, hold = { left = 1 } }\n",
    )])
    .unwrap();
    let data = &defs.items["item.a"].data;
    assert_eq!(data["reach"], shared::content::DataValue::Int(3));
    assert_eq!(data["wet"], shared::content::DataValue::Bool(false));
    assert_eq!(
        data["kind"],
        shared::content::DataValue::Text("blade".into())
    );
    assert!(matches!(&data["tags"], shared::content::DataValue::List(l) if l.len() == 2));
    assert!(matches!(&data["grip"], shared::content::DataValue::Table(t) if t.len() == 2));
}

#[test]
fn data_refuses_fractions_and_the_names_a_script_already_has() {
    let head = "[npc.a]\nname = \"N\"\nexamine = \"E\"\nmodel = \"n.tscn\"\n[npc.a.data]\n";
    assert_one_error(&format!("{head}speed = 1.5\n"), "npc.a", "data");
    assert_one_error(&format!("{head}key = \"x\"\n"), "npc.a", "key");
    assert_one_error(&format!("{head}name = \"x\"\n"), "npc.a", "name");
    assert_one_error(
        &format!("{head}[npc.a.data.sub]\nok = 1.5\n"),
        "npc.a",
        "data",
    );
    // Mistyped engine fields still fail: data is a table of its own, not a place for strays.
    assert_one_error(
        "[npc.a]\nname = \"N\"\nexamine = \"E\"\nmodel = \"n.tscn\"\nspeeed = 1\n",
        "npc.a",
        "speeed",
    );
}

#[test]
fn a_mirror_form_fits_what_it_is_the_mirror_of() {
    let left = |rest: &str| {
        errors(&format!(
            "[object.desk]\nmodel = \"a.tscn\"\nwidth = 2\n\
             [object.left]\nmodel = \"a.tscn\"\n{rest}\n"
        ))
        .join("\n")
    };
    assert!(left("width = 2\nmirror_of = \"object.nope\"").contains("no such object"));
    assert!(left("width = 2\nmirror_of = \"object.left\"").contains("names itself"));
    assert!(left("mirror_of = \"object.desk\"").contains("another width"));
    let second = "[object.left_too]\nmodel = \"a.tscn\"\nwidth = 2\nmirror_of =";
    let good = "width = 2\nmirror_of = \"object.desk\"\n";
    assert!(left(&format!("{good}{second} \"object.desk\"")).contains("already that of"));
    assert!(left(&format!("{good}{second} \"object.left\"")).contains("itself the mirror"));
}
