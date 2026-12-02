//! The InputMethodKit adapter (macOS only). All `unsafe` code of MinuxKey lives here.
//!
//! How macOS runs an input method: the system starts our binary (inside `MinuxKey.app`), we
//! create one `IMKServer` and run the app's event loop. For every text field the user types in,
//! the server creates a `MinuxKeyController` (the class named in Info.plist) and sends it the
//! key events of that field.

// The only place in MinuxKey where `unsafe` is allowed (constitution IV; see Cargo.toml). Every
// `unsafe` block below carries a `// SAFETY:` comment explaining why it is sound.
#![allow(unsafe_code)]

mod controller;
mod event;
mod input_source;
mod mode;
mod preferences;
mod settings_window;
mod status;

use std::process::ExitCode;

use objc2::{AllocAnyThread, ClassType, MainThreadMarker};
use objc2_app_kit::NSApplication;
use objc2_foundation::{NSBundle, NSString};
use objc2_input_method_kit::IMKServer;

use controller::MinuxKeyController;

/// Must match `InputMethodConnectionName` in `bundle/Info.plist`.
const CONNECTION_NAME: &str = "MinuxKey_Connection";

/// Starts the input method server and runs until macOS stops it.
pub(crate) fn run() -> ExitCode {
    // `MainThreadMarker::new()` returns `Some` only on the main thread. AppKit objects may only
    // be used there; holding the marker *proves* it to the compiler, so APIs that need the main
    // thread take it as an argument instead of trusting us.
    let Some(mtm) = MainThreadMarker::new() else {
        eprintln!("MinuxKey must start on the main thread.");
        return ExitCode::FAILURE;
    };

    // The saved Vietnamese/English mode (FR-008).
    mode::load();
    // The saved input method and tone style (feature 010).
    preferences::load();

    // Register our Objective-C class before the server looks it up by name.
    let _ = MinuxKeyController::class();

    let Some(bundle_id) = NSBundle::mainBundle().bundleIdentifier() else {
        eprintln!("MinuxKey must run from inside MinuxKey.app (no bundle identifier).");
        return ExitCode::FAILURE;
    };
    let name = NSString::from_str(CONNECTION_NAME);

    // SAFETY: `name` and `bundle_id` are valid, non-nil NSStrings, as the initializer requires.
    // `IMKServer::alloc()` gives a fresh allocation that the initializer consumes.
    let server = unsafe {
        IMKServer::initWithName_bundleIdentifier(IMKServer::alloc(), Some(&name), Some(&bundle_id))
    };
    // `server` must stay alive while the app runs: dropping it would close the connection.
    let Some(_server) = server else {
        eprintln!("MinuxKey could not start its input method server.");
        return ExitCode::FAILURE;
    };

    // MinuxKey's own VI/EN icon in the menu bar.
    status::install(mtm);

    // Runs the event loop until the system terminates the input method.
    NSApplication::sharedApplication(mtm).run();
    ExitCode::SUCCESS
}
