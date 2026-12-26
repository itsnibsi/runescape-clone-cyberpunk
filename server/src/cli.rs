//! Command line: `server [--port <n>] [--db <path>] [--content <dir>] [--exit-on-stdin-close] [--dev]`,
//! and for a server others can join `--online [--bind <ip>] [--tls-cert <pem> --tls-key <pem>] [--max-players <n>]`.
//! `--operator <name>`, `--moderator <name>` and `--no-operator <name>` change an account's rank in `--db` and exit;
//! there is no other way to give one. `--restore <file>` puts a backup in place of `--db` and exits.
//! `--metrics <port>` serves the server's numbers to this machine, with `--online` only.

use crate::persist::moderation::Rank;
use shared::names::validate_name;
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;

/// Database file used when `--db` is not given (relative to the working directory).
pub const DEFAULT_DB: &str = "last_neon.db";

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
    /// Accounts with passwords, limits per address, and a sight limit in a dense crowd.
    pub online: bool,
    /// The address to listen on.
    pub bind: IpAddr,
    /// Certificate chain and private key, PEM.
    pub tls: Option<(PathBuf, PathBuf)>,
    pub max_players: Option<usize>,
    /// Give this account this rank, then exit.
    pub grant: Option<(String, Rank)>,
    /// Put this backup in place of the database, then exit.
    pub restore: Option<PathBuf>,
    /// Serve `GET /metrics` on 127.0.0.1 at this port.
    pub metrics: Option<u16>,
    /// Run as a realm: this process is the gate, and one `region` child process per
    /// `content/regions.toml` entry ticks its squares (online stage 5).
    pub realm: bool,
}

pub const USAGE: &str = "usage: server [--port <0-65535>] [--db <path>] [--content <dir>] [--exit-on-stdin-close] [--dev]\n       server --online --port <n> [--bind <ip> --tls-cert <pem> --tls-key <pem>] [--max-players <n>] [--db <path>] [--content <dir>]\n       server --db <path> --operator <name> | --moderator <name> | --no-operator <name>\n       server --db <path> --restore <backup file>\n       with --online also: [--metrics <port>]\n       add --realm to start as a realm (gate here, one region process per content/regions.toml entry; needs the region binary beside this one)";

/// Parse arguments (without the program name).
pub fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli {
        port: 0,
        exit_on_stdin_close: false,
        dev: false,
        db: PathBuf::from(DEFAULT_DB),
        content: PathBuf::from(DEFAULT_CONTENT),
        autosave_ticks: None,
        online: false,
        bind: Ipv4Addr::LOCALHOST.into(),
        tls: None,
        max_players: None,
        grant: None,
        restore: None,
        metrics: None,
        realm: false,
    };
    let (mut cert, mut key) = (None, None);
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
            "--online" => cli.online = true,
            "--bind" => {
                let value = args.next().ok_or("--bind needs an address")?;
                cli.bind = value
                    .parse()
                    .map_err(|_| format!("invalid address {value:?}"))?;
            }
            "--tls-cert" => cert = Some(args.next().ok_or("--tls-cert needs a file")?),
            "--tls-key" => key = Some(args.next().ok_or("--tls-key needs a file")?),
            "--max-players" => {
                let value = args.next().ok_or("--max-players needs a number")?;
                let most = value.parse().ok().filter(|n| *n > 0);
                cli.max_players = Some(most.ok_or(format!("invalid number {value:?}"))?);
            }
            "--operator" | "--moderator" | "--no-operator" => {
                let rank = match arg.as_str() {
                    "--operator" => Rank::Operator,
                    "--moderator" => Rank::Moderator,
                    _ => Rank::Player,
                };
                let name = args.next().ok_or(format!("{arg} needs a name"))?;
                let name = validate_name(&name).map_err(|e| format!("{arg}: {e}"))?;
                if cli.grant.replace((name, rank)).is_some() {
                    return Err("one rank change at a time".into());
                }
            }
            "--restore" => {
                let value = args.next().filter(|v| !v.is_empty());
                cli.restore = Some(value.ok_or("--restore needs a backup file")?.into());
            }
            "--metrics" => {
                let value = args.next().ok_or("--metrics needs a port")?;
                cli.metrics = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid port {value:?}"))?,
                );
            }
            "--realm" => cli.realm = true,
            other => return Err(format!("unknown argument {other:?}")),
        }
    }
    cli.tls = match (cert, key) {
        (None, None) => None,
        (Some(cert), Some(key)) => Some((cert.into(), key.into())),
        _ => return Err("--tls-cert and --tls-key go together".into()),
    };
    if cli.metrics.is_some() && !cli.online && !cli.realm {
        return Err("--metrics is for a server others join: it needs --online (or --realm)".into());
    }
    if cli.restore.is_some() && cli.grant.is_some() {
        return Err("--restore and a rank change are two runs".into());
    }
    if cli.online && cli.dev {
        return Err("--dev gives everyone every command: not with --online".into());
    }
    if !cli.bind.is_loopback() {
        if !cli.online {
            return Err("--bind to anything but this machine needs --online (passwords)".into());
        }
        if cli.tls.is_none() {
            return Err(
                "--bind to anything but this machine needs --tls-cert and --tls-key".into(),
            );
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
                db: PathBuf::from("last_neon.db"),
                content: PathBuf::from("content"),
                autosave_ticks: None,
                online: false,
                bind: Ipv4Addr::LOCALHOST.into(),
                tls: None,
                max_players: None,
                grant: None,
                restore: None,
                metrics: None,
                realm: false,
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
    fn a_server_open_to_others_needs_passwords_and_a_certificate() {
        let tls = ["--tls-cert", "c.pem", "--tls-key", "k.pem"];
        let open = ["--bind", "0.0.0.0"];
        assert!(parse(&open).is_err());
        assert!(parse(&[&open[..], &["--online"]].concat()).is_err());
        assert!(parse(&[&open[..], &tls].concat()).is_err());
        let cli = parse(&[&open[..], &tls, &["--online", "--max-players", "50"]].concat());
        let cli = cli.unwrap();
        assert!(cli.online && cli.bind.is_unspecified());
        assert_eq!(cli.tls, Some(("c.pem".into(), "k.pem".into())));
        assert_eq!(cli.max_players, Some(50));
        // On this machine alone neither is needed, for trying things out.
        assert!(parse(&["--online"]).is_ok());
        assert!(parse(&["--online", "--dev"]).is_err());
        assert!(parse(&["--online", "--tls-cert", "c.pem"]).is_err());
        assert!(parse(&["--max-players", "0"]).is_err());
    }

    #[test]
    fn a_rank_is_given_by_name_on_the_command_line() {
        let cli = parse(&["--db", "r.db", "--operator", " Mara  Voss "]).unwrap();
        assert_eq!(cli.grant, Some(("Mara Voss".into(), Rank::Operator)));
        let of = |flag| parse(&[flag, "Jon"]).unwrap().grant.unwrap().1;
        assert_eq!(of("--moderator"), Rank::Moderator);
        assert_eq!(of("--no-operator"), Rank::Player);
        assert!(parse(&["--operator"]).is_err());
        assert!(parse(&["--operator", "!"]).is_err());
        assert!(parse(&["--operator", "Jon", "--no-operator", "Jon"]).is_err());
    }

    #[test]
    fn numbers_are_served_only_by_an_online_server() {
        let cli = parse(&["--online", "--metrics", "9100"]).unwrap();
        assert_eq!(cli.metrics, Some(9100));
        assert!(parse(&["--metrics", "9100"]).is_err());
        assert!(parse(&["--online", "--metrics"]).is_err());
        assert!(parse(&["--online", "--metrics", "x"]).is_err());
    }

    #[test]
    fn a_restore_names_its_backup() {
        let cli = parse(&["--db", "r.db", "--restore", "backups/r.db"]).unwrap();
        assert_eq!(cli.restore, Some("backups/r.db".into()));
        assert!(parse(&["--restore"]).is_err());
        assert!(parse(&["--restore", ""]).is_err());
        assert!(parse(&["--restore", "b.db", "--operator", "Jon"]).is_err());
    }

    #[test]
    fn a_realm_takes_online_and_tls_like_a_server() {
        // The gate is the public listener, so a realm open to others needs the same
        // passwords and certificate as one process does.
        let cli = parse(&["--realm"]).unwrap();
        assert!(cli.realm && !cli.online);
        let cli = parse(&[
            "--realm",
            "--online",
            "--bind",
            "0.0.0.0",
            "--tls-cert",
            "c.pem",
            "--tls-key",
            "k.pem",
            "--metrics",
            "9100",
        ])
        .unwrap();
        assert!(cli.realm && cli.online && cli.metrics == Some(9100));
        assert!(parse(&["--realm", "--bind", "0.0.0.0"]).is_err());
        assert!(parse(&["--realm", "--online", "--bind", "0.0.0.0"]).is_err());
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse(&["--port"]).is_err());
        assert!(parse(&["--port", "70000"]).is_err());
        assert!(parse(&["--port", "abc"]).is_err());
        assert!(parse(&["--wat"]).is_err());
    }
}
