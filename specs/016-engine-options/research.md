# Research: Engine Options on macOS

Sources: `minuxkey-core` (`engine.rs`, `marks.rs`, `placement.rs`, `spelling.rs`), the
frontend settings (`minuxkey-frontend/src/settings.rs`), the macOS preferences and Settings
window (`minuxkey-macos/src/imk/preferences.rs`, `settings_window.rs`), the CLI, and the spec's
"today" columns run through the CLI on 2026-12-07. Items marked **verify** are confirmed by the
tests written first in implementation.

## R1. Where the options live: three fields of `Config`

- **Decision**: add two enums to the core's public API and two fields to `Config`:
  `MarkPlacement { Free (default), Strict }` and `SplitToneTarget { FirstGroup (default),
  LastGroup, PlainLetter }`. `restore: bool` already exists (004). `Config::default()` keeps
  today's behavior.
- **Rationale**: the constitution (I) passes configuration into the core as plain data;
  `Config` already carries `restore`, `method` and `tone_style` the same way, and every frontend
  builds a `Config` from its settings. Enums (not `bool`s) for the new options: they read at the
  call site (`MarkPlacement::Strict`) and a three-way choice can't be a `bool` anyway.
- **Alternatives**: a `bool` `strict_placement` (asymmetric with the three-way option, and
  `true`/`false` hide what they mean); a separate options struct (one more type to thread
  through for no gain).

## R2. `Config::DEFAULT`, a `const`

- **Finding**: the test tables build `Config` in `const` items with every field spelled out
  (`TELEX_ONLY`, `VNI_ONLY`, …), and `Config::default()` can't be used there (trait methods
  aren't `const`). Adding fields breaks every such literal.
- **Decision**: add `pub const DEFAULT: Config` on `Config` and have `Default::default()` return
  it; the test constants become `Config { restore: false, ..Config::DEFAULT }`, so future fields
  don't touch them again.
- **Rationale**: one source of truth for the defaults that works in `const` context; struct
  update syntax (`..`) already appears in the code base. A good newcomer concept for the journey.

## R3. Strict placement: only the adjacent candidate

- **Finding**: `marks::apply` builds an ordered candidate list: the adjacent target (001 rules,
  including the `u o` pair and the `qu` exception), then free targets (007), keeps the first that
  leaves a possibly-valid word, and falls back to the adjacent target.
- **Decision**: `apply` takes the placement; with `Strict` it tries only the adjacent target
  (`adjacent.map_or(NotMark, |t| t.try_apply(letters))`), with no validity filtering, exactly 001's
  behavior. VNI's "circumflex reaches any `a e o`" and Telex's free circumflex before a tone are
  free-placement features and are skipped too. `normalize_uo_horn` (007's `uơ`/`ươ` by what
  follows) runs in both modes: it's a spelling fix, not placement (spec Assumptions).
- **Check by reading** (verify in tests): strict `dduongw` → `w` has no adjacent target → plain
  letter → word hopeless → restored → `dduongw`; `did` → `did`; `xuaw` → `xuă` → not a complete
  syllable at the space → `xuaw`; VNI `dung9` → the digit stays (`Mode::Digit`) → `dung9`;
  `mua7` → `mua7`; `d9ung`, `tieengs`, `thuowr`, `dduowngf` as today.
- **Alternatives**: keep the validity filter on the adjacent target (not what 001 did, and a
  filtered-out adjacent mark would then fall back to itself anyway).

## R4. Last vowel group: one function, used only for the tone

- **Finding**: `placement::first_vowel_group` is used by `tone_position` (where the tone shows),
  `has_vowel`, `free_targets` (which letters marks may reach) and `normalize_uo_horn`. 002 marked
  it as the "single choke point" for this setting.
- **Decision**: add `placement::vowel_group(letters, target)` returning the first or last run of
  vowels; only `tone_position` (and through it `preedit` and `canonical_keys`) takes the target.
  Marks keep using the first group: the option is about the **tone** (spec US3). The `qu`/`gi`
  rule applies only to a group starting at index 1, i.e. the first.
- **Rationale**: the tone is stored on the word, not on a letter (002), and placed at render
  time, so "last group" needs no state: when a later group appears (`bans` + `i`), the tone moves
  there by itself (`baní`).

## R5. Plain letter: replay the word once its vowels split

- **Problem**: the tone is a word property, not a character, so "show the tone key at the place
  it was typed" (spec US3 #3) needs to know where it was typed; and later tone keys must become
  letters too.
- **Decision**: a per-word flag `tone_keys_literal` in the engine. After each key in a `Normal`
  word (after the restore check), if the target is `PlainLetter`, the flag is off and the word's
  vowels are split, the engine sets the flag and **replays the word's typed keys** through a fresh
  engine with the flag on: there, a tone key (Telex `s f r x j z`, VNI `0`–`5`) is a plain
  character. In VNI that digit makes the word `Mode::Digit`, as any digit with nothing to change
  (008): the rest of the word is typed as is, so a later mark digit stays a digit too
  (`minu1` + `6` → `minu16`). That is 008's rule for stray digits, kept on purpose. The
  replay gives the tone keys back at their typed places (`bans` + `i` → `bansi`). The flag lasts
  until the word ends.
- **Rationale**: the engine already keeps the typed keys (004) and is deterministic, so a replay
  is the simplest correct way to "re-type the word with different rules"; it happens at most once
  per word and costs one pass over ≤ ~20 keys (well under SC-005's 1 ms, checked by the
  benchmark). Backspace keeps working as in 003: the letters now include the tone keys, and
  `canonical_keys` rebuilds the keys from them.
- **Where**: `placement::has_split_vowels(letters)` (two or more vowel runs) next to
  `vowel_group`, unit-tested with it.
- **Alternatives**: remember the index where the tone key was typed and render it there (breaks
  with several tone keys, cancels and Backspace); a new literal `Mode` for Telex (it would also
  stop letter marks such as `dd` → `đ`, which Telex plain-letter words still get).

## R5b. A literal word keeps its tone's group (found while implementing)

- **Finding** (property test `with_restore_on_the_split_tone_target_changes_nothing`, minimal
  input VNI `u16y`): after a cancel (003) or a digit with nothing to change (008) a word is
  *literal*: later keys are added as typed and the word is never restored, "keep what is shown".
  But letters typed after that can split the vowels (`ú6` + `y`), and "last group" then moved a
  tone the user already saw: `u6ý`, even with restore on.
- **Decision**: the engine remembers how many letters the word had when it became literal
  (`literal_from`); with "last group" the tone's group is chosen among those letters only. Where
  the tone sits *inside* the group is still decided on the whole word (a second failing input,
  `u1Y6` old style, showed that freezing the whole word also hid the digit from rule 5, "a final
  consonant follows"). So `placement::tone_position_in(letters, group, style)` places the tone in
  a given group, and `Engine::tone_index` chooses the group. "First group" never moves to later
  letters, so the default is untouched; "plain letter" only replays `Normal` words.
- **Check**: both inputs are kept in `tests/properties.proptest-regressions` and re-run first on
  every test run; 50,000 cases per property pass; `options_table.rs` has the `u16y` row.

## R6. The options only matter with restore off (and that is correct)

- **Finding**: with restore on, `restore_if_hopeless` runs after every key; a word whose vowels
  split can't become a Vietnamese syllable (`spelling::could_become_valid` is false: one vowel
  group per syllable), so it is restored to its keys *at the key that splits it*, before the
  split-vowel rule could show. So the split-vowel target has no visible effect with restore on.
  The spec was corrected (US3, FR-004).
- **Decision**: no engine special case. The Settings window says "only when restore is off"
  next to the option rather than disabling it (simpler window: no state between controls).
  **verify**: a test with restore on shows identical output for all three targets.

## R7. Frontend settings: three more names, two platforms untouched

- **Decision**: `minuxkey_frontend::settings::Settings` gains `restore`, `placement`,
  `split_tone`. `from_saved(method, tone_style)` stays as it is (Windows and Linux call it and
  get the defaults, spec FR-009); a new `with_engine_options(self, restore, placement,
  split_tone)` reads the three saved strings (`on`/`off`, `free`/`strict`,
  `first`/`last`/`plain`), unknown or missing → that option's default. Name functions
  (`restore_name`, `placement_name`, `split_tone_name`) as for method and tone style; `config()`
  carries all five.
- **macOS**: three `NSUserDefaults` keys next to the existing two: `restore`, `markPlacement`,
  `splitTone`; three setters like `set_method`. The Settings window grows: a checkbox for
  restore, two radios for placement, three radios for the split-vowel target, each with an
  example, and the "only when restore is off" note (contracts/settings-ui.md).
- **Alternatives**: one `from_saved` taking all five (changes Windows and Linux for nothing
  now; 020 will extend them).

## R8. CLI flags

- **Decision**: `--placement free|strict` and `--split-tone first|last|plain`, parsed like
  `--method`/`--tone-style` (unknown → error + usage, exit 2); `--no-restore` unchanged.
  Help text with one example each (contracts/cli.md).

## R9. Tests (constitution II)

- New table file `crates/minuxkey-core/tests/options_table.rs`: the spec's three tables (both
  methods), the restore-on no-effect check, Backspace and cancel under each option, uppercase;
  ≥ 30 cases (SC-002). Written first, failing.
- Unit tests next to the code: `vowel_group` (first/last, `qu`/`gi`), strict `marks::apply`.
- `properties.rs`: the existing properties (never panics, NFC, at most one tone, Backspace
  empties the word) run over all placements and targets too.
- Frontend: saved-name round trips and fallbacks for the three options.
- Benchmark: one extra case with `Strict` + `PlainLetter` + restore off, to watch the replay
  (SC-005).
- macOS window: manual rows in `docs/macos/manual-test.md` (constitution II, frontends).

## R10. Privacy

Only the three choices are stored, as names, next to the existing two; no typed text, no
logging, no network (constitution IV). No `unsafe` beyond the existing `NSUserDefaults` and
AppKit calls in the macOS crate (each with its `// SAFETY:` comment).
