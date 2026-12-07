//! The real binary loads content before it listens.

use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};

fn server(content: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_server"));
    cmd.args(["--port", "0", "--db", ":memory:", "--content"])
        .arg(content);
    cmd
}

/// Run a server that is expected to give up, and return its exit code, stdout and stderr.
fn refused(content: &Path) -> (Option<i32>, String, String) {
    let mut child = server(content)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("--exit-on-stdin-close")
        .spawn()
        .unwrap();
    // Closing stdin first means a server that wrongly starts still exits instead of hanging the test.
    drop(child.stdin.take());
    let (mut out, mut err) = (String::new(), String::new());
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut err)
        .unwrap();
    (child.wait().unwrap().code(), out, err)
}

#[test]
fn missing_content_stops_startup_and_says_where_it_looked() {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = refused(&dir.path().join("nowhere"));
    assert_eq!(code, Some(1), "{err}");
    assert!(!out.contains("LISTENING"), "{out}");
    assert!(err.contains("nowhere"), "{err}");
}

#[test]
fn broken_content_stops_startup_with_every_problem() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("data")).unwrap();
    let broken = "[item.a]\nname = \"N\"\n[npc.b]\nexamine = \"E\"\n";
    std::fs::write(dir.path().join("data/a.toml"), broken).unwrap();
    let (code, out, err) = refused(dir.path());
    assert_eq!(code, Some(1), "{err}");
    assert!(!out.contains("LISTENING"), "{out}");
    assert!(err.contains("item.a") && err.contains("npc.b"), "{err}");
}

#[test]
fn good_content_is_loaded_and_counted() {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let mut child = server(&content)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let _ = child.kill();
    let _ = child.wait();
    let mut err = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut err)
        .unwrap();
    assert!(line.starts_with("LISTENING "), "{line:?} {err}");
    assert!(err.contains("content loaded"), "{err}");
}
