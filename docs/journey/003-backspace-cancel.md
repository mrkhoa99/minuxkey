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

## Step 2 — `/speckit-plan` (2026-12-01)

Generated: [plan.md](../../specs/003-backspace-cancel/plan.md),
[research.md](../../specs/003-backspace-cancel/research.md),
[data-model.md](../../specs/003-backspace-cancel/data-model.md),
[contracts/](../../specs/003-backspace-cancel/contracts/),
[quickstart.md](../../specs/003-backspace-cancel/quickstart.md).

Key decisions:
- **One function for apply *and* cancel.** `telex::mark_key` returns
  `MarkOutcome { Applied, Cancelled, NotMark }` instead of a `bool`. The same rule read in two
  directions can't drift apart, and the compiler makes callers handle all three cases.
- **Literal mode is one `bool`** (clarification Q1 = B).
- **Backspace is `Vec::pop`.** Every `Letter` renders as exactly one character, so "remove the last
  character shown" (Q2) is just popping the last letter. Storing letters as structure, the decision
  from 001, paid off a third time.
- **No new `KeyOutcome` variant.** Backspace on an empty word reuses `WordEnded { word: "", key }`,
  the existing pass-through path. The only API addition is `pub const BACKSPACE`.
- **Mapping lives at the edges.** The core knows one Backspace character, and the CLI maps `\b`,
  U+0008 and U+007F to it. The macOS frontend (005) will map its own key code the same way.

## Step 3 — `/speckit-tasks` (2026-12-01)

[tasks.md](../../specs/003-backspace-cancel/tasks.md): **13 tasks**. T001 is a pure refactor
(`apply_mark_key -> bool` becomes `mark_key -> MarkOutcome`), then one test task and one code task per story.

New pattern: the **11 overturned 001/002 expectations are updated inside the story's test task**
(T002), with `// 003:` comments, so they go red together with the new table. In 002 they were
discovered broken *after* the code changed.

Hand-checking the tables caught one wrong expectation in my own draft: `assaa` is `asaa`, not
`assaa`, because the keys `a s s` produce only `as`.

## Step 4 — `/speckit-analyze` (2026-12-01)

Result: **0 CRITICAL, 0 HIGH**, 1 MEDIUM, 2 LOW, with 100% coverage (16 requirements, 13 tasks).

| Feature | CRITICAL | HIGH |
|---|---|---|
| 001 | 1 | 2 |
| 002 | 0 | 1 |
| 003 | 0 | 0 |

Fixed all three:
- **U1** `uwoww` → `uow`: cancelling `ươ` clears both horns even when they were typed separately,
  because the word doesn't record which key made which horn. Now a documented edge case with a pinned test.
- **I1**: table names aligned across plan/quickstart/research (`CANCEL`, `LITERAL`, `BACKSPACE_CASES`,
  `ENGLISH`). This is the same naming drift as 002's I3, so analyze keeps catching it.
- **I2**: FR-010 now lists DEL (U+007F), which the plan had added on its own.

Lesson: the remaining findings are design *edges* (U1) and naming drift, not missing requirements.
Hand-checking examples and listing overturned tests up front have removed the earlier categories of error.
