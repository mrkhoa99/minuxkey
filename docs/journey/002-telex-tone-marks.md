# 002 — Telex tone marks

**Branch:** `002-telex-tone-marks` · **Spec:** [specs/002-telex-tone-marks/spec.md](../../specs/002-telex-tone-marks/spec.md)

## Step 1 — `/speckit-specify` (2026-12-01)

Started from `main` after PR #1 (feature 001) was merged.

Prompt used:

> Telex tone marks: as a user typing a single Vietnamese word with Telex, I can add one of the
> five tones with the keys s (sắc), f (huyền), r (hỏi), x (ngã), j (nặng), and remove the tone
> with z. The tone is placed on the correct vowel of the syllable using the new-style placement
> rules (e.g. tieengs → tiếng, hoaf → hoà, quaas → quấn style). Tones combine with the letter
> marks from feature 001 (dduowcj → được) and keep the case behavior of 001. Typing a tone key
> when the word has no vowel leaves it as a plain letter. Old-style placement, backspace/undo,
> repeated-key cancel (ss → s), and English-word restore are out of scope. Try it with the
> existing command-line demo.

What Spec Kit produced:
- 4 user stories: P1 add a tone, P1 correct placement, P2 change/remove a tone, P3 uppercase + demo.
- **Six ordered placement rules** (`qu`/`gi`, marked vowel, single vowel, new-style `oa oe uy`,
  final consonant → last vowel, open syllable → first or middle vowel), each with real words.
- 12 functional requirements and 5 success criteria. SC-003 requires every 001 test to still pass.
- **No clarification questions**: the prompt already fixed the key decisions.

Lessons:
- **A detailed prompt means fewer questions.** Compared with 001, this prompt stated the scope
  boundaries (old style, backspace, restore) up front, so Spec Kit had nothing critical left to ask.
- **Check the examples in a spec by hand.** The first draft had an edge-case example (`tois` + `n`
  → `tón`) that the spec's own rules contradict (they give `toín`), and a "tone-early" example
  that would actually type a plain extra `s`. Both were caught during the quality checklist
  pass. Examples in a spec become test cases, so they must be right.
- **The key modeling decision appears already in the spec:** the tone belongs to the *word*, and
  the placement rules decide which vowel shows it. That is why the tone can move as you type.

## Step 2 — `/speckit-clarify` (2026-12-01)

Ran the optional clarify step to challenge the defaults `/speckit-specify` had chosen.
2 questions were asked, one at a time, each with a recommended option:

| Question | Answer |
|---|---|
| Same tone key twice (`ass`)? | **A**: plain letter, tone kept (`ás`). Unikey-style cancel (`as`) comes in 003 together with `aaa` → `aa` |
| Vowels split by consonants (`case`)? | **A**: only the first vowel group can carry the tone (`cáe`). **Should become a setting later**, added to roadmap item 010 |

Lessons:
- `/speckit-specify` makes reasonable guesses and writes them down. `/speckit-clarify` is where you
  argue with them. Q2 found a real gap: the placement rules never said what a "vowel group" is.
- "Decide now, make it configurable later" is a valid answer. Record the deferred option on the
  roadmap so it isn't lost, and keep the code shaped so the choice lives in one place.

## Step 3 — `/speckit-plan` (2026-12-01)

Generated: [plan.md](../../specs/002-telex-tone-marks/plan.md),
[research.md](../../specs/002-telex-tone-marks/research.md),
[data-model.md](../../specs/002-telex-tone-marks/data-model.md),
[contracts/core-api.md](../../specs/002-telex-tone-marks/contracts/core-api.md),
[quickstart.md](../../specs/002-telex-tone-marks/quickstart.md).

Key decisions:
- **Tone stored once per word** (`Engine.tone`), and its position recomputed at render time.
  "Tone moves while typing" and "at most one tone" are then true by construction (research R1).
- Two new private modules: `tone.rs` covers what a toned vowel looks like (12 × 6 table), and
  `placement.rs` covers where the tone goes (the six rules as pure functions).
- `first_vowel_group()` is the **single choke point** for the future "which vowel group"
  setting from clarification Q2.
- **No public API change.** The 001 contract and the CLI stay as they are; only behavior grows.
- Constitution Check: the same two deferrals as 001 (restore → 004, CI). No new ones.

Rust concepts this feature will teach: "make illegal states unrepresentable", fixed-size
arrays `[char; 6]`, methods on enums, `Range<usize>`, `iter().position()` / `rposition()`,
`matches!`, `#[default]` on enum variants, and NFD decomposition in tests.

Caught while checking the quickstart examples by hand: clarification Q2 used `case` as its
"vowels split by consonants" example, but the `s` is absorbed as a tone key, so the letters are
`c a e` and the vowels are adjacent. The output `cáe` was right; the reasoning was wrong. The spec
and data model now use `bans` + `a` → `bána`, which really is split. **Walk every example
through the rules before it becomes a test.**

## Step 4 — `/speckit-tasks` (2026-12-01)

[tasks.md](../../specs/002-telex-tone-marks/tasks.md): **14 tasks**, with no Setup phase because
001 built the workspace.

| Phase | Tasks |
|---|---|
| Foundational (tone render table, Letter helpers, placement rules) | T001–T003 |
| US1 + US2 tones placed correctly 🎯 MVP | T004–T006 |
| US3 change/remove | T007–T008 |
| US4 uppercase + CLI | T009–T010 |
| Polish (property, bench, docs, gates) | T011–T014 |

Found while generating tasks:
- **A 001 test would break.** The property "output chars come from input or the 14 marked
  letters" becomes false the moment tones exist, so T006 must widen it. When a feature
  legitimately changes an invariant, the task that changes the code also changes the test.
- **Rule 5 almost never applies to real words.** An unmarked two-vowel group before a final
  consonant is nearly always `oa`/`oe`/`uy`, which rule 4 handles first. So rule 5's test cases
  are synthetic (`cuinf → cuìn`). The rule still matters for junk input.
- Every example in the tables was walked through the rules by hand before it was written down.

## Step 5 — `/speckit-analyze` (2026-12-01)

Result: **0 CRITICAL**, 1 HIGH, 2 MEDIUM, 3 LOW, with 100% coverage (18 requirements, 14 tasks).
That's fewer findings than 001 (1 CRITICAL, 2 HIGH), largely because the examples were checked
by hand during planning. We fixed the top 5:

| ID | Issue | Fix |
|---|---|---|
| C1 (HIGH) | `expect(dead_code)` on `Letter::to_char_with` would itself fail clippy: T002 makes it live via `to_char` | Dead-code note now lists exactly which items get `expect` |
| I1 | Spec named the wrong rule for `toàn`, `hoàng`, `quyết`, `ngoài`, `xoáy`, `khuỷu` (outputs right, labels wrong) | Rules 4–6 rewritten; rules 5 and 6 (3 vowels) say that only non-words reach them |
| I2 | SC-002 demanded "real words" for every rule, but rule 5 has none | SC-002 allows synthetic entries for rules that only non-words reach |
| I3 | Plan/quickstart named one `TONES` table; tasks use four | Names aligned |
| I4 | T004/T005 marked parallel `[P]` but edit the same file | `[P]` removed |

Lesson: **the C1-style lint trap appeared again** (001 had C1/C2 for `unwrap` and `missing_docs`).
Lint suppressions that *expect* a warning are precise but strict. Analysis now checks them as a habit.

## Step 6 — `/speckit-implement` T001–T003: tone rendering and placement rules (2026-12-01)

| Task | Red | Green |
|---|---|---|
| T001 `tone.rs` | Written with its tests in one go | 4 tests. All **120 toned characters** checked |
| T002 `Letter` helpers | Compile error: `Tone` not found | 3 new tests; 001 tests unchanged |
| T003 `placement.rs` | Stub returning `None`: 9 of 10 tests failed | 10 tests, one per rule plus edge cases, passing on the first implementation |

Checks: 32 unit tests, every 001 table/property/CLI/doc test still passes, and clippy and deny are clean.
The engine output is unchanged, since nothing is wired in yet (T006).

Things worth noticing:
- **Test oracle vs. copy.** Testing the 120-character table by comparing it to a second copy of
  the same table would prove nothing. Instead each character is decomposed (NFD) and compared
  with vowel + combining tone mark, built a different way. Good tests use an *independent*
  source of truth.
- **A compile error counts as "red".** In Rust, a test that uses a method that doesn't exist yet
  fails to compile, which is the first failing state.
- **The analyze fix C1 was right.** `to_char_with` is live from T002 (via `to_char`) and has no
  `expect(dead_code)`; `is_vowel`/`has_vowel_mark` are only used by `placement` and do. Clippy is clean.
- **The six rules fit in one `match` on the slice's shape** (`[_]`, `[first, second, ..] if …`,
  `_ if has_final_consonant`, `[_, _]`, `_`). The order of the arms *is* the order of the rules.

Rust concepts: fixed-size arrays `[char; 6]` and indexing, `#[default]` on an enum variant,
`matches!`, `?` on `Option`, `iter().position()` / `rposition()`, `map_or`, `Range<usize>`
(not `Copy`, hence `.clone()`), slice patterns with match guards, and `use crate::tone::{self, Tone}`.

## Step 7 — `/speckit-implement` T004–T006: tones in the engine, the MVP (2026-12-01)

1. 🔴 **T004** `TONE_KEYS` (29 cases) and **T005** `PLACEMENT` (45 cases) failed: `bas` stayed `bas`.
2. 🟢 **T006**: `Engine` got a `tone` field. A tone key is absorbed when the word has a vowel, and
   `preedit()` renders the letter at `tone_position` with the tone.

```text
$ printf 'tieengs vieetj\ndduowcj nguowif\nhoaf muaf toanf\nquas giaf gif\n' | cargo run -q -p minuxkey-cli
tiếng việt
được người
hoà mùa toàn
quá già gì
```

**The surprise: 5 feature 001 tests broke, and that was correct.** 001 deliberately said "tone keys are
plain letters" (its FR-010), and some tests encoded that temporary rule:

| Test | 001 expected | Now |
|---|---|---|
| table `hocj`, `ddi hocj`, `Ddi Hocj` | `hocj` | `học` |
| CLI contract example | `ngươif` | `người` |
| `"Hello, world!"` pass-through | unchanged | `wỏld` (English, restore is 004) |
| property "no mark keys → unchanged" | `if` unchanged | `ì` |

Each was updated with a comment saying which 001 expectation it supersedes. The pass-through tests now
use input with no Telex keys at all. 002's spec had promised "every 001 test passes **unchanged**"
(SC-003), which was too strong, and neither `/speckit-analyze` nor I caught it earlier. SC-003 is now
reworded to list the superseded expectations.

Lessons:
- **Tests that pin an "out of scope for now" behavior are temporary by nature.** Mark them when you
  write them (here: `// tone keys are plain letters in this feature (FR-010)`), and a later feature
  can find and update them on purpose.
- **"Every old test passes unchanged" is a risky success criterion** whenever a feature changes behavior
  the old feature deliberately left out. Say "every old test passes, except those that encoded X".

Rust concepts: `return` early from a `match`-heavy method, match guards on enum payloads
(`Some(ToneKey::Set(tone)) if has_vowel`), `iter().enumerate()`, `concat!` for long string constants.

## Step 8 — `/speckit-implement` T007–T010: change/remove tones, uppercase (2026-12-01)

| Task | Red | Green |
|---|---|---|
| T007 `CHANGE_REMOVE` (12 cases) | `basz` → `báz` | — |
| T008 full tone-key `match` | — | Each arm is one row of the data-model table |
| T009 `TONE_CASE` (13 cases) + CLI guard | `VIEETJ` → `VIÊTJ`; CLI `DDUOWCJ` → `ĐƯƠCJ` | — |
| T010 case-insensitive `tone_key` | — | One line: `let key = key.to_ascii_lowercase();` |

Checks: all suites pass, 10,000 property cases each, and clippy and deny are clean.

Things worth noticing:
- **The data-model table became the code almost line for line.** The `match` in `process_key` has three
  arms with guards (`if has_vowel && tone != self.tone`, …), and the final `_` arm is "everything else
  is a plain letter". Designing the table in `/speckit-plan` made T008 a transcription.
- **The CLI "guard" test failed first too.** It used `DDUOWCJ`, whose uppercase `J` needed T010. A guard
  test only stays green from the start if its input avoids the feature under construction.
- **T010 repeated 001's T010** (shadowing + `to_ascii_lowercase`). Storing case on the letter, a
  decision made in feature 001, made uppercase almost free in both features.

Rust concepts: match guards that combine conditions (`if has_vowel && tone != self.tone`), comparing enums
with `!=` (needs `PartialEq`), and blocks `{ … }` as match-arm bodies.

## Step 9 — `/speckit-implement` T011–T014: property, benchmark, docs, final gates (2026-12-01)

- **T011**: the new property "at most one tone per word" decomposes the output (NFD) and counts
  tone marks. It passes for 10,000 random inputs (SC-004).
- **T012**: benchmark with toned words: **≈ 12 ns per key** (001: ≈ 9 ns). Placement now runs on every
  letter key; that's still ~80,000× under the 1 ms budget (SC-005).
- **T013**: README "Try it" now shows tones and a tone-key table; roadmap 002 ✅, 003 ⏳.
- **T014**: all gates.

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | ✅ |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ |
| `cargo deny check` | ✅ |
| `cargo test --workspace` | ✅ 53 tests (32 unit, 8 table with 184 cases, 5 property, 5 CLI, 3 doc) |
| `PROPTEST_CASES=10000` | ✅ |
| Quickstart demo | ✅ byte-for-byte match |

**Success criteria:** SC-001 (120 toned vowels) ✅ · SC-002 (99 tone entries ≥ 60) ✅ ·
SC-003 (001 tests pass, except the superseded expectations listed in the spec) ✅ · SC-004 ✅ · SC-005 ✅

## Retrospective: feature 002

| | 001 | 002 |
|---|---|---|
| Spec Kit steps | specify → plan → tasks → analyze → implement | + **clarify** (2 questions) |
| Clarifications | 1 (in specify) | 0 in specify, 2 in clarify |
| Analyze findings | 1 CRITICAL, 2 HIGH | 0 CRITICAL, 1 HIGH |
| Tasks | 15 | 14 |
| Speed | ≈ 9 ns/key | ≈ 12 ns/key |

What went well:
- **Design choices from 001 paid off again.** Storing case on each letter made uppercase a one-line
  change, and storing structure instead of text made tones a new field plus a render step.
- **Tables in the data model became code.** The tone-key table became T008's `match` almost word for word.
- **Checking examples by hand** found wrong examples in the spec, plan and tasks before they became tests.

What surprised us:
- `case` looked like a split-vowel example but isn't (the `s` is absorbed).
- Five 001 tests encoded "tone keys are plain letters" and correctly broke. "Every old test
  passes unchanged" was too strong a success criterion.
- The same lint trap (`expect(dead_code)` on an item that is actually used) was predicted by analyze,
  and its fix held.

Next: feature 003, backspace and repeated-key cancel (`ass` → `as`, `aaa` → `aa`).
Or CI first, to close a constitution exception.
