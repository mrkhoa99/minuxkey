# 006 — CI on Windows, macOS and Linux

**Branch:** `006-ci-three-os` · **Spec:** [specs/006-ci-three-os/spec.md](../../specs/006-ci-three-os/spec.md)

## Step 1 — `/speckit-specify` (2026-12-01)

Run without a description: the spec continues the draft written (and shelved) on the first day,
when CI was briefly feature 003 (see [docs/drafts/](../drafts/006-ci-three-os-spec.md)). The
draft's two open questions were answered now:

| Question | Answer |
|---|---|
| Check the declared minimum Rust version (1.85)? | **Yes**: one extra build-and-test run on Linux |
| Where do OS-independent gates (format, dependency check) run? | **Once, on macOS**, the primary platform; lint and tests on all three |

New since the draft: the macOS frontend (005) exists, so CI is the first place its non-macOS stub
is built, and lint must run on all three systems because that crate compiles differently on each.

Lesson: a shelved spec isn't wasted. Writing it early made the questions concrete, and by the
time the work started the answers were easy.

## Step 2 — `/speckit-plan` (2026-12-01)

Generated: [plan.md](../../specs/006-ci-three-os/plan.md), [research.md](../../specs/006-ci-three-os/research.md),
[data-model.md](../../specs/006-ci-three-os/data-model.md), [contracts/ci-checks.md](../../specs/006-ci-three-os/contracts/ci-checks.md),
[quickstart.md](../../specs/006-ci-three-os/quickstart.md).

Key decisions:
- **One job per gate and system** (`lint (Windows)`, `test (Linux)`, …), because a pull request
  lists jobs, not steps: the name alone says what failed and where.
- **One overall `ci` job** that depends on all others: the single check branch protection
  requires, so adding or renaming jobs later doesn't break the rule.
- **`cargo-deny` on macOS** via a prebuilt binary: the usual cargo-deny action is a Docker action
  and Docker actions only run on Linux.
- **MSRV is real**: the highest `rust-version` among all dependencies is exactly 1.85, so the
  whole test suite can build on 1.85 with the committed lock file.
- **Test-first for CI**: every gate is broken on purpose once to prove it can fail.
- Complexity Tracking is empty for the first time: CI was the last deferred constitution rule.

## Step 3 — `/speckit-tasks` (2026-12-01)

[tasks.md](../../specs/006-ci-three-os/tasks.md): **10 tasks**. New pattern: tasks that **push to
GitHub** (the real PR run, the break-each-gate proof, the timing check) are marked as needing the
maintainer's go-ahead at the time. CI can't be tested without running it on the real service,
but publishing is never done silently.
