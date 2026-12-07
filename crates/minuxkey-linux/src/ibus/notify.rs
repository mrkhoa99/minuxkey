//! "About" on Linux: a desktop notification with the same text macOS and Windows show in a box
//! (research R8). GNOME Shell's input menu shows no tooltips, and a window would need a GUI
//! toolkit; every Linux desktop has a notification service on the session bus
//! (`org.freedesktop.Notifications`), reached with the same `zbus` the engine already uses.

use std::collections::HashMap;
use std::thread;

use minuxkey_frontend::about;
use zbus::zvariant::Value;

/// Shows the About notification from a short-lived thread, so the engine never waits for the
/// session bus. Errors are logged (they name what failed, nothing typed).
pub fn show_about() {
    let spawned = thread::Builder::new()
        .name("minuxkey-about".to_string())
        .spawn(|| {
            if let Err(e) = notify(&about::title(), &about::details()) {
                crate::log::error(&format!("could not show About: {e}"));
            }
        });
    if let Err(e) = spawned {
        crate::log::error(&format!("could not show About: {e}"));
    }
}

/// `Notify(app_name, replaces_id, app_icon, summary, body, actions, hints, expire_timeout)`.
fn notify(summary: &str, body: &str) -> zbus::Result<()> {
    let connection = zbus::blocking::Connection::session()?;
    let actions: Vec<&str> = Vec::new();
    let hints: HashMap<&str, Value<'_>> = HashMap::new();
    connection.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify",
        &(
            "MinuxKey",
            0u32,
            "input-keyboard",
            summary,
            body,
            actions,
            hints,
            -1i32,
        ),
    )?;
    Ok(())
}
