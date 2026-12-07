//! Command line: `server [--port <n>] [--db <path>] [--content <dir>] [--exit-on-stdin-close] [--dev]`.

use std::path::PathBuf;

/// Database file used when `--db` is not given (relative to the working directory).
pub const DEFAULT_DB: &str = "rustbloom.db";

/// Content directory used when `--content` is not given (relative to the working directory).
pub const DEFAULT_CONTENT: &str = "content";

/// Parsed command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cli {
    /// 0 asks the OS for a free port.
    pub port: u16,
    /// Shut down when stdin reaches EOF. The client keeps the child's stdin open, so this fires when it dies.
    pub exit_on_stdin_close: bool,
    /// Allow `::` commands. For a developer's own server only.
    pub dev: bool,
    /// SQLite file holding accounts and characters; created if missing.
    pub db: PathBuf,
    /// Directory holding `data/` and `ids.lock`.
    pub content: PathBuf,
    /// Test hook (hidden from the usage text): override the autosave interval, in ticks.
    pub autosave_ticks: Option<u64>,
}

pub const USAGE: &str = "usage: server [--port <0-65535>] [--db <path>] [--content <dir>] [--exit-on-stdin-close] [--dev]";

/// Parse arguments (without the program name).
pub fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli {
        port: 0,
        exit_on_stdin_close: false,
        dev: false,
        db: PathBuf::from(DEFAULT_DB),
        content: PathBuf::from(DEFAULT_CONTENT),
        autosave_ticks: None,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => {
                let value = args.next().ok_or("--port needs a value")?;
                cli.port = value
                    .parse()
                    .map_err(|_| format!("invalid port {value:?}"))?;
            }
            "--db" => {
                let value = args.next().ok_or("--db needs a value")?;
                if value.is_empty() {
                    return Err("--db needs a non-empty path".into());
                }
                cli.db = PathBuf::from(value);
            }
            "--content" => {
                let value = args.next().ok_or("--content needs a value")?;
                if value.is_empty() {
                    return Err("--content needs a non-empty path".into());
                }
                cli.content = PathBuf::from(value);
            }
            "--autosave-ticks" => {
                let value = args.next().ok_or("--autosave-ticks needs a value")?;
                cli.autosave_ticks = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid tick count {value:?}"))?,
                );
            }
            "--exit-on-stdin-close" => cli.exit_on_stdin_close = true,
            "--dev" => cli.dev = true,
            other => return Err(format!("unknown argument {other:?}")),
        }
    }
    Ok(cli)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, String> {
        parse_args(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn defaults_to_an_ephemeral_port() {
        assert_eq!(
            parse(&[]),
            Ok(Cli {
                port: 0,
                exit_on_stdin_close: false,
                dev: false,
                db: PathBuf::from("rustbloom.db"),
                content: PathBuf::from("content"),
                autosave_ticks: None,
            })
        );
    }

    #[test]
    fn reads_the_database_path_and_autosave_override() {
        let cli = parse(&["--db", "some dir/x.db", "--autosave-ticks", "7"]).unwrap();
        assert_eq!(cli.db, PathBuf::from("some dir/x.db"));
        assert_eq!(cli.autosave_ticks, Some(7));
        assert!(parse(&["--db"]).is_err());
        assert!(parse(&["--db", ""]).is_err());
        assert!(parse(&["--autosave-ticks", "x"]).is_err());
    }

    #[test]
    fn reads_the_content_directory() {
        let cli = parse(&["--content", "some dir/content"]).unwrap();
        assert_eq!(cli.content, PathBuf::from("some dir/content"));
        assert!(parse(&["--content"]).is_err());
        assert!(parse(&["--content", ""]).is_err());
    }

    #[test]
    fn reads_the_port() {
        assert_eq!(parse(&["--port", "43594"]).unwrap().port, 43594);
        assert_eq!(parse(&["--port", "0"]).unwrap().port, 0);
    }

    #[test]
    fn commands_are_off_unless_asked_for() {
        assert!(!parse(&[]).unwrap().dev);
        assert!(parse(&["--dev"]).unwrap().dev);
    }

    #[test]
    fn reads_the_stdin_close_flag_in_any_position() {
        let cli = parse(&["--exit-on-stdin-close", "--port", "5"]).unwrap();
        assert!(cli.exit_on_stdin_close);
        assert_eq!(cli.port, 5);
        assert!(
            parse(&["--port", "5", "--exit-on-stdin-close"])
                .unwrap()
                .exit_on_stdin_close
        );
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse(&["--port"]).is_err());
        assert!(parse(&["--port", "70000"]).is_err());
        assert!(parse(&["--port", "abc"]).is_err());
        assert!(parse(&["--wat"]).is_err());
    }
}
