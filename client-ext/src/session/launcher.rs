//! Starts the server as a child process for single-player and makes sure it dies with the client.
//!
//! The child gets a piped stdin that we never write to and `--exit-on-stdin-close`: when this process ends for any
//! reason the OS closes the pipe, and the server shuts itself down. Dropping a [`LocalServer`] does the same on purpose.

use std::io::{BufRead, BufReader};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use thiserror::Error;

/// How long [`Drop`] waits for the server to exit by itself before killing it.
pub const DEFAULT_GRACE: Duration = Duration::from_secs(3);

#[derive(Debug, Error)]
pub enum LaunchError {
    #[error("server binary not found: {0}")]
    NotFound(PathBuf),
    #[error("game content not found: {0} has no data folder")]
    ContentNotFound(PathBuf),
    #[error("could not start the server: {0}")]
    Io(String),
    #[error("the server did not report its address in time")]
    Timeout,
    #[error("the server exited before it was ready (code {0:?}); its log says why")]
    ExitedEarly(Option<i32>),
    #[error("unexpected server output: {0}")]
    BadOutput(String),
}

/// The file `name` in the folder this library was loaded from, read off a `/proc/self/maps` listing. Android lets an
/// app run a program only from there, and gives the folder a new name at every install.
pub fn beside_library(maps: &str, library: &str, name: &str) -> Option<PathBuf> {
    maps.lines()
        .filter_map(|line| line.find('/').map(|at| Path::new(&line[at..])))
        .find(|path| path.file_name().is_some_and(|file| file == library))
        .map(|path| path.with_file_name(name))
}

/// How a stopped server ended.
#[derive(Debug, PartialEq, Eq)]
pub enum StopOutcome {
    /// It shut down by itself after stdin closed.
    Exited,
    /// It ignored the request and was killed after the grace period.
    Killed,
}

pub struct LocalServer {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    addr: SocketAddr,
}

impl LocalServer {
    /// Start `path --port 0 --exit-on-stdin-close` and wait up to `timeout` for its `LISTENING` line. `dev` allows
    /// `::` commands.
    pub fn start(
        path: &Path,
        content: &Path,
        db: &Path,
        dev: bool,
        timeout: Duration,
    ) -> Result<LocalServer, LaunchError> {
        if !content.join("data").is_dir() {
            return Err(LaunchError::ContentNotFound(content.to_path_buf()));
        }
        let mut cmd = Command::new(path);
        cmd.args(["--port", "0", "--exit-on-stdin-close", "--content"])
            .arg(content)
            .arg("--db")
            .arg(db);
        if dev {
            cmd.arg("--dev");
        }
        Self::start_command(cmd, timeout)
    }

    /// Like [`start`](Self::start) with a caller-built command (stdio is set here).
    pub fn start_command(mut cmd: Command, timeout: Duration) -> Result<LocalServer, LaunchError> {
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        let program = PathBuf::from(cmd.get_program());
        let mut child = cmd.spawn().map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => LaunchError::NotFound(program),
            _ => LaunchError::Io(e.to_string()),
        })?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().expect("stdout is piped");

        // Read stdout on a thread so the wait can time out. Lines before `LISTENING` are skipped, and the rest is
        // drained so the child can never block on a full pipe.
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut sent = false;
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if !sent && line.starts_with("LISTENING ") {
                    sent = true;
                    let _ = tx.send(line);
                }
            }
        });

        let mut server = LocalServer {
            child: Some(child),
            stdin,
            addr: SocketAddr::from(([0, 0, 0, 0], 0)),
        };
        match rx.recv_timeout(timeout) {
            Ok(line) => {
                let text = line.trim_start_matches("LISTENING ").trim();
                server.addr = text
                    .parse()
                    .map_err(|_| LaunchError::BadOutput(line.clone()))?;
                Ok(server)
            }
            Err(mpsc::RecvTimeoutError::Timeout) => Err(LaunchError::Timeout), // Drop kills the child
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let code = server
                    .child
                    .as_mut()
                    .and_then(|c| c.wait().ok())
                    .and_then(|s| s.code());
                server.child = None;
                Err(LaunchError::ExitedEarly(code))
            }
        }
    }

    /// The child's process id, while it is running.
    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }

    /// Where the server listens.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Close the child's stdin, give it `grace` to exit by itself, then kill it.
    pub fn stop(mut self, grace: Duration) -> StopOutcome {
        self.stop_inner(grace)
    }

    fn stop_inner(&mut self, grace: Duration) -> StopOutcome {
        self.stdin = None; // EOF on the child's stdin: `--exit-on-stdin-close` makes it shut down gracefully
        let Some(mut child) = self.child.take() else {
            return StopOutcome::Exited;
        };
        let deadline = Instant::now() + grace;
        while Instant::now() < deadline {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return StopOutcome::Exited;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = child.kill();
        let _ = child.wait();
        StopOutcome::Killed
    }
}

impl Drop for LocalServer {
    fn drop(&mut self) {
        self.stop_inner(DEFAULT_GRACE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_is_found_beside_the_loaded_library() {
        let maps = "7000-7100 r--p 00000000 fe:2a 11 /system/lib64/libc.so\n\
                    7100-7200 rw-p 00000000 00:00 0\n\
                    7200-7300 r-xp 00000000 fe:2a 12 /data/app/~~a==/x-b==/lib/arm64/libclient_ext.so\n";
        assert_eq!(
            beside_library(maps, "libclient_ext.so", "libserver.so"),
            Some(PathBuf::from(
                "/data/app/~~a==/x-b==/lib/arm64/libserver.so"
            ))
        );
        assert_eq!(beside_library(maps, "libother.so", "libserver.so"), None);
    }
}
