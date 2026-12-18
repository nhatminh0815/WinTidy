use std::io::{self, Write};
use std::process::ExitCode;

const HELP: &str = "WinTidy - read-only Windows 11 inventory\n\nUsage: wintidy scan [--summary]\n       wintidy --help\n       wintidy --version\n\nScanning never changes the system or runs discovered programs.";

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Version,
    Scan { summary: bool },
}

fn parse<'a>(mut args: impl Iterator<Item = &'a str>) -> Result<Command, &'static str> {
    match (args.next(), args.next(), args.next()) {
        (None | Some("--help" | "-h"), None, None) => Ok(Command::Help),
        (Some("--version" | "-V"), None, None) => Ok(Command::Version),
        (Some("scan"), None, None) => Ok(Command::Scan { summary: false }),
        (Some("scan"), Some("--summary"), None) => Ok(Command::Scan { summary: true }),
        _ => Err("Invalid arguments. Run wintidy --help."),
    }
}

fn run(command: Command, out: &mut impl Write) -> io::Result<()> {
    match command {
        Command::Help => writeln!(out, "{HELP}"),
        Command::Version => writeln!(out, "WinTidy {}", env!("CARGO_PKG_VERSION")),
        Command::Scan { summary } => wintidy::scan(summary, out),
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    // The CLI accepts at most two arguments. Bound argument processing even on invalid input.
    let parsed = args
        .by_ref()
        .take(3)
        .map(|arg| arg.into_string())
        .collect::<Result<Vec<_>, _>>();
    let Ok(args) = parsed else {
        eprintln!("Invalid arguments. Run wintidy --help.");
        return ExitCode::from(2);
    };
    let command = match parse(args.iter().map(String::as_str)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    match run(command, &mut out).and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("WinTidy: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_scan_starts_inventory() {
        assert_eq!(parse([].into_iter()), Ok(Command::Help));
        assert_eq!(
            parse(["scan"].into_iter()),
            Ok(Command::Scan { summary: false })
        );
        assert_eq!(
            parse(["scan", "--summary"].into_iter()),
            Ok(Command::Scan { summary: true })
        );
    }

    #[test]
    fn rejects_invalid_and_extra_arguments() {
        assert!(parse(["remove"].into_iter()).is_err());
        assert!(parse(["scan", "--summary", "extra"].into_iter()).is_err());
        assert!(parse(["--help", "extra"].into_iter()).is_err());
    }
}
