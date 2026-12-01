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

## Step 2 — `/speckit-plan` (2026-12-01)

Generated: [plan.md](../../specs/001-telex-letter-marks/plan.md),
[research.md](../../specs/001-telex-letter-marks/research.md),
[data-model.md](../../specs/001-telex-letter-marks/data-model.md),
[contracts/](../../specs/001-telex-letter-marks/contracts/),
[quickstart.md](../../specs/001-telex-letter-marks/quickstart.md).

Key decisions:
- Cargo workspace: `crates/minuxkey-core` (library, no runtime dependencies) and `crates/minuxkey-cli`.
- The word is stored as `Vec<Letter { base, upper, mark }>` and only rendered to text at the end.
  Later features (tones, backspace, free placement) become field changes, not string surgery.
- API shaped like real IMEs: `process_key(char) -> KeyOutcome` plus `preedit()`.
- Dev-only crates: `proptest`, `unicode-normalization`, `criterion`.
- Constitution Check: all gates pass. CI on 3 OSes is deferred to its own roadmap item and
  recorded in Complexity Tracking. This is how Spec Kit makes exceptions explicit.

Rust concepts this feature will teach (see research.md): `struct`/`enum`/`match`, `Vec` and
slices, borrowing (`&mut self`, `&mut [T]`), slice patterns, `String` vs `&str` and UTF-8,
`Result`/`?`, unit vs integration tests, dev-dependencies, workspace lints.

## Step 3 — `/speckit-tasks` (2026-12-01)

[tasks.md](../../specs/001-telex-letter-marks/tasks.md): **15 tasks**, exactly at the
"small features first" budget.

| Phase | Tasks |
|---|---|
| Setup (workspace, toolchain, licenses, cargo-deny) | T001–T003 |
| Foundational (letter model, pass-through engine) | T004–T005 |
| US1 lowercase Telex 🎯 MVP | T006–T008 |
| US2 case handling | T009–T010 |
| US3 CLI demo | T011–T012 |
| Polish (bench, docs, all gates) | T013–T015 |

Spec Kit's default template treats tests as optional. Our constitution (principle II) makes
them mandatory, so every story starts with a failing test task. This shows the constitution
overriding a template default.

## Step 4 — `/speckit-analyze` (2026-12-01)

A read-only cross-check of the spec, plan, and tasks against the constitution. It found 1
CRITICAL, 2 HIGH, 2 MEDIUM, and 6 LOW issues, with 100% requirement coverage. We fixed the top 6:

| ID | Issue | Fix |
|---|---|---|
| D1 (CRITICAL) | Deferring "restore non-Vietnamese words" violates principle III but had no Complexity Tracking entry | Added a justified row to plan.md |
| D2 (HIGH) | Constitution said MSRV lives in `rust-toolchain.toml`; plan used `rust-version` | Constitution amended to **v1.0.1** (PATCH) to match Rust practice |
| C1 (HIGH) | Workspace `unwrap_used` lint plus `clippy -D warnings` would fail on test code | `clippy.toml` with `allow-unwrap-in-tests` added to T001 |
| C2 | `missing_docs` would fail the benchmark crate | `//!` doc added to T013 |
| I1 | "Tests MUST fail first" contradicted property tests that pass from the start | Distinguished *behavior* tests from *guard* tests |
| A1 | `transform_word` duplicated `transform_text` | Dropped from the API |

Lessons:
- `/speckit-analyze` catches gaps between documents that each look fine on their own.
- When the constitution and a plan disagree, either the plan changes, or the constitution
  is amended explicitly with a version bump. Never ignore it silently.
- Lint and tooling issues (C1, C2) are cheap to fix in a task description and expensive to
  discover at the final gate.
