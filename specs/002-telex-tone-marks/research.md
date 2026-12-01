# Research: Telex Tone Marks

Each decision has a **Rust concept** note, as in 001.

## R1 — The tone belongs to the word, not to a letter

- **Decision**: `Engine` gets a field `tone: Tone`. Letters stay as they are (`base`, `upper`,
  `mark`). Only at render time does `tone_position(&letters)` choose which letter shows it.
- **Rationale**: This is the spec's key entity ("the tone belongs to the word"). It makes FR-003
  (tone moves while typing: `hos` + `a` → `hoá`) and FR-008 (at most one tone) true *by
  construction*, so no code ever has to move a tone or remove a duplicate. It also fits
  feature 006 (old-style placement): only `tone_position` changes.
- **Alternatives considered**: A `tone` field on `Letter`, moved on every key. Rejected because
  every rule that adds a letter would have to remember to move the tone, which is easy to get
  wrong and allows two tones by mistake.
- **Rust concept**: choosing data so invalid states can't be represented ("make illegal states
  unrepresentable"). One `Tone` field cannot hold two tones.

## R2 — Rendering toned vowels: a table per vowel

- **Decision**: `tone::apply(vowel: char, tone: Tone) -> char` takes the already-marked lowercase
  vowel (`a ă â e ê i o ô ơ u ư y`) and returns the precomposed toned character using a `match`
  on the vowel. Each arm is a `[char; 6]` array indexed by the tone (`Tone::index()`, 0 = none).
  Non-vowels are returned unchanged. Uppercasing happens afterwards, as in 001, and
  `to_uppercase` is correct for all 120 characters (`ạ` → `Ạ`, `ỳ` → `Ỳ`).
- **Rationale**: 12 short rows that are easy to review against a Vietnamese alphabet chart, with
  no runtime Unicode library (the same reasoning as 001 R2). SC-001 tests all 120 outputs.
- **Alternatives considered**: Compose base + combining mark, then NFC-normalize. Rejected: it
  would add a runtime dependency.
- **Rust concept**: fixed-size arrays `[char; 6]`, indexing with `usize`, a method on an enum
  (`impl Tone { fn index(self) -> usize }`).

## R3 — Placement as a pure function with one "vowel group" choke point

- **Decision**: `placement.rs` exposes two functions:
  - `first_vowel_group(letters) -> Option<Range<usize>>`: the first run of consecutive vowels,
    after removing the consonant `u` of `qu` and `i` of `gi` when another vowel follows (rule 1).
    **This is the single place that clarification Q2's future setting will change** (first group
    / last group / plain letter).
  - `tone_position(letters) -> Option<usize>`: applies rules 2–6 within that group. `None`
    means "no vowel", so the tone key becomes a plain letter (FR-007).
- **Rationale**: These are pure functions over a slice, so each rule gets direct unit tests
  without going through the engine. The engine calls `tone_position` both to decide whether a
  tone key is absorbed and when rendering.
- **Alternatives considered**: Computing placement inside `Engine::preedit`. Rejected because
  it is hard to test rule by rule. A lookup table of every Vietnamese rhyme
  (`oa, oai, uyê, …`) was also rejected: it is more data to maintain, it would encode spelling
  validity (feature 004's job), and the rules already cover junk input sensibly.
- **Rust concept**: `std::ops::Range<usize>` (`start..end`), `Option` combinators,
  `slice.iter().position(...)` / `rposition(...)`, the `matches!` macro.

## R4 — Rule details resolved during research

| Case | Resolution | Examples |
|---|---|---|
| Rule 1, `qu` | Letters 0–1 are `q`,`u` and the group starts at index 1 with length ≥ 2: drop the `u` | `quá`, `quý` (`quy` → group `y`), `quốc` |
| Rule 1, `gi` | Letters 0–1 are `g`,`i` and the group starts at index 1 with length ≥ 2: drop the `i` | `già`, `giữa`, `giờ`; `gì`, `gìn` keep `i` |
| Rule 2, several marked vowels | Take the **last** marked vowel in the group | `ươ` → `ơ` (`người`, `được`, `rượu`) |
| Rule 4, which pair | Only the group's **first two** vowels are checked for `oa`/`oe`/`uy` | `hoà`, `ngoài`, `xoáy`, `thuý`, `khuỷu`, `huỳnh` |
| Rule 5 vs 6 | "Final consonant" = any letter after the group | `toàn` (5), `mùa` (6) |
| Groups of 4+ vowels (junk) | Rule 6's "middle" means index 1 of the group | No real word; just must not panic |

All examples go into the `PLACEMENT` table (T005).

## R5 — Tone keys in the engine

- **Decision**: `telex::tone_key(key) -> Option<ToneKey>` maps `s f r x j` (any case) to
  `ToneKey::Set(Tone)` and `z` to `ToneKey::Remove`. In `Engine::process_key`, for an ASCII
  letter:
  1. Try the letter-mark rules (001). Mark keys and tone keys never overlap.
  2. Else, if it is a tone key **and** `tone_position(&letters)` is `Some`:
     - `Set(t)` with `t != self.tone` → `self.tone = t` (absorbed; replaces any tone, FR-004)
     - `Set(t)` with `t == self.tone` → plain letter (clarification Q1, FR-006)
     - `Remove` with a tone → `self.tone = Tone::None` (absorbed, FR-005)
     - `Remove` with no tone → plain letter
  3. Else push a plain letter.
  On a word boundary and in `reset()`, `self.tone` returns to `Tone::None`.
- **Rationale**: Each spec requirement maps to exactly one `match` arm.
- **Rust concept**: `match` on `(Option<ToneKey>, Option<usize>)` tuples, `if let … else`,
  deriving `Default` on an enum with `#[default]`.

## R6 — Testing "at most one tone per word" (SC-004)

- **Decision**: In the property test, decompose each output word with
  `unicode_normalization::UnicodeNormalization::nfd()` and count tone combining marks
  (U+0300, U+0301, U+0303, U+0309, U+0323). The count must be ≤ 1 per word.
- **Rationale**: This counts tones from the *output* alone, independent of the engine's
  internals, which makes it a real black-box check.
- **Rust concept**: `str::split`, `char` ranges, iterator `filter(..).count()`.
