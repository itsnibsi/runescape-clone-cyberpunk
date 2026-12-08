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
    assert!(err.contains("data/a.toml: item.a: "), "{err}");
    assert!(err.contains("data/a.toml: npc.b: "), "{err}");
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
    assert!(out.contains("14 item"), "{out}");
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
