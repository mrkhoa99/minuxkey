# 004 — Restore English words

**Branch:** `004-restore-english-words` · **Spec:** [specs/004-restore-english-words/spec.md](../../specs/004-restore-english-words/spec.md)

Second step toward the macOS-first release (roadmap 003 → **004** → 005 macOS). Closes the
principle III deferral carried since 001: Telex must not corrupt English words.

## Step 1 — `/speckit-specify` (2026-12-01)

Prompt used: `for 004 Restore English words` (the roadmap row carries the rest: "Restore raw keys
for non-Vietnamese words (`text`, `class`, `fix`)").

What Spec Kit produced: 3 stories (English words come out as typed, Vietnamese is never restored,
restore can be switched off), 11 requirements, 6 success criteria, and 1 clarification:

| Question | Answer |
|---|---|
| After a 003 cancel, should restore still apply when the word ends invalid? | **B**: a cancel means "keep what I see"; a word with a cancel is never restored (`hass` → `has`, `bosss` → `boss`, but `boss` → `bos`) |

Lessons:
- **Walk the keys, again.** Restoring only when the word ends doesn't work for `class`: by then
  the 2nd `s` has cancelled the tone, and (with answer B) a cancelled word is never restored. So the
  word must be restored *as soon as it can't be Vietnamese* (`cla`), before the `s` keys arrive.
- **Restore vs cancel is a real trade-off**, not a detail: Unikey-style (always restore) makes
  `boss` work but makes `has`, `is`, `of` impossible to type. The question put both lists side by side.
- **A switch keeps old tests honest.** With restore off the engine is exactly 001–003, so the old
  tables keep checking the mark/tone rules unchanged instead of being rewritten.

## Step 2 — `/speckit-plan` (2026-12-01)

Generated: [plan.md](../../specs/004-restore-english-words/plan.md),
[research.md](../../specs/004-restore-english-words/research.md),
[data-model.md](../../specs/004-restore-english-words/data-model.md),
[contracts/](../../specs/004-restore-english-words/contracts/),
[quickstart.md](../../specs/004-restore-english-words/quickstart.md).

Key decisions:
- **Two checks.** `could_become_valid` after each key (tone ignored, next-key marks allowed) and
  `is_valid_syllable` when the word ends (tone rule: `c ch p t` finals take only sắc/nặng).
- **Spec correction found while planning**: `tẽt` is not hopeless, because another tone key can
  make it `tét`. So `text` is restored at the space, not at the 4th key. Same result, different
  moment; the spec was fixed.
- **`Mode` enum replaces `literal: bool`**: `Normal`, `Cancelled`, `Restored`.
- **Keys are rebuilt on Backspace** from what is shown (`tĩ` → `tix`), instead of tracking which
  key made which letter.
- **`Config { restore }`** is the first engine setting, passed in as plain data.

## Rust concepts in this feature

- **Making illegal states unrepresentable.** Two `bool`s (`literal`, `restored`) allow four
  combinations, one of them meaningless. An enum with three variants allows exactly the three real
  states, and `match` makes every caller handle each one.
- **`Default` and struct update syntax.** `impl Default for Config` gives `Config::default()`;
  `Config { restore: false, ..Config::default() }` sets one field and takes the rest from the
  default, so the code keeps compiling when fields are added later.
- **`'static` lifetime.** The spelling tables are `&'static [&'static str]`: references to data
  compiled into the program. That data lives for the whole run, so the references can never dangle
  and can be shared freely.
- **`str::strip_prefix`** returns `Option<&str>`: `Some(rest)` if the text starts with the prefix.
  Parsing by peeling prefixes off a `&str` borrows the original text; nothing is copied.
- **`std::env::args`** in the CLI: an iterator over the command-line arguments as `String`s.

## Step 3 — `/speckit-tasks` (2026-12-01)

[tasks.md](../../specs/004-restore-english-words/tasks.md): **12 tasks**. T001–T002 are refactors
with no behavior change (`Mode` enum, inert `Config` + a restore-off helper for the 001–003 tables),
then test-first tasks per story.

New pattern: **old tables move behind a switch instead of being rewritten.** 003 updated 11 old
expectations by hand; here the 001–003 tables run with restore off and stay byte-for-byte the same.

Walking every planned table row by hand caught two wrong examples in the spec: `text⌫` is never
restored (`tẽt` is only incomplete, and `tẽ` after Backspace is valid), and `xoong` in Telex types
`xông` (the real word needs a cancel: `xooong`). Both were fixed before any code existed.

## Step 4 — `/speckit-implement` (2026-12-01)

All 12 tasks done. Changes: a new private module `spelling.rs` (tables + two checks),
`Mode { Normal, Cancelled, Restored }`, a `keys: Vec<char>` record per word, `Config { restore }`,
and `--no-restore` / `--help` in the demo.

**Vowel table cross-check (T004).** Compared with UniKey's `VSeqList` (`ukengine.cpp` in
ibus-unikey, 70 vowel sequences) and `CSeqList` (finals: `c ch m n ng nh p t`, identical to ours).
Differences, kept on purpose:

| Ours | UniKey | Why |
|---|---|---|
| `ă`, `â` need a final | complete on their own | No Vietnamese syllable ends in `ă`/`â`; this is what restores `law` (`lă`). One-letter words are kept anyway (FR-005) |
| `y` takes no final | `y` + final allowed | `uy` + final covers `huynh`; plain `y` + final isn't spelled |
| `oo` (xoong), `oao` (ngoao) | absent | Rare real words; UniKey handles `oo` specially |
| no vowel/final pairing (`VCPairList`) | ~150 allowed pairs | Spec assumption: not needed to catch English words |

UniKey also lists incomplete sequences (`ie`, `uo`, `ươ` typed as `ưo`…) for its own prefix logic.
Ours tries the marks the next key could add instead (`tie` → `tiê`).

**Surprises:**
- **`transform_text` skipped the word-end check** for a word at the very end of the input: it
  committed `preedit()`. Fixed by sharing one `finished_word()` between word end and end of input.
- **Backspace meets restore.** `vieetj⌫` shows `việ`, which isn't a complete syllable (`iê` needs a
  final), so with restore on the demo prints `vieej`. Consistent with the rules, so the 003 CLI
  tests now run with `--no-restore` (they test how Backspace is typed), and a new test pins the
  restore-on output.
- **Proptest found a case-sensitivity gap:** `oRC⌫b` rebuilt the keys as `or` (lowercase tone key),
  then restored `orb`, with an `r` the user never typed. The rebuilt tone key now takes the case of
  the letter that shows the tone (`VIEETJ⌫` → `VIEEJ`), and the property compares letters ignoring
  ASCII case. FR-007 only promises keys that *would type* the remaining word.
- **270 Vietnamese words, zero false restores.** The three failures in the first run were typos
  in the table (`traar` types `trẩ`, which is correctly restored).
- `#[expect(dead_code)]` (not `allow`) kept the inert `Config` field compiling in T002, and errored
  as soon as T005 started reading it, so the attribute couldn't be forgotten.

**Benchmark (SC-006):** restore on ≈ 390 ns per key (56.5 µs for 145 keys), restore off ≈ 14 ns
per key. Restore costs ~27×, almost all of it small `String`s built by the spelling check, and is
still ~2,500× under the 1 ms budget. Not worth optimizing yet.

More Rust from the implementation:
- `impl Iterator<Item = char>` as a return type (`Letter::keys`), `std::iter::once(..).chain(option)`.
- `slice::split_last` instead of `iter().enumerate().last()` (clippy: `last()` walks the whole iterator).
- `bool::then` to turn a condition into an `Option` (collecting all test failures at once).

## Step 5 — code review (2026-12-01)

`/ship` ran a high-effort review of the branch. 7 findings; fixed in this PR:

- **`Quỳnh`, `quýt`, `quỵt` were restored** (a false restore, FR-006). After `qu`, the vowel is `y`,
  and the table didn't let `y` take a final. UniKey allows it. The 270-word table had `quý` but no
  `qu` + `y` + final word. Now `y` is open and closed, and those words are in the tables.
- **The demo crashed on a non-UTF-8 argument**: `std::env::args()` panics on one. Switched to
  `args_os()` and match on `to_str()`, which is `None` for such arguments (usage error, exit 2).
- **`Engine::commit()`** is new: frontends (005) must commit on focus loss with the end-of-word
  restore check. `preedit()` alone would commit `kêp` instead of `keep`.
- **Case after Backspace** (`Ddaw⌫ak` → `DDak`) is now documented in the spec as an edge case.

Not fixed, on purpose:
- **`k` as a final** (`Đắk Lắk`, `Krông Búk`): it would make `bôk` a valid syllable, so `book` and
  `look` would no longer be restored (SC-001). Place names typed with `k` need `--no-restore` for now.
- **`thuở`, `quở`** can't be typed: `uo` + `w` always horns both vowels (an 001 rule). Recorded in
  ROADMAP 007.

More Rust concepts (missed in step 4, flagged by the review):
- **The anonymous lifetime `'_`.** `after_initials(word: &str) -> impl Iterator<Item = &str> + '_`
  returns an iterator that *borrows* `word`: the `&str`s it yields are slices of `word`. `+ '_`
  tells the compiler the iterator can't outlive `word`, so `word` can't be dropped while the
  iterator still points into it. No copy is made.
- **`move` closures.** In `Letter::keys`, `move |key| ...` makes the closure take its own copy of
  `self` (a `Letter` is `Copy`). Without `move`, the closure would borrow `self`, and the returned
  iterator would point at a value that no longer exists when `keys()` returns, which the compiler
  rejects.
- **`OsString` vs `String`.** Command-line arguments are raw OS strings and may not be UTF-8.
  `args()` converts each one and panics if it can't; `args_os()` hands them over as they are.

## Step 6 — second code review (2026-12-01)

6 findings. Fixed:
- **`quở`, `quờ`, `quơ` now type correctly.** After `q`, `uo` + `w` horns only the `o`, as in
  UniKey (the `u` belongs to `qu`). `thuở`/`huơ` still give `thưở`/`hươ`. Restore had made these
  worse (raw keys), so open `ươ` is accepted as a **stopgap** until roadmap 007.
- **Spelling variants now come from the real Telex rule.** `variants()` used to copy the mark
  rules by hand and got `ưo` + `w` wrong. Now it runs `telex::mark_key` on a copy for each mark
  key, so the spelling check can never disagree with typing.
- **`--help | true` panicked** (`println!` panics on a closed stdout). Usage is now written with
  `writeln!`, and a failed write is ignored.
- **A test could race**: `--bogus` exits without reading stdin, so writing input to it could hit a
  closed pipe. It now sends no input.

Not fixed: `Config` literals in tests and the bench list every field and will need `..` or a new
field when roadmap 012 adds settings. The compiler will point at each one.

More Rust concepts:
- **`const fn`**: a function the compiler can run at compile time, so it can build a `const`
  table (`n(...)` in `NUCLEI`).
- **`#[rustfmt::skip]`**: tells `cargo fmt` not to reformat one item (the compact vowel table).
- **`#[cfg(unix)]`**: compile an item only on some platforms (the non-UTF-8 argument test).
- **`matches!` with a guard**: `matches!(&*letters, [.., q, _, _] if q.base == 'q')` checks a
  slice shape and a condition in one expression. `&*letters` re-borrows the `&mut` slice as a
  shared one just for the check.
- **`println!` vs `writeln!`**: the macros that print to the terminal panic on write errors; `writeln!`
  to a handle returns an `io::Result` the caller can decide about.
