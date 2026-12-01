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
