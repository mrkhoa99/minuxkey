# 003 — Backspace & cancel

**Branch:** `003-backspace-cancel` · **Spec:** [specs/003-backspace-cancel/spec.md](../../specs/003-backspace-cancel/spec.md)

First step toward the macOS-first release (roadmap 003 → 004 → **005 macOS**).

## Step 1 — `/speckit-specify` (2026-12-01)

Prompt used:

> Backspace & cancel: while typing a Vietnamese word with Telex, pressing Backspace edits the word in
> progress correctly instead of breaking it, and pressing a mark or tone key a second time cancels it
> and types the key as a letter, like Unikey: ass → as, aaa → aa, ddd → dd, aww → aw, uww → uw, and
> the tone/mark that was cancelled stays cancelled for that word. Backspace on an empty word passes
> through to the application. The command-line demo needs a way to send Backspace so it can be tried.
> Restoring English words, free mark placement and OS integration are out of scope.

What Spec Kit produced: 4 stories (cancel, cancel sticks, Backspace, demo `\b`), 11 requirements,
5 success criteria, and 2 clarification questions:

| Question | Answer |
|---|---|
| After a cancel, do other marks/tones still work? | **B**: the word becomes **literal** (`assf` → `asf`, `adddress` → `address`) |
| What does Backspace remove? | **A**: the last character shown (`việt` → `việ`), like Unikey |

Lessons applied from earlier features:
- **List the tests you overturn, up front.** 001/002 pinned `aaa → âa`, `ass → ás` etc. as interim
  behavior. The spec has an "Expectations replaced on purpose" table (11 cases), so SC-003 doesn't
  promise "every old test unchanged" (002's mistake).
- **Walk every example key by key.** Typing `class` gives `clas`, because the 2nd `s` cancels.
  Doubled letters cost one extra key (`classs`). `address` and `coffee` only work with answer B.
  The question was framed around them, which made the trade-off concrete.
