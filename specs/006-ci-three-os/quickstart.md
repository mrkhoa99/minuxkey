# Quickstart: validate feature 006

## 1. Static check of the workflow (local)

```bash
brew install actionlint   # once
actionlint .github/workflows/ci.yml
```

Expected: no output.

## 2. The real run (GitHub)

Push the branch and open a pull request to `main`. Expected on the PR page:
`format`, `dependencies`, `lint (macOS|Linux|Windows)`, `test (macOS|Linux|Windows)`,
`msrv (Rust 1.85)` and `ci`, all green (SC-001). Note the duration of this first, cold run
(SC-003: < 15 min).

Push one more commit (e.g. a comment change) and note the cached duration (< 8 min). Push again
while it runs: the older run is cancelled (FR-010).

## 3. Each gate fails on purpose (SC-004)

On a throwaway branch, one commit per row; each must turn **only** the listed check red. Revert
after each.

| Break | Expected red check |
|---|---|
| Misformat a line in `crates/minuxkey-core/src/lib.rs` | `format` |
| Add `let x = 1;` (unused) in a function | `lint (…)` on all three |
| Change one expected value in `tests/telex_table.rs` | `test (…)` on all three |
| Remove `"MIT"` from `allow` in `deny.toml` | `dependencies` |
| Use `slice.get_disjoint_mut` (stable since 1.86) in a test | `msrv (Rust 1.85)` |

`ci` turns red in every row.

## 4. Same commands locally (US3)

The commands in CONTRIBUTING.md are exactly the ones in `ci.yml`; running them locally reproduces
any CI failure.
