//! The user's settings: input method and tone style (specs/010-macos-release/data-model.md).
//!
//! Pure Rust, no `objc2`, so it compiles and is tested on every OS. `imk/preferences.rs` reads
//! and writes the two strings in `NSUserDefaults`; this file decides what they mean. The names
//! are the same as the command-line options (`--method telex|vni`, `--tone-style new|old`).
//!
//! Privacy: only these two choices (and 005's on/off mode) are ever stored, never typed text.

use minuxkey_core::{Config, InputMethod, ToneStyle};

/// `NSUserDefaults` key of the input method (`"telex"` or `"vni"`).
pub(crate) const METHOD_KEY: &str = "inputMethod";
/// `NSUserDefaults` key of the tone style (`"new"` or `"old"`).
pub(crate) const TONE_STYLE_KEY: &str = "toneStyle";

/// What the user chose in the Settings window. `Default` is Telex and new style (FR-005).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Settings {
    pub(crate) method: InputMethod,
    pub(crate) tone_style: ToneStyle,
}

impl Settings {
    /// Settings from the saved strings. A missing (`None`) or unknown value gives that field's
    /// default; the other field is still read (spec edge case "Saved value unreadable").
    pub(crate) fn from_saved(method: Option<&str>, tone_style: Option<&str>) -> Self {
        // A `match` on `Option<&str>`: `Some("vni")` matches only that exact string; the `_` arm
        // takes everything else, including `None`. No error can escape: a bad value is ignored.
        let method = match method {
            Some("vni") => InputMethod::Vni,
            _ => InputMethod::Telex,
        };
        let tone_style = match tone_style {
            Some("old") => ToneStyle::Old,
            _ => ToneStyle::New,
        };
        Settings { method, tone_style }
    }

    /// The engine configuration for these settings. Restore stays on (its switch is roadmap 013).
    pub(crate) fn config(self) -> Config {
        Config {
            method: self.method,
            tone_style: self.tone_style,
            ..Config::default()
        }
    }
}

/// The saved name of an input method.
pub(crate) fn method_name(method: InputMethod) -> &'static str {
    match method {
        InputMethod::Telex => "telex",
        InputMethod::Vni => "vni",
    }
}

/// The saved name of a tone style.
pub(crate) fn tone_style_name(style: ToneStyle) -> &'static str {
    match style {
        ToneStyle::New => "new",
        ToneStyle::Old => "old",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_saved_gives_telex_and_new_style() {
        assert_eq!(Settings::from_saved(None, None), Settings::default());
        assert_eq!(Settings::default().method, InputMethod::Telex);
        assert_eq!(Settings::default().tone_style, ToneStyle::New);
    }

    #[test]
    fn saved_names_are_read() {
        let settings = Settings::from_saved(Some("vni"), Some("old"));
        assert_eq!(settings.method, InputMethod::Vni);
        assert_eq!(settings.tone_style, ToneStyle::Old);
        let settings = Settings::from_saved(Some("telex"), Some("new"));
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn a_bad_value_falls_back_for_that_field_only() {
        for bad in ["", "foo", "VNI", " vni", "Telex"] {
            let settings = Settings::from_saved(Some(bad), Some("old"));
            assert_eq!(settings.method, InputMethod::Telex, "{bad:?}");
            assert_eq!(settings.tone_style, ToneStyle::Old, "{bad:?}");
            let settings = Settings::from_saved(Some("vni"), Some(bad));
            assert_eq!(settings.method, InputMethod::Vni, "{bad:?}");
            assert_eq!(settings.tone_style, ToneStyle::New, "{bad:?}");
        }
    }

    #[test]
    fn names_round_trip() {
        for method in [InputMethod::Telex, InputMethod::Vni] {
            for style in [ToneStyle::New, ToneStyle::Old] {
                let settings =
                    Settings::from_saved(Some(method_name(method)), Some(tone_style_name(style)));
                assert_eq!(settings.method, method);
                assert_eq!(settings.tone_style, style);
            }
        }
        assert_eq!(method_name(InputMethod::Vni), "vni");
        assert_eq!(tone_style_name(ToneStyle::Old), "old");
    }

    #[test]
    fn config_carries_both_choices_and_keeps_restore_on() {
        let config = Settings::from_saved(Some("vni"), Some("old")).config();
        assert_eq!(config.method, InputMethod::Vni);
        assert_eq!(config.tone_style, ToneStyle::Old);
        assert!(config.restore);
        assert_eq!(Settings::default().config(), Config::default());
    }
}
