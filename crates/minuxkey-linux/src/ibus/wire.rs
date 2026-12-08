//! IBus objects in D-Bus form (research R9, contracts/ibus-dbus.md "Serialized objects").
//!
//! IBus sends text and menu items over D-Bus as structures that start with the type's name and an
//! (always empty here) dictionary of attachments, followed by the object's own fields. An object
//! inside another one is wrapped in a *variant* (`v`: "a value that carries its own type").
//!
//! `zvariant` (part of `zbus`) builds these: a [`Structure`] is a D-Bus struct `(…)`, a [`Value`]
//! any D-Bus value. Building can only fail on an internal type mismatch, so every function returns
//! `zvariant::Result` and the caller passes the error on instead of panicking.

use std::collections::HashMap;

use zbus::zvariant::{Result, Structure, StructureBuilder, Value};

use crate::props::{Prop, PropType};

/// IBus's `IBUS_ATTR_TYPE_UNDERLINE`.
const ATTR_UNDERLINE: u32 = 1;
/// IBus's `IBUS_ATTR_UNDERLINE_SINGLE`.
const UNDERLINE_SINGLE: u32 = 1;

/// The start every IBus object shares: its type name and an empty attachments dictionary `a{sv}`.
fn object(type_name: &str) -> StructureBuilder<'static> {
    let attachments: HashMap<String, Value<'static>> = HashMap::new();
    StructureBuilder::new()
        .add_field(type_name.to_string())
        .add_field(attachments)
}

/// Wraps an object in a variant, as IBus expects for nested objects.
pub fn variant(object: Structure<'static>) -> Value<'static> {
    Value::Value(Box::new(Value::Structure(object)))
}

/// An `IBusAttrList`: `(sa{sv}av)`, each attribute wrapped in a variant.
///
/// Careful: a `Vec<Value>` becomes an `av` array and zvariant wraps each element in a variant
/// itself (`Value::new`), so the elements go in as plain structures, not through [`variant`]
/// (that would wrap them twice; the `underline_counts_characters_not_bytes` test caught it).
fn attr_list(attributes: Vec<Structure<'static>>) -> Result<Structure<'static>> {
    let attributes: Vec<Value<'static>> = attributes.into_iter().map(Value::Structure).collect();
    object("IBusAttrList").add_field(attributes).build()
}

/// An `IBusAttribute`: `(sa{sv}uuuu)` type, value, start, end (counted in characters).
fn attribute(attr_type: u32, value: u32, start: u32, end: u32) -> Result<Structure<'static>> {
    object("IBusAttribute")
        .add_field(attr_type)
        .add_field(value)
        .add_field(start)
        .add_field(end)
        .build()
}

/// An `IBusText` with the given attributes: `(sa{sv}sv)`.
fn text_with(s: &str, attributes: Vec<Structure<'static>>) -> Result<Structure<'static>> {
    object("IBusText")
        .add_field(s.to_string())
        .append_field(variant(attr_list(attributes)?))
        .build()
}

/// Plain text (committed text, labels).
pub fn text(s: &str) -> Result<Structure<'static>> {
    text_with(s, Vec::new())
}

/// The number of characters in `s`, which is how IBus counts positions (`"việt"` is 4, though it
/// takes 7 bytes in UTF-8).
pub fn char_count(s: &str) -> u32 {
    u32::try_from(s.chars().count()).unwrap_or(u32::MAX)
}

/// Text underlined from start to end: the word being typed.
pub fn underlined_text(s: &str) -> Result<Structure<'static>> {
    let underline = attribute(ATTR_UNDERLINE, UNDERLINE_SINGLE, 0, char_count(s))?;
    text_with(s, vec![underline])
}

/// An `IBusPropList`: `(sa{sv}av)`.
pub fn prop_list(props: &[Prop]) -> Result<Structure<'static>> {
    // `collect::<Result<Vec<_>>>()` turns "a list of results" into "a result with a list": the
    // first error stops the loop and becomes the answer.
    let items = props
        .iter()
        .map(|p| property(p).map(Value::Structure)) // wrapped once by zvariant, see attr_list
        .collect::<Result<Vec<_>>>()?;
    object("IBusPropList").add_field(items).build()
}

/// An `IBusProperty`: `(sa{sv}suvsvbbuvv)` key, type, label, icon, tooltip, sensitive, visible,
/// state, sub-properties, symbol. The symbol comes last (IBus added it later and kept the order).
pub fn property(p: &Prop) -> Result<Structure<'static>> {
    let prop_type = match p.prop_type {
        PropType::Normal => 0u32,
        PropType::Toggle => 1,
        PropType::Radio => 2,
        PropType::Separator => 4,
    };
    object("IBusProperty")
        .add_field(p.key.to_string())
        .add_field(prop_type)
        .append_field(variant(text(&p.label)?))
        .add_field(String::new()) // icon: none, GNOME shows the label
        .append_field(variant(text(&p.tooltip)?))
        .add_field(true) // sensitive
        .add_field(true) // visible
        .add_field(u32::from(p.checked)) // state: 1 = PROP_STATE_CHECKED
        .append_field(variant(prop_list(&[])?))
        .append_field(variant(text(&p.symbol)?))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::props;
    use minuxkey_frontend::settings::Settings;

    /// The field at `i`, unwrapping one variant level if there is one.
    fn field<'a>(s: &'a Structure<'static>, i: usize) -> &'a Value<'static> {
        match &s.fields()[i] {
            Value::Value(inner) => inner,
            other => other,
        }
    }

    fn structure<'a>(v: &'a Value<'static>) -> &'a Structure<'static> {
        match v {
            Value::Structure(s) => s,
            other => panic!("not a structure: {other:?}"),
        }
    }

    #[test]
    fn signatures_match_ibus() -> Result<()> {
        assert_eq!(text("a")?.signature().to_string(), "(sa{sv}sv)");
        assert_eq!(
            attribute(1, 1, 0, 1)?.signature().to_string(),
            "(sa{sv}uuuu)"
        );
        assert_eq!(attr_list(Vec::new())?.signature().to_string(), "(sa{sv}av)");
        assert_eq!(prop_list(&[])?.signature().to_string(), "(sa{sv}av)");
        let prop = props::input_mode(true);
        assert_eq!(
            property(&prop)?.signature().to_string(),
            "(sa{sv}suvsvbbuvv)"
        );
        Ok(())
    }

    #[test]
    fn underline_counts_characters_not_bytes() -> Result<()> {
        let t = underlined_text("việt")?;
        assert_eq!(t.fields()[0], Value::from("IBusText"));
        assert_eq!(t.fields()[2], Value::from("việt"));
        let attrs = structure(field(&t, 3));
        assert_eq!(attrs.fields()[0], Value::from("IBusAttrList"));
        let Value::Array(list) = &attrs.fields()[2] else {
            panic!("attributes are not an array");
        };
        assert_eq!(list.len(), 1);
        let attr = match &list[0] {
            Value::Value(inner) => structure(inner),
            other => panic!("attribute not in a variant: {other:?}"),
        };
        let numbers: Vec<_> = attr.fields()[2..].to_vec();
        assert_eq!(
            numbers,
            [
                Value::U32(ATTR_UNDERLINE),
                Value::U32(UNDERLINE_SINGLE),
                Value::U32(0),
                Value::U32(4)
            ]
        );
        Ok(())
    }

    #[test]
    fn plain_text_has_no_attributes() -> Result<()> {
        let t = text("tiếng")?;
        let attrs = structure(field(&t, 3));
        assert!(matches!(&attrs.fields()[2], Value::Array(a) if a.is_empty()));
        Ok(())
    }

    #[test]
    fn input_mode_property_fields() -> Result<()> {
        let p = property(&props::input_mode(false))?;
        let f = p.fields();
        assert_eq!(f[0], Value::from("IBusProperty"));
        assert_eq!(f[2], Value::from("InputMode"));
        assert_eq!(f[3], Value::U32(0));
        assert_eq!(
            structure(field(&p, 4)).fields()[2],
            Value::from("English (EN)")
        );
        assert_eq!(f[7], Value::Bool(true));
        assert_eq!(f[8], Value::Bool(true));
        assert_eq!(f[9], Value::U32(0));
        assert_eq!(structure(field(&p, 11)).fields()[2], Value::from("EN"));
        Ok(())
    }

    #[test]
    fn restore_switch_is_a_toggle_with_its_state() -> Result<()> {
        let off = Settings {
            restore: false,
            ..Settings::DEFAULT
        };
        for (settings, state) in [(Settings::DEFAULT, 1), (off, 0)] {
            let p = property(&props::restore_item(settings))?;
            let f = p.fields();
            assert_eq!(f[2], Value::from("restore"));
            assert_eq!(f[3], Value::U32(1), "PROP_TYPE_TOGGLE");
            assert_eq!(f[9], Value::U32(state), "PROP_STATE_CHECKED when on");
        }
        Ok(())
    }

    #[test]
    fn the_menu_serializes() -> Result<()> {
        let menu = props::menu(true, Settings::default());
        let list = prop_list(&menu)?;
        assert!(matches!(&list.fields()[2], Value::Array(a) if a.len() == menu.len()));
        Ok(())
    }
}
