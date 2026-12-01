# 007 — Free mark placement (Telex)

**Branch:** `007-free-mark-placement` · **Spec:** [specs/007-free-mark-placement/spec.md](../../specs/007-free-mark-placement/spec.md)

## Step 1 — `/speckit-specify` (2026-12-02)

Started from a real dogfooding report on the macOS input method: typing `xuaw` gave `xuaw` instead
of `xưa`. Since 001, a mark key only changed the letter right before it; free placement was
deferred to this roadmap item, and the maintainer's long-term preference was always Unikey-style.

What Spec Kit produced: 3 stories (`w` placed later, `uơ` vs `ươ`, `d`/circumflex placed later),
10 requirements, 6 success criteria, **no clarifications**: the roadmap entry, the report and a
saved preference already answered the scope questions.

Lessons:
- **Record "today" next to "after".** Running every example through the current demo first made
  the tables concrete, and caught an error in the roadmap: `cuawr` gives `cửa`, not `của`.
- **Earlier stopgaps come due.** 005 accepted open `ươ` only so `thưở` wasn't restored to raw
  keys; this feature produces `thuở` correctly, so the stopgap goes.

## Step 2 — `/speckit-plan` (2026-12-02)

Key decisions:
- **Let the spelling rules choose the vowel.** A mark key lists candidate letters (the one before
  it first, then the vowel group, then the initial `d`) and takes the first one after which the
  word could still be Vietnamese, the check 004 already has. `xua` + `w`: `xuă` fails, `xưa`
  passes. If nothing passes, the adjacent letter wins as before, so no 001–006 rule breaks.
- **Cancel stays a toggle**: pressing the key on an already-marked target removes it, wherever it is.
- **`uơ` vs `ươ` is recomputed from the letters** after every key and Backspace, like tone
  placement: the shape depends on what follows, which isn't known when `w` is typed.
- Two earlier expectations change on purpose (`uow` → `uơ`, and the stopgap rows `thưở`/`hươ`).

## Step 3 — `/speckit-tasks` (2026-12-02)

[tasks.md](../../specs/007-free-mark-placement/tasks.md): **11 tasks**. T001 is a pure refactor
(`mark_key` built around a candidate list that only has today's candidate), so each story then
adds candidates without touching the others. A new table, `MARKS_AT_END`, types common words with
all their marks at the end: the way Unikey users type, and the best regression test for this feature.

## Step 4 — `/speckit-implement` (2026-12-02)

All 11 tasks done in five commits: a pure refactor, then one commit per story, then the polish.

How it works: a mark key lists *candidate* letters (the one before it, then the vowel group, then
the initial `d`), tries each on a copy, and keeps the first one after which the word could still
be Vietnamese (the 004 spelling check). If none does, the letter before the key wins as before.
`uơ`/`ươ` is recomputed from the letters after every key and Backspace.

**What implementation found:**
1. **A loop waiting to happen.** `spelling::could_become_valid` asked `telex::mark_key` which marks
   the next key could add; with free placement `mark_key` asks `could_become_valid`. Spelling now
   lists every possible mark on the vowel group itself, which also had to change anyway: `duon`
   must count as "could still become `đương`" once `w` can reach back.
2. **`quaw` was never `quă`.** The spec misread today's output: `quă` alone isn't a syllable, so
   restore returns `quaw`. The test caught it; `quanw` → `quăn` shows the rule instead.
3. **Free circumflex vs English.** `express` became `êps` (the second `e` reached back to the
   first after a tone, then `ss` cancelled into a literal word). Measuring 353 common English
   words found only `express`, `sense` and `did` changed. The maintainer chose: a repeated vowel
   reaches back **only before a tone key**. Vietnamese is typed tone-last, so nothing is lost.
4. **Expectations that changed on purpose**, each commented `// 007:` in the tests: `uow` → `uơ`,
   `thuowr` → `thuở`, the step-by-step `dduowng` preedit (`đuơ` before the `n`),
   `dduowc⌫⌫` → `đu`, and the restore-off split-vowel row `bananas` → `bannas`.

Numbers: 126 tests (FREE_PLACEMENT 47, MARKS_AT_END 46, all earlier tables); properties hold for
10,000 cases. A key takes ~0.58 µs with restore on (was ~0.39) and ~94 ns with restore off (was
~14: mark keys now run the spelling check to choose a target): still ~1,700× under 1 ms.

Rust concepts used:
- **Slice patterns on sub-slices**: `if let Some([u, o]) = letters.get_mut(i..i + 2)` borrows two
  neighbouring letters mutably at once, with no index that could panic.
- **`Option::into_iter`** to start a `Vec` with zero or one item, and `Vec::contains` to skip duplicates.
- **`#[cfg(test)]` on a function**: `mark_key` without a tone is now only used by tests.
- **Ranges as iterators**: `group.clone().rev()` walks the vowel group from the end; a `Range` is
  consumed by iterating, hence the `clone()`.
