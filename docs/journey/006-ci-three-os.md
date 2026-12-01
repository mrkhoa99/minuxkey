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

## Step 4 — `/speckit-implement` (2026-12-01)

Built: `.github/workflows/ci.yml` (one job per gate and system, one overall `ci`),
`.gitattributes`, `CONTRIBUTING.md`, a README badge. Verified on PR #6 and five throwaway branches.

**What the real runs taught us:**
1. **The overall check used a deny-list and passed by mistake.** On the first run GitHub never
   got macOS runners and reported those jobs as `abandoned`, a value the step didn't list, so
   `ci` showed green. Now it is an allow-list: every result must be exactly `success`.
2. **GitHub's macOS runners were scarce.** Jobs queued ~15 min and were cancelled ("capacity
   constraints") on three runs, while Linux and Windows started at once. Two decisions with the
   maintainer: format and dependency checks moved to Linux, then macOS lint and tests became
   **non-blocking** (still run on every PR, not part of `ci`). Dropping macOS completely would
   need a constitution amendment; this keeps the rule "CI runs on three systems".
3. **Pushing a workflow needs the `workflow` OAuth scope.** `gh auth refresh -s workflow` added
   it to `gh`, but `git` used an older Keychain token; the push went through `gh`'s credential
   for that one command (`gh auth setup-git` makes that permanent).

**Every gate was seen failing on purpose** (SC-004), each on its own throwaway branch started with
`workflow_dispatch` (no extra PRs):

| Broken | Red |
|---|---|
| formatting | `format` (+ `lint`: the test line also lacked a doc comment) |
| an unused variable | `lint (Linux, Windows)` |
| a wrong expected value | `test (Linux, Windows)`, `msrv` (it runs the tests too) |
| `MIT` removed from allowed licenses | `dependencies` |
| a Rust 1.86 API | `msrv (Rust 1.85)` |

`ci` was red in every case. **Timings**: with the cache, `ci` reports about 1 minute after a push
(SC-003: < 8 min); a newer push cancelled the older PR run as designed (FR-010).

GitHub Actions concepts used: workflows, jobs and steps; `runs-on`; a `matrix` with
`fail-fast: false`; `needs` with `if: always()` for an aggregate job; `concurrency` with
`cancel-in-progress`; least-privilege `permissions`; caching (`Swatinem/rust-cache`); and
`workflow_dispatch` for manual runs.

Lessons:
- **Prove a check can fail before trusting it passing.** The aggregate passed with jobs that never ran.
- **Use allow-lists for "everything is fine"**: you can't list every way something goes wrong.
- **A good proof breaks one thing at a time**: the format proof accidentally broke lint too.
