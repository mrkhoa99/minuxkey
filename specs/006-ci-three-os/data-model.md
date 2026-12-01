# Data Model: CI on Windows, macOS and Linux

There is no application data; these are the parts of the CI configuration and how they relate.

## Trigger

| Event | Runs | Cancelled by a newer commit? |
|---|---|---|
| `pull_request` to `main` (opened, new commit, reopened) | all jobs | yes, same PR |
| `push` to `main` | all jobs | no |
| `workflow_dispatch` (manual) | all jobs | no |

## Gate → job

| Gate | Command (same as quickstart) | Job | Systems |
|---|---|---|---|
| Format | `cargo fmt --all --check` | `format` | macOS |
| Dependencies | `cargo deny check` | `dependencies` | macOS |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | `lint (<os>)` | macOS, Linux, Windows |
| Tests | `cargo test --workspace` | `test (<os>)` | macOS, Linux, Windows |
| Property tests | `PROPTEST_CASES=10000 cargo test -p minuxkey-core --test properties` | `test (<os>)` (second step) | macOS, Linux, Windows |
| MSRV | `cargo +1.85 test --workspace --locked` | `msrv (Rust 1.85)` | Linux |

## Overall status (`ci` job)

```text
format ─┐
dependencies ─┤
lint (×3) ─────┼──▶ ci: success only if every job above is `success`
test (×3) ─────┤      (runs even if some failed: `if: always()`)
msrv ──────────┘
```

`ci` is the one check a maintainer marks as required for merging (FR-007).
