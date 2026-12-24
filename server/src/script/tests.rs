use super::*;
use shared::content::Content;

const NPC: u32 = 1;
const PLANK: u32 = 1;
const SCRIP: u32 = 2;
const COUNT: u32 = 1;
const SEEN: u32 = 2;

fn content() -> Content {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("data")).unwrap();
    let data = r#"
[item.plank]
name = "Plank"
examine = "Wood."
[item.plank.data]
reach = 3
wood = true
tags = ["flat", "long"]
grip = { hands = 2 }
[item.scrip]
name = "Scrip"
examine = "Paper."
stackable = true
[npc.mara]
name = "Mara"
examine = "Counting."
model = "m.tscn"
options = ["Talk to", "Poke"]
[npc.mara.data]
mood = "dry"
[object.ladder]
name = "Ladder"
examine = "Down."
model = "l.tscn"
options = ["Climb-down", "Look"]
[var.count]
type = "int"
default = 5
sync = true
[var.seen]
type = "bool"
[quest.tally]
name = "Tally"
var = "var.count"
[quest.tally.stages]
not_started = 0
counted = 5
[[quest.tally.steps]]
at = [0]
text = "Count"
places = [[1, 1, 0]]
"#;
    std::fs::write(dir.path().join("data/test.toml"), data).unwrap();
    let lock = "version = 1\n[next]\nitem = 3\nnpc = 2\nobject = 2\nvar = 3\nquest = 2\n[item]\nplank = 1\nscrip = 2\n\
                [npc]\nmara = 1\n[object]\nladder = 1\n[var]\ncount = 1\nseen = 2\n[quest]\ntally = 1\n";
    std::fs::write(dir.path().join("ids.lock"), lock).unwrap();
    Content::load(dir.path()).unwrap()
}

fn source(name: &str, code: &str) -> ScriptSource {
    ScriptSource {
        name: name.into(),
        code: code.into(),
    }
}

/// A host whose "Talk to" handler has `body`.
fn talking(body: &str) -> ScriptHost {
    let code = format!(
        "on_npc(\"npc.mara\", \"Talk to\", function(event)\nlocal player = event.actor\n{body}\nend)"
    );
    ScriptHost::load(&[source("t.luau", &code)], &content()).unwrap()
}

fn ada() -> ScriptEntity {
    ScriptEntity {
        id: 3,
        def: None,
        name: "Ada".into(),
        x: 10,
        y: 20,
        level: 0,
    }
}

fn start(host: &ScriptHost) -> Script {
    host.start(NPC, 7, "Talk to", &ada()).unwrap()
}

/// The first step of a "Talk to" with `body`.
fn first(body: &str) -> Step {
    let host = talking(body);
    let mut script = start(&host);
    host.resume(&mut script, Answer::Go)
}

fn failure(body: &str) -> String {
    match first(body) {
        Step::Failed(why) => why,
        other => panic!("{body}: expected a failure, got {other:?}"),
    }
}

fn say(text: &str) -> Step {
    Step::Ask(Request::Say(text.into()))
}

#[test]
fn a_handler_asks_in_order_and_gets_answers_back() {
    let host = talking(
        r#"
        say("Hello " .. player.name)
        local pick = options("a", "b")
        message("picked " .. pick)
        if has("item.plank", 2) then say("yes") else say("no") end
        local traded = exchange{ take = { ["item.plank"] = 2 }, give = { ["item.scrip"] = 10 } }
        say(tostring(traded))
        say(tostring(var("var.count")))
        set_var("var.count", 41)
        say(tostring(var("var.seen")))
        set_var("var.seen", true)
        "#,
    );
    let mut s = start(&host);
    let mut next = |answer| host.resume(&mut s, answer);
    assert_eq!(next(Answer::Go), say("Hello Ada"));
    let both = vec![Choice::open("a"), Choice::open("b")];
    assert_eq!(next(Answer::Go), Step::Ask(Request::Options(both)));
    assert_eq!(
        next(Answer::Choice(1)),
        Step::Ask(Request::Message("picked 2".into())),
        "Lua counts from 1"
    );
    let has = Request::Has {
        item: PLANK,
        count: 2,
        held: Held::Inventory,
    };
    assert_eq!(next(Answer::Go), Step::Ask(has));
    assert_eq!(next(Answer::Yes(false)), say("no"));
    let trade = Request::Exchange {
        take: vec![(PLANK, 2)],
        give: vec![(SCRIP, 10)],
        held: Held::Inventory,
    };
    assert_eq!(next(Answer::Go), Step::Ask(trade));
    assert_eq!(next(Answer::Yes(true)), say("true"));
    let read = Request::Var {
        var: COUNT,
        default: 5,
    };
    assert_eq!(next(Answer::Go), Step::Ask(read));
    assert_eq!(next(Answer::Number(7)), say("7"));
    let write = Request::SetVar {
        var: COUNT,
        value: 41,
        default: 5,
    };
    assert_eq!(next(Answer::Go), Step::Ask(write));
    let read = Request::Var {
        var: SEEN,
        default: 0,
    };
    assert_eq!(next(Answer::Go), Step::Ask(read));
    assert_eq!(
        next(Answer::Number(0)),
        say("false"),
        "bool vars are booleans"
    );
    let write = Request::SetVar {
        var: SEEN,
        value: 1,
        default: 0,
    };
    assert_eq!(next(Answer::Go), Step::Ask(write));
    assert_eq!(next(Answer::Go), Step::Finished);
}

#[test]
fn only_registered_options_are_handled() {
    let host = talking("");
    assert!(host.handles(NPC, "Talk to"));
    assert!(!host.handles(NPC, "Poke"));
    assert!(!host.handles(99, "Talk to"));
    assert!(host.start(NPC, 7, "Poke", &ada()).is_none());
}

#[test]
fn runaway_scripts_are_ended_and_the_next_one_still_runs() {
    for body in [
        "while true do end",
        "while true do pcall(function() while true do end end) end",
        "pcall(function() while true do end end) say('survived')",
        "local t = {} while true do t[#t + 1] = string.rep('x', 1000000) .. #t end",
    ] {
        let host = talking(&format!(
            "if player.name == 'Ada' then {body} end say('fine')"
        ));
        let mut bad = start(&host);
        let step = host.resume(&mut bad, Answer::Go);
        assert!(matches!(step, Step::Failed(_)), "{body}: {step:?}");
        let bo = ScriptEntity {
            name: "Bo".into(),
            ..ada()
        };
        let mut good = host.start(NPC, 7, "Talk to", &bo).unwrap();
        assert_eq!(host.resume(&mut good, Answer::Go), say("fine"), "{body}");
    }
}

#[test]
fn the_budget_is_per_resume() {
    let host = talking("for i = 1, 20 do for j = 1, 20000 do end say('x') end");
    let mut s = start(&host);
    for _ in 0..20 {
        assert_eq!(host.resume(&mut s, Answer::Go), say("x"));
    }
}

#[test]
fn nothing_dangerous_or_unrepeatable_is_there() {
    for name in [
        "os",
        "io",
        "loadstring",
        "getfenv",
        "setfenv",
        "coroutine",
        "collectgarbage",
        "gcinfo",
        "_G",
        "math.random",
        "math.randomseed",
    ] {
        assert_eq!(
            first(&format!("say(tostring({name} == nil))")),
            say("true"),
            "{name}"
        );
    }
}

#[test]
fn files_do_not_share_globals() {
    let files = [
        source("a.luau", "secret = 1"),
        source(
            "b.luau",
            "on_npc('npc.mara', 'Talk to', function() say(tostring(secret)) end)",
        ),
    ];
    let host = ScriptHost::load(&files, &content()).unwrap();
    let mut s = start(&host);
    assert_eq!(host.resume(&mut s, Answer::Go), say("nil"));
}

#[test]
fn every_load_problem_is_reported_with_its_file() {
    let files = [
        source(
            "who.luau",
            "on_npc('npc.nobody', 'Talk to', function() end)",
        ),
        source("what.luau", "on_npc('npc.mara', 'Dance', function() end)"),
        source(
            "twice.luau",
            "on_npc('npc.mara', 'Poke', function() end) on_npc('npc.mara', 'Poke', function() end)",
        ),
        source("typo.luau", "on_npc("),
        source("early.luau", "say('at load')"),
        source("hang.luau", "while true do end"),
    ];
    let errors = ScriptHost::load(&files, &content()).err().unwrap();
    assert_eq!(errors.len(), files.len(), "{errors:?}");
    for (file, error) in files.iter().zip(&errors) {
        assert!(error.starts_with(&file.name), "{error}");
    }
}

#[test]
fn bad_arguments_end_the_script() {
    assert!(failure("has('item.' .. 'nothing', 1)").contains("item.nothing"));
    assert!(failure("var('var.' .. 'nothing')").contains("var.nothing"));
    failure("has('item.plank', 0)");
    failure("has('item.plank', 1.5)");
    failure("exchange{ give = { ['item.plank'] = -1 } }");
    failure("exchange{ gives = {} }");
    failure("set_var('var.count', true)");
    failure("set_var('var.seen', 1)");
    failure("set_var('var.count', 3000000000)");
    failure("options()");
    failure("options('1', '2', '3', '4', '5', '6')");
    failure("say(5 + nil)");
    // More than a screenful would not fit in a network frame for long.
    failure("say(string.rep('a', 501))");
    failure("message(string.rep('a', 501))");
    failure("options(string.rep('a', 501))");
    assert_eq!(first("say(string.rep('a', 500))"), say(&"a".repeat(500)));
}

#[test]
fn sources_are_read_in_path_order() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("scripts/server");
    std::fs::create_dir_all(root.join("b")).unwrap();
    std::fs::write(root.join("b/z.luau"), "-- z").unwrap();
    std::fs::write(root.join("a.luau"), "-- a").unwrap();
    std::fs::write(root.join("notes.txt"), "no").unwrap();
    let names: Vec<String> = read_sources(dir.path())
        .unwrap()
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, ["a.luau", "b/z.luau"]);
    assert!(
        read_sources(&dir.path().join("nowhere"))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn quest_stages_are_constants_in_scripts_and_typings() {
    let host = talking("say(tostring(Stage.tally.counted))");
    let mut s = start(&host);
    assert_eq!(host.resume(&mut s, Answer::Go), say("5"));
    let typings = definitions(&content());
    assert!(typings.contains("declare Stage: {"), "{typings}");
    assert!(
        typings.contains("tally: { counted: number, not_started: number }"),
        "{typings}"
    );
}

#[test]
fn each_resume_records_the_interrupts_it_used() {
    let host = talking("say('a') say('b')");
    assert!(host.take_costs().is_empty());
    let mut s = start(&host);
    host.resume(&mut s, Answer::Go);
    host.resume(&mut s, Answer::Go);
    let costs = host.take_costs();
    assert_eq!(costs.len(), 2);
    assert!(costs.iter().all(|c| *c > 0 && *c < BUDGET), "{costs:?}");
    assert!(host.take_costs().is_empty());
}

#[test]
fn the_typings_name_every_key() {
    let typings = definitions(&content());
    for line in [
        r#"type ItemKey = "item.plank" | "item.scrip""#,
        r#"export type NpcKey = "npc.mara""#,
        r#"declare var: ((key: "var.count") -> number) & ((key: "var.seen") -> boolean)"#,
    ] {
        assert!(typings.contains(line), "{line}\n{typings}");
    }
    // Every function a script can call is declared.
    for line in include_str!("prelude.luau").lines() {
        if let Some(rest) = line.strip_prefix("function ") {
            let name = rest.split('(').next().unwrap();
            // Methods of the actor handle are typed on `Actor`.
            if name.starts_with("Actor.") || name.contains('.') {
                continue;
            }
            assert!(
                typings.contains(&format!("declare function {name}("))
                    || typings.contains(&format!("declare {name}:")),
                "{name}"
            );
        }
    }
    assert!(typings.contains("declare function on_npc("));
}

#[test]
fn a_reload_happens_only_when_the_files_change_or_when_asked() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("scripts/server");
    std::fs::create_dir_all(&root).unwrap();
    let write = |code: &str| std::fs::write(root.join("a.luau"), code).unwrap();
    write("on_npc('npc.mara', 'Talk to', function() end)");
    let mut reloader = Reloader::new(dir.path(), content());
    assert!(reloader.poll(false).is_none(), "what is already running");
    assert!(reloader.poll(true).unwrap().is_ok());

    write("on_npc('npc.mara', 'Poke', function() end)");
    let host = reloader.poll(false).unwrap().ok().unwrap();
    assert!(host.handles(NPC, "Poke") && !host.handles(NPC, "Talk to"));
    assert!(reloader.poll(false).is_none());

    write("on_npc(");
    assert!(reloader.poll(false).unwrap().is_err());
    assert!(
        reloader.poll(false).is_none(),
        "a broken file is reported once"
    );
}

#[test]
fn a_misspelled_key_anywhere_in_a_file_stops_it_loading() {
    for code in [
        "local function f() exchange({ take = { ['item.plonk'] = 1 } }) end",
        "local function f() has(\"item.plonk\") end",
        "local KEY = 'var.cout'",
        "local function f() on_npc(\"npc.nobody\", 'Talk to', f) end",
    ] {
        let errors = ScriptHost::load(&[source("k.luau", code)], &content());
        let errors = errors.err().unwrap_or_else(|| panic!("{code}"));
        assert!(
            errors[0].starts_with("k.luau:1: there is no "),
            "{errors:?}"
        );
    }
    // All of them at once, each with its line, what was meant, and what does not parse besides.
    let code = "local a = 'item.plonk'\n\nlocal b = 'npc.nobody'\nlocal c = (";
    let errors = ScriptHost::load(&[source("k.luau", code)], &content());
    let errors = errors.err().unwrap();
    assert_eq!(
        errors[0],
        "k.luau:1: there is no item.plonk; did you mean item.plank?"
    );
    assert_eq!(errors[1], "k.luau:3: there is no npc.nobody");
    assert!(errors[2].starts_with("k.luau:4: "), "{errors:?}");
    assert_eq!(errors.len(), 3);
    let code = "local function mine() end\nmine()\nnot_there(1)";
    let errors = ScriptHost::load(&[source("k.luau", code)], &content());
    assert_eq!(errors.err().unwrap(), ["k.luau:3: there is no not_there"]);
    // Prose that merely looks a bit like one is left alone.
    let prose = "local a = \"It's one item. Or var. npc.\" local b = 'item.' local c = 'items.x'";
    assert!(ScriptHost::load(&[source("p.luau", prose)], &content()).is_ok());
}

#[test]
fn a_timer_needs_a_real_npc_a_name_a_sensible_range_and_no_twin() {
    let load = |code: &str| ScriptHost::load(&[source("t.luau", code)], &content());
    let timer = |npc: &str, name: &str, range: &str| {
        format!("on_npc_timer(\"{npc}\", \"{name}\", {range}, function() end)")
    };
    assert!(load(&timer("npc.mara", "pace", "{ 1, 5 }")).is_ok());
    for bad in [
        timer("npc.nobody", "pace", "{ 1, 5 }"),
        timer("npc.mara", "", "{ 1, 5 }"),
        timer("npc.mara", "pace", "{ 0, 5 }"),
        timer("npc.mara", "pace", "{ 5, 1 }"),
        timer("npc.mara", "pace", "{ 1 }"),
        timer("npc.mara", "pace", "{ 1.5, 2 }"),
        timer("npc.mara", "pace", "{ 1, 1000000 }"),
        timer("npc.mara", "pace", "{ 1, 0/0 }"),
        timer("npc.mara", "pace", "{ 1, 1e300 }"),
        timer("npc.mara", "pace", "{ -4294967295, 5 }"),
        timer("npc.mara", "pace", "{ 4294967297, 4294967298 }"),
        timer("npc.mara", "pace", "{ 1, 5 }") + "\n" + &timer("npc.mara", "pace", "{ 1, 5 }"),
    ] {
        assert!(load(&bad).is_err(), "{bad}");
    }
}

const LADDER: u32 = 1;

fn ladder() -> ScriptObject {
    ScriptObject {
        x: 11,
        y: 20,
        level: 0,
        rot: 1,
        width: 1,
        length: 2,
    }
}

#[test]
fn an_object_handler_knows_where_the_player_and_the_object_are_and_can_move_the_player() {
    let code = r#"
on_object("object.ladder", "Climb-down", function(event)
    local player, object = event.actor, event.target
    message(player.name .. " at " .. player.x .. "," .. player.y .. "," .. player.level)
    message(object.x .. "," .. object.y .. "," .. object.level .. " turned " .. object.rot
        .. " covering " .. object.width .. "x" .. object.length)
    if move_to(object.x, object.y + 1, object.level - 1) then
        message("down")
    end
end)
"#;
    let host = ScriptHost::load(&[source("l.luau", code)], &content()).unwrap();
    assert!(host.handles_object(LADDER, "Climb-down"));
    assert!(!host.handles_object(LADDER, "Look"));
    assert!(
        !host.handles(LADDER, "Climb-down"),
        "objects and NPCs are apart"
    );
    let mut script = host
        .start_object(LADDER, "Climb-down", &ada(), &ladder())
        .unwrap();
    let message = |text: &str| Step::Ask(Request::Message(text.into()));
    assert_eq!(
        host.resume(&mut script, Answer::Go),
        message("Ada at 10,20,0")
    );
    assert_eq!(
        host.resume(&mut script, Answer::Go),
        message("11,20,0 turned 1 covering 1x2")
    );
    assert_eq!(
        host.resume(&mut script, Answer::Go),
        Step::Ask(Request::MoveTo {
            x: 11,
            y: 21,
            level: -1
        })
    );
    assert_eq!(host.resume(&mut script, Answer::Yes(true)), message("down"));
    assert_eq!(host.resume(&mut script, Answer::Go), Step::Finished);
}

#[test]
fn an_object_handler_needs_a_real_object_and_option_and_no_twin() {
    let load = |code: &str| ScriptHost::load(&[source("o.luau", code)], &content());
    let empty = "on_object(%, function() end)";
    for (args, why) in [
        (
            "\"object.lader\", \"Climb-down\"",
            "there is no object.lader",
        ),
        ("\"object.ladder\", \"Jump\"", "has no option"),
    ] {
        let errors = load(&empty.replace('%', args)).err().unwrap().join("\n");
        assert!(errors.contains(why), "{errors}");
    }
    let twice = "on_object(\"object.ladder\", \"Climb-down\", function() end)\n".repeat(2);
    let errors = load(&twice).err().unwrap().join("\n");
    assert!(errors.contains("already has a handler"), "{errors}");
}

#[test]
fn move_to_wants_three_whole_numbers() {
    for call in [
        "move_to(1, 2)",
        "move_to(1.5, 2, 0)",
        "move_to(\"a\", 2, 0)",
        "move_to(1, 2, 40000)",
    ] {
        let why = failure(call);
        assert!(why.contains("move_to"), "{call}: {why}");
    }
    assert_eq!(
        first("move_to(-3, 4, -2)"),
        Step::Ask(Request::MoveTo {
            x: -3,
            y: 4,
            level: -2
        })
    );
}

#[test]
fn level_of_asks_for_a_real_skill() {
    assert_eq!(
        first("level_of(\"stat.salvaging\")"),
        Step::Ask(Request::Level(StatId::SALVAGING))
    );
    assert!(failure("level_of(\"stat.juggling\")").contains("no stat stat.juggling"));
}

#[test]
fn an_option_may_be_locked_with_a_reason() {
    let host =
        talking(r#"options("a", { text = "b", locked = "Needs Smithing 20" }, { text = "c" })"#);
    let mut s = start(&host);
    let choices = vec![
        Choice::open("a"),
        Choice {
            text: "b".into(),
            locked: Some("Needs Smithing 20".into()),
        },
        Choice::open("c"),
    ];
    assert_eq!(
        host.resume(&mut s, Answer::Go),
        Step::Ask(Request::Options(choices))
    );
}

#[test]
fn a_malformed_locked_option_is_refused() {
    failure("options({ locked = 'why' })");
    failure("options({ text = 'a', locked = {} })");
    failure("options({ text = 'a', other = 1 })");
    failure("options({ text = 'a', locked = '' })");
    failure("options({ text = 'a', locked = string.rep('a', 501) })");
}

fn loaded(files: &[(&str, &str)]) -> Result<ScriptHost, Vec<String>> {
    let sources: Vec<ScriptSource> = files.iter().map(|(n, c)| source(n, c)).collect();
    ScriptHost::load(&sources, &content())
}

#[test]
fn a_script_can_require_a_shared_module() {
    let host = loaded(&[
        (
            "shared/greet.luau",
            "return { hello = function() return 'hi' end }",
        ),
        (
            "t.luau",
            "local g = require('shared/greet')\n\
             on_npc('npc.mara', 'Talk to', function() say(g.hello()) end)",
        ),
    ])
    .unwrap();
    assert!(host.handles(NPC, "Talk to"));
    let mut script = host.start(NPC, 7, "Talk to", &ada()).unwrap();
    assert_eq!(host.resume(&mut script, Answer::Go), say("hi"));
}

#[test]
fn a_module_may_be_required_by_a_relative_path_as_luau_lsp_reads_it() {
    for name in ["../shared/greet", "./shared/greet", "../../shared/greet"] {
        let code = format!("require('{name}')");
        let host = loaded(&[("shared/greet.luau", "return {}"), ("quests/t.luau", &code)]);
        assert!(host.is_ok(), "{name}: {:?}", host.err());
    }
}

#[test]
fn modules_are_cycle_checked_frozen_and_confined() {
    let errors = |files: &[(&str, &str)]| loaded(files).err().unwrap().join("\n");
    let cycle = errors(&[
        ("shared/a.luau", "return require('shared/b')"),
        ("shared/b.luau", "return require('shared/a')"),
        ("t.luau", "require('shared/a')"),
    ]);
    assert!(cycle.contains("require cycle"), "{cycle}");
    // Only shared modules resolve: not other scripts, not paths.
    for name in ["quests/q", "../ids.lock", "shared/../t", "shared/nope"] {
        let e = errors(&[
            ("quests/q.luau", "return {}"),
            ("t.luau", &format!("require('{name}')")),
        ]);
        assert!(e.contains("there is no module"), "{name}: {e}");
    }
    let e = errors(&[
        ("shared/m.luau", "return { n = 1 }"),
        ("t.luau", "require('shared/m').n = 2"),
    ]);
    assert!(e.contains("t.luau"), "{e}");
    let e = errors(&[
        ("shared/m.luau", "return 5"),
        ("t.luau", "require('shared/m')"),
    ]);
    assert!(e.contains("must return a table"), "{e}");
}

#[test]
fn def_reads_a_definitions_name_and_its_data() {
    let host = talking(
        r#"
        local plank = def("item.plank")
        say(plank.key .. " " .. plank.name .. " " .. plank.reach .. " " .. tostring(plank.wood))
        say(plank.tags[2] .. " " .. plank.grip.hands)
        say(def("npc.mara").mood)
        say(tostring(def("object.ladder").reach))
        "#,
    );
    let mut s = start(&host);
    let mut next = |answer| host.resume(&mut s, answer);
    assert_eq!(next(Answer::Go), say("item.plank Plank 3 true"));
    assert_eq!(next(Answer::Go), say("long 2"));
    assert_eq!(next(Answer::Go), say("dry"));
    assert_eq!(next(Answer::Go), say("nil"), "a field nobody wrote is nil");
}

#[test]
fn def_refuses_an_unknown_key_and_cannot_be_changed() {
    // A quoted key is already refused when the file loads; a built one is caught when it runs.
    assert!(failure(r#"def("item." .. "nope")"#).contains("item.nope"));
    assert!(failure(r#"def(7)"#).contains("key"));
    assert!(failure(r#"def("item.plank").reach = 9"#).contains("readonly"));
    assert!(failure(r#"def("item.plank").grip.hands = 9"#).contains("readonly"));
}

#[test]
fn all_lists_the_keys_of_a_kind_in_order() {
    let host = talking(
        r#"
        say(table.concat(all("item"), ","))
        say(#all("quest") .. " " .. #all("var"))
        "#,
    );
    let mut s = start(&host);
    let mut next = |answer| host.resume(&mut s, answer);
    assert_eq!(next(Answer::Go), say("item.plank,item.scrip"));
    assert_eq!(next(Answer::Go), say("1 2"));
    assert!(failure(r#"all("colour")"#).contains("colour"));
}

#[test]
fn has_and_exchange_may_name_a_container() {
    let has = |held| {
        Step::Ask(Request::Has {
            item: PLANK,
            count: 2,
            held,
        })
    };
    assert_eq!(first("has('item.plank', 2)"), has(Held::Inventory));
    assert_eq!(
        first("has('item.plank', 2, 'container.bank')"),
        has(Held::Bank)
    );
    assert_eq!(
        first("has('item.plank', 2, 'container.implants')"),
        has(Held::Implants)
    );
    assert_eq!(
        first("exchange{ give = { ['item.plank'] = 1 }, container = 'container.bank' }"),
        Step::Ask(Request::Exchange {
            take: vec![],
            give: vec![(PLANK, 1)],
            held: Held::Bank,
        })
    );
    assert!(failure("has('item.plank', 1, 'container.vault')").contains("container.vault"));
    assert!(failure("has('item.plank', 1, 3)").contains("container"));
    // Things are put in and taken out of a row of plain slots, not of named ones.
    let worn = "exchange{ give = { ['item.plank'] = 1 }, container = 'container.equipment' }";
    assert!(failure(worn).contains("plain"));
}

// ---- cut 2: event tables, handles, `interrupt`, the verb table (ADR 0032) ----

/// What a script says about the event it was handed, one message each.
fn say_all(host: &ScriptHost, mut script: Script) -> Vec<String> {
    let mut said = Vec::new();
    loop {
        match host.resume(&mut script, Answer::Go) {
            Step::Ask(Request::Message(text)) => said.push(text),
            Step::Finished => return said,
            other => panic!("unexpected {other:?} after {said:?}"),
        }
    }
}

#[test]
fn a_handler_gets_one_event_table_with_handles() {
    let code = r#"
on_npc("npc.mara", "Talk to", function(event)
    local a, t = event.actor, event.target
    message(a.kind .. " " .. a.id .. " " .. a.name .. " " .. a.x .. "," .. a.y .. "," .. a.level)
    message(t.kind .. " " .. t.id .. " " .. t.def .. " " .. t.name)
    message(event.option .. " | " .. event.key)
end)
"#;
    let host = ScriptHost::load(&[source("e.luau", code)], &content()).unwrap();
    let script = host.start(NPC, 7, "Talk to", &ada()).unwrap();
    assert_eq!(
        say_all(&host, script),
        [
            "player 3 Ada 10,20,0",
            "npc 7 npc.mara Mara",
            "Talk to | npc:npc.mara:Talk to"
        ]
    );
}

#[test]
fn an_object_event_has_the_object_as_its_target() {
    let code = r#"
on_object("object.ladder", "Climb-down", function(event)
    local t = event.target
    message(t.kind .. " " .. t.def .. " " .. t.name .. " " .. t.x .. "," .. t.y .. " " .. t.width .. "x" .. t.length)
end)
"#;
    let host = ScriptHost::load(&[source("o.luau", code)], &content()).unwrap();
    let script = host
        .start_object(LADDER, "Climb-down", &ada(), &ladder())
        .unwrap();
    assert_eq!(
        say_all(&host, script),
        ["object object.ladder Ladder 11,20 1x2"]
    );
}

#[test]
fn only_the_actor_handle_has_methods_and_they_act_on_the_actor() {
    let code = r#"
on_npc("npc.mara", "Talk to", function(event)
    event.actor:message("hi")
    message(tostring(event.actor:has("item.plank")))
    message(tostring(event.target.message))
end)
"#;
    let host = ScriptHost::load(&[source("m.luau", code)], &content()).unwrap();
    let mut s = host.start(NPC, 7, "Talk to", &ada()).unwrap();
    let say = |t: &str| Step::Ask(Request::Message(t.into()));
    assert_eq!(host.resume(&mut s, Answer::Go), say("hi"));
    let has = Step::Ask(Request::Has {
        item: PLANK,
        count: 1,
        held: Held::Inventory,
    });
    assert_eq!(host.resume(&mut s, Answer::Go), has);
    assert_eq!(host.resume(&mut s, Answer::Yes(false)), say("false"));
    assert_eq!(host.resume(&mut s, Answer::Go), say("nil"));
}

#[test]
fn on_event_binds_keys_and_is_what_the_helpers_are_sugar_for() {
    let keyed = r#"on_event("npc:npc.mara:Talk to", function(e) message("keyed") end)"#;
    let host = ScriptHost::load(&[source("k.luau", keyed)], &content()).unwrap();
    assert!(host.handles(NPC, "Talk to"));
    let keyed = r#"on_event("object:object.ladder:Climb-down", function(e) end)"#;
    let host = ScriptHost::load(&[source("k.luau", keyed)], &content()).unwrap();
    assert!(host.handles_object(LADDER, "Climb-down"));
    for (key, why) in [
        ("npc:npc.nobody:Talk to", "there is no npc.nobody"),
        ("npc:npc.mara:Dance", "has no option"),
        ("sing:npc.mara:Talk to", "unknown event key"),
        ("npc.mara", "unknown event key"),
    ] {
        let code = format!("on_event(\"{key}\", function() end)");
        let errors = ScriptHost::load(&[source("k.luau", &code)], &content())
            .err()
            .unwrap_or_else(|| panic!("{key} loaded"));
        assert!(errors[0].contains(why), "{key}: {errors:?}");
    }
}

#[test]
fn an_interrupt_handler_gets_the_actor_the_reason_and_the_key_of_what_was_ended() {
    let code = r#"
on_npc("npc.mara", "Talk to", function(event) wait_ticks(5) end)
on_event("interrupt", function(event)
    message(event.reason .. " " .. event.key .. " " .. event.actor.name)
end)
"#;
    let host = ScriptHost::load(&[source("i.luau", code)], &content()).unwrap();
    assert!(host.has_interrupt());
    let script = host.start(NPC, 7, "Talk to", &ada()).unwrap();
    assert_eq!(script.key(), "npc:npc.mara:Talk to");
    let interrupt = host.start_interrupt(script.key(), &ada(), "moved").unwrap();
    assert_eq!(
        say_all(&host, interrupt),
        ["moved npc:npc.mara:Talk to Ada"]
    );
    let none = ScriptHost::load(&[], &content()).unwrap();
    assert!(!none.has_interrupt());
    assert!(
        none.start_interrupt(script.key(), &ada(), "moved")
            .is_none()
    );
}

#[test]
fn only_one_interrupt_handler_and_only_while_loading() {
    let twice = r#"on_event("interrupt", function() end) on_event("interrupt", function() end)"#;
    let errors = ScriptHost::load(&[source("i.luau", twice)], &content())
        .err()
        .unwrap();
    assert!(errors[0].contains("already has a handler"), "{errors:?}");
}

#[test]
fn wait_until_checks_once_a_tick_and_gives_up_at_the_cap() {
    let host = talking(
        r#"
        local n = 0
        local ok = wait_until(function() n += 1 return n == 3 end)
        message(tostring(ok) .. n)
        local never = wait_until(function() return false end)
        message(tostring(never))
        "#,
    );
    let mut s = start(&host);
    let wait = Step::Ask(Request::Wait(1));
    assert_eq!(host.resume(&mut s, Answer::Go), wait);
    assert_eq!(host.resume(&mut s, Answer::Go), wait);
    assert_eq!(
        host.resume(&mut s, Answer::Go),
        Step::Ask(Request::Message("true3".into()))
    );
    for _ in 0..MAX_WAIT_TICKS {
        assert_eq!(host.resume(&mut s, Answer::Go), wait);
    }
    assert_eq!(
        host.resume(&mut s, Answer::Go),
        Step::Ask(Request::Message("false".into()))
    );
}

/// What a verb is named in the prelude's `yield("...")`, in order of appearance.
fn prelude_verbs() -> Vec<String> {
    let prelude = include_str!("prelude.luau");
    prelude
        .split("yield(\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn the_verb_table_the_prelude_the_typings_and_the_request_parser_agree() {
    let content = content();
    let table: Vec<&str> = VERBS.iter().map(|v| v.name).collect();
    let mut sorted = table.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), table.len(), "a verb listed twice");

    let mut in_prelude = prelude_verbs();
    in_prelude.sort_unstable();
    in_prelude.dedup();
    assert_eq!(in_prelude, sorted, "VERBS and prelude.luau differ");

    let typings = definitions(&content);
    let host = ScriptHost::load(&[], &content).unwrap();
    let lua = Lua::new();
    for verb in VERBS {
        let name = verb.name;
        // `hp.strike` is a field of the declared table `hp`.
        let declared = match verb.lua.split_once('.') {
            Some((head, field)) => {
                typings.contains(&format!("declare {head}:"))
                    && typings.contains(&format!("{field}: ("))
            }
            None => {
                typings.contains(&format!("declare function {}(", verb.lua))
                    || typings.contains(&format!("declare {}:", verb.lua))
            }
        };
        assert!(declared, "{} is not in server.d.luau", verb.lua);
        assert!(
            include_str!("prelude.luau").contains(&format!("function {}(", verb.lua)),
            "{} is not defined in prelude.luau",
            verb.lua
        );
        let args: MultiValue = [Value::String(lua.create_string(name).unwrap())]
            .into_iter()
            .collect();
        let parsed = host.keys.request(args, &mut false);
        let unknown = parsed
            .as_ref()
            .err()
            .is_some_and(|e| e.starts_with("unknown request"));
        assert!(!unknown, "the request parser does not know {name}");
    }
}

// ---- cut 4, step 2: engine events (`attack`, `hit`) and the hit-point verbs ----

fn mara() -> ScriptEntity {
    ScriptEntity {
        id: 7,
        def: Some(NPC),
        name: "Mara".into(),
        x: 11,
        y: 20,
        level: 0,
    }
}

#[test]
fn attack_and_hit_bind_to_a_creature_the_player_or_anything() {
    let code = r#"
on_event("attack:npc.mara", function(e) end)
on_event("attack:player", function(e) end)
on_event("hit:npc.mara", function(e) end)
on_event("hit:*", function(e) end)
"#;
    let host = ScriptHost::load(&[source("s.luau", code)], &content()).unwrap();
    assert!(host.has_event(EventKind::Attack, Some(NPC)));
    assert!(host.has_event(EventKind::Attack, None));
    assert!(host.has_event(EventKind::Hit, Some(NPC)));
    assert!(host.has_event(EventKind::Hit, None), "`*` takes the rest");
    assert!(
        !host.has_event(EventKind::Attack, Some(99)),
        "no such NPC, no `attack:*`"
    );
    let none = ScriptHost::load(&[], &content()).unwrap();
    assert!(!none.has_event(EventKind::Attack, Some(NPC)));
}

#[test]
fn an_exact_key_beats_the_star() {
    let code = r#"
on_event("attack:*", function(e) message("star") end)
on_event("attack:npc.mara", function(e) message("exact") end)
"#;
    let host = ScriptHost::load(&[source("s.luau", code)], &content()).unwrap();
    let ada = ada();
    let event = EngineEvent::Attack {
        nth: 1,
        attacker: &mara(),
        target: &ada,
        option: "",
    };
    let script = host.start_event(&event).unwrap();
    assert_eq!(say_all(&host, script), ["exact"]);
    let event = EngineEvent::Attack {
        nth: 1,
        attacker: &ada,
        target: &mara(),
        option: "",
    };
    let script = host.start_event(&event).unwrap();
    assert_eq!(say_all(&host, script), ["star"]);
}

#[test]
fn bad_engine_event_keys_fail_the_file() {
    for (key, why) in [
        ("attack:npc.nobody", "there is no npc.nobody"),
        ("attack:item.plank", "attack is for npc.<key>, player or *"),
        (
            "attack:object.ladder",
            "attack is for npc.<key>, player or *",
        ),
        ("fell:player", "fell is for npc.<key> or *"),
        ("hit:", "unknown event key"),
    ] {
        let code = format!("on_event(\"{key}\", function() end)");
        let errors = ScriptHost::load(&[source("s.luau", &code)], &content())
            .err()
            .unwrap_or_else(|| panic!("{key} loaded"));
        assert!(errors[0].contains(why), "{key}: {errors:?}");
    }
    let twice = r#"on_event("attack:*", function() end) on_event("attack:*", function() end)"#;
    let errors = ScriptHost::load(&[source("s.luau", twice)], &content())
        .err()
        .unwrap();
    assert!(errors[0].contains("already has a handler"), "{errors:?}");
}

#[test]
fn an_attack_event_names_the_attacker_the_target_and_where_they_stand() {
    let code = r#"
on_event("attack:npc.mara", function(event)
    local a, t = event.actor, event.target
    message(a.kind .. " " .. a.id .. " " .. a.def .. " " .. a.name .. " " .. a.x .. "," .. a.y .. "," .. a.level)
    message(t.kind .. " " .. t.id .. " " .. t.name .. " " .. tostring(t.def))
    message(event.key .. " [" .. event.option .. "]")
    message(tostring(a.message) .. " " .. type(t.message))
end)
"#;
    let host = ScriptHost::load(&[source("s.luau", code)], &content()).unwrap();
    let event = EngineEvent::Attack {
        nth: 1,
        attacker: &mara(),
        target: &ada(),
        option: "slash",
    };
    let script = host.start_event(&event).unwrap();
    assert_eq!(
        say_all(&host, script),
        [
            "npc 7 npc.mara Mara 11,20,0",
            "player 3 Ada nil",
            "attack:npc.mara [slash]",
            "nil nil",
        ],
        "a creature's handle has no methods; they belong to a player's own run"
    );
}

#[test]
fn a_hit_event_names_the_one_hit_the_one_who_hit_and_the_damage() {
    let code = r#"
on_event("hit:player", function(event)
    message(event.target.name .. " took " .. event.amount .. " from " .. event.source.name)
    event.target:message("ow")
end)
"#;
    let host = ScriptHost::load(&[source("h.luau", code)], &content()).unwrap();
    let event = EngineEvent::Hit {
        target: &ada(),
        source: &mara(),
        amount: 12,
    };
    let mut script = host.start_event(&event).unwrap();
    let say = |t: &str| Step::Ask(Request::Message(t.into()));
    assert_eq!(
        host.resume(&mut script, Answer::Go),
        say("Ada took 12 from Mara")
    );
    assert_eq!(
        host.resume(&mut script, Answer::Go),
        say("ow"),
        "the one hit owns the run, so their handle has methods"
    );
}

/// The request a body of script makes first.
fn asks(body: &str) -> Step {
    first(body)
}

#[test]
fn the_hit_point_verbs_take_a_handle_or_an_id() {
    assert_eq!(asks("hp.get(7)"), Step::Ask(Request::Hp(7)));
    assert_eq!(asks("hp.get(event.target)"), Step::Ask(Request::Hp(7)));
    assert_eq!(asks("hp.max(event.actor)"), Step::Ask(Request::MaxHp(3)));
    assert_eq!(
        asks("hp.heal(7, 5)"),
        Step::Ask(Request::Heal {
            target: 7,
            amount: 5
        })
    );
    assert_eq!(
        asks("hp.strike(7, 12)"),
        Step::Ask(Request::Strike {
            target: 7,
            amount: 12,
            kind: StrikeKind::Hit
        })
    );
    assert_eq!(
        asks("hp.strike(event.target, 0, 'miss')"),
        Step::Ask(Request::Strike {
            target: 7,
            amount: 0,
            kind: StrikeKind::Miss
        })
    );
    assert_eq!(
        asks("hp.strike(7, 3, 'sure')"),
        Step::Ask(Request::Strike {
            target: 7,
            amount: 3,
            kind: StrikeKind::Sure
        })
    );
}

#[test]
fn bad_hit_point_arguments_end_the_script() {
    for (body, why) in [
        ("hp.get('mara')", "entity"),
        ("hp.get(0)", "entity"),
        ("hp.get(-4)", "entity"),
        ("hp.get(2.5)", "entity"),
        ("hp.get()", "entity"),
        ("hp.strike(7, -1)", "amount"),
        ("hp.strike(7, 1.5)", "amount"),
        ("hp.strike(7, 1e9)", "amount"),
        ("hp.strike(7, 'a lot')", "amount"),
        ("hp.strike(7, 4, 'crit')", "kind"),
        ("hp.heal(7, 0)", "amount"),
        ("hp.heal(7, -3)", "amount"),
    ] {
        assert!(failure(body).contains(why), "{body}: {}", failure(body));
    }
}

#[test]
fn random_draws_from_the_world_and_chance_is_built_on_it() {
    assert_eq!(
        asks("random(6)"),
        Step::Ask(Request::Random { low: 1, high: 6 })
    );
    assert_eq!(
        asks("random(-2, 3)"),
        Step::Ask(Request::Random { low: -2, high: 3 })
    );
    assert_eq!(
        asks("chance(250)"),
        Step::Ask(Request::Random { low: 1, high: 1000 })
    );
    for bad in [
        "random(0)",
        "random(3, 2)",
        "random(1.5)",
        "random('x')",
        "random(2000000)",
        "random()",
    ] {
        assert!(failure(bad).contains("random"), "{bad}: {}", failure(bad));
    }
    let host = talking("message(tostring(chance(250))) message(tostring(chance(250)))");
    let mut s = start(&host);
    let roll = Step::Ask(Request::Random { low: 1, high: 1000 });
    assert_eq!(host.resume(&mut s, Answer::Go), roll);
    assert_eq!(
        host.resume(&mut s, Answer::Number(250)),
        Step::Ask(Request::Message("true".into())),
        "a roll at or under the chance is true"
    );
    assert_eq!(host.resume(&mut s, Answer::Go), roll);
    assert_eq!(
        host.resume(&mut s, Answer::Number(251)),
        Step::Ask(Request::Message("false".into()))
    );
}

#[test]
fn add_xp_asks_for_a_real_stat_and_a_whole_amount() {
    assert!(failure("add_xp('stat.juggling', 5)").contains("no stat stat.juggling"));
    assert!(failure("add_xp('stat.salvaging', 0)").contains("amount"));
    assert!(failure("add_xp('stat.salvaging', 2.5)").contains("amount"));
}

// ---- cut 4, step 6: formulas, the pure functions the engine asks of scripts ----

#[test]
fn a_bound_formula_answers_the_engine_synchronously() {
    let code = "on_formula('max_hit', function(strength, damage) return (strength + 8) * (damage + 64) // 64 end)";
    let host = ScriptHost::load(&[source("f.luau", code)], &content()).unwrap();
    assert_eq!(host.formula("max_hit", &[10, 20]), Ok(23));
    assert_eq!(host.formula("max_hit", &[99, 100]), Ok(274));
    assert_eq!(
        host.formula("max_hit", &[99, 100]),
        Ok(274),
        "again, the same"
    );
}

#[test]
fn the_formulas_nobody_bound_are_listed() {
    let none = ScriptHost::load(&[], &content()).unwrap();
    let every: Vec<&str> = FORMULAS.iter().map(|f| f.name).collect();
    assert_eq!(none.unbound_formulas(), every);
    assert!(
        none.formula("max_hit", &[1, 1])
            .unwrap_err()
            .contains("not bound")
    );
    let code = "on_formula('combat_level', function(a, s, d, c, r) return 1 end)";
    let host = ScriptHost::load(&[source("f.luau", code)], &content()).unwrap();
    assert!(!host.unbound_formulas().contains(&"combat_level"));
    assert!(host.formula("combat_level", &[1, 1, 1, 10, 1]).is_ok());
}

#[test]
fn a_formula_is_pure_whole_and_bounded() {
    for (body, why) in [
        ("return random(6)", "cannot wait or ask"),
        ("wait_ticks(1) return 1", "cannot wait or ask"),
        ("message('x') return 1", "cannot wait or ask"),
        ("return 1.5", "whole number"),
        ("return 'seven'", "whole number"),
        ("return", "whole number"),
        ("return 0/0", "whole number"),
        ("while true do end", "budget"),
        ("error('boom')", "boom"),
    ] {
        let code = format!("on_formula('max_hit', function(s, d) {body} end)");
        let host = ScriptHost::load(&[source("f.luau", &code)], &content()).unwrap();
        let err = host.formula("max_hit", &[1, 1]).unwrap_err();
        assert!(err.contains(why), "{body}: {err}");
    }
    let host = ScriptHost::load(
        &[source(
            "f.luau",
            "on_formula('max_hit', function(s, d) return s end)",
        )],
        &content(),
    )
    .unwrap();
    assert!(
        host.formula("max_hit", &[1])
            .unwrap_err()
            .contains("takes 2")
    );
    assert!(
        host.formula("juggling", &[1])
            .unwrap_err()
            .contains("no formula juggling")
    );
}

#[test]
fn only_the_engines_formulas_can_be_bound_and_only_once() {
    for (code, why) in [
        (
            "on_formula('juggling', function() end)",
            "no formula juggling",
        ),
        (
            "on_formula('max_hit', function() end) on_formula('max_hit', function() end)",
            "already bound",
        ),
        ("on_formula('max_hit', 5)", "function"),
    ] {
        let errors = ScriptHost::load(&[source("f.luau", code)], &content())
            .err()
            .unwrap_or_else(|| panic!("{code} loaded"));
        assert!(errors[0].contains(why), "{code}: {errors:?}");
    }
}

#[test]
fn a_formula_is_asked_once_for_the_same_arguments() {
    // A pure formula cannot show it, so this one counts its own calls.
    let code = "local calls = 0
on_formula('max_hit', function(s, d) calls += 1 return calls * 1000 + s end)";
    let host = ScriptHost::load(&[source("f.luau", code)], &content()).unwrap();
    assert_eq!(host.formula("max_hit", &[5, 1]), Ok(1005));
    assert_eq!(host.formula("max_hit", &[5, 1]), Ok(1005), "remembered");
    assert_eq!(
        host.formula("max_hit", &[6, 1]),
        Ok(2006),
        "other arguments, asked"
    );
}

#[test]
fn a_slip_inside_a_handler_is_found_before_anyone_gets_there() {
    let slip = "local function thanks()\n\tsya(\"Thanks (really).\") -- say(it)\nend\n\
        on_npc('npc.mara', 'Talk to', function()\n\tthanks()\n\tmaht.floor(1)\nend)";
    let errors = ScriptHost::load(&[source("slip.luau", slip)], &content());
    assert_eq!(
        errors.err().unwrap(),
        [
            "slip.luau:2: there is no sya; did you mean say?",
            "slip.luau:6: there is no maht"
        ]
    );
    let fine = "local t = { go = function(f) return (f)(1) .. `{f} nope()` end }\n--[[ gone()\n]]\n\
        local say2: any = nil\nfor _, each in {} do each() end\nif (t) and not (say2) then t.go(math.abs) end";
    assert!(ScriptHost::load(&[source("fine.luau", fine)], &content()).is_ok());
}
