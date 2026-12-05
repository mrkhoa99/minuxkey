//! Where to find the IBus bus (research R4).
//!
//! IBus runs its own small D-Bus daemon, separate from the desktop's session bus. Its address is
//! written to a file whose name depends on the machine and the display; this module rebuilds
//! that name and reads the file's text, exactly as IBus's own `ibus_get_address()` does
//! (`src/ibusshare.c`). Pure functions: the caller reads the environment and the files.

use std::path::{Path, PathBuf};

/// The address file's path: `<config_dir>/ibus/bus/<machine-id>-<host>-<display>`.
///
/// - Wayland (`wayland_display` set): host `unix`, display = the whole name (`wayland-0`).
/// - X11 (`display` = `host:N.screen`): that host (`unix` if empty) and `N`.
/// - Neither: `unix` and `0`.
pub fn socket_path(
    config_dir: &Path,
    machine_id: &str,
    wayland_display: Option<&str>,
    display: Option<&str>,
) -> PathBuf {
    let (host, number) = match (wayland_display.filter(|w| !w.is_empty()), display) {
        (Some(wayland), _) => ("unix", wayland),
        (None, Some(display)) => {
            // "host:N.screen" → ("host", "N.screen") → "N".
            let (host, rest) = display.split_once(':').unwrap_or(("", display));
            let number = rest.split('.').next().unwrap_or("");
            (host, number)
        }
        (None, None) => ("unix", "0"),
    };
    let host = if host.is_empty() { "unix" } else { host };
    let number = if number.is_empty() { "0" } else { number };
    config_dir
        .join("ibus")
        .join("bus")
        .join(format!("{}-{host}-{number}", machine_id.trim()))
}

/// The address (and the daemon's process id, if given) from the address file's text, which has
/// `IBUS_ADDRESS=…` and `IBUS_DAEMON_PID=…` lines after some `#` comments.
pub fn parse_address_file(text: &str) -> Option<(String, Option<u32>)> {
    let mut address = None;
    let mut pid = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("IBUS_ADDRESS=") {
            address = Some(value.trim().to_string());
        } else if let Some(value) = line.strip_prefix("IBUS_DAEMON_PID=") {
            pid = value.trim().parse().ok();
        }
    }
    // `filter`: an empty address is no address.
    address.filter(|a| !a.is_empty()).map(|a| (a, pid))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(wayland: Option<&str>, display: Option<&str>) -> PathBuf {
        socket_path(Path::new("/home/u/.config"), "abc123\n", wayland, display)
    }

    fn expected(name: &str) -> PathBuf {
        PathBuf::from("/home/u/.config/ibus/bus").join(name)
    }

    #[test]
    fn socket_path_rules() {
        let cases = [
            (Some("wayland-0"), Some(":0"), "abc123-unix-wayland-0"),
            (None, Some(":0"), "abc123-unix-0"),
            (None, Some(":1.0"), "abc123-unix-1"),
            (None, Some("host:2"), "abc123-host-2"),
            (Some(""), Some(":3"), "abc123-unix-3"),
            (None, Some(""), "abc123-unix-0"),
            (None, None, "abc123-unix-0"),
        ];
        for (wayland, display, name) in cases {
            assert_eq!(
                path(wayland, display),
                expected(name),
                "{wayland:?} {display:?}"
            );
        }
    }

    #[test]
    fn parses_the_address_file() {
        let text = "# This file is created by ibus-daemon, please do not modify it.\n\
                    # This file allows processes on the machine to find the\n\
                    # ibus session bus with the below address.\n\
                    IBUS_ADDRESS=unix:path=/home/u/.cache/ibus/dbus-XYZ,guid=0123\n\
                    IBUS_DAEMON_PID=4242\n";
        assert_eq!(
            parse_address_file(text),
            Some((
                "unix:path=/home/u/.cache/ibus/dbus-XYZ,guid=0123".to_string(),
                Some(4242)
            ))
        );
    }

    #[test]
    fn missing_pid_or_address() {
        assert_eq!(
            parse_address_file("IBUS_ADDRESS=unix:path=/x\n"),
            Some(("unix:path=/x".to_string(), None))
        );
        assert_eq!(parse_address_file("IBUS_DAEMON_PID=1\n"), None);
        assert_eq!(parse_address_file("IBUS_ADDRESS=\n"), None);
        assert_eq!(parse_address_file(""), None);
    }
}
