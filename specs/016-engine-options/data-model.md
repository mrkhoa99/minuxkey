# Data Model: Engine Options on macOS

## Engine configuration (`minuxkey_core::Config`)

| Field | Type | Default | New? | Meaning |
|---|---|---|---|---|
| `restore` | `bool` | `true` | 004 | Give back the typed keys for words that can't be Vietnamese |
| `method` | `InputMethod` | `Telex` | 008 | Telex or VNI |
| `tone_style` | `ToneStyle` | `New` | 009 | `hoà` or `hòa` |
| `placement` | `MarkPlacement` | `Free` | **016** | Where a letter-mark key may apply (R3) |
| `split_tone` | `SplitToneTarget` | `FirstGroup` | **016** | Where the tone goes when vowels are split (R4, R5) |

`Config::DEFAULT` (a `const`) holds the defaults; `Config::default()` returns it (R2).

### `MarkPlacement`

| Variant | Saved name | Rule |
|---|---|---|
| `Free` (default) | `free` | 007: adjacent letter first, then any matching letter of the vowel group (and `đ` at the start) that keeps the word possible |
| `Strict` | `strict` | 001: only the letter right before the key (or the `u o` pair ending there); otherwise the key is a plain letter / digit |

### `SplitToneTarget`

| Variant | Saved name | Rule (word with ≥ 2 vowel groups; restore off) |
|---|---|---|
| `FirstGroup` (default) | `first` | Tone on the first group (002 FR-008a) |
| `LastGroup` | `last` | Tone on the last group, placed within it by 002/009's rules |
| `PlainLetter` | `plain` | No tone: every tone key of the word is a plain letter / digit at its typed place, for the rest of the word |

## Engine state (per word, `Engine`)

| Field | New? | Meaning |
|---|---|---|
| `letters`, `tone`, `mode`, `keys`, `config` | — | as today |
| `tone_keys_literal: bool` | **016** | Set once a `PlainLetter` word's vowels split; tone keys are then plain characters. Cleared by `reset()` (word end) |
| `literal_from: Option<usize>` | **016** | Letters the word had when it became literal (cancel, stray VNI digit); with `LastGroup` the tone's group is chosen among them (research R5b). Cleared by `reset()` and when Backspace removes the digit |

State change (R5): `Normal` word, `split_tone == PlainLetter`, flag off, vowels split → flag on,
word rebuilt by replaying `keys` with the flag on. The flag never turns off within a word.

## Frontend settings (`minuxkey_frontend::settings::Settings`)

| Field | Saved name values | Unknown / missing |
|---|---|---|
| `method` | `telex`, `vni` | `Telex` |
| `tone_style` | `new`, `old` | `New` |
| `restore` (**016**) | `on`, `off` | `on` |
| `placement` (**016**) | `free`, `strict` | `Free` |
| `split_tone` (**016**) | `first`, `last`, `plain` | `FirstGroup` |

Each field falls back on its own (spec edge case). Windows and Linux read only the first two
(FR-009).

## macOS saved values (`NSUserDefaults`, `io.github.mrkhoa99.inputmethod.MinuxKey`)

| Key | Values | Since |
|---|---|---|
| `vietnameseEnabled` | bool | 005 |
| `inputMethod` | `telex` / `vni` | 010 |
| `toneStyle` | `new` / `old` | 010 |
| `restore` | `on` / `off` | **016** |
| `markPlacement` | `free` / `strict` | **016** |
| `splitTone` | `first` / `last` / `plain` | **016** |

Nothing else is stored; never typed text (FR-008).
