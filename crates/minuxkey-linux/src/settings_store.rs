//! How the settings are stored on Linux: a small text file (contracts/settings-file.md,
//! research R10).
//!
//! Pure Rust with `std` only, compiled and tested on every OS. The file holds `key=value` lines,
//! using the same value names as macOS and Windows; the last three are new in 020 (a file without
//! them gives their defaults):
//!
//! ```text
//! enabled=true
//! method=telex
//! tone_style=new
//! restore=on
//! placement=free
//! split_tone=first
//! ```
//!
//! Reading never fails: anything missing or unknown falls back to its default.
//!
//! Privacy: only these six values are ever written, never typed text (014 FR-012, 020 FR-007).

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use minuxkey_frontend::settings::{self, Settings};

/// Everything MinuxKey keeps between sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stored {
    /// Vietnamese on (`true`) or off.
    pub enabled: bool,
    /// Input method, tone style and the engine options.
    pub settings: Settings,
}

impl Default for Stored {
    /// Vietnamese on, Telex, new style (FR-010).
    fn default() -> Self {
        Stored {
            enabled: true,
            settings: Settings::default(),
        }
    }
}

/// The settings file's path: `$XDG_CONFIG_HOME/minuxkey/settings`, or
/// `$HOME/.config/minuxkey/settings` when `XDG_CONFIG_HOME` is unset, empty or relative (as the
/// XDG Base Directory spec says). `None` if neither variable is usable.
pub fn settings_path(xdg_config_home: Option<&OsStr>, home: Option<&OsStr>) -> Option<PathBuf> {
    let config_dir = match xdg_config_home.map(Path::new) {
        Some(dir) if dir.is_absolute() => dir.to_path_buf(),
        _ => Path::new(home.filter(|h| !h.is_empty())?).join(".config"),
    };
    Some(config_dir.join("minuxkey").join("settings"))
}

/// Reads the file's text. Comments (`#`), blank lines and unknown keys are ignored; an unknown
/// or missing value keeps the default; if a key appears twice, the last one wins.
pub fn parse(text: &str) -> Stored {
    let mut enabled = None;
    let mut method = None;
    let mut tone_style = None;
    let mut restore = None;
    let mut placement = None;
    let mut split_tone = None;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // `split_once` returns `Some((before, after))` at the first `=`, or `None` if there is
        // none; `let … else` skips a line without `=`.
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "enabled" => match value {
                "true" => enabled = Some(true),
                "false" => enabled = Some(false),
                _ => {}
            },
            "method" => method = Some(value),
            "tone_style" => tone_style = Some(value),
            "restore" => restore = Some(value),
            "placement" => placement = Some(value),
            "split_tone" => split_tone = Some(value),
            _ => {}
        }
    }
    Stored {
        enabled: enabled.unwrap_or(true),
        settings: Settings::from_saved(method, tone_style)
            .with_engine_options(restore, placement, split_tone),
    }
}

/// The file's text for these settings.
pub fn format(stored: Stored) -> String {
    format!(
        "# MinuxKey settings (typed text is never stored here)\nenabled={}\nmethod={}\ntone_style={}\nrestore={}\nplacement={}\nsplit_tone={}\n",
        stored.enabled,
        settings::method_name(stored.settings.method),
        settings::tone_style_name(stored.settings.tone_style),
        settings::restore_name(stored.settings.restore),
        settings::placement_name(stored.settings.placement),
        settings::split_tone_name(stored.settings.split_tone),
    )
}

/// The settings saved at `path`, or the defaults if the file is missing or unreadable.
pub fn load(path: &Path) -> Stored {
    fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or_default()
}

/// Saves the settings at `path`: creates the folder if needed (only the user can open it), writes
/// a temporary file next to it, then renames it over the old one, so a crash never leaves half a
/// file behind.
pub fn save(path: &Path, stored: Stored) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        create_private_dir(dir)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, format(stored))?;
    fs::rename(&temp, path)
}

/// Creates `dir` (and its parents) with permissions 0700 on Unix.
fn create_private_dir(dir: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    // `#[cfg(unix)]` keeps this line out of Windows builds, where `DirBuilderExt` doesn't exist.
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use minuxkey_core::{InputMethod, MarkPlacement, SplitToneTarget, ToneStyle};

    fn stored(enabled: bool, method: InputMethod, tone_style: ToneStyle) -> Stored {
        Stored {
            enabled,
            settings: Settings {
                method,
                tone_style,
                ..Settings::DEFAULT
            },
        }
    }

    #[test]
    fn round_trip_for_every_combination() {
        for enabled in [true, false] {
            for method in [InputMethod::Telex, InputMethod::Vni] {
                for tone_style in [ToneStyle::New, ToneStyle::Old] {
                    let s = stored(enabled, method, tone_style);
                    assert_eq!(parse(&format(s)), s);
                }
            }
        }
    }

    #[test]
    fn format_writes_the_contract_names() {
        let text = format(stored(false, InputMethod::Vni, ToneStyle::Old));
        assert!(text.starts_with('#'));
        assert!(text.contains(
            "\nenabled=false\nmethod=vni\ntone_style=old\nrestore=on\nplacement=free\nsplit_tone=first\n"
        ));
    }

    // ---- Feature 020: the engine options ----

    #[test]
    fn engine_options_round_trip() {
        for restore in [true, false] {
            for placement in [MarkPlacement::Free, MarkPlacement::Strict] {
                for split_tone in [
                    SplitToneTarget::FirstGroup,
                    SplitToneTarget::LastGroup,
                    SplitToneTarget::PlainLetter,
                ] {
                    let s = Stored {
                        enabled: true,
                        settings: Settings {
                            restore,
                            placement,
                            split_tone,
                            ..Settings::DEFAULT
                        },
                    };
                    assert_eq!(parse(&format(s)), s);
                }
            }
        }
        let text = "restore=off\nplacement=strict\nsplit_tone=plain\n";
        let settings = parse(text).settings;
        assert!(!settings.restore);
        assert_eq!(settings.placement, MarkPlacement::Strict);
        assert_eq!(settings.split_tone, SplitToneTarget::PlainLetter);
    }

    #[test]
    fn an_old_three_line_file_gives_the_engine_defaults() {
        let old = "# MinuxKey settings\nenabled=false\nmethod=vni\ntone_style=old\n";
        assert_eq!(parse(old), stored(false, InputMethod::Vni, ToneStyle::Old));
    }

    #[test]
    fn a_bad_engine_option_falls_back_for_that_option_only() {
        let settings = parse("restore=no\nplacement=strict\nsplit_tone=middle\n").settings;
        assert!(settings.restore);
        assert_eq!(settings.placement, MarkPlacement::Strict);
        assert_eq!(settings.split_tone, SplitToneTarget::FirstGroup);
    }

    #[test]
    fn missing_or_unknown_values_fall_back_to_defaults() {
        assert_eq!(parse(""), Stored::default());
        assert_eq!(
            parse("enabled=maybe\nmethod=qwerty\ntone_style=newest\n"),
            Stored::default()
        );
        // One bad value doesn't spoil the others.
        assert_eq!(
            parse("enabled=yes\nmethod=vni\n"),
            stored(true, InputMethod::Vni, ToneStyle::New)
        );
    }

    #[test]
    fn comments_blanks_spaces_unknown_keys_and_duplicates() {
        let text = "\n# a comment\n  enabled = false  \ncolour=blue\nno equals sign\nmethod=telex\nmethod=vni\n";
        assert_eq!(parse(text), stored(false, InputMethod::Vni, ToneStyle::New));
    }

    #[test]
    fn path_prefers_an_absolute_xdg_config_home() {
        // An absolute path on every OS that runs these tests (`/x` isn't one on Windows).
        let config = std::env::temp_dir().join("x-config");
        let path = settings_path(Some(config.as_os_str()), Some(OsStr::new("/home/u")));
        assert_eq!(path, Some(config.join("minuxkey").join("settings")));
    }

    #[test]
    fn path_falls_back_to_home() {
        let expected = Some(PathBuf::from("/home/u/.config/minuxkey/settings"));
        assert_eq!(settings_path(None, Some(OsStr::new("/home/u"))), expected);
        assert_eq!(
            settings_path(Some(OsStr::new("")), Some(OsStr::new("/home/u"))),
            expected
        );
        assert_eq!(
            settings_path(Some(OsStr::new("relative")), Some(OsStr::new("/home/u"))),
            expected
        );
        assert_eq!(settings_path(None, None), None);
        assert_eq!(settings_path(None, Some(OsStr::new(""))), None);
    }

    #[test]
    fn save_then_load_in_a_new_folder() -> io::Result<()> {
        let dir = std::env::temp_dir().join(format!("minuxkey-test-{}", std::process::id()));
        let path = dir.join("minuxkey").join("settings");
        assert_eq!(
            load(&path),
            Stored::default(),
            "a missing file gives defaults"
        );

        let s = stored(false, InputMethod::Vni, ToneStyle::Old);
        save(&path, s)?;
        assert_eq!(load(&path), s);
        assert!(
            !path.with_extension("tmp").exists(),
            "the temp file was renamed"
        );

        fs::remove_dir_all(&dir)
    }
}
