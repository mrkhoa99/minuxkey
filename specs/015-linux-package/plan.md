# Implementation Plan: Linux Package and Release (`.deb`)

**Branch**: `015-linux-package` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/015-linux-package/spec.md`

## Summary

Package the 014 IBus engine as a `.deb` for x86_64 and ARM64 and publish it on the same GitHub
release as the macOS and Windows files. A shell script (`scripts/linux/package.sh`) builds the
release binary on Ubuntu 22.04, lays out four files (the program in `/usr/libexec`, IBus's
component, copyright, changelog) and runs `dpkg-deb`; dependencies come from `dpkg-shlibdeps`
plus `ibus`. No install scripts: IBus picks up the new input method at the next log-in. CI
builds, lints, installs, types into and removes the package on every supported release; the
release workflow gains a `linux` job that the publishing `macos` job waits for, keeping
releases all-or-nothing. First release with all three systems: v0.3.0.

## Technical Context

**Language/Version**: Rust (edition 2024, MSRV 1.85) for the unchanged engine; Bash for the
packaging script; YAML for the workflows.

**Primary Dependencies**: no new crates. Build tools already on Debian/Ubuntu and GitHub's
runners: `dpkg-deb`, `dpkg-shlibdeps` (`dpkg-dev`), `gzip`, `lintian` (CI only).

**Storage**: none new (014's per-user settings file, untouched by the package).

**Testing**: CI `linux (package)`: lintian, install, 014's end-to-end test against the installed
files (`ibus-smoke-test.sh --installed`), removal check; containers for Ubuntu 24.04, 26.04 and
Debian 12. Manual: quickstart Q1–Q10 on the Ubuntu 26.04 VM.

**Target Platform**: Ubuntu 22.04, 24.04, 26.04 and Debian 12+, x86_64 (`amd64`) and ARM64
(`arm64`), with IBus ≥ 1.5.26.

**Project Type**: packaging and release automation for an existing desktop input method.

**Performance Goals**: none new; release build as today.

**Constraints**: binary built against glibc ≤ 2.35 (built on 22.04); no maintainer scripts; no
network at install; release stays all-or-nothing; the Linux jobs need no secrets.

**Scale/Scope**: two `.deb` files per release; ~13 tasks.

## Constitution Check

| Principle | How this plan complies | |
|---|---|---|
| I. Platform-agnostic core | No code change in `minuxkey-core` or the engine; packaging only | ✅ |
| II. Test-first | No new engine behavior. The package is tested automatically (install, type, remove) on every supported release in CI, and by the manual checklist (constitution: frontends need a manual checklist) | ✅ |
| III. Correct Vietnamese | Same engine and adapter as 014 | ✅ |
| IV. Privacy & safety | Package installs the 014 program unchanged; no install scripts, no downloads at install; no `unsafe` added; no new dependency for the program (tools only, R1) | ✅ |
| V. Idiomatic, learnable | A readable script instead of a packaging framework (R1); each step commented; the journey explains Debian packaging for newcomers | ✅ |
| VI. Responsive | Unchanged | ✅ |
| VII. Spec-driven | Spec, plan, research, contracts, quickstart; journey entry 015 | ✅ |
| Small features first | ~13 tasks; ends with a downloadable package typing in Text Editor | ✅ |
| CI on three OSes | Existing jobs unchanged; `linux (package)` added to the `ci` gate | ✅ |

Post-design re-check (after Phase 1): unchanged, no violations. No complexity to justify.

## Project Structure

### Documentation (this feature)

```text
specs/015-linux-package/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R11
├── data-model.md        # package fields and files; the release's files
├── quickstart.md        # automated and manual validation
├── contracts/
│   ├── package.md       # package.sh, data files, checks, smoke-test --installed, dev-install changes
│   └── release.md       # release.yml linux job, notes, verification
└── checklists/requirements.md
```

### Source Code (repository root)

```text
scripts/linux/
├── package.sh                     # NEW: build target/minuxkey_<v>_<arch>.deb
├── ibus-smoke-test.sh             # CHANGED: --installed mode
└── dev-install.sh                 # CHANGED: refuse over the package; uninstall leaves it alone
crates/minuxkey-linux/data/
├── minuxkey.xml.in                # 014, unchanged
├── copyright                      # NEW: Debian copyright file (MIT and Apache-2.0)
├── changelog                      # NEW: Debian changelog, one entry per version
└── lintian-overrides              # NEW: accepted lintian tags, with reasons
.github/workflows/
├── ci.yml                         # CHANGED: linux (package) job, in the ci gate
└── release.yml                    # CHANGED: linux job; macos needs [windows, linux]; .deb files published
docs/linux/
├── release-notes.md               # NEW: Linux section of the release notes
├── README.md                      # CHANGED: install from the package first; source second
└── manual-test.md                 # CHANGED: package rows (quickstart Q1–Q10)
README.md, README.en.md, ROADMAP.md, CONTRIBUTING.md, docs/journey/015-linux-package.md
Cargo.toml                         # version 0.3.0 (release preparation)
```

**Structure Decision**: no new crate; the package is assembled from the existing
`minuxkey-linux` binary by a script, like `scripts/macos/package.sh` and
`scripts/windows/package.ps1` do for their platforms.

## Phase 0 / Phase 1 outputs

- [research.md](research.md): build approach (R1), Ubuntu 22.04 build and glibc (R2),
  dependencies (R3), file layout (R4), no install scripts (R5), update/remove (R6), developer
  install (R7), CI (R8), release workflow (R9), version (R10), privacy (R11).
- [data-model.md](data-model.md), [contracts/package.md](contracts/package.md),
  [contracts/release.md](contracts/release.md), [quickstart.md](quickstart.md).

## Complexity Tracking

None.
