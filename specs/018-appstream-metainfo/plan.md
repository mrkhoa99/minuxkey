# Implementation Plan: AppStream Description for the Linux Package

**Branch**: `018-appstream-metainfo` | **Date**: 2026-12-07 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/018-appstream-metainfo/spec.md`

## Summary

Add an AppStream description (`io.github.mrkhoa99.minuxkey`, kind `inputmethod`) and the leaf
icon to the 015 `.deb`, so the installed MinuxKey appears in the system's software catalog as
"MinuxKey" with its summary, license, icon and links; this same file is what 019's repository
catalog will be built from. `package.sh` fills the version and date from the sources it already
uses. CI and the release workflow install the package in an Ubuntu 26.04 container, validate the
description strictly and check the catalog entry. Research found that App Center's page for a
**downloaded** `.deb` can't be changed by the package (PackageKit reports "License unknown" for
every local file, R1), so the release notes say so and 015's manual-test note is corrected.

## Technical Context

**Language/Version**: no Rust change. XML (the description), Bash (`package.sh`, a new check
script), YAML (workflows).

**Primary Dependencies**: no new crate, no new package dependency. CI tools: `appstream`
(`appstreamcli`) from Ubuntu 26.04's archive, inside a container.

**Storage**: none.

**Testing**: CI `linux (package, amd64/arm64)`: contents check, `check-metainfo.sh` (strict
validation + catalog entry) in an Ubuntu 26.04 container, plus all 015 checks. A deliberately
broken template, once, while implementing (SC-003). Manual: quickstart M1–M3 on the 26.04 VM.

**Target Platform**: the 015 packages (Ubuntu 22.04/24.04/26.04, Debian 12+, amd64 and arm64);
App Center on Ubuntu 26.04 for the hand test.

**Project Type**: packaging metadata for an existing desktop input method.

**Performance Goals**: none.

**Constraints**: description valid under AppStream ≥ 1.0 with `--strict` (R6); no install
scripts and no new dependency (015); version and date from one source (R4); validation offline
(`--no-net`).

**Scale/Scope**: 2 new packaged files, 1 new script, 2 workflow steps, docs; ~9 tasks.

## Constitution Check

| Principle | How this plan complies | |
|---|---|---|
| I. Platform-agnostic core | No code change in any crate | ✅ |
| II. Test-first | No engine behavior. The description is checked automatically on every PR and release (validator + catalog entry), with the broken-file case proven once; manual rows M1–M3 added to the Linux checklist | ✅ |
| III. Correct Vietnamese | Unchanged | ✅ |
| IV. Privacy & safety | Static data only; no network (validation `--no-net`), no typed text, no `unsafe`, no new dependency | ✅ |
| V. Idiomatic, learnable | A short commented check script; the journey explains AppStream and why App Center's download page can't use it | ✅ |
| VI. Responsive | Unchanged | ✅ |
| VII. Spec-driven | Spec (narrowed by a recorded clarification), plan, research, contract, quickstart; journey entry 018 | ✅ |
| Small features first | ~9 tasks; ends with `appstreamcli get io.github.mrkhoa99.minuxkey` showing MinuxKey | ✅ |
| CI on three OSes | Existing jobs unchanged; new steps inside `linux (package)`, already in the `ci` gate | ✅ |

Post-design re-check (after Phase 1): unchanged, no violations.

## Project Structure

### Documentation (this feature)

```text
specs/018-appstream-metainfo/
├── spec.md
├── plan.md              # this file
├── research.md          # R1–R8
├── data-model.md        # description fields, icon
├── quickstart.md        # automated check, broken-file check, manual M1–M3
├── contracts/
│   └── metainfo.md      # template, package.sh, check script, CI, release, docs
└── checklists/requirements.md
```

### Source Code (repository root)

```text
crates/minuxkey-linux/data/
└── minuxkey.metainfo.xml.in       # NEW: AppStream description template
scripts/linux/
├── package.sh                     # CHANGED: install the description and the icon
└── check-metainfo.sh              # NEW: validate + check the installed catalog entry
.github/workflows/
├── ci.yml                         # CHANGED: linux (package): contents + AppStream steps
└── release.yml                    # CHANGED: linux: AppStream step before upload
docs/linux/
├── release-notes.md               # CHANGED: "License unknown" explained
└── manual-test.md                 # CHANGED: 015 Q2 note corrected; rows M1–M3
ROADMAP.md, docs/journey/018-appstream-metainfo.md, docs/journey/README.md
```

**Structure Decision**: the template sits next to IBus's `minuxkey.xml.in` in the Linux crate's
`data/` folder and is filled the same way; the icon stays in `docs/images/` (one copy).

## Phase 0 / Phase 1 outputs

- [research.md](research.md): App Center and PackageKit (R1), ID and names (R2), fields (R3),
  version and date (R4), installed catalog entry (R5), validation (R6), lintian (R7), privacy
  (R8).
- [data-model.md](data-model.md), [contracts/metainfo.md](contracts/metainfo.md),
  [quickstart.md](quickstart.md).

## Complexity Tracking

None.
