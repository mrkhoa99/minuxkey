# 016 — Engine options on macOS

Spec: [specs/016-engine-options](../../specs/016-engine-options/spec.md)

## Step 1: specify (2026-12-07)

- The roadmap's 016 ("more settings": shortcut, restore, strict/free, underline, split-vowel
  tone, settings on Windows and Linux) was too big for one feature (~15 tasks). The maintainer
  chose **016 = the three engine options, in the core, the CLI and the macOS Settings window**.
  Settings on Windows and Linux and the on/off shortcut became **020**, added at the end of the
  roadmap rather than renumbering, because 018 was already in flight. The composing-underline
  option was dropped: 017 (type without underline) is the real answer to that need.
- **`/speckit-specify`**: restore on/off (P1), strict placement (P2), split-vowel tone target
  first/last/plain (P3). The "today" columns of the tables were run through the CLI first, so
  they are real output, not guesses.

## Step 2: plan, and two corrections from reading the engine (2026-12-07)

- **The split-vowel option does nothing while restore is on.** No Vietnamese syllable has two
  vowel groups, so the engine restores such a word at the very key that splits its vowels,
  before the tone could move. The spec first said the option "changes what you see while
  typing"; it doesn't. The Settings window says "Only when Restore is off."
- **Backspace** was over-promised ("as if never typed"); it removes the last character shown,
  as in 003.
- Design: restore already existed (`Config::restore`, 004); strict placement = only the
  "adjacent" candidate in `marks::apply` (001's rule); last group changes only which group
  `tone_position` uses; plain letter **replays** the word's typed keys with tone keys as letters
  once its vowels split.
- **`/speckit-analyze`** found three medium issues, fixed before implementing: the VNI case of
  plain letter (a tone digit that becomes a digit makes the rest of the word literal, as in 008),
  SC-001's "unchanged tests" vs. editing the tests' `Config` literals, and a helper function no
  task named.

## Step 3: implement (2026-12-07)

Tests first, story by story (`tests/options_table.rs`: 11 test functions, ~120 checks over the
three options, both methods):

- **T001 `Config::DEFAULT`**. Adding fields broke every `Config { … }` literal in the tests
  that listed all fields, and those were `const` items where `Config::default()` can't be called.
  A `const DEFAULT` plus struct update syntax (`..Config::DEFAULT`) fixed it for good; the same
  trick was needed for the frontend's `Settings` (`Settings::DEFAULT`) when the Linux tests broke.
- **US1 (restore)**: the table passed at once (the engine had it since 004); the Settings window
  got bigger and a checkbox.
- **US2 (strict)**: one early `return` in `marks::apply`. The whole table, VNI and uppercase
  included, passed on the first run.
- **US3 (split vowels)**: `vowel_group(letters, target)` and `has_split_vowels`; the replay for
  plain letter. Two test rows of mine were wrong, not the code: `hotoas` repeats an `o` (free
  circumflex makes it `hốta`), and `z` with no tone is already a plain letter.
- **The property tests found a real bug** (T013). With restore on, the three targets must give
  the same output, and proptest found `u16y` in VNI: `u1` → `ú`, the `6` has nothing to change so
  the word becomes literal (never restored), then `y` split the vowels and "last group" moved the
  tone the user already saw (`u6ý`). Fix: a literal word chooses the tone's group among the
  letters it had when it became literal. The first fix froze the whole word, and proptest found a
  second case (`u1Y6`, old style): the frozen word no longer saw the digit after the vowels,
  which changes where the tone sits *inside* the group. So the group choice and the placement
  inside it became two functions. Both inputs stay in `properties.proptest-regressions` and are
  re-run first every time; 50,000 random cases per property pass.
- **Benchmark**: the new case (strict, plain letter, restore off, words that split) takes
  ~3.5 µs for 106 keys, about 33 ns per key, far below the 1 ms budget, replay included.
- CLI `--placement` and `--split-tone`; three `NSUserDefaults` keys on macOS; Windows and Linux
  unchanged (their test literals only).

## Step 4: device test (2026-12-08)

- S1–S8 passed on the Mac with a source build of `main` after #26 merged. One wording fix:
  `defaults read` also lists `NSStatusItem VisibleCC Item-0`, which macOS writes for any app
  with a menu-bar icon; S7 now says so.
- Setup snag: `cargo` wasn't found in zsh because rustup's PATH line was only in `~/.profile`,
  which zsh doesn't read; added `. "$HOME/.cargo/env"` to `~/.zshrc`.

## Step 5: a second bug found by the property test on CI (2026-12-08)

- `test (Windows)` failed on #27 after a docs-only push: CI runs the property tests with 10,000
  fresh random inputs each time, and this run found `eEJeA` (Telex, restore on) giving `eẹA`
  with the first group but `ẹeA` with the last group. The rule "with restore on, the target
  changes nothing" caught it.
- Cause: step 3's fix (`literal_from`) chose the group among the letters typed before the word
  became literal, but also cut the group there: in `eeA` made literal after the first `e`, the
  group was `e` instead of `eeA`. Fix: `placement::whole_group` grows the chosen group to the end
  of its vowels in the whole word. The 016 row `basaaani` had recorded the cut-off result
  (`báaani`); it is now `baaáni`, the same as the first group.
- The failing seed is saved in `properties.proptest-regressions`, so every run tries it first;
  a run of a million cases (`PROPTEST_CASES=1000000 cargo test --release …`) found nothing else.
- **Rust: iterator adapters**: `letters.iter().skip(n).take_while(|l| l.is_vowel()).count()`
  counts the vowels right after index `n`: `skip` jumps ahead, `take_while` stops at the first
  item that fails the test, `count` consumes what's left. Nothing is allocated.

## Rust concepts in this feature

- **`const` items**: `pub const DEFAULT: Config = Config { … };` is a value known at compile
  time. It can be used inside other `const`s, where calling `Config::default()` isn't allowed
  (trait methods aren't `const`). Even a field of a `const` works in a `const`:
  `Settings::DEFAULT` takes `Config::DEFAULT.method`.
- **Struct update syntax**: `Config { restore: false, ..Config::DEFAULT }` sets one field and
  takes the rest from another value, so the line keeps compiling when fields are added.
- **`#[derive(Default)]` on an enum** needs `#[default]` on one variant: that's what
  `MarkPlacement::default()` returns.
- **`Option::map_or(default, f)`**: `default` for `None`, `f(value)` for `Some(value)`; strict
  placement is `adjacent.map_or(MarkOutcome::NotMark, |target| target.try_apply(letters))`.
- **Replacing `self`**: `*self = fresh;` writes a whole new value through `&mut self`; the old
  fields are dropped. The plain-letter replay builds a fresh engine and takes its state.
- **`self` by value on a `Copy` type**: `Settings::with_engine_options(self, …)` takes a copy
  and returns a changed one, so calls chain: `Settings::from_saved(…).with_engine_options(…)`.
- **`#[cfg(test)]` on a function**: `tone_position` is now compiled only for the unit tests
  that still use it.
- **Property testing pays off**: hand-written tables only check cases you think of;
  `proptest` checks a rule ("restore on ⇒ the target never shows") on thousands of random
  inputs and shrinks a failure to the smallest one (`u16y`).
