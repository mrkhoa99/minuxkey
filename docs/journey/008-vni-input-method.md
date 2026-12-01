# 008 — VNI input method

**Branch:** `008-vni-input-method` · **Spec:** [specs/008-vni-input-method/spec.md](../../specs/008-vni-input-method/spec.md)

## Step 1 — `/speckit-specify` (2026-12-02)

Started while PR #9 (007) waited for CI. VNI is the second common Vietnamese method: digits after
the letters instead of Telex letters (`tieng61` → `tiếng`). The branch was created from the 007
branch, because VNI reuses 007's free placement; it is rebased on `main` once #9 merges.

What Spec Kit produced: 3 stories (type with digits, marks typed at the end, numbers stay
numbers), 11 requirements, 5 success criteria, **no clarifications**. Two choices were made
without asking and reported: `6` may reach back after a tone (a digit is never part of an English
word, so the 007 limit isn't needed), and a digit that can't apply makes the rest of the word
literal (`h2o2`).

Lesson: **a second method is mostly a key table.** Writing the examples showed every hard part
(placement, cancel, Backspace, restore) was already decided in 002–007.

## Step 2 — `/speckit-plan` (2026-12-02)

Key decisions:
- **`InputMethod { Telex, Vni }` in `Config`**: plain data, as the constitution asks.
- **One mark engine, two key tables.** 007's candidate logic moves to `marks.rs` and works on a
  *mark action* (circumflex, horn-or-breve, horn, breve, stroke) instead of a key, so Telex and
  VNI can't drift apart.
- **Digits belong to the word in VNI** and end it in Telex, as before.
- **No `clap`** for one more CLI flag.

## Step 3 — `/speckit-tasks` (2026-12-02)

[tasks.md](../../specs/008-vni-input-method/tasks.md): **13 tasks**. Three refactor tasks first
(no behavior change), then one pair (tests, code) per story. The 270 Vietnamese words of 004 are
reused: a test helper turns each expected word into VNI keys, in two ways.

## Step 4 — `/speckit-implement` (2026-12-02)

All 13 tasks done in five commits.

How it works: `method.rs` is the only place that matches on `InputMethod`. It answers four
questions for the engine: does this key belong to the word, which mark or tone does it ask for,
may a circumflex reach back, and which keys rebuild a letter after Backspace. Everything else is
shared.

**What implementation found:**
1. **US2 needed no code.** After the refactor and the VNI key table (US1), all 540 typings of the
   004 words (marks after each letter, and all digits at the end) passed on the first run:
   the shared `marks.rs` already placed them. The planned "fix placement" task had nothing to fix.
2. **A digit typed by mistake must be undoable.** The plan reused the cancel state (003) for "a
   digit was typed as itself". But a cancel lasts for the whole word, so `h2` ⌫ `a1` gave `ha1`.
   A new `Mode::Digit` behaves like a cancel, except that Backspace over the last such digit
   gives the word back (`há`).
3. **A test that assumed Telex.** The "one tone per word" property split the output on spaces and
   dots only. Run with Telex and digits, it failed on `Eaj0Uj` → `Ẹa0Ụ`, which is two words in
   Telex (a digit ends the word). The property now splits where each method ends words.
4. **A flaky test caught by CI.** The new usage-error test sent input to a program that exits
   before reading it; on the MSRV runner the write hit the closed pipe (`BrokenPipe`). The 004
   test next to it already sends no input for that reason, with a comment saying so: read the
   neighbours before adding a test.
5. **No expectation changed**: every 001–007 table passes untouched; the only edits to old tests
   were the new `Config` field and moving the shared word lists.

Numbers: 39 numbers and codes come out as typed (SC-003), all 270 words in both VNI passes
(SC-002), properties hold for 10,000 cases with a random method (SC-004). A key takes ~0.60 µs
in VNI and ~0.58 µs in Telex (SC-005).

Rust concepts used:
- **Enum dispatch vs trait objects.** `InputMethod` is an `enum`, and `method.rs` `match`es on
  it. A `trait Method` with `Box<dyn Method>` would allow methods defined elsewhere, but needs
  allocation and stops `Config` from being `Copy` and comparable. With two known methods, an enum
  is simpler, and the compiler checks every `match` handles both.
- **`#[default]` on an enum variant**: `#[derive(Default)]` plus `#[default] Telex` makes
  `InputMethod::default()` return `Telex`, so `Config::default()` stays one line.
- **`while let Some(arg) = args.next()`**: a loop over an iterator whose body may also call
  `args.next()` to take an option's value (`--method vni`). A `for` loop borrows the iterator for
  the whole loop, so the body couldn't.
- **`?` inside a closure**: `args.next().and_then(|value| parse_method(value.to_str()?))`: the
  `?` returns `None` from the closure, not from `main`.
- **Shared test modules**: each file in `tests/` is its own crate. `tests/common/mod.rs` is not
  (it's in a subdirectory); each test file includes it with `mod common;`. `#![allow(dead_code)]`
  is needed because each test crate uses only part of it.
- **Unicode NFD in tests**: decomposing `ế` gives `e` + U+0302 + U+0301, which maps directly to
  VNI's `e` `6` `1`.
