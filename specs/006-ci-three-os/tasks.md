---
description: "Task list for feature 006 — CI on Windows, macOS and Linux"
---

# Tasks: CI on Windows, macOS and Linux

**Input**: Design documents from `specs/006-ci-three-os/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/ci-checks.md](contracts/ci-checks.md), [quickstart.md](quickstart.md)

**Tests**: For CI, "test-first" means every gate is seen **failing on purpose** before it is
trusted (SC-004, research R8), and the workflow is checked statically with `actionlint` first.

**Pushing**: T003, T004 and T008 push branches to GitHub. Each needs the maintainer's go-ahead at
the time; nothing is pushed silently.

**Organization**: Grouped by user story. Budget ≤ 15 tasks.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US4)

---

## Phase 1: Setup

- [X] T001 Add `.gitattributes` with `* text=auto eol=lf` (research R6), then run `git add --renormalize .` and check `git status` shows no content changes on macOS (the repository is already LF); commit separately so the line-ending rule is its own change

---

## Phase 2: Foundational

None: the workflow file is the feature.

---

## Phase 3: User Story 1 — A pull request shows whether it is safe to merge (Priority: P1) 🎯 MVP

**Goal**: Every PR to `main` runs all gates on all three systems, with one named check per gate and system, and one overall `ci` result.

**Independent Test**: [quickstart.md §2–3](quickstart.md#2-the-real-run-github): all checks green on a real PR; each gate turns red when broken on purpose.

- [X] T002 [US1] Write `.github/workflows/ci.yml` per [contracts/ci-checks.md](contracts/ci-checks.md) and [data-model.md](data-model.md): `name: CI`; triggers `pull_request` (branches `main`), `push` (branches `main`), `workflow_dispatch`; top-level `permissions: contents: read`; `env: CARGO_TERM_COLOR: always`. Jobs, each with `actions/checkout@v4` and (Rust jobs) `Swatinem/rust-cache@v2`: `format` (`macos-latest`, `cargo fmt --all --check`); `dependencies` (`macos-latest`, `taiki-e/install-action@v2` with `tool: cargo-deny`, then `cargo deny check`); `lint` and `test` as matrices over `{os: macos-latest, name: macOS}`, `{ubuntu-latest, Linux}`, `{windows-latest, Windows}` with `fail-fast: false` and `name: lint (${{ matrix.name }})` / `test (${{ matrix.name }})` (lint: `cargo clippy --workspace --all-targets -- -D warnings`; test: `cargo test --workspace`, then a step `cargo test -p minuxkey-core --test properties` with `env: PROPTEST_CASES: 10000`); `msrv` (`ubuntu-latest`, `name: msrv (Rust 1.85)`, `rustup toolchain install 1.85 --profile minimal`, `cargo +1.85 test --workspace --locked`); `ci` (`ubuntu-latest`, `needs:` all others, `if: always()`, one step that fails unless every `needs.<job>.result` is `success`, research R7). Use `shell: bash` where a step relies on bash syntax (Windows defaults to PowerShell). Add a short comment per job explaining it, for readers new to GitHub Actions. Verify locally with `actionlint .github/workflows/ci.yml` (install with `brew install actionlint`) and fix all findings
- [ ] T003 [US1] **With the maintainer's go-ahead**: commit, push `006-ci-three-os`, open a PR to `main` (linking the spec), and watch the run with `gh pr checks --watch`. Every check in the contract must appear and pass; fix and push again until green. Record the cold-run duration (SC-003) in the journey
- [ ] T004 [US1] **With the maintainer's go-ahead**: prove each gate per [quickstart.md §3](quickstart.md#3-each-gate-fails-on-purpose-sc-004) on a throwaway branch `ci-proof` based on this branch: one commit per row (format, lint, test, dependencies, MSRV via `get_disjoint_mut`), push, open a **draft** PR, check with `gh pr checks` that exactly the expected check (and `ci`) is red, then revert. Close the draft PR and delete the branch (local and remote) afterwards; record the results table in the journey

**Checkpoint**: MVP: PRs show trustworthy, named results on three systems.

---

## Phase 4: User Story 2 — `main` is always known to be healthy (Priority: P1)

**Goal**: Runs on every push to `main`; the README shows `main`'s status.

**Independent Test**: After merge, a run starts on `main` and the README badge reflects it.

- [X] T005 [P] [US2] Add the CI badge from [contracts/ci-checks.md](contracts/ci-checks.md) to the top of `README.md` (linking to the workflow's runs). The `push` trigger is already in T002; the post-merge check of the first `main` run is noted for the maintainer in T010

---

## Phase 5: User Story 3 — CI checks exactly what developers check locally (Priority: P2)

**Goal**: One documented list of commands, identical to `ci.yml`.

**Independent Test**: The commands in CONTRIBUTING.md and in `ci.yml` are the same.

- [X] T006 [P] [US3] Write `CONTRIBUTING.md`: the Spec Kit flow (link to the constitution), the exact gate commands CI runs (format, deny, clippy, tests, `PROPTEST_CASES=10000` properties, MSRV with `cargo +1.85 test --workspace --locked`), which system runs which, how to read a failing check name, and (for the maintainer) how to make `ci` a required check (contract). Link it from `README.md` ("Run the tests" line). Cross-check every command against `ci.yml` and the existing quickstarts

---

## Phase 6: User Story 4 — Checks finish quickly (Priority: P3)

**Goal**: Cached reruns are faster; outdated PR runs are cancelled.

**Independent Test**: A second push to the PR finishes faster; a third push during a run cancels the older run.

- [X] T007 [US4] Add the workflow-level `concurrency` group from [research.md R4](research.md#r4--caching-and-cancellation) to `.github/workflows/ci.yml` (cancel only for `pull_request` events) and re-run `actionlint`
- [ ] T008 [US4] **With the maintainer's go-ahead**: push a trivial follow-up commit to the PR and record the cached duration (SC-003: < 8 min); push another while it runs and confirm the older run shows "cancelled". Record both in the journey

---

## Phase 7: Polish & Cross-Cutting Concerns

- [ ] T009 [P] Docs: `docs/journey/006-ci-three-os.md` (tasks, what failed on which system and why, timings, GitHub Actions concepts: jobs, matrix, `needs`, `if: always()`, cache, concurrency, permissions), `docs/journey/README.md` row, `ROADMAP.md` (006 ✅, 007 ⏳), and remove the "CI not set up" line from any template or note that still suggests it (SC-006)
- [ ] T010 Run the local quickstart gates and `actionlint`; check off every task; set the spec status to Implemented; in the PR description, remind the maintainer to (1) make `ci` a required check after merge and (2) confirm the first run on `main` (US2)

---

## Dependencies & Execution Order

```text
T001 (.gitattributes)
  │
US1: T002 (ci.yml) → T003 (real PR run) → T004 (break each gate)
                       │
US2: T005 (badge)      │          [P] with T006
US3: T006 (CONTRIBUTING)          [P] with T005
US4: T007 (concurrency) → T008 (timings, cancellation; needs the PR from T003)
Polish: T009 → T010
```

- T002 and T007 both edit `ci.yml`: sequential.
- T005 and T006 both touch `README.md` (one line each): do them in either order, not at once.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T005 ∥ T006 (apart from the one README line each) | Different files otherwise |
| T009 while waiting for runs in T003/T004/T008 | Docs only |

## Implementation Strategy

1. T001 → commit. T002 + T007 locally (actionlint clean) → commit.
2. **MVP**: T003, the first real run on a PR. Then T004 proves every gate.
3. T005, T006 → commit, push (the PR re-runs, which also gives T008's cached timing).
4. T009–T010 → ready to merge; the maintainer then makes `ci` required.

Suggested commits: `chore: normalize line endings with .gitattributes` · `ci: lint, test and dependency checks on three systems` ·
`docs: CI badge and CONTRIBUTING with the gate commands` · `docs: journey and roadmap for 006`

## Notes

- Total: **10 tasks**.
- No secrets, no artifacts, read-only token (FR-008, FR-013). Don't add release, packaging or benchmark jobs.
