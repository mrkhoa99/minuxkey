//! MinuxKey's menu in the desktop's input indicator, as IBus "properties" (data-model.md
//! "Properties", research R8).
//!
//! Pure Rust, compiled and tested on every OS: plain structs here, turned into IBus's D-Bus format
//! by `ibus::wire`. GNOME Shell shows the `InputMode` property's symbol (`VI` or `EN`) in the top
//! bar and turns the list into menu items: radio items for Telex/VNI and the tone style.

use minuxkey_core::{InputMethod, ToneStyle};
use minuxkey_frontend::{about, settings::Settings};

/// Key of the property whose symbol GNOME shows in the top bar.
pub const INPUT_MODE: &str = "InputMode";
/// Key of the About item.
pub const ABOUT: &str = "about";

/// IBus's `PROP_STATE_CHECKED`.
pub const STATE_CHECKED: u32 = 1;

/// How a property shows in the menu (IBus `IBusPropType`; the numbers are IBus's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropType {
    /// A plain item (`PROP_TYPE_NORMAL`).
    Normal = 0,
    /// One choice of a group (`PROP_TYPE_RADIO`).
    Radio = 2,
    /// A line between groups (`PROP_TYPE_SEPARATOR`).
    Separator = 4,
}

/// One menu item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prop {
    /// The name IBus sends back when the item is chosen.
    pub key: &'static str,
    /// Plain, radio or separator.
    pub prop_type: PropType,
    /// The text shown.
    pub label: String,
    /// Shown on hover, where the desktop supports it.
    pub tooltip: String,
    /// A radio item is the current choice.
    pub checked: bool,
    /// Short text for the top bar (only `InputMode` has one).
    pub symbol: String,
}

impl Prop {
    fn new(key: &'static str, prop_type: PropType, label: &str) -> Self {
        Prop {
            key,
            prop_type,
            label: label.to_string(),
            tooltip: String::new(),
            checked: false,
            symbol: String::new(),
        }
    }

    fn radio(key: &'static str, label: &str, checked: bool) -> Self {
        Prop {
            checked,
            ..Prop::new(key, PropType::Radio, label)
        }
    }

    fn separator(key: &'static str) -> Self {
        Prop::new(key, PropType::Separator, "")
    }
}

/// What choosing a menu item changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Turn Vietnamese on or off.
    Toggle,
    /// New input method or tone style.
    Settings(Settings),
    /// Show the About text (as a desktop notification: GNOME's menu shows no tooltips).
    About,
}

/// The `InputMode` item: `VI` or `EN` in the top bar; choosing it switches.
pub fn input_mode(enabled: bool) -> Prop {
    let (label, symbol) = if enabled {
        ("Vietnamese (VI)", "VI")
    } else {
        ("English (EN)", "EN")
    };
    Prop {
        symbol: symbol.to_string(),
        tooltip: "Switch with Ctrl+Shift".to_string(),
        ..Prop::new(INPUT_MODE, PropType::Normal, label)
    }
}

/// The radio items for the input method.
pub fn method_items(settings: Settings) -> [Prop; 2] {
    [
        Prop::radio(
            "method.telex",
            "Telex",
            settings.method == InputMethod::Telex,
        ),
        Prop::radio("method.vni", "VNI", settings.method == InputMethod::Vni),
    ]
}

/// The radio items for the tone style.
pub fn tone_items(settings: Settings) -> [Prop; 2] {
    [
        Prop::radio(
            "tone.new",
            "New style (hoà)",
            settings.tone_style == ToneStyle::New,
        ),
        Prop::radio(
            "tone.old",
            "Old style (hòa)",
            settings.tone_style == ToneStyle::Old,
        ),
    ]
}

/// The whole menu, in order.
pub fn menu(enabled: bool, settings: Settings) -> Vec<Prop> {
    let mut items = vec![input_mode(enabled), Prop::separator("sep.1")];
    items.extend(method_items(settings));
    items.push(Prop::separator("sep.2"));
    items.extend(tone_items(settings));
    items.push(Prop::separator("sep.3"));
    items.push(Prop {
        tooltip: about::details(),
        ..Prop::new(ABOUT, PropType::Normal, &about::title())
    });
    items
}

/// What choosing the item `key` (reported with `state`) changes, or `None` if nothing does.
///
/// GNOME reports a radio choice for the item chosen (`state` = checked) and may also report the
/// one being unchecked; only the checked one counts.
pub fn activate(key: &str, state: u32, settings: Settings) -> Option<Change> {
    let checked = state == STATE_CHECKED;
    let new = match key {
        INPUT_MODE => return Some(Change::Toggle),
        ABOUT => return Some(Change::About),
        "method.telex" if checked => Settings {
            method: InputMethod::Telex,
            ..settings
        },
        "method.vni" if checked => Settings {
            method: InputMethod::Vni,
            ..settings
        },
        "tone.new" if checked => Settings {
            tone_style: ToneStyle::New,
            ..settings
        },
        "tone.old" if checked => Settings {
            tone_style: ToneStyle::Old,
            ..settings
        },
        _ => return None,
    };
    (new != settings).then_some(Change::Settings(new))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TELEX_NEW: Settings = Settings {
        method: InputMethod::Telex,
        tone_style: ToneStyle::New,
    };
    const VNI_OLD: Settings = Settings {
        method: InputMethod::Vni,
        tone_style: ToneStyle::Old,
    };

    fn keys(items: &[Prop]) -> Vec<&str> {
        items.iter().map(|p| p.key).collect()
    }

    fn checked(items: &[Prop]) -> Vec<&str> {
        items.iter().filter(|p| p.checked).map(|p| p.key).collect()
    }

    #[test]
    fn menu_order() {
        assert_eq!(
            keys(&menu(true, TELEX_NEW)),
            [
                "InputMode",
                "sep.1",
                "method.telex",
                "method.vni",
                "sep.2",
                "tone.new",
                "tone.old",
                "sep.3",
                "about"
            ]
        );
    }

    #[test]
    fn radios_follow_the_settings() {
        assert_eq!(
            checked(&menu(true, TELEX_NEW)),
            ["method.telex", "tone.new"]
        );
        assert_eq!(checked(&menu(true, VNI_OLD)), ["method.vni", "tone.old"]);
        assert!(
            menu(true, VNI_OLD)
                .iter()
                .filter(|p| p.key.contains('.') && !p.key.starts_with("sep"))
                .all(|p| p.prop_type == PropType::Radio)
        );
    }

    #[test]
    fn input_mode_symbol() {
        assert_eq!(input_mode(true).symbol, "VI");
        assert_eq!(input_mode(false).symbol, "EN");
        assert_eq!(menu(false, TELEX_NEW)[0], input_mode(false));
    }

    #[test]
    fn about_item_shows_the_shared_text() {
        let items = menu(true, TELEX_NEW);
        let about_item = items.last();
        assert_eq!(about_item.map(|p| p.label.clone()), Some(about::title()));
        assert_eq!(
            about_item.map(|p| p.tooltip.clone()),
            Some(about::details())
        );
    }

    #[test]
    fn activate_rows() {
        let cases = [
            ("InputMode", 0, TELEX_NEW, Some(Change::Toggle)),
            (
                "method.vni",
                STATE_CHECKED,
                TELEX_NEW,
                Some(Change::Settings(Settings {
                    method: InputMethod::Vni,
                    ..TELEX_NEW
                })),
            ),
            (
                "tone.old",
                STATE_CHECKED,
                TELEX_NEW,
                Some(Change::Settings(Settings {
                    tone_style: ToneStyle::Old,
                    ..TELEX_NEW
                })),
            ),
            (
                "method.telex",
                STATE_CHECKED,
                VNI_OLD,
                Some(Change::Settings(Settings {
                    method: InputMethod::Telex,
                    ..VNI_OLD
                })),
            ),
            (
                "tone.new",
                STATE_CHECKED,
                VNI_OLD,
                Some(Change::Settings(Settings {
                    tone_style: ToneStyle::New,
                    ..VNI_OLD
                })),
            ),
            ("about", 0, TELEX_NEW, Some(Change::About)),
            // The item being unchecked, the current choice again, unknown keys.
            ("method.telex", 0, VNI_OLD, None),
            ("method.telex", STATE_CHECKED, TELEX_NEW, None),
            ("sep.1", 0, TELEX_NEW, None),
            ("nonsense", STATE_CHECKED, TELEX_NEW, None),
        ];
        for (key, state, settings, expected) in cases {
            assert_eq!(activate(key, state, settings), expected, "{key} {state}");
        }
    }
}
