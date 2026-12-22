#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

const A: &str = "[item.a]\nname = \"N\"\nexamine = \"E\"\n";
const B: &str = "[item.b]\nname = \"N\"\nexamine = \"E\"\n";

/// One map square of open ground with the spawn in its corner.
fn map() -> String {
    let row = format!("\"{}\"", "d".repeat(64));
    let rows = vec![row; 64].join(", ");
    format!(
        "version = 2\nsquare = {{ x = 0, y = 0 }}\nspawn = {{ x = 0, y = 0 }}\n[ground]\nrows = [{rows}]\n"
    )
}

/// Exit code, stdout, stderr.
fn run_args(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_content-check"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn run(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let mut all = vec!["--content", dir.to_str().unwrap()];
    all.extend_from_slice(args);
    run_args(&all)
}

fn content(data: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("data")).unwrap();
    fs::create_dir(dir.path().join("maps")).unwrap();
    set_map(&dir, &map());
    set_data(&dir, data);
    dir
}

fn set_map(dir: &TempDir, map: &str) {
    fs::write(dir.path().join("maps/0_0.toml"), map).unwrap();
}

fn set_data(dir: &TempDir, data: &str) {
    fs::write(dir.path().join("data/a.toml"), data).unwrap();
}

fn lock(dir: &TempDir) -> String {
    fs::read_to_string(dir.path().join("ids.lock")).unwrap()
}

#[test]
fn init_then_check_passes() {
    let dir = content(A);
    let (code, _, err) = run(dir.path(), &["--init"]);
    assert_eq!(code, 0, "{err}");
    assert!(lock(&dir).contains("a = 1"));
    let (code, out, err) = run(dir.path(), &[]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("1 item"), "{out}");
}

#[test]
fn init_never_overwrites_and_nothing_else_creates_the_lock() {
    let dir = content(A);
    for args in [&[][..], &["--write"], &["--retire", "item.z"]] {
        let (code, _, err) = run(dir.path(), args);
        assert_eq!(code, 1, "{args:?}");
        assert!(err.contains("ids.lock"), "{err}");
        assert!(!dir.path().join("ids.lock").exists(), "{args:?}");
    }
    fs::write(dir.path().join("ids.lock"), "garbage [").unwrap();
    for args in [&["--init"][..], &["--write"]] {
        assert_eq!(run(dir.path(), args).0, 1, "{args:?}");
        assert_eq!(lock(&dir), "garbage [");
    }
}

#[test]
fn errors_are_listed_and_exit_1() {
    let dir = content("[item.a]\nname = \"N\"\n[npc.b]\nexamine = \"E\"\n");
    let (code, _, err) = run(dir.path(), &["--init"]);
    assert_eq!(code, 1);
    assert!(err.contains("data/a.toml:1: item.a: "), "{err}");
    assert!(err.contains("data/a.toml:3: npc.b: "), "{err}");
    assert!(err.contains("2 problems"), "{err}");
}

#[test]
fn write_adds_new_keys_only() {
    let dir = content(A);
    run(dir.path(), &["--init"]);
    set_data(&dir, &format!("{A}{B}"));
    let (code, _, err) = run(dir.path(), &[]);
    assert_eq!(code, 1);
    assert!(err.contains("item.b"), "{err}");
    let (code, out, err) = run(dir.path(), &["--write"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("item.b = 2"), "{out}");
    assert_eq!(run(dir.path(), &[]).0, 0);
}

#[test]
fn rename_and_retire() {
    let dir = content(A);
    run(dir.path(), &["--init"]);
    set_data(&dir, B);
    let before = lock(&dir);
    assert_eq!(run(dir.path(), &["--write"]).0, 1);
    assert_eq!(lock(&dir), before);
    let (code, _, err) = run(dir.path(), &["--rename", "item.a", "item.b"]);
    assert_eq!(code, 0, "{err}");
    assert!(lock(&dir).contains("b = 1"));
    set_data(&dir, "");
    let (code, _, err) = run(dir.path(), &["--retire", "item.b"]);
    assert_eq!(code, 0, "{err}");
    assert!(lock(&dir).contains("[retired.item]"));
    assert_eq!(run(dir.path(), &[]).0, 0);
}

#[test]
fn bad_arguments_exit_2_with_usage() {
    for args in [
        &["--wat"][..],
        &["--content"],
        &["--rename", "item.a"],
        &["--retire"],
        &["--write", "--init"],
    ] {
        let (code, _, err) = run_args(args);
        assert_eq!(code, 2, "{args:?}");
        assert!(err.contains("usage:"), "{err}");
    }
}

#[test]
fn the_committed_content_passes() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let (code, out, err) = run(&dir, &[]);
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("OK: ") && out.contains(" item,"), "{out}");
}

#[test]
fn check_fails_on_a_broken_map_and_names_it() {
    let dir = content(A);
    assert_eq!(run(dir.path(), &["--init"]).0, 0);
    set_map(&dir, &map().replace("version = 2", "version = 9"));
    let (code, _, err) = run(dir.path(), &[]);
    assert_eq!(code, 1);
    assert!(err.contains("maps/0_0.toml"), "{err}");
}

#[test]
fn third_party_files_and_their_listing_must_match() {
    // A repository: `content/` with `client/` beside it.
    let repo = TempDir::new().unwrap();
    let source = content(A);
    let root = repo.path().join("content");
    fs::rename(source.path(), &root).unwrap();
    assert_eq!(run(&root, &["--init"]).0, 0);
    let assets = repo.path().join("client/assets/third_party");
    fs::create_dir_all(assets.join("site/Rock")).unwrap();
    fs::write(assets.join("site/Rock/rock.jpg"), "x").unwrap();
    fs::write(assets.join("site/Rock/rock.jpg.import"), "x").unwrap();
    fs::write(assets.join("site/loose.glb"), "x").unwrap();

    let (code, _, err) = run(&root, &[]);
    assert_eq!(code, 1);
    assert!(err.contains("THIRD_PARTY.md"), "{err}");

    let list = "| Path | Source |\n|---|---|\n| `site/Rock/` | u |\n| `site/gone.glb` | u |\n";
    fs::write(assets.join("THIRD_PARTY.md"), list).unwrap();
    let (code, _, err) = run(&root, &[]);
    assert_eq!(code, 1);
    assert!(err.contains("site/loose.glb: not listed"), "{err}");
    assert!(err.contains("site/gone.glb: listed but missing"), "{err}");
    assert!(!err.contains("rock.jpg"), "{err}");

    fs::write(
        assets.join("THIRD_PARTY.md"),
        list.replace("site/gone.glb", "site/loose.glb"),
    )
    .unwrap();
    let (code, _, err) = run(&root, &[]);
    assert_eq!(code, 0, "{err}");
}

#[test]
fn an_npc_model_the_client_does_not_have_is_refused() {
    let repo = TempDir::new().unwrap();
    let root = repo.path().join("content");
    fs::create_dir_all(root.join("data")).unwrap();
    fs::create_dir_all(root.join("maps")).unwrap();
    fs::create_dir_all(repo.path().join("client/models/characters")).unwrap();
    fs::write(root.join("maps/0_0.toml"), map()).unwrap();
    fs::write(
        root.join("data/a.toml"),
        "[npc.b]
name = \"N\"
examine = \"E\"
model = \"characters/b.tscn\"
",
    )
    .unwrap();
    assert_eq!(run(&root, &["--init"]).0, 0);
    let (code, _, err) = run(&root, &[]);
    assert_eq!(code, 1);
    assert!(
        err.contains("npc.b") && err.contains("characters/b.tscn"),
        "{err}"
    );
    fs::write(repo.path().join("client/models/characters/b.tscn"), "").unwrap();
    let (code, _, err) = run(&root, &[]);
    assert_eq!(code, 0, "{err}");
}

#[test]
fn scripts_are_loaded_and_their_typings_kept_current() {
    let dir = content(A);
    run(dir.path(), &["--init"]);
    let scripts = dir.path().join("scripts/server");
    fs::create_dir_all(&scripts).unwrap();
    fs::write(scripts.join("a.luau"), "-- nothing yet").unwrap();
    let types = dir.path().join("scripts/types/server.d.luau");

    let (code, _, err) = run(dir.path(), &[]);
    assert_eq!(code, 1);
    assert!(err.contains("server.d.luau"), "{err}");
    assert_eq!(run(dir.path(), &["--write"]).0, 0);
    assert!(fs::read_to_string(&types).unwrap().contains("\"item.a\""));
    assert_eq!(run(dir.path(), &[]).0, 0);
    // A checkout that turned the line ends into CRLF is still current.
    let crlf = fs::read_to_string(&types).unwrap().replace('\n', "\r\n");
    fs::write(&types, crlf).unwrap();
    assert_eq!(run(dir.path(), &[]).0, 0);

    fs::write(
        scripts.join("a.luau"),
        "on_npc('npc.nobody', 'Talk to', function() end)",
    )
    .unwrap();
    let (code, _, err) = run(dir.path(), &[]);
    assert_eq!(code, 1);
    assert!(
        err.contains("a.luau") && err.contains("npc.nobody"),
        "{err}"
    );
}

/// `--json` output: stdout is one JSON document, stderr stays empty.
fn run_json(dir: &Path, args: &[&str]) -> (i32, serde_json::Value) {
    let mut all = vec!["--json"];
    all.extend_from_slice(args);
    let (code, out, err) = run(dir, &all);
    assert_eq!(err, "", "stderr must stay empty with --json");
    (
        code,
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}")),
    )
}

#[test]
fn json_for_a_clean_check_is_ok_with_no_diagnostics() {
    let dir = content(A);
    run(dir.path(), &["--init"]);
    let (code, json) = run_json(dir.path(), &[]);
    assert_eq!(code, 0);
    assert_eq!(json["ok"], true);
    assert_eq!(json["diagnostics"], serde_json::json!([]));
}

#[test]
fn json_for_a_clean_check_has_counts_by_kind() {
    let dir = content(A);
    run(dir.path(), &["--init"]);
    let (_, json) = run_json(dir.path(), &[]);
    let counts = json["counts"].as_object().expect("counts object");
    for key in ["item", "npc", "object", "quest", "map_square"] {
        assert!(counts[key].is_u64(), "{key} missing in {counts:?}");
    }
    assert!(counts["item"].as_u64().unwrap() >= 1);
}

#[test]
fn json_for_other_actions_has_no_counts() {
    let dir = content(A);
    let (_, json) = run_json(dir.path(), &["--init"]);
    assert!(json.get("counts").is_none());
}

#[test]
fn json_diagnostics_have_code_category_file_key_line_and_action() {
    let dir = content("[item.a]\nname = \"N\"\n[npc.b]\nexamine = \"E\"\n");
    let (code, json) = run_json(dir.path(), &["--init"]);
    assert_eq!(code, 1);
    assert_eq!(json["ok"], false);
    let found = json["diagnostics"].as_array().unwrap();
    assert_eq!(found.len(), 2);
    let item = &found[0];
    assert_eq!(item["code"], "LN-CONTENT-004");
    assert_eq!(item["category"], "definition");
    assert_eq!(item["severity"], "error");
    assert_eq!(item["file"], "data/a.toml");
    assert_eq!(item["key"], "item.a");
    assert_eq!(item["line"], 1);
    assert!(item["message"].as_str().unwrap().contains("examine"));
    assert!(!item["action"].as_str().unwrap().is_empty());
    assert_eq!(found[1]["key"], "npc.b");
    assert_eq!(found[1]["line"], 3);
}

#[test]
fn json_codes_by_category() {
    // Syntax, with the parser's line.
    let dir = content("[item.a]\nname = \n");
    let (_, json) = run_json(dir.path(), &["--init"]);
    let d = &json["diagnostics"][0];
    assert_eq!(
        (d["code"].as_str(), d["line"].as_i64()),
        (Some("LN-CONTENT-001"), Some(2))
    );
    assert!(d["key"].is_null());

    // Bad key, and a reference to nothing.
    let dir = content(&format!("[item.Bad]\nname = \"N\"\nexamine = \"E\"\n{A}"));
    let (_, json) = run_json(dir.path(), &["--init"]);
    assert_eq!(json["diagnostics"][0]["code"], "LN-CONTENT-003");
    let stock = "[shop.s]\nname = \"S\"\nstock = [{ item = \"item.zzz\", count = 1 }]\n";
    let dir = content(stock);
    let (_, json) = run_json(dir.path(), &["--init"]);
    assert_eq!(json["diagnostics"][0]["code"], "LN-CONTENT-005");

    // A broken map, a missing lock and an outdated one.
    let dir = content(A);
    run(dir.path(), &["--init"]);
    set_map(&dir, &map().replace("version = 2", "version = 9"));
    let (_, json) = run_json(dir.path(), &[]);
    assert_eq!(json["diagnostics"][0]["code"], "LN-CONTENT-006");
    assert_eq!(json["diagnostics"][0]["file"], "maps/0_0.toml");
    let dir = content(A);
    let (_, json) = run_json(dir.path(), &[]);
    assert_eq!(json["diagnostics"][0]["code"], "LN-CONTENT-007");
    assert_eq!(json["diagnostics"][0]["file"], "ids.lock");
    set_data(&dir, &format!("{A}{B}"));
    run(dir.path(), &["--init"]);
    set_data(
        &dir,
        &format!("{A}{B}[item.c]\nname = \"N\"\nexamine = \"E\"\n"),
    );
    let (_, json) = run_json(dir.path(), &[]);
    assert_eq!(json["diagnostics"][0]["code"], "LN-CONTENT-007");
}

#[test]
fn json_codes_for_scripts_typings_assets_and_models() {
    let dir = content(A);
    run(dir.path(), &["--init"]);
    let scripts = dir.path().join("scripts/server");
    fs::create_dir_all(&scripts).unwrap();
    fs::write(scripts.join("a.luau"), "-- nothing yet").unwrap();
    let (_, json) = run_json(dir.path(), &[]);
    let d = &json["diagnostics"][0];
    assert_eq!(
        (d["code"].as_str(), d["category"].as_str()),
        (Some("LN-CONTENT-009"), Some("typings"))
    );
    assert!(d["file"].as_str().unwrap().ends_with("server.d.luau"));

    run(dir.path(), &["--write"]);
    fs::write(
        scripts.join("a.luau"),
        "on_npc('npc.nobody', 'Talk to', function() end)",
    )
    .unwrap();
    let (_, json) = run_json(dir.path(), &[]);
    assert_eq!(json["diagnostics"][0]["code"], "LN-CONTENT-008");
    assert!(
        json["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("npc.nobody")
    );

    // Third-party listing and a missing model, in a repository layout.
    let repo = TempDir::new().unwrap();
    let root = repo.path().join("content");
    fs::create_dir_all(root.join("data")).unwrap();
    fs::create_dir_all(root.join("maps")).unwrap();
    fs::create_dir_all(repo.path().join("client/models")).unwrap();
    fs::create_dir_all(repo.path().join("client/assets/third_party/site")).unwrap();
    fs::write(root.join("maps/0_0.toml"), map()).unwrap();
    fs::write(
        root.join("data/a.toml"),
        "[npc.b]\nname = \"N\"\nexamine = \"E\"\nmodel = \"b.tscn\"\n",
    )
    .unwrap();
    fs::write(
        repo.path().join("client/assets/third_party/site/x.glb"),
        "x",
    )
    .unwrap();
    run(&root, &["--init"]);
    let (_, json) = run_json(&root, &[]);
    let codes: Vec<&str> = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"LN-CONTENT-010"), "{codes:?}");
    assert!(codes.contains(&"LN-CONTENT-011"), "{codes:?}");
    let model = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["code"] == "LN-CONTENT-011")
        .unwrap();
    assert_eq!(model["key"], "npc.b");
}

#[test]
fn json_covers_argument_errors_and_actions_too() {
    // Bad arguments stay a plain usage error with exit 2, even with --json.
    let (code, _, err) = run_args(&["--json", "--wat"]);
    assert_eq!(code, 2);
    assert!(err.contains("usage:"), "{err}");
    // An action's own failure is a diagnostic as well.
    let dir = content(A);
    let (code, json) = run_json(dir.path(), &["--write"]);
    assert_eq!(code, 1);
    assert_eq!(json["diagnostics"][0]["code"], "LN-CONTENT-007");
}

#[test]
fn schemas_are_written_with_the_ids_and_kept_current() {
    let dir = content(A);
    assert_eq!(run(dir.path(), &["--init"]).0, 0);
    let data = dir.path().join("schemas/data.schema.json");
    let zones = dir.path().join("schemas/zones.schema.json");
    let text = fs::read_to_string(&data).unwrap();
    let schema: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        schema["definitions"]["ItemDef"]["additionalProperties"],
        false
    );
    assert!(fs::read_to_string(&zones).unwrap().contains("\"min\""));
    assert_eq!(run(dir.path(), &[]).0, 0);

    // A schema that no longer matches the types is stale, like the script typings.
    fs::write(&data, text.replace("ItemDef", "ItemDefs")).unwrap();
    let (code, json) = run_json(dir.path(), &[]);
    assert_eq!(code, 1);
    let d = &json["diagnostics"][0];
    assert_eq!(d["code"], "LN-CONTENT-012");
    assert_eq!(d["category"], "schema");
    assert_eq!(d["file"], "schemas/data.schema.json");
    // A line-ending change from a checkout does not count.
    fs::write(&data, text.replace('\n', "\r\n")).unwrap();
    assert_eq!(run(dir.path(), &[]).0, 0);
    fs::write(&data, "{}").unwrap();
    assert_eq!(run(dir.path(), &["--write"]).0, 0);
    assert_eq!(fs::read_to_string(&data).unwrap(), text);
    assert_eq!(run(dir.path(), &[]).0, 0);
}

#[test]
fn interface_files_are_checked_with_the_rest() {
    let dir = content(A);
    assert_eq!(run(dir.path(), &["--init"]).0, 0);
    fs::create_dir(dir.path().join("ui")).unwrap();
    let window = "[window.bag]\nplace = \"dock\"\nroot = \"grid\"\nwat = 1\n";
    fs::write(dir.path().join("ui/bag.toml"), window).unwrap();
    let (code, json) = run_json(dir.path(), &[]);
    assert_eq!(code, 1);
    let wrong = json["diagnostics"].as_array().unwrap();
    let d = wrong.iter().find(|d| d["line"] == 4).unwrap();
    assert_eq!(d["file"], "ui/bag.toml");
    assert_eq!(d["key"], "window.bag");
}

#[test]
fn without_a_schemas_folder_nothing_is_checked() {
    let dir = content(A);
    assert_eq!(run(dir.path(), &["--init"]).0, 0);
    fs::remove_dir_all(dir.path().join("schemas")).unwrap();
    assert_eq!(run(dir.path(), &[]).0, 0);
}

#[test]
fn the_index_says_where_each_definition_is() {
    let dir = content(A);
    run(dir.path(), &["--init"]);
    let (code, out, err) = run(dir.path(), &["--index"]);
    assert_eq!(code, 0, "{err}");
    let index: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(index["version"], 1);
    assert_eq!(index["definitions"]["item.a"]["file"], "data/a.toml");
}

#[test]
fn texts_left_to_write_are_listed_and_stop_nothing() {
    let dir = content(&format!(
        "[item.a]\n{}",
        "name = \"A\"\nexamine = \"TODO: one dry line.\"\n"
    ));
    assert_eq!(run(dir.path(), &["--init"]).0, 0);
    let (code, out, _) = run(dir.path(), &[]);
    assert_eq!(code, 0);
    assert!(out.contains("1 still to write"), "{out}");
    assert!(out.contains("data/a.toml:3: examine"), "{out}");
}
