# Research: Old-Style Tone Placement Option

## R1 — `ToneStyle` is a plain enum in `Config`, like `InputMethod`

- **Decision**: `pub enum ToneStyle { #[default] New, Old }` and `Config::tone_style`, next to
  `Config::method` (008). Re-exported from the crate root.
- **Rationale**: same reasons as 008 R1: plain data (constitution I), `Copy`, a closed set, and
  every `match` must handle both. Struct update syntax keeps existing callers compiling.
- **Alternatives considered**: a `bool` `old_style`: reads badly at call sites (`true` means
  what?) and can't grow (a third style is unlikely but an enum costs nothing).

## R2 — Only rule 4 changes

- **Decision**: `placement::tone_position(letters, style)`. Rules 1–3, 5 and 6 are unchanged.
  Rule 4 becomes: new style, `oa`/`oe`/`uy` as the group's first two vowels → the second vowel
  (as today); old style → no special case, so the word falls through to rules 5/6. With a final
  consonant rule 5 gives the last vowel (`hoàn`); open with two vowels rule 6 gives the first
  (`hòa`, `thủy`); open with three vowels rule 6 gives the middle one (`ngoài`, `xoáy`, `khuỷu`).
- **Rationale**: this *is* the traditional rule: old style treats `oa`/`oe`/`uy` like any other
  pair. Every row of the spec's two tables follows from it with no extra case; `quý` is rule 1
  (one vowel after `qu`).
- **Alternatives considered**: an explicit old-style rule "open `oa`/`oe`/`uy` → first": same
  results, one more rule to test.

## R3 — "Has a vowel" stops asking where the tone goes

- **Decision**: the engine's three "does the word have a vowel?" checks call
  `first_vowel_group(..).is_some()` instead of `tone_position(..).is_some()`. Only rendering
  (`preedit`) and the tone key's case after Backspace (`canonical_keys`) pass the style.
- **Rationale**: having a vowel doesn't depend on the style; fewer call sites carry it.

## R4 — CLI flag `--tone-style old|new`

- **Decision**: `--tone-style old|new` and `--tone-style=old|new`, parsed like `--method` (008 R6).
- **Rationale**: matches the spec's wording ("tone style"), and the 008 parser takes one more arm.

## R5 — Testing old style on the 270 words

- **Decision**: in `tests/telex_table.rs`, type every `common::VIETNAMESE_WORDS` entry in old
  style and expect the same word, except for an explicit `OLD_STYLE_WORDS` table of the words
  ending in open `oa`/`oe`/`uy` (found by running the test; e.g. `khoẻ` → `khỏe`, `thuý` → `thúy`).
- **Rationale**: every difference from new style is listed by hand and reviewed, so an unwanted
  change elsewhere fails the test (FR-003).
