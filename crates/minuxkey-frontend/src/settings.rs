//! The user's settings: input method and tone style (specs/010-macos-release/data-model.md;
//! shared with Windows since 012 and Linux since 014), and since 016 the engine options restore,
//! mark placement and split-vowel tone target (specs/016-engine-options/data-model.md).
//!
//! Pure Rust, compiled and tested on every OS. Each frontend stores the names its own way
//! (macOS: `NSUserDefaults`; Windows: the registry; Linux: a file); this file decides what they
//! mean. The names are the same as the command-line options (`--method telex|vni`,
//! `--tone-style new|old`, `--placement free|strict`, `--split-tone first|last|plain`).
//! Only macOS stores the three 016 options so far; Windows and Linux use their defaults (roadmap
//! 020).
//!
//! Privacy: only these choices (and the on/off mode) are ever stored, never typed text.

use minuxkey_core::{Config, InputMethod, MarkPlacement, SplitToneTarget, ToneStyle};

/// What the user chose in the Settings window. The defaults are the engine's (`Config::DEFAULT`):
/// Telex, new style, restore on, free placement, tone on the first group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Telex or VNI.
    pub method: InputMethod,
    /// New (`hoà`) or old (`hòa`) tone placement.
    pub tone_style: ToneStyle,
    /// Give back the typed keys of words that can't be Vietnamese (004, switch since 016).
    pub restore: bool,
    /// Free or strict letter-mark placement (016).
    pub placement: MarkPlacement,
    /// Where the tone goes when vowels are split (016).
    pub split_tone: SplitToneTarget,
}

impl Settings {
    /// The defaults, taken field by field from `Config::DEFAULT` (one source of truth). A `const`,
    /// like `Config::DEFAULT`, so tests can write `Settings { method, ..Settings::DEFAULT }` in
    /// a `const` item.
    pub const DEFAULT: Settings = Settings {
        method: Config::DEFAULT.method,
        tone_style: Config::DEFAULT.tone_style,
        restore: Config::DEFAULT.restore,
        placement: Config::DEFAULT.placement,
        split_tone: Config::DEFAULT.split_tone,
    };
}

// Written by hand, like `Config`'s: a derived `Default` would make `restore` `false`.
impl Default for Settings {
    fn default() -> Self {
        Settings::DEFAULT
    }
}

impl Settings {
    /// Settings from the saved strings. A missing (`None`) or unknown value gives that field's
    /// default; the other field is still read (spec edge case "Saved value unreadable").
    /// The three 016 options keep their defaults; see [`Settings::with_engine_options`].
    pub fn from_saved(method: Option<&str>, tone_style: Option<&str>) -> Self {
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
        Settings {
            method,
            tone_style,
            ..Settings::default()
        }
    }

    /// These settings with the three engine options read from their saved names (016):
    /// restore `on`/`off`, placement `free`/`strict`, split-vowel tone `first`/`last`/`plain`.
    /// A missing or unknown value gives that option's default; the others are still read.
    ///
    /// `self` (not `&self`) takes the settings by value: `Settings` is `Copy`, so the caller's
    /// copy is untouched and a changed copy comes back, ready to chain after `from_saved`.
    pub fn with_engine_options(
        self,
        restore: Option<&str>,
        placement: Option<&str>,
        split_tone: Option<&str>,
    ) -> Self {
        let defaults = Settings::default();
        let restore = match restore {
            Some("off") => false,
            Some("on") => true,
            _ => defaults.restore,
        };
        let placement = match placement {
            Some("strict") => MarkPlacement::Strict,
            Some("free") => MarkPlacement::Free,
            _ => defaults.placement,
        };
        let split_tone = match split_tone {
            Some("last") => SplitToneTarget::LastGroup,
            Some("plain") => SplitToneTarget::PlainLetter,
            Some("first") => SplitToneTarget::FirstGroup,
            _ => defaults.split_tone,
        };
        Settings {
            restore,
            placement,
            split_tone,
            ..self
        }
    }

    /// The engine configuration for these settings.
    pub fn config(self) -> Config {
        Config {
            restore: self.restore,
            method: self.method,
            tone_style: self.tone_style,
            placement: self.placement,
            split_tone: self.split_tone,
        }
    }
}

/// The saved name of an input method.
pub fn method_name(method: InputMethod) -> &'static str {
    match method {
        InputMethod::Telex => "telex",
        InputMethod::Vni => "vni",
    }
}

/// The saved name of a tone style.
pub fn tone_style_name(style: ToneStyle) -> &'static str {
    match style {
        ToneStyle::New => "new",
        ToneStyle::Old => "old",
    }
}

/// The saved name of the restore switch (016).
pub fn restore_name(restore: bool) -> &'static str {
    if restore { "on" } else { "off" }
}

/// The saved name of a mark placement (016).
pub fn placement_name(placement: MarkPlacement) -> &'static str {
    match placement {
        MarkPlacement::Free => "free",
        MarkPlacement::Strict => "strict",
    }
}

/// The saved name of a split-vowel tone target (016).
pub fn split_tone_name(target: SplitToneTarget) -> &'static str {
    match target {
        SplitToneTarget::FirstGroup => "first",
        SplitToneTarget::LastGroup => "last",
        SplitToneTarget::PlainLetter => "plain",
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

    // ---- Feature 016: engine options ----

    #[test]
    fn nothing_saved_gives_the_engine_defaults() {
        let settings = Settings::default().with_engine_options(None, None, None);
        assert_eq!(settings, Settings::default());
        assert!(settings.restore);
        assert_eq!(settings.placement, MarkPlacement::Free);
        assert_eq!(settings.split_tone, SplitToneTarget::FirstGroup);
        // Windows and Linux (FR-009): `from_saved` alone keeps the defaults.
        assert_eq!(
            Settings::from_saved(Some("vni"), None).config(),
            Config {
                method: InputMethod::Vni,
                ..Config::DEFAULT
            }
        );
    }

    #[test]
    fn engine_option_names_are_read() {
        let settings = Settings::from_saved(Some("vni"), Some("old")).with_engine_options(
            Some("off"),
            Some("strict"),
            Some("plain"),
        );
        assert_eq!(
            settings.config(),
            Config {
                restore: false,
                method: InputMethod::Vni,
                tone_style: ToneStyle::Old,
                placement: MarkPlacement::Strict,
                split_tone: SplitToneTarget::PlainLetter,
            }
        );
        let last = Settings::default().with_engine_options(None, None, Some("last"));
        assert_eq!(last.split_tone, SplitToneTarget::LastGroup);
    }

    #[test]
    fn a_bad_engine_option_falls_back_for_that_option_only() {
        for bad in ["", "OFF", "yes", "Strict", "last ", "middle"] {
            let settings =
                Settings::default().with_engine_options(Some(bad), Some("strict"), Some("last"));
            assert!(settings.restore, "{bad:?}");
            assert_eq!(settings.placement, MarkPlacement::Strict, "{bad:?}");
            let settings =
                Settings::default().with_engine_options(Some("off"), Some(bad), Some("last"));
            assert_eq!(settings.placement, MarkPlacement::Free, "{bad:?}");
            assert_eq!(settings.split_tone, SplitToneTarget::LastGroup, "{bad:?}");
            let settings =
                Settings::default().with_engine_options(Some("off"), Some("strict"), Some(bad));
            assert_eq!(settings.split_tone, SplitToneTarget::FirstGroup, "{bad:?}");
            assert!(!settings.restore, "{bad:?}");
        }
    }

    #[test]
    fn engine_option_names_round_trip() {
        for restore in [true, false] {
            for placement in [MarkPlacement::Free, MarkPlacement::Strict] {
                for split in [
                    SplitToneTarget::FirstGroup,
                    SplitToneTarget::LastGroup,
                    SplitToneTarget::PlainLetter,
                ] {
                    let settings = Settings::default().with_engine_options(
                        Some(restore_name(restore)),
                        Some(placement_name(placement)),
                        Some(split_tone_name(split)),
                    );
                    assert_eq!(settings.restore, restore);
                    assert_eq!(settings.placement, placement);
                    assert_eq!(settings.split_tone, split);
                }
            }
        }
    }
}
