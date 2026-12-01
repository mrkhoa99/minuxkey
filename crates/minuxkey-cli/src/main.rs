//! `minuxkey-cli`: try the MinuxKey engine (Telex or VNI) from a terminal.
//!
//! Reads text from standard input, line by line, and prints each line transformed:
//!
//! ```text
//! $ cargo run -q -p minuxkey-cli
//! dduowng          ← you type this and press Enter
//! đương            ← the program prints this
//! ```
//!
//! Works interactively (end with Ctrl-D, or Ctrl-Z then Enter on Windows) and with pipes:
//! `printf 'ddaau\n' | minuxkey-cli`. See specs/001-telex-letter-marks/contracts/cli.md.
//!
//! Backspace (feature 003): a terminal edits the line itself when you press the real Backspace
//! key, so the program never sees it. Type `\b` (backslash, `b`) instead: `vieetj\b` → `việ`.
//! In piped input, the control characters BS (U+0008) and DEL (U+007F) also mean Backspace.
//!
//! Restore (feature 004): words that can't be Vietnamese come back as typed (`text` → `text`,
//! not `tẽt`). Pass `--no-restore` to see the Telex rules alone.
//!
//! Input method (feature 008): Telex by default; `--method vni` types with digits
//! (`tieng61` → `tiếng`). See specs/008-vni-input-method/contracts/cli.md.
//!
//! Privacy: input is only ever written to stdout, never logged or stored.

use std::io::{self, BufRead, BufWriter, ErrorKind, Write};
use std::process::ExitCode;

use minuxkey_core::{BACKSPACE, Config, InputMethod, transform_text_with};

/// Printed for `--help` and for unknown arguments.
const USAGE: &str = "\
Usage: minuxkey-cli [--method telex|vni] [--no-restore]

Reads lines from stdin and prints each one as typed with Telex (or VNI).
Type \\b for Backspace.

Options:
  --method telex|vni  Input method (default: telex); VNI types tones and marks with digits
  --no-restore        Don't restore non-Vietnamese words to the typed keys
  -h, --help          Show this help";

/// `main` can return `ExitCode` to choose the process exit status without calling
/// `std::process::exit` (which would skip running destructors, e.g. flushing buffers).
fn main() -> ExitCode {
    let mut config = Config::default();
    // `std::env::args_os()` yields the program name first, then each argument as an `OsString`.
    // Unlike `args()`, it doesn't panic on arguments that aren't valid UTF-8. `skip(1)` drops the
    // program name.
    let mut args = std::env::args_os().skip(1);
    // `while let` loops as long as the pattern matches: `args.next()` returns `Some(arg)` for each
    // argument, then `None`. Unlike a `for` loop, the body can call `args.next()` itself to take
    // an option's value (`--method vni`).
    while let Some(arg) = args.next() {
        // `to_str()` gives `Some(&str)` for valid UTF-8 and `None` otherwise; `None` falls
        // through to the usage-error arm.
        let method = match arg.to_str() {
            Some("--no-restore") => {
                config.restore = false;
                continue;
            }
            Some("-h" | "--help") => {
                // `println!` would panic if stdout is closed (`--help | true`); `writeln!`
                // returns the error instead, and a closed reader is not our problem.
                let _ = writeln!(io::stdout().lock(), "{USAGE}");
                return ExitCode::SUCCESS;
            }
            // `--method vni`: the value is the next argument. Inside the closure, `?` returns
            // `None` early if the value is not valid UTF-8; a missing value is `None` already.
            Some("--method") => args.next().and_then(|value| parse_method(value.to_str()?)),
            // `--method=vni`. `strip_prefix` gives the rest of the string if it starts with the
            // prefix, so any other argument ends up `None` here.
            Some(other) => other.strip_prefix("--method=").and_then(parse_method),
            None => None,
        };
        match method {
            Some(method) => config.method = method,
            None => {
                // Exit code 2 is the Unix convention for "wrong usage". `let _ =` ignores a
                // failed write: we exit with the usage error either way.
                let _ = writeln!(io::stderr().lock(), "{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    // `match` with a *guard* (`if ...`) picks an arm only when the condition also holds.
    match run(config) {
        Ok(()) => ExitCode::SUCCESS,
        // The reader went away (e.g. `minuxkey-cli | head -1`): not an error for us.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            // The error describes what went wrong (e.g. invalid UTF-8), never the input text.
            eprintln!("minuxkey-cli: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The input method named on the command line, or `None` for an unknown name.
fn parse_method(name: &str) -> Option<InputMethod> {
    match name {
        "telex" => Some(InputMethod::Telex),
        "vni" => Some(InputMethod::Vni),
        _ => None,
    }
}

/// Copies stdin to stdout, transforming each line.
///
/// Returns `io::Result<()>`: either `Ok(())` or an I/O error. The `?` operator after a call
/// means "if this is an error, return it from `run` right now; otherwise unwrap the value".
fn run(config: Config) -> io::Result<()> {
    // Locking once avoids re-locking the global stdin/stdout for every line.
    let input = io::stdin().lock();
    // `BufWriter` collects small writes into larger ones.
    let mut output = BufWriter::new(io::stdout().lock());

    // `lines()` yields `io::Result<String>` per line, without the trailing `\n` or `\r\n`.
    for line in input.lines() {
        let line = line?;
        writeln!(
            output,
            "{}",
            transform_text_with(&map_backspace(&line), config)
        )?;
        // Flush per line so an interactive user sees the result right after pressing Enter.
        output.flush()?;
    }
    Ok(())
}

/// Turns the demo's ways of writing Backspace into the engine's single [`BACKSPACE`] key.
///
/// `str::replace` returns a new `String` and leaves `line` untouched (it is only borrowed).
fn map_backspace(line: &str) -> String {
    line.replace("\\b", &BACKSPACE.to_string())
        .replace('\u{7f}', &BACKSPACE.to_string())
}
