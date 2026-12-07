//! `ibus-engine-minuxkey`: the program ibus-daemon starts (contracts/ibus-dbus.md "Process").
//!
//! - `--ibus`: run as IBus's engine (what the component file says).
//! - `--version`: print the version.
//!
//! Errors are one line on stderr, never with typed text (constitution IV).

use std::process::ExitCode;

use minuxkey_frontend::about;

#[cfg(target_os = "linux")]
fn run_engine() -> ExitCode {
    use minuxkey_linux::{ibus, settings_store};
    use std::env;

    minuxkey_linux::log::log_panics();
    let path = settings_store::settings_path(
        env::var_os("XDG_CONFIG_HOME").as_deref(),
        env::var_os("HOME").as_deref(),
    );
    let stored = path
        .as_deref()
        .map(settings_store::load)
        .unwrap_or_default();
    match ibus::run(stored, path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            minuxkey_linux::log::error(&message);
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn run_engine() -> ExitCode {
    eprintln!("MinuxKey's IBus engine runs only on Linux.");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    // `skip(1)`: the first argument is the program's own path.
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--ibus") => run_engine(),
        Some("--version") => {
            println!("{}", about::title());
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: ibus-engine-minuxkey --ibus | --version");
            eprintln!("(ibus-daemon starts this program; see docs/linux/README.md)");
            ExitCode::from(2)
        }
    }
}
