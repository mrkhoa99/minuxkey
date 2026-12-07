//! Saves the settings on a background thread (research R10, constitution VI).
//!
//! The key handler must never wait for the disk. It sends the new settings into a *channel*
//! (`std::sync::mpsc`: "multiple producers, single consumer", a queue between threads) and returns
//! at once; this thread receives them and writes the file.

use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::thread;

use crate::settings_store::{self, Stored};

/// Starts the writer thread and returns the sending end of its channel. With no path (no
/// `$HOME`), settings simply aren't saved.
pub fn spawn(path: Option<PathBuf>) -> Sender<Stored> {
    let (sender, receiver) = mpsc::channel::<Stored>();
    // `move`: the closure takes ownership of `receiver` and `path`, so the new thread owns them.
    let spawned = thread::Builder::new()
        .name("minuxkey-settings".into())
        .spawn(move || {
            let mut reported = false;
            // `recv` waits for the next value; it fails only when every sender is gone (the
            // program is ending), which ends the loop.
            while let Ok(mut stored) = receiver.recv() {
                // Several changes queued up (quick toggling): only the latest one matters.
                while let Ok(newer) = receiver.try_recv() {
                    stored = newer;
                }
                let Some(path) = &path else { continue };
                if let Err(error) = settings_store::save(path, stored) {
                    // Once only, and without the values (they're settings, not typed text, but
                    // nothing more than needed goes to the log).
                    if !reported {
                        crate::log::error(&format!("could not save settings: {error}"));
                        reported = true;
                    }
                }
            }
        });
    if let Err(error) = spawned {
        crate::log::error(&format!("settings will not be saved: {error}"));
    }
    sender
}
