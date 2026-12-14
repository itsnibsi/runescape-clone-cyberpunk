//! The real binary loads content before it listens.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use shared::coords::TileCoord;
use shared::protocol::{
    ClientMessage, FrameBuffer, Hello, LoginReply, PROTOCOL_VERSION, ServerMessage, decode,
    encode_frame,
};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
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

/// A minimal good content folder with one open 8x8 area and the player spawn at (5, 6).
fn tiny_content() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("data")).unwrap();
    std::fs::create_dir(dir.path().join("maps")).unwrap();
    std::fs::write(
        dir.path().join("data/a.toml"),
        "[item.a]\nname = \"N\"\nexamine = \"E\"\n",
    )
    .unwrap();
    let mut lock = shared::content::IdLock::default();
    lock.assign(&shared::content::load_defs(dir.path()).unwrap())
        .unwrap();
    std::fs::write(dir.path().join("ids.lock"), lock.to_text()).unwrap();
    let row = format!("\"{}\"", "d".repeat(64));
    let rows = vec![row; 64].join(", ");
    let map = format!(
        "version = 2\nsquare = {{ x = 0, y = 0 }}\nspawn = {{ x = 5, y = 6 }}\n[ground]\nrows = [{rows}]\n"
    );
    std::fs::write(dir.path().join("maps/0_0.toml"), map).unwrap();
    dir
}

#[test]
fn a_broken_map_stops_startup_and_names_the_file() {
    let dir = tiny_content();
    std::fs::write(dir.path().join("maps/0_0.toml"), "version = 9").unwrap();
    let (code, out, err) = refused(dir.path());
    assert_eq!(code, Some(1), "{err}");
    assert!(!out.contains("LISTENING"), "{out}");
    assert!(err.contains("maps/0_0.toml"), "{err}");
}

#[test]
fn new_characters_start_at_the_map_spawn() {
    let dir = tiny_content();
    let mut child = server(dir.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let position = line.trim().strip_prefix("LISTENING ").map(log_in);
    let _ = child.kill();
    let _ = child.wait();
    let defs = shared::content::load_defs(dir.path()).unwrap();
    let map = shared::map::load_maps(dir.path(), &defs).ok().unwrap();
    assert_eq!(
        position,
        Some((map.fingerprint, TileCoord::new(5, 6, 0))),
        "{line:?}"
    );
}

/// Log in as a new character; returns the map fingerprint sent and where the server puts it.
fn log_in(addr: &str) -> (u64, TileCoord) {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .unwrap();
    for message in [
        ClientMessage::Hello(Hello {
            protocol_version: PROTOCOL_VERSION,
            client_name: "test".into(),
        }),
        ClientMessage::Login {
            name: "Newcomer".into(),
        },
    ] {
        stream.write_all(&encode_frame(&message).unwrap()).unwrap();
    }
    let mut frames = FrameBuffer::new();
    let mut sent = 0;
    loop {
        while let Some(frame) = frames.next_frame().unwrap() {
            match decode(&frame).unwrap() {
                ServerMessage::LoginReply(LoginReply::Accepted { fingerprint }) => {
                    sent = fingerprint;
                }
                ServerMessage::Welcome { position, .. } => return (sent, position),
                _ => {}
            }
        }
        let mut buf = [0u8; 1024];
        let n = stream.read(&mut buf).unwrap();
        assert!(n > 0, "closed before Welcome");
        frames.push(&buf[..n]);
    }
}
