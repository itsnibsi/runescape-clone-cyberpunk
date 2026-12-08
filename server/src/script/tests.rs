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
[item.scrip]
name = "Scrip"
examine = "Paper."
stackable = true
[npc.mara]
name = "Mara"
examine = "Counting."
model = "m.tscn"
options = ["Talk to", "Poke"]
[var.count]
type = "int"
default = 5
[var.seen]
type = "bool"
"#;
    std::fs::write(dir.path().join("data/test.toml"), data).unwrap();
    let lock = "version = 1\n[next]\nitem = 3\nnpc = 2\nvar = 3\n[item]\nplank = 1\nscrip = 2\n\
                [npc]\nmara = 1\n[var]\ncount = 1\nseen = 2\n";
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
    let code = format!("on_npc(\"npc.mara\", \"Talk to\", function(player)\n{body}\nend)");
    ScriptHost::load(&[source("t.luau", &code)], &content()).unwrap()
}

fn start(host: &ScriptHost) -> Script {
    host.start(NPC, "Talk to", "Ada").unwrap()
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
    let both = vec!["a".to_string(), "b".to_string()];
    assert_eq!(next(Answer::Go), Step::Ask(Request::Options(both)));
    assert_eq!(
        next(Answer::Choice(1)),
        Step::Ask(Request::Message("picked 2".into())),
        "Lua counts from 1"
    );
    let has = Request::Has {
        item: PLANK,
        count: 2,
    };
    assert_eq!(next(Answer::Go), Step::Ask(has));
    assert_eq!(next(Answer::Yes(false)), say("no"));
    let trade = Request::Exchange {
        take: vec![(PLANK, 2)],
        give: vec![(SCRIP, 10)],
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
    assert!(host.start(NPC, "Poke", "Ada").is_none());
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
        let mut good = host.start(NPC, "Talk to", "Bo").unwrap();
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
        "require",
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
    assert!(failure("has('item.nothing', 1)").contains("item.nothing"));
    assert!(failure("var('var.nothing')").contains("var.nothing"));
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
