# Implementation Plan: Homebrew cask

**Branch**: `011-homebrew-cask` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/011-homebrew-cask/spec.md`

## Summary

Mac users install, upgrade and remove MinuxKey with Homebrew, from the maintainer's own tap
`mrkhoa99/homebrew-tap`. The work has three parts:

- **A new download in each release.** It also attaches a signed, notarized, stapled
  `MinuxKey-<version>.zip` of the app. `package.sh` staples the ticket the `.pkg`
  notarization already produced, then archives the app with `ditto` (research R3).
- **The cask.** It lives in this repository as a template, `packaging/homebrew/minuxkey.rb.in`.
  It uses Homebrew's `input_method` artifact, which installs into `~/Library/Input Methods`
  with no password (R1). It restarts MinuxKey after an upgrade with
  `postflight_steps { terminate_process }`, stops it on uninstall with `signal:`, and removes
  the settings with `zap` (R4, R5). Its caveats explain the manual Input Sources step (R6).
- **Automatic tap updates.** After the GitHub release is published, the release workflow runs
  `scripts/release/update-tap.sh`. The script renders the cask with the version and the
  `.zip` checksum, audits it, and pushes it to the tap using a token that can only write to
  the tap (R10). The same script is the manual fallback.

On every pull request, CI renders the cask and runs `brew style` (R9). The roadmap is
renumbered (R11). MinuxKey's Rust code doesn't change.

## Technical Context

**Language/Version**: Bash (scripts), Ruby (the Homebrew cask, Homebrew's own syntax), YAML
(GitHub Actions). There is no Rust change: Rust stable, edition 2024, MSRV 1.85 as before.

**Primary Dependencies**:
- Homebrew 4+ on users' Macs. Checked against 7.0.18.
- Apple tools already used by 010: `codesign`, `notarytool`, `stapler`, `ditto`, `spctl`.
- `gh` CLI, already used by the release workflow.

**Storage**: None new. The cask's `zap` removes the 010 settings plist.

**Testing**:
- `brew style` on the rendered cask, in CI on every pull request.
- `brew audit --cask --online --strict` before every tap push.
- `shellcheck` and `actionlint`.
- `package.sh --unsigned` produces the `.zip`.
- A local cask install from a file URL, in a separate macOS user account.
- The manual checklist rows (quickstart).

**Target Platform**: macOS 13+ (Apple silicon and Intel; universal app from 010).

**Project Type**: Distribution and packaging for the existing desktop input method.

**Performance Goals**: The cask reflects a new release within 30 minutes of the tag (SC-003). The
tap step adds under a minute to the release run.

**Constraints**:
- No administrator password.
- No network use by MinuxKey (constitution IV).
- The tap token is limited to one repository and lives only in the `release` environment.
- A failed tap update leaves the release untouched.

**Scale/Scope**: One cask, one new release asset, two scripts, one CI job, one workflow step, docs.
That is about 12 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|---|---|---|
| I. Platform-agnostic core | ✅ | `minuxkey-core` untouched; packaging only. |
| II. Test-first engine | ✅ n/a | No engine change. The frontend's manual checklist gains Homebrew rows (quickstart Q1–Q6), as II requires for frontends. |
| III. Correct Vietnamese | ✅ n/a | No behavior change. |
| IV. Privacy & safety | ✅ | MinuxKey still makes no network requests and has no update check: Homebrew updates it (FR-014). `zap` removes only the settings plist, which holds no typed text. No `unsafe`. The new dependency is a *service* (the tap repository), justified in research R8/R10. Its credential has write access to that one repository only. |
| V. Idiomatic, learnable Rust | ✅ | No Rust change. Scripts follow the 010 style: `set -euo pipefail`, comments for newcomers, shellcheck clean. |
| VI. Responsive | ✅ n/a | Nothing on the key path. |
| VII. Spec-driven & transparent | ✅ | This spec/plan/tasks; the journey entry `docs/journey/011-homebrew-cask.md`. |
| Small features first (≤ 15 tasks) | ✅ | About 12 tasks. |
| CI on 3 OSes | ✅ | Unchanged. The new `cask` job joins the `ci` gate. |

No violations, so the Complexity Tracking table stays empty.

**Post-design re-check**: ✅ The design (data-model, contracts, quickstart) adds no code to
the app and no new crate. It also adds no secret beyond `HOMEBREW_TAP_TOKEN`, which is
justified above.

## Project Structure

### Documentation (this feature)

```text
specs/011-homebrew-cask/
├── plan.md              # This file
├── research.md          # Phase 0: R1–R12
├── data-model.md        # Phase 1: app archive, cask, tap, token
├── quickstart.md        # Phase 1: validation guide (Q1–Q6)
├── contracts/
│   ├── cask.md          # What `brew install/upgrade/uninstall` does for users
│   └── release.md       # Release-workflow additions: .zip asset, tap update, secret
├── checklists/requirements.md
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
packaging/homebrew/
└── minuxkey.rb.in              # NEW: the cask template (@VERSION@, @SHA256@)
scripts/macos/package.sh        # + step: staple the app, ditto → MinuxKey-<version>.zip
scripts/release/
├── render-cask.sh              # NEW: VERSION SHA256 → cask on stdout
└── update-tap.sh               # NEW: vX.Y.Z [TAP_DIR] → render, audit, commit, push
.github/workflows/
├── ci.yml                      # + job `cask` (render + brew style), in the `ci` gate
└── release.yml                 # + .zip checksum/upload/attestation; + "update the Homebrew tap" step
docs/macos/release-notes.md     # + Homebrew section, .zip line
docs/macos/manual-test.md       # + rows H1–H6
README.md, CONTRIBUTING.md      # Homebrew route; tap repo + token setup, manual tap update
ROADMAP.md + ~30 references     # renumber 011→012, 012→013, 013→014; add 011
docs/journey/011-homebrew-cask.md, docs/journey/README.md
```

The tap repository (`mrkhoa99/homebrew-tap`, created by the maintainer) receives only
`Casks/minuxkey.rb` (rendered) and a README. Its initial README content is part of
`CONTRIBUTING.md`'s setup steps.

**Structure Decision**: `packaging/homebrew/` is a new top-level folder for distribution
metadata that isn't part of a crate. Windows and Linux packaging (012, 013) can sit beside it.
The scripts go into the existing `scripts/release/`, next to `check-version.sh`.

## Complexity Tracking

No violations.
