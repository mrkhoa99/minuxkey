> **Draft, shelved on 2026-12-01.** Written with `/speckit-specify` as feature 003, then postponed
> when the priority became "a stable macOS release first" (see ROADMAP.md). It becomes roadmap
> item **006**: when work starts, run `/speckit-specify` again and reuse this text (two open
> clarification questions remain: minimum-Rust-version check, and where OS-independent gates run).

# Feature Specification: CI on Windows, macOS and Linux

**Feature Branch**: `006-ci-three-os`

**Created**: 2026-12-01

**Status**: Draft

**Input**: User description: "Continuous integration on Windows, macOS, and Linux: every pull request and every push to main automatically runs the project's quality gates (formatting check, lint with warnings as errors, all tests, dependency/license/advisory check) on all three operating systems, and the pull request shows a clear pass/fail status. Contributors can see which OS and which gate failed. The checks should match what developers run locally (the quickstart gates), run in a reasonable time, and not require any secrets. This removes the "CI not set up" exception from the constitution's Complexity Tracking."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A pull request shows whether it is safe to merge (Priority: P1)

A contributor opens or updates a pull request. Without doing anything else, the pull request
shows the quality gates running on Windows, macOS and Linux, then an overall pass or fail.
If something fails, the contributor can tell **which operating system** and **which gate**
(format, lint, tests, dependencies) failed, and open its log.

**Why this priority**: This is the core value. An input method has to behave identically on
three operating systems, and today only one of them (the maintainer's Mac) is ever checked.

**Independent Test**: Open a pull request with a deliberate formatting error; the PR shows a
failed "format" check while the other checks still report their own results. Fix it, push again,
and every check turns green.

**Acceptance Scenarios**:

1. **Given** a pull request targeting `main`, **When** it is opened or a new commit is pushed to it, **Then** the checks start automatically on Windows, macOS and Linux.
2. **Given** all gates pass on all three systems, **When** the run finishes, **Then** the pull request shows a single overall "passed" status.
3. **Given** a test fails only on Windows, **When** the run finishes, **Then** the PR shows failure, the failing check's name identifies Windows and "tests", and macOS and Linux still report their own (passing) results.
4. **Given** a pull request from a fork by an outside contributor, **When** it is opened, **Then** the same checks run without needing any secret or special permission.

---

### User Story 2 - `main` is always known to be healthy (Priority: P1)

Every change that lands on `main` (merges or direct pushes) runs the same checks, and the
README shows the current status of `main`, so anyone visiting the project can see whether the
latest code passes.

**Why this priority**: People following the open-source journey clone `main`. They need to
trust that it builds and passes on their operating system.

**Independent Test**: After merging a pull request, the run for `main` starts automatically and
the README status indicator reflects its result.

**Acceptance Scenarios**:

1. **Given** a commit lands on `main`, **When** it is pushed, **Then** the checks run on all three systems.
2. **Given** the latest `main` run passed, **When** someone opens the README, **Then** it shows a "passing" status that links to the run.

---

### User Story 3 - CI checks exactly what developers check locally (Priority: P2)

A contributor can reproduce any CI failure on their own machine by running the same commands
the project's quickstart already lists. CI does not invent extra or different checks.

**Why this priority**: When CI and local checks differ, contributors stop trusting both. This
keeps the existing quickstart as the single definition of "done".

**Independent Test**: Compare the gate list in CI with the quickstart gate list; they are the same
commands. Breaking a gate locally makes the same gate fail in CI.

**Acceptance Scenarios**:

1. **Given** the quickstart gates (format check, lint with warnings as errors, workspace tests, dependency check, property tests with 10,000 cases), **When** CI runs, **Then** it runs those same gates with the same settings.
2. **Given** a contributor reads the contributing notes, **When** they want to check a change before pushing, **Then** they find the exact command list CI uses.

---

### User Story 4 - Checks finish quickly (Priority: P3)

Contributors get results fast enough to keep working: repeated runs reuse previous build work
instead of starting from scratch every time.

**Why this priority**: Slow checks are tolerated but discourage small pull requests, which the
constitution asks for. Correctness of the checks matters more than speed.

**Independent Test**: Push two commits in a row to the same pull request; the second run is
noticeably faster than the first.

**Acceptance Scenarios**:

1. **Given** a pull request that only changes documentation or code, **When** checks run a second time, **Then** they reuse earlier build results and finish faster than the first run.
2. **Given** a new commit is pushed while a previous run for the same pull request is still in progress, **When** the new run starts, **Then** the outdated run is cancelled.

---

### Edge Cases

- **Operating-system-specific failure** (path separators, line endings): only that system's check
  fails; the others still complete and report (US1 scenario 3).
- **Line endings on Windows**: Windows may check files out with CRLF line endings; the format check
  MUST NOT fail just because of checkout line endings.
- **Pull request from a fork**: no secrets are available; all gates still run (FR-006).
- **A new security advisory** is published for a dependency between two runs: the dependency
  check fails even though no code changed. This is intended (constitution IV); the failure names the advisory.
- **Toolchain update**: a new stable Rust release adds a lint warning; the lint gate fails on the
  next run. This is intended and fixed in a follow-up change.
- **Documentation-only changes** still run the checks (simple and safe; cost is acceptable for a project this size).
- **Minimum supported Rust version**: the project declares 1.85 as its minimum. [NEEDS CLARIFICATION: Should CI also verify that the code builds and passes tests on the declared minimum version (1.85), not only on the latest stable?]

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Checks MUST run automatically for every pull request targeting `main` (on open and
  on every new commit) and for every push to `main`. A maintainer MUST also be able to start a run manually.
- **FR-002**: Checks MUST run on current versions of Windows, macOS and Linux.
- **FR-003**: The gates MUST be exactly the quickstart gates: format check, lint with warnings
  treated as errors (all targets), all workspace tests including documentation examples, property
  tests with 10,000 cases, and the dependency check (advisories, licenses, banned crates, sources).
- **FR-004**: [NEEDS CLARIFICATION: Do the operating-system-independent gates (format check and dependency check) run on all three systems as described, or once on one system, with lint and tests on all three?]
- **FR-005**: Each gate on each operating system MUST be reported as a separately named result,
  so a failure identifies both the system and the gate.
- **FR-006**: A failure on one operating system MUST NOT stop the other systems from completing
  and reporting.
- **FR-007**: The pull request MUST show one overall pass/fail result that a maintainer can mark as
  required before merging.
- **FR-008**: Checks MUST NOT require any secret, token or paid service, and MUST work for pull
  requests from forks. They MUST only need read access to the repository.
- **FR-009**: Checks MUST use the toolchain the repository declares (stable channel with format and
  lint components), so local and CI results match.
- **FR-010**: Repeated runs MUST reuse earlier build results where safe, and a newer commit on the
  same pull request MUST cancel the outdated run.
- **FR-011**: The README MUST show the current status of `main`, linked to the latest run.
- **FR-012**: Contributor documentation MUST list the exact gate commands CI runs.
- **FR-013**: Checks MUST NOT print or upload anything beyond build and test output (no telemetry,
  no artifacts containing user data). The project handles no user data in CI, but the privacy
  principle applies to tooling too.

### Key Entities

- **Gate**: one quality check (format, lint, tests, property tests, dependencies) with a pass/fail result.
- **Check run**: all gates for one commit on one operating system.
- **Overall status**: the combined result for one commit, shown on the pull request and the README.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of pull requests to `main` and pushes to `main` after this feature receive check
  results on all three operating systems without manual action.
- **SC-002**: For any failing run, a contributor can identify the failing operating system and gate
  from the pull request page alone, without opening logs, in under 30 seconds.
- **SC-003**: A complete run (all systems, all gates) finishes in under 15 minutes from a cold start
  and under 8 minutes when earlier build results can be reused.
- **SC-004**: Introducing a deliberate failure in each gate (format, lint, test, dependency) makes
  exactly that gate fail, verified once for each gate before the feature is considered done.
- **SC-005**: Zero secrets are configured for the checks.
- **SC-006**: The "CI not set up" exception no longer appears in the Complexity Tracking of plans
  written after this feature.

## Assumptions

- The project is hosted on GitHub (https://github.com/mrkhoa99/minuxkey), which provides free hosted
  runners for public repositories on all three operating systems.
- Making the overall check *required* for merging is a repository setting the maintainer turns on
  after the feature lands; the feature documents how.
- The benchmark is not part of CI: timing on shared machines is too noisy to gate on. It stays a
  local check (quickstart).
- Release packaging and installers are a separate roadmap item.
- The constitution already requires these checks on all three systems (Development Workflow &
  Quality Gates); this feature implements that rule rather than changing it.
