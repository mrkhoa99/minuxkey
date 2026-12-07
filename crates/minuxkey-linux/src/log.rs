//! MinuxKey's own log lines: to stderr and, on Linux, straight to the systemd journal.
//!
//! ibus-daemon starts the engine with stderr sent to `/dev/null` (unless the daemon itself runs
//! with `--verbose`; found in the 014 device test), so stderr alone would lose every message. The
//! journal's native socket takes one datagram per entry, `FIELD=value` lines; it needs nothing but
//! the standard library. Read with `journalctl -b -t minuxkey`.
//!
//! Privacy: callers pass only fixed text and error descriptions, never typed text (FR-012).

/// The journal's priority (syslog levels).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    /// Something failed (`3`, "err").
    Error = 3,
    /// A normal event worth knowing when diagnosing: start, stop (`6`, "info").
    Info = 6,
}

/// The name `journalctl -t` finds MinuxKey's entries by.
pub const IDENTIFIER: &str = "minuxkey";

/// One journal entry in the native format. A newline would end the `MESSAGE` field, so newlines
/// become spaces.
pub fn entry(priority: Priority, message: &str) -> String {
    format!(
        "PRIORITY={}\nSYSLOG_IDENTIFIER={IDENTIFIER}\nMESSAGE={}\n",
        priority as u8,
        message.replace('\n', " ")
    )
}

/// Logs that something failed.
pub fn error(message: &str) {
    write(Priority::Error, message);
}

/// Logs a normal event (start, stop).
pub fn info(message: &str) {
    write(Priority::Info, message);
}

/// Logs a panic (a Rust crash) with only where it happened: a panic's message could quote data,
/// and nothing typed may reach the log.
pub fn log_panics() {
    std::panic::set_hook(Box::new(|info| {
        let place = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "an unknown place".to_string());
        error(&format!("crashed (panic) at {place}"));
    }));
}

fn write(priority: Priority, message: &str) {
    match priority {
        Priority::Error => eprintln!("{IDENTIFIER}: error: {message}"),
        Priority::Info => eprintln!("{IDENTIFIER}: {message}"),
    }
    #[cfg(target_os = "linux")]
    {
        // No journal (a container, a system without systemd): stderr is all there is.
        let _ = journal::send(&entry(priority, message));
    }
    #[cfg(not(target_os = "linux"))]
    let _ = priority;
}

#[cfg(target_os = "linux")]
mod journal {
    use std::io;
    use std::os::unix::net::UnixDatagram;

    const SOCKET: &str = "/run/systemd/journal/socket";

    pub fn send(entry: &str) -> io::Result<()> {
        UnixDatagram::unbound()?.send_to(entry.as_bytes(), SOCKET)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_fields() {
        assert_eq!(
            entry(Priority::Error, "could not save settings: denied"),
            "PRIORITY=3\nSYSLOG_IDENTIFIER=minuxkey\nMESSAGE=could not save settings: denied\n"
        );
        assert!(entry(Priority::Info, "started").starts_with("PRIORITY=6\n"));
    }

    #[test]
    fn newlines_cannot_add_fields() {
        assert_eq!(
            entry(Priority::Info, "a\nPRIORITY=0"),
            "PRIORITY=6\nSYSLOG_IDENTIFIER=minuxkey\nMESSAGE=a PRIORITY=0\n"
        );
    }
}
