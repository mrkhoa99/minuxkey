# Research: VNI Input Method

## R1 — The method is a plain enum in `Config`

- **Decision**: add `pub enum InputMethod { Telex, Vni }` (`#[default] Telex`) and a field
  `Config::method`. The engine asks the method what a key means (`mark_key`, `tone_key`, whether
  it belongs to a word, which keys rebuild a letter); a `match` on the enum dispatches to the
  `telex` or `vni` module.
- **Rationale**: constitution I says configuration is plain data. A closed set of two methods is
  what an enum is for: `Copy`, comparable, no allocation, and every `match` must handle both, so
  a third method (or a forgotten case) is a compile error. `Config` was designed for this (004:
  struct update syntax, `..Config::default()`).
- **Alternatives considered**: (a) a `trait Method` with `Box<dyn Method>` in the engine: open
  for extension we don't need, and `Config` would stop being `Copy`/`Eq`. (b) a separate
  `VniEngine`: duplicates Backspace, restore and composing logic.

## R2 — One mark engine, two key tables

- **Decision**: move the 007 candidate machinery (`Target`, `MarkOutcome`, adjacent and free
  candidates, the validity choice, the fallback) from `telex.rs` into a new `marks.rs`, driven by
  a *mark action* instead of a key character:

  | Action | Telex key | VNI key | Targets |
  |---|---|---|---|
  | `Circumflex(Some(v))` | `a`/`e`/`o` (`v` = the key) | — | the same vowel `v` |
  | `Circumflex(None)` | — | `6` | any `a`/`e`/`o` |
  | `HornOrBreve` | `w` | — | `a` → breve; `o`/`u` → horn; the `uo` pair |
  | `Horn` | — | `7` | `o`/`u` → horn; the `uo` pair |
  | `Breve` | — | `8` | `a` |
  | `Stroke` | `d` | `9` | `d` (adjacent, or the word's first letter) |

  `telex.rs` and `vni.rs` only map keys to actions and tones. First step: a pure refactor with
  Telex alone (no behavior change), as in 007's T001.
- **Rationale**: free placement, cancel, `qu`/`gi` handling and the `uơ`/`ươ` rule are about
  Vietnamese, not about keys; VNI gets all of 007 for free and the two methods can't drift.
- **Alternatives considered**: copy `telex.rs` to `vni.rs` and edit: two copies of the subtle
  candidate logic.

## R3 — Digits in a VNI word

- **Decision**: in VNI, ASCII digits are word keys (they don't end the word). For a digit in a
  `Normal` word the engine tries, in order: mark action → tone action → plain character. A digit
  added as a plain character makes the word literal: a new `Mode::Digit` ("keep what I see",
  never restored). In Telex digits keep ending the word, as today.
  *Changed during implementation:* the plan reused `Mode::Cancelled`, but a cancel stays for the
  whole word (003), while a mistyped digit removed with Backspace should give the word back
  (`h2` ⌫ `a1` → `há`). `Digit` behaves like `Cancelled` except that Backspace over the last
  plain digit returns the word to `Normal`.
- **Rationale**: matches the spec (`2024`, `mp3`, `h2o2`, `ba0`). A word with a literal digit is
  never Vietnamese, and "keep what I see" is exactly 003's cancel behavior, so no new state.
  Words that went wrong earlier (`covid` at `v`) are restored before their digits by 004's
  hopeless check, so `covid19` comes back as typed.
- **Alternatives considered**: (a) digits always end the word when they can't apply: then
  `a1b2`-style input and mixed codes split in odd places, and the digit couldn't cancel later.
  (b) reuse `Mode::Cancelled` (the plan's first choice): see the change above.

## R4 — `6` reaches back after a tone in VNI

- **Decision**: the `free_circumflex` switch from 007 becomes a parameter the method decides:
  Telex = "no tone typed yet" (007 clarification); VNI = always.
- **Rationale**: 007 limited Telex because a repeated `e` in English (`express`) looked like a
  circumflex; a `6` never appears in an English word, so `vie5t6`-style typing should work.

## R5 — Restore and Backspace per method

- **Decision**: restore (004) is unchanged: `keys` records every word key, digits included, and a
  hopeless or incomplete word gives them back. After Backspace the engine rebuilds `keys` from
  the letters (`canonical_keys`); this now asks the method: Telex `ơ` → `ow`, tone → `s f r x j`;
  VNI `ơ` → `o7`, tone → `1`–`5` at the end of the word.
- **Rationale**: a word restored after Backspace must show keys of the method in use: in VNI,
  `tiếng` ⌫ leaves `tiến`, whose rebuilt keys are `tie6n1`, never Telex `tieens`.

## R6 — `--method` in the CLI without a dependency

- **Decision**: parse `--method telex|vni` (value in the next argument) and `--method=telex|vni`
  by hand, with the existing loop turned into `while let Some(arg) = args.next()`. Unknown value
  or a missing one → usage on stderr, exit 2 (004 convention).
- **Rationale**: two flags don't justify `clap` (supply chain, constitution IV / `cargo deny`).

## R7 — Test data: the 270 Vietnamese words in VNI

- **Decision**: move `VIETNAMESE_WORDS` (and `ENGLISH_NATURAL`) from `tests/telex_table.rs` into
  `tests/common/mod.rs`, shared by `telex_table.rs` and a new `tests/vni_table.rs`. The VNI test
  derives the keys from the expected word with a small decomposition table (`ế` → `e` + `6` +
  tone `1`), in two passes: marks right after their letter, and all digits at the end of the
  word (one `7` for `ươ`), tone last in both.
- **Rationale**: SC-002 without hand-typing 540 rows; one list for both methods.
- **Alternatives considered**: a second hand-written table (drift, typos).
