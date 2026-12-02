# Research: Restore English Words

## R1 — Remember the keys, rebuild them on Backspace

- **Decision**: `Engine.keys: Vec<char>`, every letter key pushed as typed (case kept). It's
  cleared by `reset()`. On Backspace, after 003's `letters.pop()`, the record is **rebuilt** from
  what is shown: each letter's canonical keys (`Letter::keys()`: `ơ` → `ow`, `â` → `aa`, `đ` → `dd`,
  `ă` → `aw`), then the tone key (`s f r x j`) at the end.
- **Rationale**: FR-007 asks for "keys that would type the remaining word". After Backspace there
  is no exact mapping from typed keys to shown letters (`tieex⌫`: which of the 5 keys made the `ễ`?),
  but the canonical spelling always retypes the same letters under the 001/002 rules, including `ươ`
  (`uwow`: `u w` → `ư`, `o w` → `ơ`). One rule covers every mode: in a restored word all letters are
  plain, so the canonical keys are just the letters.
- **Alternatives considered**: (a) Store, per letter, the keys that made it. More state on every
  letter for one Backspace case; rejected. (b) Pop the last key on Backspace. Wrong whenever one
  shown letter came from two keys (`đ`).
- **Rust concept**: building a `Vec<char>` with `extend` from an iterator; `char::to_ascii_uppercase`.

## R2 — `Mode` enum replaces `literal: bool`

- **Decision**: `enum Mode { Normal, Cancelled, Restored }` with `#[default] Normal`.
  `Cancelled` and `Restored` both mean "literal" (003 FR-003); only `Normal` words are checked for
  restore (FR-010, clarification Q1 = B).
- **Rationale**: 004 needs to know *why* a word is literal. A second `bool` (`literal`,
  `restored`) would allow the meaningless state `restored && !literal`. Three named states make
  illegal states unrepresentable, and `match` forces every caller to decide.
- **Alternatives considered**: two `bool`s; rejected for the reason above.
- **Rust concept**: "make illegal states unrepresentable"; `#[derive(Default)]` on an enum with a
  `#[default]` variant; `matches!(self.mode, Mode::Cancelled | Mode::Restored)`.

## R3 — Spelling rules: what is a valid syllable

- **Decision**: a syllable is `initial? + nucleus + final?` plus a tone, where:
  - **initials**: `b c ch d đ g gh gi h k kh l m n ng ngh nh p ph qu r s t th tr v x` (27, incl. none);
  - **finals**: `c ch m n ng nh p t`;
  - **nuclei**: the vowel combinations of Vietnamese, each flagged *open* (may end the syllable)
    and/or *closed* (may take a final). Full table in [data-model.md](data-model.md#nuclei);
  - **tone rule**: with a stop final (`c ch p t`), only sắc or nặng (FR-004). A stop final with no
    tone is invalid at the end of a word (`kêp` → `keep`).
- **Sources**: the nucleus list follows the rhyme tables of Vietnamese orthography (Wikipedia,
  "Vietnamese phonology", *Rhymes*; "Vietnamese alphabet") and the vowel-sequence table of
  UniKey's open-source engine (`ukengine`). The implementation task cross-checks the final table
  against both and records any difference in the journey.
- **Not checked** (spec assumption): `c`/`k`, `g`/`gh`, `ng`/`ngh` before front vowels; which
  finals go with which vowels (`ach` vs `ăch`); `i`/`y` and `iê`/`yê` position rules. Each is a
  small table later if real false negatives show up.
- **Rationale**: Enough to catch English words (letters `f j w z`, clusters `cl st br`, finals
  `s d k l x`, vowel pairs `ae ea ou`), and simple enough to read in one screen.
- **Rust concept**: `&'static [&'static str]` tables; `'static` is the lifetime of data compiled
  into the program, which lives for the whole run, so references to it never dangle.

## R4 — Two checks: "could still be valid" and "is valid"

- **Decision**: `spelling.rs` exports two functions:
  - `could_become_valid(letters) -> bool`, called after each letter key in `Normal` mode. The tone
    is **ignored** (a later tone key can change it: `tẽt` → `tét`). The last letter may still get a
    mark from the next key (001 rules are adjacent-only), so the check also tries the mark variants
    of the tail: `e` → `ê`; `a` → `â`, `ă`; `o` → `ô`, `ơ`; `u` → `ư`; `d` → `đ`; `uo` → `ươ`.
    A variant passes if it is a prefix of some valid syllable.
  - `is_valid_syllable(letters, tone) -> bool`, called when the word ends: a complete parse plus
    the tone rule.
- **Rationale**: Restoring as soon as a word is hopeless (spec FR-002) is what makes `class` and
  `fix` work: by the time `s` or `x` arrives, the word is already literal. The word-end check catches
  words that were only incomplete (`kêp`, `tẽt`).
- **Prefix rule** (data-model has the algorithm): a variant `L` passes if some split `L = I·V·F`
  exists with `I` an initial (or, when nothing follows, a prefix of one: `n` → `ng`, `q` → `qu`),
  and either `F` is empty and `V` is a prefix of a nucleus, or `V` is a *closed* nucleus and `F` is
  a prefix of a final (`n` → `ng`/`nh`, `c` → `ch`).
- **Free placement (roadmap 007)** will let marks reach earlier letters (`tien` + `e` → `tiên`).
  Then the variant set must include earlier letters. The check takes the letters only, so 007
  changes the variant generation, not the tables.
- **Alternatives considered**: only checking at the end of the word. Rejected: `class` would become
  `clá` → cancel → `clas`, a `Cancelled` word, which is never restored (Q1 = B).
- **Rust concept**: `str::strip_prefix` → `Option<&str>`; `Iterator::any`; small helper `fn`s instead
  of one large function.

## R5 — Where restore happens in `process_key`

```text
key == BACKSPACE   → 003 Backspace; then keys = canonical(letters, tone)                (R1)
non-letter         → word = if should_restore_at_end() { keys } else { preedit }; reset
letter             → keys.push(key)
  mode is literal  → push plain letter
  else             → 003 rules (mark / cancel → Cancelled / tone / plain)
                     if restore on && mode == Normal && has vowel && !could_become_valid(letters)
                        → letters = keys as plain letters; tone = None; mode = Restored
```

`should_restore_at_end()` = restore on, `mode == Normal`, has a vowel, more than one letter
(FR-005), and `!is_valid_syllable(letters, tone)`.

- **Rationale**: The restore while typing reuses the literal path from 003, so later keys need no
  new code. `KeyOutcome` stays the same.

## R6 — Configuration

- **Decision**: `pub struct Config { pub restore: bool }` with a hand-written `Default`
  (`restore: true`); `Engine::with_config(Config)`; `transform_text_with(keys, Config)`.
  `Engine::new()` = `with_config(Config::default())`; `transform_text(keys)` = with default.
- **Rationale**: Constitution I: "configuration is passed into the core as plain data". A struct
  (not a `bool` parameter) is where VNI (008), old-style tones (009) and the settings of 010 and 014 will go.
  Callers write `Config { restore: false, ..Config::default() }`, which keeps compiling when fields
  are added.
- **Alternatives considered**: (a) `#[non_exhaustive]` + builder methods: more API for one field.
  (b) A setter `set_restore`. The config is fixed for a text field's engine; a frontend that changes
  settings creates a new engine.
- **Rust concept**: the `Default` trait, struct update syntax `..Config::default()`, `Copy` structs.

## R7 — CLI flag

- **Decision**: `minuxkey-cli [--no-restore]`, parsed with `std::env::args().skip(1)`. `--help`
  prints usage to stdout (exit 0). Any other argument prints usage to stderr (exit 2).
- **Rationale**: One flag doesn't justify a parser dependency (constitution IV: every dependency must
  be justified). Exit code 2 for usage errors is the Unix convention.
- **Rust concept**: `std::env::args()` iterator, `match` on `&str` via `as_str()`.

## R8 — Testing

- The 001–003 tables call a helper `telex_only(keys)` = `transform_text_with(keys, Config { restore:
  false, .. })`; their expectations stay byte-for-byte the same (SC-004).
- `RESTORE` (≥ 40, SC-002): every spec acceptance scenario and edge case, including Backspace
  (`tieex\u{8}t` → `tixt`), case (`FiX`, `TEXT`), cancels (`hass`, `boss`, `bosss`), no-vowel and
  single-vowel words, split vowels.
- `ENGLISH_NATURAL` (SC-001): the 15 words, each mapped to itself.
- `VIETNAMESE_WORDS` (SC-003, ≥ 200 pairs `telex → vietnamese`), checked with restore on, plus every
  001–003 table row whose expected output is a valid syllable, also run with restore on.
- Properties: the existing ones run with restore on (default) and off. New: for any letters-only word,
  the restore-on output equals the restore-off output **or** the typed keys (SC-005, "a restored word
  is always exactly its typed keys").
- `spelling.rs` unit tests: each table entry parses; a list of prefixes that must pass
  (`ti`, `tie`, `nguo`, `q`, `ngh`, `kêp`); a list that must fail (`cl`+vowel, `ae`, `ađ`, `fi`).
