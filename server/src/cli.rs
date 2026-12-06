//! Command line: `server [--port <n>]`.

/// Parsed command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cli {
    /// 0 asks the OS for a free port.
    pub port: u16,
}

pub const USAGE: &str = "usage: server [--port <0-65535>]";

/// Parse arguments (without the program name).
pub fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli { port: 0 };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => {
                let value = args.next().ok_or("--port needs a value")?;
                cli.port = value
                    .parse()
                    .map_err(|_| format!("invalid port {value:?}"))?;
            }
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
        assert_eq!(parse(&[]), Ok(Cli { port: 0 }));
    }

    #[test]
    fn reads_the_port() {
        assert_eq!(parse(&["--port", "43594"]), Ok(Cli { port: 43594 }));
        assert_eq!(parse(&["--port", "0"]), Ok(Cli { port: 0 }));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse(&["--port"]).is_err());
        assert!(parse(&["--port", "70000"]).is_err());
        assert!(parse(&["--port", "abc"]).is_err());
        assert!(parse(&["--wat"]).is_err());
    }
}
