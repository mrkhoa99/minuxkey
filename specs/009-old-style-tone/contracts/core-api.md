# Contract: `minuxkey-core` API — changes in feature 009

Additive; everything from 001–008 is unchanged.

```rust
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ToneStyle {
    #[default]
    New, // hoà, khoẻ, thuỷ
    Old, // hòa, khỏe, thủy
}

pub struct Config {
    pub restore: bool,          // 004, default true
    pub method: InputMethod,    // 008, default Telex
    pub tone_style: ToneStyle,  // 009, default New
}
```

| Guarantee | Source |
|---|---|
| `Config::default()` behaves exactly as in 008 (new style) | FR-001, FR-008 |
| Old style puts the tone on the first vowel of an open `oa`/`oe`/`uy`; otherwise as new style | FR-002, FR-003 |
| Works with either method, free placement, Backspace and restore | FR-004, FR-005 |
