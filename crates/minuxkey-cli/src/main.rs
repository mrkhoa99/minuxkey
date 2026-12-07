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
//! Tone style (feature 009): new style by default (`hoà`); `--tone-style old` gives `hòa`.
//!
//! Engine options (feature 016): `--placement strict` lets a mark key mark only the letter right
//! before it (`dduongw` stays `dduongw`); `--split-tone last|plain` decides where the tone goes
//! when a word's vowels are split, with `--no-restore` (`minus` → `minú` or `minus`). See
//! specs/016-engine-options/contracts/cli.md.
//!
//! Privacy: input is only ever written to stdout, never logged or stored.

use std::io::{self, BufRead, BufWriter, ErrorKind, Write};
use std::process::ExitCode;

use minuxkey_core::{
    BACKSPACE, Config, InputMethod, MarkPlacement, SplitToneTarget, ToneStyle, transform_text_with,
};

/// Printed for `--help` and for unknown arguments.
const USAGE: &str = "\
Usage: minuxkey-cli [--method telex|vni] [--tone-style new|old] [--no-restore]
                    [--placement free|strict] [--split-tone first|last|plain]

Reads lines from stdin and prints each one as typed with Telex (or VNI).
Type \\b for Backspace.

Options:
  --method telex|vni    Input method (default: telex); VNI types tones and marks with digits
  --tone-style new|old  Tone on open oa, oe, uy: new hoà (default) or old hòa
  --no-restore          Don't restore non-Vietnamese words to the typed keys
  --placement free|strict
                        Letter marks: free (default, dduongw → đương) or strict
                        (only the letter right before the key)
  --split-tone first|last|plain
                        Tone when vowels are split by consonants, with --no-restore:
                        first group (default, minus → mínu), last (minú) or plain (minus)
  -h, --help            Show this help";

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
        // `to_str()` gives `Some(&str)` for valid UTF-8 and `None` otherwise.
        let Some(arg) = arg.to_str() else {
            return usage_error();
        };
        // `--name=value` or `--name value` (features 008, 009). `split_once` returns the parts
        // before and after the first `=`, or `None` if there is none.
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (arg, None),
        };
        // The option's value: the inline one, or else the next argument. `?` inside the closure
        // returns `None` from the closure if there is no next argument or it isn't UTF-8.
        let mut value = || match inline {
            Some(value) => Some(value.to_owned()),
            None => args.next()?.into_string().ok(),
        };
        let ok = match name {
            "--no-restore" if inline.is_none() => {
                config.restore = false;
                true
            }
            "-h" | "--help" => {
                // `println!` would panic if stdout is closed (`--help | true`); `writeln!`
                // returns the error instead, and a closed reader is not our problem.
                let _ = writeln!(io::stdout().lock(), "{USAGE}");
                return ExitCode::SUCCESS;
            }
            // `as_deref` turns `Option<String>` into `Option<&str>` for the parse functions.
            "--method" => match value().as_deref().and_then(parse_method) {
                Some(method) => {
                    config.method = method;
                    true
                }
                None => false,
            },
            "--tone-style" => match value().as_deref().and_then(parse_tone_style) {
                Some(style) => {
                    config.tone_style = style;
                    true
                }
                None => false,
            },
            "--placement" => match value().as_deref().and_then(parse_placement) {
                Some(placement) => {
                    config.placement = placement;
                    true
                }
                None => false,
            },
            "--split-tone" => match value().as_deref().and_then(parse_split_tone) {
                Some(target) => {
                    config.split_tone = target;
                    true
                }
                None => false,
            },
            _ => false,
        };
        if !ok {
            return usage_error();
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

/// Prints the usage on stderr and returns the "wrong usage" exit code.
///
/// Exit code 2 is the Unix convention for "wrong usage". `let _ =` ignores a failed write: we
/// exit with the usage error either way.
fn usage_error() -> ExitCode {
    let _ = writeln!(io::stderr().lock(), "{USAGE}");
    ExitCode::from(2)
}

/// The tone style named on the command line, or `None` for an unknown name (feature 009).
fn parse_tone_style(name: &str) -> Option<ToneStyle> {
    match name {
        "new" => Some(ToneStyle::New),
        "old" => Some(ToneStyle::Old),
        _ => None,
    }
}

/// The mark placement named on the command line, or `None` for an unknown name (feature 016).
fn parse_placement(name: &str) -> Option<MarkPlacement> {
    match name {
        "free" => Some(MarkPlacement::Free),
        "strict" => Some(MarkPlacement::Strict),
        _ => None,
    }
}

/// The split-vowel tone target named on the command line, or `None` for an unknown name (016).
fn parse_split_tone(name: &str) -> Option<SplitToneTarget> {
    match name {
        "first" => Some(SplitToneTarget::FirstGroup),
        "last" => Some(SplitToneTarget::LastGroup),
        "plain" => Some(SplitToneTarget::PlainLetter),
        _ => None,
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
