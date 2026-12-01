# 001 — Telex letter marks

**Branch:** `001-telex-letter-marks` · **Spec:** [specs/001-telex-letter-marks/spec.md](../../specs/001-telex-letter-marks/spec.md)

## Step 1 — `/speckit-specify` (2026-12-01)

Prompt used:

> Telex letter transformation: as a user typing a single Vietnamese word, when I type aa, aw,
> ee, oo, ow, uw, or dd, the letters become â, ă, ê, ô, ơ, ư, đ. Uppercase works (AA → Â,
> Dd → Đ). Tone marks are out of scope. The result can be tried with a small command-line demo
> that reads keystrokes and prints the word.

What Spec Kit produced:
- `spec.md`: 3 prioritized user stories (P1 lowercase pairs, P2 case, P3 CLI demo), edge cases,
  10 functional requirements, measurable success criteria, assumptions.
- `checklists/requirements.md`: spec quality checklist, all items passing.
- One `[NEEDS CLARIFICATION]` question, about how `w` behaves after `uo`.

Decision: **B**, adjacent pairs plus `uow → ươ`. The preferred long-term behavior is **C**, free
placement like Unikey (`did → đi`). It was split into roadmap item 004b to keep 001 small
(constitution: "small features first").

Lesson: the spec says *what* happens for each keystroke sequence, not *how*. It doesn't mention
Rust, crates, or data structures. Those come in `/speckit-plan`.

## Next

`/speckit-plan`: choose the workspace layout, the engine API, and the demo binary.
