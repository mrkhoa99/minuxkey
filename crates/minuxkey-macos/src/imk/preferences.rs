//! The current settings for the whole app, saved in `NSUserDefaults`: input method and tone
//! style (specs/010-macos-release/data-model.md, "Current config"), and since 016 restore, mark
//! placement and split-vowel tone target (specs/016-engine-options/data-model.md).
//!
//! The meaning of the saved strings lives in the pure `minuxkey_frontend::settings`; this file only reads and
//! writes them. Stored next to 005's on/off mode, in
//! `~/Library/Preferences/io.github.mrkhoa99.inputmethod.MinuxKey.plist`. Only these five
//! choices are stored, as names, never typed text (010 FR-007, 016 FR-008).

use std::cell::Cell;

use minuxkey_core::{Config, InputMethod, MarkPlacement, SplitToneTarget, ToneStyle};
use objc2_foundation::{NSString, NSUserDefaults};

use minuxkey_frontend::settings::{self, Settings};

/// `NSUserDefaults` key of the input method (`"telex"` or `"vni"`).
const METHOD_KEY: &str = "inputMethod";
/// `NSUserDefaults` key of the tone style (`"new"` or `"old"`).
const TONE_STYLE_KEY: &str = "toneStyle";
/// `NSUserDefaults` key of the restore switch (`"on"` or `"off"`, 016).
const RESTORE_KEY: &str = "restore";
/// `NSUserDefaults` key of the mark placement (`"free"` or `"strict"`, 016).
const PLACEMENT_KEY: &str = "markPlacement";
/// `NSUserDefaults` key of the split-vowel tone target (`"first"`, `"last"` or `"plain"`, 016).
const SPLIT_TONE_KEY: &str = "splitTone";

// `Cell` lets a value change behind a shared reference without `unsafe`, for `Copy` types: `get`
// returns a copy and `set` replaces it, so no reference into the cell ever exists. Only the main
// thread (IMK and AppKit call us there) ever uses this, hence `thread_local!` and no lock.
thread_local! {
    static CURRENT: Cell<Settings> = Cell::new(Settings::default());
}

/// Reads the saved settings; defaults for anything missing or unknown. Call once at startup.
pub(super) fn load() {
    let defaults = NSUserDefaults::standardUserDefaults();
    // `stringForKey` gives `Option<Retained<NSString>>`; `map` turns the NSString into a Rust
    // `String` when there is one, and `as_deref` lends it as `Option<&str>`.
    let read = |key: &str| {
        defaults
            .stringForKey(&NSString::from_str(key))
            .map(|value| value.to_string())
    };
    let method = read(METHOD_KEY);
    let tone_style = read(TONE_STYLE_KEY);
    let loaded = Settings::from_saved(method.as_deref(), tone_style.as_deref())
        .with_engine_options(
            read(RESTORE_KEY).as_deref(),
            read(PLACEMENT_KEY).as_deref(),
            read(SPLIT_TONE_KEY).as_deref(),
        );
    CURRENT.with(|current| current.set(loaded));
}

/// The settings now in force.
pub(super) fn current() -> Settings {
    CURRENT.with(Cell::get)
}

/// The engine configuration for the next word (read on every key; no I/O).
pub(super) fn config() -> Config {
    current().config()
}

/// Changes and saves the input method. Called from the Settings window only.
pub(super) fn set_method(method: InputMethod) {
    CURRENT.with(|current| {
        current.set(Settings {
            method,
            ..current.get()
        })
    });
    save(METHOD_KEY, settings::method_name(method));
}

/// Changes and saves the tone style. Called from the Settings window only.
pub(super) fn set_tone_style(tone_style: ToneStyle) {
    CURRENT.with(|current| {
        current.set(Settings {
            tone_style,
            ..current.get()
        })
    });
    save(TONE_STYLE_KEY, settings::tone_style_name(tone_style));
}

/// Changes and saves the restore switch (016). Called from the Settings window only.
pub(super) fn set_restore(restore: bool) {
    CURRENT.with(|current| {
        current.set(Settings {
            restore,
            ..current.get()
        })
    });
    save(RESTORE_KEY, settings::restore_name(restore));
}

/// Changes and saves the mark placement (016). Called from the Settings window only.
pub(super) fn set_placement(placement: MarkPlacement) {
    CURRENT.with(|current| {
        current.set(Settings {
            placement,
            ..current.get()
        })
    });
    save(PLACEMENT_KEY, settings::placement_name(placement));
}

/// Changes and saves the split-vowel tone target (016). Called from the Settings window only.
pub(super) fn set_split_tone(split_tone: SplitToneTarget) {
    CURRENT.with(|current| {
        current.set(Settings {
            split_tone,
            ..current.get()
        })
    });
    save(SPLIT_TONE_KEY, settings::split_tone_name(split_tone));
}

/// Writes one string setting.
fn save(key: &str, value: &str) {
    let value = NSString::from_str(value);
    // SAFETY: `setObject:forKey:` needs a property-list object; an `NSString` is one, and
    // `NSUserDefaults` copies it, so it may be released after the call.
    unsafe {
        NSUserDefaults::standardUserDefaults()
            .setObject_forKey(Some(&value), &NSString::from_str(key));
    }
}
