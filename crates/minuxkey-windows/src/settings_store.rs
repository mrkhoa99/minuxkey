//! How the settings are stored on Windows (data-model.md "Settings", research R8).
//!
//! Pure Rust, compiled and tested on every OS: only names and number encodings, no registry or
//! TSF calls (those are in `tsf/compartments.rs`).
//!
//! Two places hold the six settings (on/off, method, tone style, and since 020 the engine options
//! restore, mark placement and split-vowel tone target):
//! - **TSF global compartments**: numbers that Windows shares with every app while it runs, so a
//!   choice made in one app reaches the others. `0` always means "not set yet".
//! - **The registry**, `HKCU\Software\MinuxKey`, so the choices survive a sign-out. Written when
//!   the user changes something, read once when a compartment is still unset.
//!
//! Privacy: only these six values are ever stored, never typed text (012 FR-011, 020 FR-007).

use minuxkey_core::{InputMethod, MarkPlacement, SplitToneTarget, ToneStyle};
use minuxkey_frontend::settings::{self, Settings};

/// Registry key under `HKEY_CURRENT_USER`.
pub const REGISTRY_KEY: &str = r"Software\MinuxKey";
/// `REG_DWORD`: 1 = Vietnamese on, 0 = off. Missing means on.
pub const ENABLED_VALUE: &str = "Enabled";
/// `REG_SZ`: `"telex"` or `"vni"`, the same names as on macOS.
pub const METHOD_VALUE: &str = "InputMethod";
/// `REG_SZ`: `"new"` or `"old"`, the same names as on macOS.
pub const TONE_STYLE_VALUE: &str = "ToneStyle";
/// `REG_SZ`: `"on"` or `"off"`, restore English words (020; macOS since 016).
pub const RESTORE_VALUE: &str = "Restore";
/// `REG_SZ`: `"free"` or `"strict"`, mark placement (020).
pub const PLACEMENT_VALUE: &str = "MarkPlacement";
/// `REG_SZ`: `"first"`, `"last"` or `"plain"`, the split-vowel tone target (020).
pub const SPLIT_TONE_VALUE: &str = "SplitTone";

/// The registry's string values, in the order they are written.
pub const SETTING_VALUES: [&str; 5] = [
    METHOD_VALUE,
    TONE_STYLE_VALUE,
    RESTORE_VALUE,
    PLACEMENT_VALUE,
    SPLIT_TONE_VALUE,
];

/// Compartment value meaning "nobody has set this yet": read the registry instead.
pub const UNSET: u32 = 0;

/// The on/off mode from the registry's `Enabled` value. Missing or unreadable means on (the
/// default, FR-010); any non-zero number means on.
pub fn enabled_from_registry(value: Option<u32>) -> bool {
    value.is_none_or(|v| v != 0)
}

/// The registry's `Enabled` value for a mode.
pub fn enabled_to_registry(enabled: bool) -> u32 {
    u32::from(enabled)
}

/// The settings from the registry's strings; `read` gives the string stored under a value name
/// ([`SETTING_VALUES`]), or `None`. A missing or unknown one gives its default.
///
/// Taking a function instead of five parameters keeps the call sites short and the order
/// impossible to mix up: `read(RESTORE_VALUE)` can only mean the restore value. `impl Fn(&str) ->
/// Option<String>` accepts any closure with that shape (the registry reader, or a map in tests).
pub fn settings_from_registry(read: impl Fn(&str) -> Option<String>) -> Settings {
    Settings::from_saved(
        read(METHOD_VALUE).as_deref(),
        read(TONE_STYLE_VALUE).as_deref(),
    )
    .with_engine_options(
        read(RESTORE_VALUE).as_deref(),
        read(PLACEMENT_VALUE).as_deref(),
        read(SPLIT_TONE_VALUE).as_deref(),
    )
}

/// The registry strings for the settings, as `(value name, string)` pairs in the order of
/// [`SETTING_VALUES`].
pub fn settings_to_registry(settings: Settings) -> [(&'static str, &'static str); 5] {
    [
        (METHOD_VALUE, settings::method_name(settings.method)),
        (
            TONE_STYLE_VALUE,
            settings::tone_style_name(settings.tone_style),
        ),
        (RESTORE_VALUE, settings::restore_name(settings.restore)),
        (
            PLACEMENT_VALUE,
            settings::placement_name(settings.placement),
        ),
        (
            SPLIT_TONE_VALUE,
            settings::split_tone_name(settings.split_tone),
        ),
    ]
}

/// The on/off compartment's number: on = 1, off = 2 (so that 0 can mean "unset").
pub fn enabled_to_compartment(enabled: bool) -> u32 {
    if enabled { 1 } else { 2 }
}

/// The mode in the on/off compartment, or `None` if it is unset or holds an unknown number.
pub fn enabled_from_compartment(value: u32) -> Option<bool> {
    match value {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// The method compartment's number: Telex = 1, VNI = 2.
pub fn method_to_compartment(method: InputMethod) -> u32 {
    match method {
        InputMethod::Telex => 1,
        InputMethod::Vni => 2,
    }
}

/// The method in its compartment, or `None` if unset or unknown.
pub fn method_from_compartment(value: u32) -> Option<InputMethod> {
    match value {
        1 => Some(InputMethod::Telex),
        2 => Some(InputMethod::Vni),
        _ => None,
    }
}

/// The tone-style compartment's number: new = 1, old = 2.
pub fn tone_style_to_compartment(style: ToneStyle) -> u32 {
    match style {
        ToneStyle::New => 1,
        ToneStyle::Old => 2,
    }
}

/// The tone style in its compartment, or `None` if unset or unknown.
pub fn tone_style_from_compartment(value: u32) -> Option<ToneStyle> {
    match value {
        1 => Some(ToneStyle::New),
        2 => Some(ToneStyle::Old),
        _ => None,
    }
}

/// The restore compartment's number: on = 1, off = 2 (020).
pub fn restore_to_compartment(restore: bool) -> u32 {
    if restore { 1 } else { 2 }
}

/// The restore switch in its compartment, or `None` if unset or unknown.
pub fn restore_from_compartment(value: u32) -> Option<bool> {
    match value {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// The mark-placement compartment's number: free = 1, strict = 2 (020).
pub fn placement_to_compartment(placement: MarkPlacement) -> u32 {
    match placement {
        MarkPlacement::Free => 1,
        MarkPlacement::Strict => 2,
    }
}

/// The mark placement in its compartment, or `None` if unset or unknown.
pub fn placement_from_compartment(value: u32) -> Option<MarkPlacement> {
    match value {
        1 => Some(MarkPlacement::Free),
        2 => Some(MarkPlacement::Strict),
        _ => None,
    }
}

/// The split-vowel compartment's number: first = 1, last = 2, plain = 3 (020).
pub fn split_tone_to_compartment(target: SplitToneTarget) -> u32 {
    match target {
        SplitToneTarget::FirstGroup => 1,
        SplitToneTarget::LastGroup => 2,
        SplitToneTarget::PlainLetter => 3,
    }
}

/// The split-vowel tone target in its compartment, or `None` if unset or unknown.
pub fn split_tone_from_compartment(value: u32) -> Option<SplitToneTarget> {
    match value {
        1 => Some(SplitToneTarget::FirstGroup),
        2 => Some(SplitToneTarget::LastGroup),
        3 => Some(SplitToneTarget::PlainLetter),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_names_match_the_data_model() {
        assert_eq!(REGISTRY_KEY, r"Software\MinuxKey");
        assert_eq!(ENABLED_VALUE, "Enabled");
        assert_eq!(METHOD_VALUE, "InputMethod");
        assert_eq!(TONE_STYLE_VALUE, "ToneStyle");
        assert_eq!(RESTORE_VALUE, "Restore");
        assert_eq!(PLACEMENT_VALUE, "MarkPlacement");
        assert_eq!(SPLIT_TONE_VALUE, "SplitTone");
    }

    /// A registry stand-in: `read` for `settings_from_registry` from `(name, value)` pairs.
    fn registry(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        // `to_vec` copies the pairs into the closure, so it doesn't borrow `pairs`.
        let pairs = pairs.to_vec();
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[test]
    fn a_missing_enabled_value_means_on() {
        assert!(enabled_from_registry(None));
        assert!(enabled_from_registry(Some(1)));
        assert!(enabled_from_registry(Some(7)));
        assert!(!enabled_from_registry(Some(0)));
        for enabled in [true, false] {
            assert_eq!(
                enabled_from_registry(Some(enabled_to_registry(enabled))),
                enabled
            );
        }
    }

    #[test]
    fn registry_strings_round_trip_and_bad_ones_give_defaults() {
        assert_eq!(settings_from_registry(registry(&[])), Settings::default());
        let bad = [
            (METHOD_VALUE, "VNI"),
            (TONE_STYLE_VALUE, "Old"),
            (RESTORE_VALUE, "OFF"),
            (PLACEMENT_VALUE, "loose"),
            (SPLIT_TONE_VALUE, "middle"),
        ];
        assert_eq!(settings_from_registry(registry(&bad)), Settings::default());
        for method in [InputMethod::Telex, InputMethod::Vni] {
            for restore in [true, false] {
                for placement in [MarkPlacement::Free, MarkPlacement::Strict] {
                    for split_tone in [
                        SplitToneTarget::FirstGroup,
                        SplitToneTarget::LastGroup,
                        SplitToneTarget::PlainLetter,
                    ] {
                        let settings = Settings {
                            method,
                            tone_style: ToneStyle::Old,
                            restore,
                            placement,
                            split_tone,
                        };
                        let pairs = settings_to_registry(settings);
                        assert_eq!(settings_from_registry(registry(&pairs)), settings);
                    }
                }
            }
        }
        let names: Vec<&str> = settings_to_registry(Settings::default())
            .iter()
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(names, SETTING_VALUES);
        assert_eq!(
            settings_to_registry(Settings::default()).map(|(_, value)| value),
            ["telex", "new", "on", "free", "first"]
        );
    }

    #[test]
    fn an_old_registry_without_the_020_values_gives_their_defaults() {
        let old = [(METHOD_VALUE, "vni"), (TONE_STYLE_VALUE, "old")];
        let settings = settings_from_registry(registry(&old));
        assert_eq!(settings.method, InputMethod::Vni);
        assert_eq!(settings.tone_style, ToneStyle::Old);
        assert!(settings.restore);
        assert_eq!(settings.placement, MarkPlacement::Free);
        assert_eq!(settings.split_tone, SplitToneTarget::FirstGroup);
    }

    #[test]
    fn zero_means_unset_in_every_compartment() {
        assert_eq!(UNSET, 0);
        assert_eq!(enabled_from_compartment(UNSET), None);
        assert_eq!(method_from_compartment(UNSET), None);
        assert_eq!(tone_style_from_compartment(UNSET), None);
        // Unknown numbers are treated like unset (read the registry again).
        assert_eq!(enabled_from_compartment(3), None);
        assert_eq!(method_from_compartment(9), None);
        assert_eq!(tone_style_from_compartment(u32::MAX), None);
        assert_eq!(restore_from_compartment(UNSET), None);
        assert_eq!(placement_from_compartment(UNSET), None);
        assert_eq!(split_tone_from_compartment(UNSET), None);
        assert_eq!(restore_from_compartment(3), None);
        assert_eq!(placement_from_compartment(3), None);
        assert_eq!(split_tone_from_compartment(4), None);
    }

    #[test]
    fn compartment_numbers_round_trip_and_never_use_zero() {
        for enabled in [true, false] {
            let n = enabled_to_compartment(enabled);
            assert_ne!(n, UNSET);
            assert_eq!(enabled_from_compartment(n), Some(enabled));
        }
        for method in [InputMethod::Telex, InputMethod::Vni] {
            let n = method_to_compartment(method);
            assert_ne!(n, UNSET);
            assert_eq!(method_from_compartment(n), Some(method));
        }
        for style in [ToneStyle::New, ToneStyle::Old] {
            let n = tone_style_to_compartment(style);
            assert_ne!(n, UNSET);
            assert_eq!(tone_style_from_compartment(n), Some(style));
        }
        for restore in [true, false] {
            let n = restore_to_compartment(restore);
            assert_ne!(n, UNSET);
            assert_eq!(restore_from_compartment(n), Some(restore));
        }
        for placement in [MarkPlacement::Free, MarkPlacement::Strict] {
            let n = placement_to_compartment(placement);
            assert_ne!(n, UNSET);
            assert_eq!(placement_from_compartment(n), Some(placement));
        }
        for target in [
            SplitToneTarget::FirstGroup,
            SplitToneTarget::LastGroup,
            SplitToneTarget::PlainLetter,
        ] {
            let n = split_tone_to_compartment(target);
            assert_ne!(n, UNSET);
            assert_eq!(split_tone_from_compartment(n), Some(target));
        }
    }
}
