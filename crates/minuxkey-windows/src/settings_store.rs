//! How the settings are stored on Windows (data-model.md "Settings", research R8).
//!
//! Pure Rust, compiled and tested on every OS: only names and number encodings, no registry or
//! TSF calls (those are in `tsf/compartments.rs`).
//!
//! Two places hold the three settings:
//! - **TSF global compartments**: numbers that Windows shares with every app while it runs, so a
//!   choice made in one app reaches the others. `0` always means "not set yet".
//! - **The registry**, `HKCU\Software\MinuxKey`, so the choices survive a sign-out. Written when
//!   the user changes something, read once when a compartment is still unset.
//!
//! Privacy: only these three values are ever stored, never typed text (FR-011).

use minuxkey_core::{InputMethod, ToneStyle};
use minuxkey_frontend::settings::{self, Settings};

/// Registry key under `HKEY_CURRENT_USER`.
pub const REGISTRY_KEY: &str = r"Software\MinuxKey";
/// `REG_DWORD`: 1 = Vietnamese on, 0 = off. Missing means on.
pub const ENABLED_VALUE: &str = "Enabled";
/// `REG_SZ`: `"telex"` or `"vni"`, the same names as on macOS.
pub const METHOD_VALUE: &str = "InputMethod";
/// `REG_SZ`: `"new"` or `"old"`, the same names as on macOS.
pub const TONE_STYLE_VALUE: &str = "ToneStyle";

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

/// The settings from the registry's two strings (a missing or unknown one gives its default).
pub fn settings_from_registry(method: Option<&str>, tone_style: Option<&str>) -> Settings {
    Settings::from_saved(method, tone_style)
}

/// The registry strings for the settings: `(InputMethod, ToneStyle)`.
pub fn settings_to_registry(settings: Settings) -> (&'static str, &'static str) {
    (
        settings::method_name(settings.method),
        settings::tone_style_name(settings.tone_style),
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_names_match_the_data_model() {
        assert_eq!(REGISTRY_KEY, r"Software\MinuxKey");
        assert_eq!(ENABLED_VALUE, "Enabled");
        assert_eq!(METHOD_VALUE, "InputMethod");
        assert_eq!(TONE_STYLE_VALUE, "ToneStyle");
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
        assert_eq!(settings_from_registry(None, None), Settings::default());
        assert_eq!(
            settings_from_registry(Some("VNI"), Some("Old")),
            Settings::default()
        );
        for method in [InputMethod::Telex, InputMethod::Vni] {
            for tone_style in [ToneStyle::New, ToneStyle::Old] {
                let settings = Settings {
                    method,
                    tone_style,
                    ..Settings::DEFAULT
                };
                let (m, t) = settings_to_registry(settings);
                assert_eq!(settings_from_registry(Some(m), Some(t)), settings);
            }
        }
        assert_eq!(settings_to_registry(Settings::default()), ("telex", "new"));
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
    }
}
