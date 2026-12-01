# Contributing to MinuxKey

Thanks for helping. MinuxKey is built in the open with [GitHub Spec Kit](https://github.com/github/spec-kit),
and the rules every change follows are in the [constitution](.specify/memory/constitution.md).

## How a change is made

1. Every feature goes through the Spec Kit flow: `/speckit-specify` → (`/speckit-clarify`) →
   `/speckit-plan` → `/speckit-tasks` → (`/speckit-analyze`) → `/speckit-implement`. Artifacts
   live in `specs/NNN-feature-name/`; the order of work is in [ROADMAP.md](ROADMAP.md).
2. Work on a branch named after the feature (`NNN-feature-name`) and open a pull request to `main`.
3. Commits follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`,
   `docs:`, `test:`, `refactor:`, `ci:`, `chore:`).
4. Add what you learned to the feature's entry in [docs/journey/](docs/journey/).

## The checks (what CI runs)

CI runs exactly these commands, so running them locally reproduces any CI failure.
Prerequisites: Rust via `rustup` (the toolchain is pinned in `rust-toolchain.toml`) and
`cargo install cargo-deny`.

| Check | Command | Runs in CI on |
|---|---|---|
| `format` | `cargo fmt --all --check` | Linux |
| `dependencies` | `cargo deny check` | Linux |
| `lint (…)` | `cargo clippy --workspace --all-targets -- -D warnings` | macOS, Linux, Windows |
| `test (…)` | `cargo test --workspace` | macOS, Linux, Windows |
| `test (…)`, second step | `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties` | macOS, Linux, Windows |
| `msrv (Rust 1.85)` | `rustup toolchain install 1.85 --profile minimal` then `cargo +1.85 test --workspace --locked` | Linux |
| `ci` | passes only when all of the above passed, **except** `lint (macOS)` and `test (macOS)` | — |

The workflow is [.github/workflows/ci.yml](.github/workflows/ci.yml). A pull request shows one
check per gate and system, e.g. `test (Windows)`: the name tells you what failed and where.
Click it for the log.

The macOS checks (`lint (macOS)`, `test (macOS)`) still run on every pull request but don't
block merging: GitHub's hosted macOS runners are often unavailable. Run the commands above on a
Mac before pushing changes to the macOS frontend.

Not run in CI: the benchmark (`cargo bench -p minuxkey-core`; shared machines are too noisy to
gate on) and the macOS input method's manual checklist ([docs/macos/manual-test.md](docs/macos/manual-test.md)).

## For the maintainer: make `ci` required

Once, after the CI workflow is on `main`: GitHub → **Settings** → **Rules** (or **Branches**) →
add a rule for `main` → **Require status checks to pass** → select **`ci`**. Require only `ci`:
it already depends on every other check, and individual check names may change.

## Privacy

MinuxKey never logs, stores or sends typed text (constitution IV). That applies to tests,
debugging aids and CI too: no telemetry, and no artifacts containing user data.
