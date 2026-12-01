---
description: "Task list for feature 002 — Telex tone marks"
---

# Tasks: Telex Tone Marks

**Input**: Design documents from `specs/002-telex-tone-marks/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/core-api.md](contracts/core-api.md), [quickstart.md](quickstart.md)

**Tests**: REQUIRED (constitution II). Behavior tests (tables) MUST fail before their
implementation task. Guard tests (properties, CLI) may already pass. Unit tests inside new
modules are written first within the same task (Red → Green inside the task).

**Organization**: Grouped by user story. Budget ≤ 15 tasks (constitution: small features first).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US4)

## Path Conventions

Existing workspace: `crates/minuxkey-core/` (all changes), `crates/minuxkey-cli/` (tests only).

---

## Phase 1: Setup

None. The workspace, toolchain, lints and dev-dependencies already exist from feature 001.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: The building blocks every story needs: rendering a toned vowel, and deciding which
vowel carries the tone. Both are pure and unit-tested; nothing is wired into the engine yet.

**Dead-code note**: until T006 wires them in, the new items are only used by tests. Put
`#[cfg_attr(not(test), expect(dead_code, reason = "wired into the engine in T006"))]` on the new
`mod tone;` and `mod placement;` declarations in `lib.rs`, and on `Letter::is_vowel` and
`Letter::has_vowel_mark` (used only by `placement` until T006). **Not** on `Letter::to_char_with`:
T002 makes `to_char` call it, so it is live from day one and an `expect` there would itself fail
with "unfulfilled lint expectation" under `clippy -D warnings`. T006 removes the remaining
attributes; `expect` flags any that are left behind.

- [X] T001 [P] Create `crates/minuxkey-core/src/tone.rs` and declare `mod tone;` in `crates/minuxkey-core/src/lib.rs`. Write the `#[cfg(test)] mod tests` **first**: a test that renders all 12 vowels (`a ă â e ê i o ô ơ u ư y`) × 6 tones exactly as in the [data-model.md toned vowel table](data-model.md#toned-vowel-table-rendering--new-toneapply), and asserts that each uppercase form (via `to_uppercase`) is a single `char` (SC-001: 120 toned characters), plus a test that a non-vowel (`d`, `đ`, `b`) is returned unchanged for every tone. Then implement `pub(crate) enum Tone { #[default] None, Acute, Grave, HookAbove, Tilde, DotBelow }` (derive `Debug, Clone, Copy, PartialEq, Eq, Default`), `impl Tone { pub(crate) fn index(self) -> usize }` (0–5), and `pub(crate) fn apply(vowel: char, tone: Tone) -> char` using a `match` on the vowel whose arms are `[char; 6]` arrays indexed by `tone.index()` (research R2). Add `///` docs and a comment explaining fixed-size arrays for Rust newcomers
- [X] T002 Extend `crates/minuxkey-core/src/letter.rs`. Write tests first: `is_vowel` (true for a, e, i, o, u, y; false for d, q, g), `has_vowel_mark` (true for â ă ê ô ơ ư; false for plain vowels and for đ), and `to_char_with` (`a`+Circumflex+Acute → `ấ`, `o`+Horn+DotBelow → `ợ`, upper `a`+Breve+Tilde → `Ẵ`, `d`+Stroke+Acute → `đ`, so tones never affect consonants). Then add `pub(crate) fn is_vowel(self) -> bool`, `pub(crate) fn has_vowel_mark(self) -> bool`, and `pub(crate) fn to_char_with(self, tone: Tone) -> char` (marked lowercase char → `tone::apply` → uppercase if `upper`). Rewrite `to_char` as `self.to_char_with(Tone::None)` so 001 behavior is unchanged. Depends on T001
- [X] T003 Create `crates/minuxkey-core/src/placement.rs` and declare `mod placement;` in `crates/minuxkey-core/src/lib.rs`. Write unit tests **first**, one or more per rule (build letters with a helper that runs the 001 Telex marks, e.g. `word("ddu" + "o" + "w" + "c")`, or construct `Letter`s directly): every row of the [data-model.md rule walkthrough](data-model.md#rule-walkthrough-examples) asserts the expected index, plus: an empty word gives `None`, consonants only (`nh`) give `None`, `gin` gives the `i`, `quoc` with `ô` gives the `ô`, `khuyu` gives the `y` (rule 4 on a 3-vowel group), and a 4-vowel junk group (`oaoa`) gives `Some(_)` without panicking. Then implement `pub(crate) fn first_vowel_group(letters: &[Letter]) -> Option<Range<usize>>` (rule 1 inside it, with a doc comment saying **this is the single choke point for the roadmap-012 "which vowel group" setting**) and `pub(crate) fn tone_position(letters: &[Letter]) -> Option<usize>` (rules 2–6 exactly as in the data-model pseudocode). Depends on T002

**Checkpoint**: `cargo test -p minuxkey-core` passes, including all 001 tests. The engine output is unchanged.

---

## Phase 3: User Stories 1 & 2 — Add a tone, placed on the correct vowel (Priority: P1) 🎯 MVP

**Goal**: Lowercase `s f r x j` add a tone, shown on the vowel the placement rules choose, and the tone moves as more keys are typed.

**Independent Test**: `cargo test -p minuxkey-core --test telex_table` passes the `TONE_KEYS` and `PLACEMENT` tables, e.g. `tieengs → tiếng`, `dduowcj → được`, `hoaf → hoà`, `muaf → mùa`, `mus` + `a` → `múa`.

- [X] T004 [US1] Add a failing `const TONE_KEYS: &[(&str, &str)]` table (≥ 20 cases) and its test loop to `crates/minuxkey-core/tests/telex_table.rs`: each tone key on a single vowel (`bas bá`, `baf bà`, `bar bả`, `bax bã`, `baj bạ`) and on each of the 12 vowels at least once (`aws ắ`, `aaf ầ`, `ees ế`, `owj ợ`, `uwx ữ`, `yr ỷ`, …); the US1 acceptance scenarios (`vieetj việt`, `tieengs tiếng`, `dduowcj được`, `maf mà`, `nguowif người`); and no-vowel edge cases (`s s`, `fl fl`, `str str`, `nhs nhs`). Use the same `assert_eq!(transform_text(input), expected, "input: {input:?}")` loop as 001
- [X] T005 [US2] Add a failing `const PLACEMENT: &[(&str, &str)]` table (≥ 40 cases) and its test loop to `crates/minuxkey-core/tests/telex_table.rs`. Cover every rule with real words: rule 1 (`quas quá`, `quys quý`, `quoocs quốc`, `giaf già`, `giuwax giữa`, `giowf giờ`, `gif gì`, `ginf gìn`); rule 2 (`tieengs tiếng`, `nguowif người`, `ruwowuj rượu`, `hoawcj hoặc`, `tuaafn tuần`, `muoons muốn`); rule 3 (`ddif đì`, `tys tý`, `bonf bòn`); rule 4 (`hoaf hoà`, `hoef hoè`, `thuys thuý`, `toanf toàn`, `hoangf hoàng`, `ngoaif ngoài`, `xoays xoáy`, `khuyur khuỷu`, `huynhf huỳnh`); rule 5 (`cuinf cuìn`, `aonf aòn`, `euts eút`, `cuits cuít` — synthetic on purpose: in real Vietnamese an unmarked two-vowel group before a final consonant is almost always `oa`/`oe`/`uy`, which rule 4 catches first, so rule 5 only matters for non-words; note this in the journey); rule 6 (`muaf mùa`, `cuar của`, `kiaf kìa`, `mais mái`, `caos cáo`, `keos kéo`, `tuis túi`, `mays máy`); moving tone (`musa múa`, `hosa hoá`, `tiese tiế`, `tieseng tiếng`); split vowel groups (`bansa bána`, `bananas bánana`), and `case cáe` (not split: the `s` is absorbed, so `a e` are adjacent → rule 6). The input column is the full keystroke string. Every expected word MUST be walked through the data-model rules by hand before it is added (lesson from the 002 journey)
- [X] T006 [US1] Wire tones into the engine. In `crates/minuxkey-core/src/telex.rs`, add `pub(crate) enum ToneKey { Set(Tone), Remove }` and `pub(crate) fn tone_key(key: char) -> Option<ToneKey>` mapping **lowercase** `s f r x j` to `Set(...)` and `z` to `Remove`. Uppercase tone keys are US4 (T010). In `crates/minuxkey-core/src/engine.rs`, add a `tone: Tone` field. In `process_key`, after the 001 mark rules: if `tone_key(key)` is `Some(Set(t))` and `placement::tone_position(&self.letters).is_some()`, set `self.tone = t` (absorbed); otherwise push a plain letter. `Remove` and the "same tone key" rule are US3 (T008), so for now `z` stays a plain letter. Reset `tone` on word end and in `reset()`. `preedit()` renders the letter at `tone_position` with `to_char_with(self.tone)` and every other letter with `to_char()`. Remove the T001–T003 `expect(dead_code)` attributes. Update the property `output_chars_come_from_input_or_marked_letters` in `crates/minuxkey-core/tests/properties.rs` so its allowed set also includes the 120 toned vowels; it would otherwise fail as soon as tones exist. Update the `lib.rs` crate doc example to show `tieengs` → `tiếng`. T004 and T005 MUST pass; every 001 test MUST still pass (SC-003), except expectations that encoded 001's "tone keys are plain letters" rule. *Done: 5 such expectations updated and commented (`hocj` → `học`, CLI `nguowif` → `người`, `Hello, world!` pass-through input, and the mark-keys property alphabet); SC-003 wording amended in spec.md.*

**Checkpoint**: Lowercase Vietnamese with tones can be typed. This is the MVP.

---

## Phase 4: User Story 3 — Change or remove a tone (Priority: P2)

**Goal**: A different tone key replaces the tone, the same key types a plain letter (clarification Q1), and `z` removes the tone.

**Independent Test**: The `CHANGE_REMOVE` table passes: `bafs → bá`, `basz → ba`, `baz → baz`, `ass → ás`.

- [X] T007 [US3] Add a failing `const CHANGE_REMOVE: &[(&str, &str)]` table (≥ 10 cases) and its test loop to `crates/minuxkey-core/tests/telex_table.rs`: replace (`bafs bá`, `basf bà`, `asr ả`, `tieengsf tiềng`); remove (`basz ba`, `tieengsz tiêng`, `dduowcjz đươc`); `z` without a tone (`baz baz`, `z z`); same key again (`ass ás`, `baff bàf`, `vieetjj việtj`). It fails because T006 does not handle `z` or a repeated tone key
- [X] T008 [US3] Complete tone-key handling in `crates/minuxkey-core/src/engine.rs` per the [data-model.md tone key table](data-model.md#tone-key-handling-per-process_keykey-for-an-ascii-letter-after-the-001-mark-rules): a `match` on `(tone_key(key), tone_position(...))` with arms for `Set(t)` when `t != self.tone` (absorbed), `Set(t)` when `t == self.tone` (plain letter, Q1/FR-006), `Remove` with a tone (absorbed, FR-005), and everything else (plain letter). T007 MUST pass with no regressions

**Checkpoint**: Tones can be fixed without backspace.

---

## Phase 5: User Story 4 — Uppercase and the demo (Priority: P3)

**Goal**: Uppercase tone keys work, toned capitals render correctly, and the CLI shows tones.

**Independent Test**: The `TONE_CASE` table passes (`VIEETJ → VIỆT`, `Hoaf → Hoà`), and the CLI prints `tiếng việt` for `tieengs vieetj`.

- [X] T009 [US4] Add a failing `const TONE_CASE: &[(&str, &str)]` table (≥ 12 cases) and its test loop to `crates/minuxkey-core/tests/telex_table.rs`: `VIEETJ VIỆT`, `Hoaf Hoà`, `DDUOWCJ ĐƯỢC`, `NGUOWIF NGƯỜI`, `BAS BÁ`, `baS bá`, `BaF Bà`, `TIEENGS TIẾNG`, `QUAS QUÁ`, `GIAF GIÀ`, `HOAFZ HOA` (uppercase `Z` removes), `ASS ÁS`. Also add a guard test to `crates/minuxkey-cli/tests/cli.rs` that pipes `tieengs vieetj\nDDUOWCJ\n` and expects `tiếng việt\nĐƯỢC\n`. The table fails because uppercase tone keys are not recognized yet
- [X] T010 [US4] Make `tone_key` in `crates/minuxkey-core/src/telex.rs` case-insensitive (`key.to_ascii_lowercase()`, shadowing as in 001 T010). Tone keys never change letter case (FR-010). T009 MUST pass

**Checkpoint**: All four stories work.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T011 [P] Add the guard property `at_most_one_tone_per_word` to `crates/minuxkey-core/tests/properties.rs` (SC-004): for input from `"[a-zA-Z .]{0,32}"`, split the output on `' '` and `'.'`, NFD-decompose each word with `UnicodeNormalization::nfd()`, and assert that the count of tone combining marks (U+0300, U+0301, U+0303, U+0309, U+0323) is ≤ 1 (research R6)
- [X] T012 [P] Extend `crates/minuxkey-core/benches/process_key.rs` with toned words (`tieengs vieetj dduowcj nguowif ngoaif khuyur`), and record the per-key time in the journey (SC-005)
- [X] T013 [P] Update the docs: the `README.md` "Try it" section (tone keys table `s f r x j z`, examples `tieengs → tiếng`, `vieetj → việt`), `ROADMAP.md` (002 ✅, next item ⏳), and `docs/journey/002-telex-tone-marks.md` (implementation steps, Rust concepts used, surprises)
- [X] T014 Run every gate in [quickstart.md](quickstart.md) and fix all findings: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check`, `cargo test --workspace`, `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties`, the quickstart demo (output must match exactly), and the benchmark. Check off every task in this file and set the spec status to Implemented

---

## Dependencies & Execution Order

```text
Foundational: T001 → T002 → T003
                                │
US1+US2 (MVP): T004, T005 ──► T006
                                │
               ┌────────────────┴───────────────┐
US3:   T007 → T008                  US4:   T009 → T010
               └────────────────┬───────────────┘
Polish:             T011, T012, T013 → T014
```

- T002 needs `Tone` (T001); T003 needs `is_vowel`/`has_vowel_mark` (T002).
- T004/T005 are pure test-data tasks and can be written any time before T006 (they edit the same file, so in practice one after the other, but neither depends on the other's content).
- US3 and US4 both depend only on T006. They touch different code (`engine.rs` vs `telex.rs`) but the same test file.
- T014 runs last.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T001 ∥ T004 → T005 | Production module vs test data (T004 and T005 share a file, so they are sequential with each other) |
| T007 ∥ T009 (authoring) | Test data only; merge carefully, same file |
| T011 ∥ T012 ∥ T013 | Different files |

### Parallel Example: MVP

```text
Task: "T004 TONE_KEYS table in tests/telex_table.rs"
Task: "T005 PLACEMENT table in tests/telex_table.rs"   # same file: write sequentially, think in parallel
# then
Task: "T006 Wire tones into the engine"
```

## Implementation Strategy

### MVP first (US1 + US2)

1. T001–T003: render table + placement rules, all unit-tested and not yet used.
2. T004–T006: lowercase tones in the engine. **Stop and validate** with `tieengs → tiếng` in the CLI.
3. Commit.

### Incremental delivery

1. + US3 (T007–T008): change and remove tones → commit.
2. + US4 (T009–T010): uppercase → commit.
3. Polish (T011–T014) → PR for `002-telex-tone-marks`.

### Suggested commits

`feat(core): tone rendering and placement rules` (T001–T003) · `feat(core): telex tone keys (US1, US2)` (T004–T006) ·
`feat(core): change and remove tones (US3)` (T007–T008) · `feat(core): tone key case handling (US4)` (T009–T010) ·
`chore: tone property, bench, docs, gates` (T011–T014)

## Notes

- Total: **14 tasks**, within the budget.
- Do not build the "which vowel group" setting (roadmap 012), old-style placement (009), cancel (003) or restore (004).
- Real-word examples are test data: walk each one through the data-model rules before adding it.
