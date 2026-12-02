---
description: "Task list for feature 009 — Old-style tone placement option"
---

# Tasks: Old-Style Tone Placement Option

**Input**: Design documents from `specs/009-old-style-tone/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/core-api.md](contracts/core-api.md), [contracts/cli.md](contracts/cli.md), [quickstart.md](quickstart.md)

**Tests**: REQUIRED (constitution II), written red first. No 001–008 expectation changes.

**Organization**: Grouped by user story. Budget ≤ 8 tasks.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US2)

---

## Phase 1: Setup

None.

---

## Phase 2: Foundational (Blocking Prerequisites)

- [X] T001 Add `pub enum ToneStyle { #[default] New, Old }` in `crates/minuxkey-core/src/placement.rs` (doc comment with `hoà`/`hòa`), re-export it from `crates/minuxkey-core/src/lib.rs`, add `Config::tone_style` (default `New`) in `crates/minuxkey-core/src/engine.rs`; change `tone_position(letters)` to `tone_position(letters, style)` with **no behavior change yet** (both styles use rule 4); the engine's three has-vowel checks use `placement::first_vowel_group(..).is_some()` ([research R3](research.md#r3--has-a-vowel-stops-asking-where-the-tone-goes)), `preedit` and `canonical_keys` pass `self.config.tone_style`. Update every `Config { … }` struct literal without `..Config::default()` (`crates/minuxkey-core/tests/telex_table.rs` `TELEX_ONLY`, `tests/vni_table.rs` `VNI`, `tests/properties.rs`, `benches/process_key.rs`) to add `tone_style: ToneStyle::New`. `cargo test --workspace` MUST pass unchanged

**Checkpoint**: The setting exists and does nothing yet; everything green.

---

## Phase 3: User Story 1 — Choose old-style tone placement (Priority: P1) 🎯 MVP

**Goal**: `hoaf` → `hòa`, `khoer` → `khỏe`, `thuyr` → `thủy`, `uys` → `úy` with old style; new style unchanged.

**Independent Test**: The spec's US1 table with `Config { tone_style: ToneStyle::Old, ..Config::default() }` and with `--tone-style old`.

- [X] T002 [US1] Add to `crates/minuxkey-core/tests/telex_table.rs` an `old_style(keys)` helper and `const OLD_STYLE: &[(&str, &str)]` with every US1 row, uppercase (`HOAF` → `HÒA`), VNI (`hoa2` → `hòa`, via `Config { method: InputMethod::Vni, tone_style: ToneStyle::Old, .. }`), the tone key typed before the second vowel (`hofa` → `hòa`: the position is decided when the word is shown, 002), and a test that the default `transform_text` still gives the "New style" column. Add unit tests in `crates/minuxkey-core/src/placement.rs` for `tone_position(.., ToneStyle::Old)` on `hoa`, `hoe`, `thuy`, `uy` (first vowel) and the same words with `ToneStyle::New` (second). Add CLI tests in `crates/minuxkey-cli/tests/cli.rs` per [contracts/cli.md](contracts/cli.md): `--tone-style old`, `--tone-style=old`, `--tone-style new`, combined with `--method vni`, bad or missing value → exit 2 with **empty stdin** (the 008 lesson: no race with the exit), `--help` lists `--tone-style new|old`. Confirm they fail
- [X] T003 [US1] In `crates/minuxkey-core/src/placement.rs`, apply rule 4 only for `ToneStyle::New` ([research R2](research.md#r2--only-rule-4-changes); rename `is_new_style_pair`'s comment accordingly). In `crates/minuxkey-cli/src/main.rs` add `--tone-style new|old` and `--tone-style=…` like `--method` (a `parse_tone_style` function; update `USAGE` and module docs). T002 MUST pass; all earlier tables pass

**Checkpoint**: MVP: `printf 'hoaf\n' | minuxkey-cli --tone-style old` prints `hòa`.

---

## Phase 4: User Story 2 — Words where both styles agree stay the same (Priority: P1)

**Goal**: `hoàn`, `toán`, `huýt`, `ngoài`, `xoáy`, `khuỷu`, `quá`, `tiếng`, `được` in both styles; the tone moves `hòa` → `hoàn`.

**Independent Test**: The spec's US2 table and the 270 words of 004 in old style.

- [X] T004 [US2] In `crates/minuxkey-core/tests/telex_table.rs` add `const BOTH_STYLES: &[(&str, &str)]` (every US2 row, `quys` → `quý`, `ngoeor` → `ngoẻo`) checked in both styles; Engine preedit tests in old style for `hoafn` (`…`, `hòa`, `hoàn`) and `hoanf` + Backspace (`hoàn` ⌫ → `hòa`); and the SC-002 test ([research R5](research.md#r5--testing-old-style-on-the-270-words)): every `common::VIETNAMESE_WORDS` row typed in old style equals its expected word, except rows listed in `const OLD_STYLE_WORDS: &[(&str, &str)]` (keys → old-style word), which must differ from the new-style word. Start with `OLD_STYLE_WORDS` empty, run, and add each reported word only after checking it ends in open `oa`/`oe`/`uy`; any other difference is a bug
- [X] T005 [US2] Fix anything T004 found in `crates/minuxkey-core/src/placement.rs` (never the expectation); T004 MUST pass with every 001–008 table

**Checkpoint**: Both stories done.

---

## Phase 5: Polish & Cross-Cutting Concerns

- [X] T006 [P] `crates/minuxkey-core/tests/properties.rs`: a random `tone_style` (an `any_tone_style()` strategy next to `any_method()`) in `never_panics`, `output_is_nfc`, `at_most_one_tone_per_word` and `backspace_per_character_empties_the_word`; run `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties` (SC-003)
- [X] T007 [P] Docs: `README.md` (old style: `--tone-style old`, `hòa`), `ROADMAP.md` (009 ✅, 010 ⏳), crate docs in `crates/minuxkey-core/src/lib.rs` (a doctest), `docs/journey/009-old-style-tone.md` (steps 1–4, surprises, Rust concepts), `docs/journey/README.md` row
- [X] T008 Run every gate in [quickstart.md](quickstart.md) (fmt, clippy, deny, tests, properties, the demo byte-for-byte, `--tone-style foo` exit 2), install on the Mac with `scripts/macos/install.sh` (still new style: `hoaf` → `hoà`), check off every task, set the spec status to Implemented; commit, and (with the maintainer's go-ahead) push and open a PR — `ci` must be green

---

## Dependencies & Execution Order

```text
T001 (ToneStyle, no behavior change)
  │
US1: T002 → T003      (old style + CLI)
  │
US2: T004 → T005      (agreement + 270 words)
  │
Polish: T006 ∥ T007 → T008
```

- T002 and T004 edit `telex_table.rs`: sequential. T003 and T005 edit `placement.rs`: sequential.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T006 ∥ T007 | properties vs docs |
| CLI tests ∥ core tests in T002 | different crates |

## Implementation Strategy

1. T001 → commit (setting, no change).
2. **MVP = US1** (T002–T003) → commit.
3. US2 (T004–T005) → commit.
4. Polish (T006–T008) → PR.

## Notes

- Total: **8 tasks**.
- Don't add the style to the macOS input method or a settings file (roadmap 012).
