//! The global Vietnamese/English mode (data-model.md, "Mode").
//!
//! One value for the whole app, shown by MinuxKey's menu-bar icon (status.rs) and remembered in
//! `NSUserDefaults` (FR-008). Nothing else is stored (FR-009).

use std::sync::atomic::{AtomicBool, Ordering};

use objc2_foundation::{NSString, NSUserDefaults};

/// The `NSUserDefaults` key, in `~/Library/Preferences/io.github.mrkhoa99.inputmethod.MinuxKey.plist`.
const DEFAULTS_KEY: &str = "vietnameseEnabled";

/// The current mode. An atomic lets a `static` change without `unsafe`; IMK and AppKit only call
/// us on the main thread, so `Relaxed` ordering (no cross-thread guarantees) is enough.
static VIETNAMESE: AtomicBool = AtomicBool::new(true);

/// Reads the saved mode; Vietnamese when nothing was saved yet. Call once at startup.
pub(super) fn load() {
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = NSString::from_str(DEFAULTS_KEY);
    // `objectForKey` is `None` when the key was never written: then keep the default (on).
    if defaults.objectForKey(&key).is_some() {
        VIETNAMESE.store(defaults.boolForKey(&key), Ordering::Relaxed);
    }
}

/// Whether Vietnamese typing is on.
pub(super) fn is_enabled() -> bool {
    VIETNAMESE.load(Ordering::Relaxed)
}

/// Sets and saves the mode. Only called on a toggle, never per key.
pub(super) fn set_enabled(enabled: bool) {
    VIETNAMESE.store(enabled, Ordering::Relaxed);
    NSUserDefaults::standardUserDefaults()
        .setBool_forKey(enabled, &NSString::from_str(DEFAULTS_KEY));
}
