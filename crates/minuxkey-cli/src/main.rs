//! `minuxkey-cli`: try the MinuxKey Telex engine from a terminal.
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
//! Privacy: input is only ever written to stdout, never logged or stored.

use std::io::{self, BufRead, BufWriter, ErrorKind, Write};
use std::process::ExitCode;

use minuxkey_core::{BACKSPACE, transform_text};

/// `main` can return `ExitCode` to choose the process exit status without calling
/// `std::process::exit` (which would skip running destructors, e.g. flushing buffers).
fn main() -> ExitCode {
    // `match` with a *guard* (`if ...`) picks an arm only when the condition also holds.
    match run() {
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

/// Copies stdin to stdout, transforming each line.
///
/// Returns `io::Result<()>`: either `Ok(())` or an I/O error. The `?` operator after a call
/// means "if this is an error, return it from `run` right now; otherwise unwrap the value".
fn run() -> io::Result<()> {
    // Locking once avoids re-locking the global stdin/stdout for every line.
    let input = io::stdin().lock();
    // `BufWriter` collects small writes into larger ones.
    let mut output = BufWriter::new(io::stdout().lock());

    // `lines()` yields `io::Result<String>` per line, without the trailing `\n` or `\r\n`.
    for line in input.lines() {
        let line = line?;
        writeln!(output, "{}", transform_text(&map_backspace(&line)))?;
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
