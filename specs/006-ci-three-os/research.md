# Research: CI on Windows, macOS and Linux

## R1 — GitHub Actions with GitHub-hosted runners

- **Decision**: GitHub Actions, runners `ubuntu-latest`, `windows-latest`, `macos-latest`.
- **Rationale**: The repository is on GitHub; hosted runners for all three systems are free for
  public repositories and need no secrets (FR-008, spec assumption).
- **Alternatives considered**: other CI services (an extra account and integration for no gain).

## R2 — One job per gate and system

- **Decision**: separate jobs `format`, `dependencies`, `lint (<os>)`, `test (<os>)`,
  `msrv (Rust 1.85)`, plus an aggregate `ci` job.
- **Rationale**: A PR's check list shows *job* names, not steps. One job per gate and system means
  the failing system and gate are readable on the PR page without opening logs (FR-005, SC-002).
  Lint and test are separate jobs although both compile the workspace: the extra compile is
  mostly served from the cache (R4), and a clear name is worth more than a minute.
- **Alternatives considered**: one job per system with steps per gate (fewer compiles, but the PR
  shows only "macOS failed"; you must open the log to see which gate).

## R3 — Third-party actions, kept to three well-known ones

| Action | Why |
|---|---|
| `actions/checkout@v4` | GitHub's own checkout |
| `Swatinem/rust-cache@v2` | caches `~/.cargo` and `target/` per job and lock file (FR-010) |
| `taiki-e/install-action@v2` (`tool: cargo-deny`) | installs a prebuilt `cargo-deny` in seconds. (Chosen when Q2 put this gate on macOS, where Docker actions like `EmbarkStudios/cargo-deny-action` can't run; kept after the gate moved to Linux, see R9) |

- The toolchain comes from `rust-toolchain.toml`: `rustup`, preinstalled on all runners, installs
  the pinned channel and components on the first `cargo` call, so CI and local use the same
  toolchain (FR-009). No toolchain action is needed for the main jobs.
- **Pinning**: actions are referenced by major version tag (`@v4`), which is readable and gets fixes.
  Pinning to commit SHAs is stricter supply-chain hygiene; the token is read-only and no secrets
  exist, which limits what a compromised action could do. Recorded as a possible hardening step.

## R4 — Caching and cancellation

- **Decision**: `Swatinem/rust-cache@v2` in every Rust job (its cache key includes the job and
  OS), and at workflow level:
  `concurrency: { group: ci-${{ github.ref }}, cancel-in-progress: ${{ github.event_name == 'pull_request' }} }`.
- **Rationale**: FR-010 and SC-003. Runs on `main` are never cancelled, so every commit on `main`
  gets a result (US2).

## R5 — MSRV job

- **Decision**: on Linux, `rustup toolchain install 1.85 --profile minimal`, then
  `cargo +1.85 test --workspace --locked`.
- **Rationale**: Clarification Q1. The `+1.85` override beats `rust-toolchain.toml`. `--locked`
  tests with the committed `Cargo.lock`; the highest `rust-version` among all current
  dependencies is 1.85 (proptest, clap, getrandom), so the full test suite can build on 1.85.
  If a future dependency update needs a newer Rust, this job fails on that PR: intended, the
  maintainer then raises the MSRV or keeps the older dependency.
- **Alternatives considered**: `cargo-msrv` (a tool to *find* the MSRV; we only verify it).

## R6 — Windows line endings

- **Decision**: add `.gitattributes` with `* text=auto eol=lf`.
- **Rationale**: Git for Windows may check out files with CRLF; `rustfmt` keeps the file's
  existing style, but tests that compare text (and a stray mixed file) should see the same bytes
  on every system. Forcing LF in the working tree removes the question (spec edge case).

## R7 — Overall status for branch protection

- **Decision**: a final `ci` job, `needs:` every other job, `if: always()`, which fails unless
  every needed job's result is `success`.
- **Rationale**: Branch protection needs one stable check name (FR-007). Requiring the six matrix
  jobs individually would break whenever a job is renamed or added. The README badge shows the
  workflow's result on `main` (FR-011).

## R8 — Verifying the workflow

- **Decision**: (1) `actionlint` on the workflow file locally (static check of syntax and
  expressions); (2) on a throwaway branch, one commit per gate that breaks it (bad formatting, a
  clippy warning, a failing test, a disallowed license via a temporary `deny.toml` change, a
  1.86-only API for MSRV) to see exactly that check fail (SC-004); (3) time a cold and a cached run
  (SC-003).
- **Rationale**: Test-first for CI: a gate that has never been seen failing isn't proven to work.

## R9 — Changed during implementation (2026-12-01)

1. **Overall result used a deny-list.** The first real run: GitHub couldn't get macOS runners
   ("not acquired by Runner … capacity constraints") and reported those jobs as `abandoned`, a
   value the `ci` step didn't list, so `ci` *passed*. Fixed with an allow-list: every result must
   be exactly `success`. The second run confirmed it (`ci` failed when `test (macOS)` was cancelled).
2. **macOS runner shortage.** Both runs had macOS jobs waiting ~15 min and then cancelled, while
   Linux and Windows started at once. As agreed in advance with the maintainer, `format` and
   `dependencies` moved to Linux (clarification Q2 amended), halving the macOS jobs per run.
   macOS keeps `lint` and `test`, which compile and test the macOS frontend.
3. **Stop waiting for macOS.** On the third run Linux and Windows finished in ~1 minute while both
   macOS jobs sat in the queue again. The maintainer asked to ignore the macOS runner: macOS
   lint and tests moved to a separate `macos` job that still runs on every PR but isn't in the
   overall `ci` result. Dropping macOS from CI entirely would need a constitution amendment
   (Development Workflow: "CI MUST run on Windows, macOS, and Linux"); this keeps the rule.
4. **`main` runs queued behind macOS (after merge).** The concurrency group was per branch, and
   runs on `main` are never cancelled, so the next commit's run waited until the previous run
   finished, including its non-blocking macOS jobs still waiting for a runner. Pushes now use one
   group per commit (`github.sha`); pull requests keep one group per PR with cancellation.
