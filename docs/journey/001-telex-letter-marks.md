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

## Step 5 — `/speckit-implement` T001–T005 (2026-12-01)

Toolchain: rustc/cargo **1.100.1**, cargo-deny 0.22.2.

Built the workspace, the letter model, and a pass-through engine (no Telex rules yet).

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | ✅ after one auto-format (long `assert_eq!` lines get wrapped) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ no warnings |
| `cargo test --workspace` | ✅ 12 unit tests + 3 doc tests |
| `cargo deny check` | ✅ advisories, bans, licenses, sources |

Notes:
- Dev-dependencies are added with `cargo add --dev` in the task that first uses them, rather
  than up front. A `[[bench]]` entry whose file doesn't exist yet breaks the build.
- `deny.toml` sets `unused-allowed-license = "allow"`. With zero dependencies, every allowed
  license is "unused".

Rust concepts met (see the comments in `letter.rs` and `engine.rs`):
- `#[derive(Debug, Clone, Copy, PartialEq, Eq)]`, and why a `Copy` type's method can take `self` by value.
- `match` on a tuple with a catch-all arm, i.e. exhaustiveness.
- `char::to_uppercase()` returns an iterator (`ß` → `SS`). Use `unwrap_or` instead of `unwrap`.
- `#[cfg(test)] mod tests` for unit tests. Doc comments with code blocks also run as tests.
- `#[cfg_attr(not(test), expect(dead_code, reason = ...))]` is a lint suppression that
  *complains when it's no longer needed*. It will remind us to delete it in T008.
- `&self` (shared borrow) vs `&mut self` (exclusive borrow), and private fields as an API boundary.
- `&str` (borrowed text) vs `String` (owned text). `.chars()` walks Unicode scalar values.
- `if let Pattern = value { … }`.

## Step 6 — `/speckit-implement` T006–T008: the MVP (2026-12-01)

Followed TDD as the constitution requires:

1. 🔴 **T006**: wrote 52 table cases in `tests/telex_table.rs`. They failed: `"dd"` stayed `"dd"`.
2. 🟢 **T007**: property tests in `tests/properties.rs`. These are *guard* tests, green from the start.
3. 🟢 **T008**: rules in `src/telex.rs`, called from `Engine::process_key`. Everything passes.

Results: 15 unit + 52 table cases + 4 properties × 10,000 random inputs + 3 doc tests.
`clippy -D warnings` and `cargo deny` are clean.

Things worth noticing:
- **The property test was wrong at first.** "Output is always NFC for *any* input" is false.
  If someone types a combining mark (U+0309) after `ow`, the engine passes it through, and
  `ơ` + U+0309 is not NFC (`ở` exists). With only 256 random cases the bug never showed up.
  Thinking about what the property *means* found it. The fix splits it into "never panics"
  (any input) and "NFC in → NFC out" (input without combining marks). Lesson: a passing
  property test is only as good as the property.
- **`cargo add` respected our MSRV.** It chose `proptest 1.11.0`, not 1.12 (which needs
  Rust 1.88), because the workspace declares `rust-version = "1.85"` and resolver 3 honors it.
- **The `expect(dead_code)` reminder worked.** Once the rules construct `Mark::Horn` etc., the
  attribute became unnecessary, and we removed it as planned.
- Case handling (`AA`, `Dd`) deliberately does **not** work yet. That's US2 (T009–T010), so
  its tests can fail first.

Rust concepts: slice patterns (`[.., u, o]`), `&mut [T]` vs `&mut Vec<T>`, deref coercion,
`let … else`, `|` in match arms, `return` from inside a `match`, integration tests in
`tests/` (separate crates that only see the public API), the `proptest!` macro.

## Step 7 — `/speckit-implement` T009–T010: case handling (2026-12-01)

1. 🔴 **T009**: added 33 mixed-case cases (`AA → Â`, `aA → â`, `UOW → ƯƠ`, `uOW → ưƠ`, …).
   The table now has **85** cases, and a test asserts SC-001's minimum of 50. First failure: `"AA"` stayed `"AA"`.
2. 🟢 **T010**: one line, `let key = key.to_ascii_lowercase();`.

Why so small: the data model already separated *what was typed* (`base`, always lowercase)
from *how to show it* (`upper`). Some mixed-case inputs (`Dd`, `Ow`) even worked before
T010, since only an uppercase *mark key* failed to match. "Store structure, render at the
end" (research R1) paid off on the first follow-up story.

Rust concept: **shadowing**. `let key = …` declares a new variable that hides the parameter
of the same name. This is idiomatic for "the same value, transformed", and unlike
reassignment the parameter doesn't need to be `mut`.

## Step 8 — `/speckit-implement` T011–T012: the CLI demo (2026-12-01)

1. 🔴 **T011**: created `crates/minuxkey-cli` with an empty `fn main() {}` and 4 end-to-end
   tests that run the real binary (`env!("CARGO_BIN_EXE_minuxkey-cli")`). 3 of 4 failed.
   The empty-input test passes trivially, since an empty program prints nothing.
2. 🟢 **T012**: `main.rs` reads stdin line by line and prints `transform_text(&line)`.

```text
$ printf 'ddaau\nCHAAN\nddi hocj\nnguowif\nbook\n' | cargo run -q -p minuxkey-cli
đâu
CHÂN
đi hocj
ngươif
bôk
```

Things worth noticing:
- **An analyze finding came back in a new form.** `clippy.toml`'s `allow-expect-in-tests`
  covers `#[test]` functions but not a *helper* function in an integration test. We added a
  file-level `#![allow(clippy::expect_used, reason = "...")]` with the reason written down.
- **Interactive vs piped output.** `BufWriter` batches output, so we `flush()` after each
  line. Otherwise an interactive user sees nothing until Ctrl-D.
- **Broken pipe.** `minuxkey-cli | head -1` closes the pipe early. Rust reports that as an
  `ErrorKind::BrokenPipe` error, which we treat as success (verified: exit code 0).

Rust concepts: `fn main() -> ExitCode`, `io::Result` and the `?` operator, `match` guards
(`Err(e) if e.kind() == …`), `BufRead::lines()`, `writeln!` to any `Write`,
`Option::take()` to close a child's stdin, `env!` (a compile-time environment variable).

## Step 9 — `/speckit-implement` T013–T015: benchmark, docs, final gates (2026-12-01)

**Benchmark (SC-004):** `cargo bench -p minuxkey-core` takes **≈ 306 ns for 34 keys, about 9 ns
per key** (≈ 108 million keys/s, optimized build, Apple Silicon). The budget is 1 ms, so
we're about 100,000× under it.

**Final gates (quickstart.md):**

| Gate | Result |
|---|---|
| `cargo fmt --all --check` | ✅ |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ |
| `cargo deny check` | ✅ |
| `cargo test --workspace` | ✅ 30 tests: 15 unit, 4 table (85 cases), 4 property, 4 CLI, 3 doc |
| `PROPTEST_CASES=10000 … --test properties` | ✅ |
| Manual demo + README pipe example | ✅ |

**Success criteria:** SC-001 (85 ≥ 50 cases) ✅ · SC-002 (README "Try it") ✅ ·
SC-003 (10,000 random inputs) ✅ · SC-004 (9 ns ≪ 1 ms) ✅

Things worth noticing:
- **MSRV-aware resolution again:** `cargo add criterion` chose 0.7.0 because 0.8.2 needs Rust 1.86.
- **The analyze finding C2 was close but not exact.** We predicted the bench crate would need
  a `//!` doc. The real failure was `criterion_group!` generating an undocumented `pub fn`.
  You can't document macro output, so the bench file has
  `#![allow(missing_docs, reason = "...")]`. Analysis lowers risk but doesn't remove it.
  The final gate is what proves the work.

## Retrospective: feature 001

| | |
|---|---|
| Spec Kit steps | constitution → specify (1 clarification) → plan → tasks (15) → analyze (6 fixes) → implement (×5 batches) |
| Code | `minuxkey-core` (letter, telex, engine) + `minuxkey-cli` |
| Commits | one per task batch, all on `001-telex-letter-marks` |
| Surprises | wrong NFC property (caught by reasoning, not by the 256 default cases); clippy's test allowance not covering helpers; macro-generated items vs `missing_docs` |
| What made it easy | storing letters as structure (`base`, `upper`, `mark`): case handling was one line |

Next: feature 002, Telex tone marks (`tieengs → tiếng`). Start with `/speckit-specify`.
