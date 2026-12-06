//! Command line: `server [--port <n>] [--exit-on-stdin-close]`.

/// Parsed command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cli {
    /// 0 asks the OS for a free port.
    pub port: u16,
    /// Shut down when stdin reaches EOF. The client keeps the child's stdin open, so this fires when it dies.
    pub exit_on_stdin_close: bool,
}

pub const USAGE: &str = "usage: server [--port <0-65535>] [--exit-on-stdin-close]";

/// Parse arguments (without the program name).
pub fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli {
        port: 0,
        exit_on_stdin_close: false,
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
            "--exit-on-stdin-close" => cli.exit_on_stdin_close = true,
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
                exit_on_stdin_close: false
            })
        );
    }

    #[test]
    fn reads_the_port() {
        assert_eq!(parse(&["--port", "43594"]).unwrap().port, 43594);
        assert_eq!(parse(&["--port", "0"]).unwrap().port, 0);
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
