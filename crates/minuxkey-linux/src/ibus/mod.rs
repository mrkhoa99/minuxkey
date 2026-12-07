//! The D-Bus side of the engine (Linux only; research R3, R4).
//!
//! [`run`] connects to IBus's bus, serves the [`factory::Factory`], takes the bus name from the
//! component file and then waits until IBus goes away (log-out, `ibus restart`).

// Private modules: only [`run`] is used from outside. (This also keeps the `missing_docs` lint off
// the helper methods zbus's macro generates, which can't carry doc comments.)
mod engine;
mod factory;
mod notify;
mod wire;
mod writer;

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use zbus::blocking::{MessageIterator, connection};

use crate::bus_address;
use crate::settings_store::Stored;

/// The bus name in the IBus component file (`data/minuxkey.xml.in`).
pub const BUS_NAME: &str = "org.freedesktop.IBus.MinuxKey";
/// Where IBus looks for an engine program's factory (`IBUS_PATH_FACTORY`).
pub const FACTORY_PATH: &str = "/org/freedesktop/IBus/Factory";

/// Runs the engine until the IBus connection closes, logging when it starts and stops. The error
/// is a short message for the log.
pub fn run(stored: Stored, settings_path: Option<PathBuf>) -> Result<(), String> {
    let address = ibus_address()?;
    // Tracing: on while `trace` exists next to the settings file (read once, at start).
    let trace = settings_path
        .as_deref()
        .and_then(Path::parent)
        .is_some_and(|dir| dir.join("trace").exists());
    let shared = engine::Shared::new(stored, writer::spawn(settings_path), trace);

    // The blocking (non-async) connection API: zbus still runs the objects on its own executor
    // thread, while this thread just waits. `?` passes each error up, converted to a message by
    // `map_err`.
    let connection = connection::Builder::address(address.as_str())
        .and_then(|b| b.serve_at(FACTORY_PATH, factory::Factory::new(shared)))
        .and_then(|b| b.name(BUS_NAME))
        .and_then(|b| b.build())
        .map_err(|e| format!("could not connect to IBus: {e}"))?;
    crate::log::info(&format!(
        "{} started (pid {}{})",
        minuxkey_frontend::about::title(),
        std::process::id(),
        if trace { ", tracing" } else { "" }
    ));

    // Wait for the connection to close. Listening for one rare signal (a lost bus name) keeps
    // this thread idle; the iterator ends, or yields an error, when IBus disconnects.
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.DBus")
        .and_then(|b| b.member("NameLost"))
        .map(|b| b.build())
        .map_err(|e| format!("could not watch the IBus connection: {e}"))?;
    let messages = MessageIterator::for_match_rule(rule, &connection, Some(8))
        .map_err(|e| format!("could not watch the IBus connection: {e}"))?;
    for message in messages {
        if let Err(e) = message {
            crate::log::info(&format!("IBus connection closed ({e}); exiting"));
            return Ok(());
        }
    }
    crate::log::info("IBus connection closed; exiting");
    Ok(())
}

/// IBus's bus address, found as IBus itself does (research R4).
fn ibus_address() -> Result<String, String> {
    if let Some(address) = env::var("IBUS_ADDRESS").ok().filter(|a| !a.is_empty()) {
        return Ok(address);
    }
    let file = match env::var_os("IBUS_ADDRESS_FILE").filter(|f| !f.is_empty()) {
        Some(file) => PathBuf::from(file),
        None => {
            let config_dir = config_dir().ok_or("neither XDG_CONFIG_HOME nor HOME is set")?;
            let machine_id = ["/var/lib/dbus/machine-id", "/etc/machine-id"]
                .iter()
                .find_map(|p| fs::read_to_string(p).ok())
                .unwrap_or_else(|| "machine-id".to_string());
            bus_address::socket_path(
                &config_dir,
                &machine_id,
                env_str("WAYLAND_DISPLAY").as_deref(),
                env_str("DISPLAY").as_deref(),
            )
        }
    };
    let text = fs::read_to_string(&file).map_err(|e| {
        format!(
            "could not read the IBus address file {}: {e}",
            file.display()
        )
    })?;
    bus_address::parse_address_file(&text)
        .map(|(address, _pid)| address)
        .ok_or_else(|| format!("no IBUS_ADDRESS in {}", file.display()))
}

/// `$XDG_CONFIG_HOME` if absolute, else `$HOME/.config`.
fn config_dir() -> Option<PathBuf> {
    match env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
        Some(dir) if dir.is_absolute() => Some(dir),
        _ => env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(|h| Path::new(&h).join(".config")),
    }
}

/// An environment variable as text, if set and valid UTF-8.
fn env_str(name: &str) -> Option<String> {
    env::var_os(name).and_then(|v: OsString| v.into_string().ok())
}
