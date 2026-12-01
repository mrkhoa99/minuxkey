# Implementation Plan: CI on Windows, macOS and Linux

**Branch**: `006-ci-three-os` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/006-ci-three-os/spec.md`

## Summary

One GitHub Actions workflow, `.github/workflows/ci.yml`, triggered by pull requests to `main`,
pushes to `main`, and manual runs. It has one **job per gate and system**, so the PR's check list
names both (FR-005, SC-002):

| Job (check name) | Runs on | Gate |
|---|---|---|
| `format` | Linux | `cargo fmt --all --check` |
| `dependencies` | Linux | `cargo deny check` |
| `lint (macOS / Linux / Windows)` | each system | `cargo clippy --workspace --all-targets -- -D warnings` |
| `test (macOS / Linux / Windows)` | each system | `cargo test --workspace` (incl. doc tests) + properties at `PROPTEST_CASES=10000` |
| `msrv (Rust 1.85)` | Linux | `cargo test --workspace --locked` on 1.85 |
| `ci` | Linux | the single overall result: passes only if every job above passed (FR-007) |

Format and dependency checks run once on Linux (clarification Q2, amended: GitHub's macOS runners were often unavailable); the rest is a matrix with
`fail-fast: false` (FR-006). Read-only permissions, no secrets (FR-008); build caching with
`Swatinem/rust-cache`, and a `concurrency` group that cancels outdated PR runs (FR-010).

Also: a `.gitattributes` that keeps Rust files LF on Windows checkouts, a CI badge in the README
(FR-011), a `CONTRIBUTING.md` listing the gate commands (FR-012), and the constitution's
"CI not set up" exception removed from future plans (SC-006).

## Technical Context

**Language/Version**: Rust stable (from `rust-toolchain.toml`, with `rustfmt` and `clippy`);
MSRV 1.85 checked separately. Workflow in GitHub Actions YAML.

**Primary Dependencies** (CI only, no change to the crates): `actions/checkout@v4`,
`Swatinem/rust-cache@v2`, `taiki-e/install-action@v2` (prebuilt `cargo-deny`). Justified in R3.

**Storage**: N/A (the build cache is GitHub's Actions cache; nothing user-related).

**Testing**: The feature is verified by deliberately breaking each gate on a throwaway branch
(SC-004) and by `actionlint` on the workflow file.

**Target Platform**: GitHub-hosted `ubuntu-latest`, `windows-latest`, `macos-latest`.

**Project Type**: CI configuration for the existing workspace.

**Performance Goals**: < 15 min cold, < 8 min with cache (SC-003).

**Constraints**: no secrets; `permissions: contents: read`; works for fork PRs; CI runs exactly
the quickstart gates, nothing invented (US3).

**Scale/Scope**: one workflow (~100 lines), three small docs; ≤ 10 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | No code change; CI builds the core on all three systems | ✅ |
| II | Test-first | Each gate is proven to fail on purpose before it is trusted (SC-004) | ✅ |
| III | Correct Vietnamese | Unchanged; tests now also run on Windows and Linux | ✅ |
| IV | Privacy & safety | No secrets, read-only token, no artifacts uploaded; `cargo deny` runs on every PR | ✅ |
| V | Idiomatic Rust | `clippy -D warnings` enforced on three systems | ✅ |
| VI | Responsive | The benchmark stays local (shared runners are too noisy to gate on) | ✅ |
| VII | Spec-driven & transparent | Artifacts in `specs/006-…`; journey 006 | ✅ |
| — | CI on 3 OSes | **This feature removes the long-standing deferral** | ✅ |
| — | Small features first | 4 stories, ≤ 10 tasks | ✅ |

**Post-design re-check**: ✅ No violations. Complexity Tracking is empty for the first time.

## Project Structure

### Documentation (this feature)

```text
specs/006-ci-three-os/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1: jobs, gates, triggers, overall status
├── quickstart.md        # Phase 1: how to verify CI (including the break-each-gate check)
├── contracts/
│   └── ci-checks.md     # check names, triggers, permissions: what branch protection relies on
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
.github/workflows/ci.yml   # NEW: the workflow
.gitattributes             # NEW: `*.rs text eol=lf` (and other text files) for Windows checkouts
CONTRIBUTING.md            # NEW: the gate commands CI runs (FR-012)
README.md                  # CI badge (FR-011); link to CONTRIBUTING
docs/journey/006-ci-three-os.md
ROADMAP.md                 # 006 ✅
```

**Structure Decision**: One workflow file with separate jobs, rather than several workflow files,
so one overall `ci` result can depend on all of them (FR-007).

## Complexity Tracking

None.
