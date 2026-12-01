# Contract: CI checks

What contributors, branch protection and the README rely on. Renaming any of these is a breaking
change for branch protection and must update this file.

| Item | Value |
|---|---|
| Workflow file | `.github/workflows/ci.yml` |
| Workflow name (badge) | `CI` |
| Required check (branch protection) | `ci` (covers everything except the macOS checks) |
| Non-blocking checks | `lint (macOS)`, `test (macOS)`: reported on every PR, not part of `ci` |
| Other checks | `format`, `dependencies`, `lint (macOS)`, `lint (Linux)`, `lint (Windows)`, `test (macOS)`, `test (Linux)`, `test (Windows)`, `msrv (Rust 1.85)` |
| Triggers | PRs to `main`, pushes to `main`, manual (`workflow_dispatch`) |
| Token permissions | `contents: read` only |
| Secrets | none |
| Artifacts uploaded | none |
| README badge | `https://github.com/mrkhoa99/minuxkey/actions/workflows/ci.yml/badge.svg?branch=main`, linking to the workflow's runs |

## Turning on "required" (maintainer, once, after merge)

GitHub → Settings → Branches (or Rules) → add a rule for `main` → "Require status checks to pass"
→ select **`ci`**. Documented in CONTRIBUTING.md.
