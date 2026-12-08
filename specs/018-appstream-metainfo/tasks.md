---
description: "Task list for feature 018 — AppStream description for the Linux package"
---

# Tasks: AppStream Description for the Linux Package

**Input**: Design documents from `specs/018-appstream-metainfo/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/metainfo.md](contracts/metainfo.md),
[quickstart.md](quickstart.md)

**Tests**: no Rust or engine change, so no new Rust tests (constitution II applies to
`minuxkey-core`, untouched). The description is tested by `scripts/linux/check-metainfo.sh`
(strict validation + the installed catalog entry) in CI and the release workflow, and the
broken-file case is proven once by hand (T007). All 015 checks keep passing. Every script stays
shellcheck-clean.

**Organization**: grouped by user story. Budget ≤ 15 tasks (this list: 9).

**Checking locally**: OrbStack/Docker on the Mac: build the package in `ubuntu:22.04` (015
quickstart), check it in `ubuntu:26.04` (this feature's quickstart "Automated").

**Maintainer steps (not agent tasks)**: quickstart M1–M3 on the Ubuntu 26.04 VM (T009).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: US1 installed catalog entry, US2 checks in CI and release

---

## Phase 1: Setup

- [X] T001 Create the description template `crates/minuxkey-linux/data/minuxkey.metainfo.xml.in`
  with the fields of data-model.md (research R3), `@VERSION@` and `@DATE@` as the only
  placeholders in `<release version="@VERSION@" date="@DATE@"/>`. Start from the draft that
  passed `appstreamcli validate --strict --no-net` on Ubuntu 26.04 (research R6). An XML comment
  at the top: what the file is (AppStream description, installed as
  `/usr/share/metainfo/io.github.mrkhoa99.minuxkey.metainfo.xml`), that
  `scripts/linux/package.sh` fills the placeholders, that the ID must never change (software
  centers and 019 key on it), and a link to `specs/018-appstream-metainfo/`.

---

## Phase 2: Foundational

- [X] T002 Change `scripts/linux/package.sh` (contracts/metainfo.md "package.sh"):
  - read the newest changelog entry's date from its signature line (the same line the
    maintainer is read from) and convert it with `date -d "…" +%F`; `die` with a clear message
    if it can't be read or converted;
  - install the filled template as
    `$root/usr/share/metainfo/io.github.mrkhoa99.minuxkey.metainfo.xml` and
    `$repo_root/docs/images/minuxkey-leaf.svg` as
    `$root/usr/share/icons/hicolor/scalable/apps/io.github.mrkhoa99.minuxkey.svg` (both 0644,
    with `install -D -m 0644`), next to the IBus component, before `Installed-Size` is measured;
  - comments for newcomers: what AppStream is, why the version and date come from the
    changelog (R4), why no install script is needed for the icon (R7);
  - update the header comment's file list. Build in `ubuntu:22.04` and check with
    `dpkg-deb --contents` that both files are there with the right modes, and that the
    filled description has the workspace version and the changelog date.

**Checkpoint**: the package carries the description and the icon.

---

## Phase 3: User Story 1 — The installed MinuxKey in the software catalog (P1) 🎯 MVP

**Goal**: after installing, the system's software catalog returns MinuxKey with its name,
summary, license, icon, links and version; the download page's "License unknown" is explained.

**Independent Test**: quickstart "Automated" in an `ubuntu:26.04` container: install the package
and `appstream`, run `scripts/linux/check-metainfo.sh <version>`: all checks pass;
`appstreamcli get --details io.github.mrkhoa99.minuxkey` shows the entry.

- [X] T003 [US1] Create `scripts/linux/check-metainfo.sh <version>` (contracts/metainfo.md
  "check-metainfo.sh"): `set -euo pipefail`; needs `appstreamcli` (fail clearly if missing or
  older than 1.0, which lacks `--strict`); checks 1–4 of the contract, each failure printed as
  `error: …` and counted, exit 1 if any failed. Checking `dump` output: match each expected
  line exactly (`<name>MinuxKey</name>`, `<summary>…</summary>`,
  `<project_license>MIT OR Apache-2.0</project_license>`,
  `<icon type="stock">io.github.mrkhoa99.minuxkey</icon>`, the homepage `url`,
  `version="<version>"`), so a missing license is caught even though the validator accepts it
  (R6). Header comment: usage, where it runs (installed package, AppStream ≥ 1.0: Ubuntu 26.04),
  link to the contract. Run it per quickstart against the T002 package: passes.
- [X] T004 [P] [US1] Docs for the download page (spec FR-008, US1 #5):
  - `docs/linux/release-notes.md`: in the "Potentially unsafe" bullet, add that App Center also
    shows "License unknown" for any downloaded package (it reads downloaded files through
    PackageKit, which doesn't report licenses); MinuxKey's license is MIT OR Apache-2.0; once
    installed, the system lists it as MinuxKey;
  - `docs/linux/manual-test.md`: correct the 015 Q2 note in the 2026-12-07 results row ("it
    reads AppStream metainfo, which the package doesn't ship" → PackageKit reports every
    downloaded package's license as unknown; see `specs/018-appstream-metainfo/research.md`
    R1); add a "Software catalog (018)" table with rows M1–M3 from the quickstart.

**Checkpoint**: US1 works and is explained; checked by hand in a container.

---

## Phase 4: User Story 2 — Checks in CI and the release (P2)

**Goal**: a broken description or a missing file fails the pull request and stops a release.

**Independent Test**: CI's `linux (package, amd64)` and `(…, arm64)` run the new steps green on
the PR; T007 shows a broken template fails `check-metainfo.sh`.

- [X] T005 [US2] `.github/workflows/ci.yml`, job `linux-package` (contracts/metainfo.md "CI"):
  - in "build the package", after `dpkg-deb --contents`: fail unless both
    `./usr/share/metainfo/io.github.mrkhoa99.minuxkey.metainfo.xml` and
    `./usr/share/icons/hicolor/scalable/apps/io.github.mrkhoa99.minuxkey.svg` are listed;
  - new step "AppStream description (Ubuntu 26.04)" after lintian, both architectures:
    `docker run --rm -v "$PWD:/src" -w /src -e DEBIAN_FRONTEND=noninteractive ubuntu:26.04`
    installing `./target/minuxkey_*.deb` and `appstream`, then
    `scripts/linux/check-metainfo.sh <version>` (version read from `Cargo.toml` as
    `package.sh` does);
  - update the job's header comment (018: the description is validated and the catalog entry
    checked). Check lintian's output on the PR: still no error (R7); add an override with a
    reason only if a tag is accepted on purpose.
- [X] T006 [P] [US2] `.github/workflows/release.yml`, job `linux`: the same "AppStream
  description (Ubuntu 26.04)" step after "build the package" and before the upload, so a package
  whose description fails is never published (015's all-or-nothing). Comment pointing to the
  contract.
- [X] T007 [US2] Prove the broken-file case (spec SC-003, quickstart "Broken on purpose") in
  containers: remove `<project_license>` from the template, rebuild, run `check-metainfo.sh`:
  fails with an `error:` line about the license; remove `<summary>` instead: the validator
  fails. Restore the template (`git diff` clean for it). Record the outputs in the journey
  (T008).

**Checkpoint**: CI green on the PR with the new steps on both architectures.

---

## Phase 5: Polish & Cross-Cutting

- [X] T008 [P] Records:
  - `docs/journey/018-appstream-metainfo.md`: commands run (specify → plan with the narrowing
    → tasks → implement), the planning finding (App Center's download page reads PackageKit,
    license hard-coded "unknown"; R1) and the decision to narrow; the validator checks done
    while planning (R5, R6) and T007's results; concepts for newcomers: what AppStream is (one
    XML file per component, collected into a catalog that software centers search), component
    IDs, how a repository's catalog differs from installed metainfo (why 019 is the real fix);
    no new Rust concepts in this feature, say so;
  - `docs/journey/README.md`: index row 018, and a decisions row (2026-12-07: 018 narrowed to
    the installed catalog entry; the download page's listing moves to 019);
  - `ROADMAP.md`: 018 row reworded to what it does (installed catalog entry, validated in CI;
    the download page keeps "License unknown", a PackageKit limit) and its status; 019 row:
    its repository needs an AppStream catalog (DEP-11) built from 018's description for App
    Center to show the proper page;
  - `specs/018-appstream-metainfo/spec.md` status → Implemented (date).
- [X] T009 Device test (maintainer runs; agent records results): quickstart M1–M3 on the Ubuntu
  26.04 VM (ARM64) with the `arm64` package from CI's artifact or built there; fill in the
  `docs/linux/manual-test.md` table from T004; if App Center doesn't list the installed
  MinuxKey (M2, best effort), record what it shows and add it to 019's roadmap row; update the
  ROADMAP 018 status with the result.

---

## Dependencies & Execution Order

- **T001** → **T002** (the script installs the template).
- **T002** → T003 (needs a package to check).
- **T003** → T005, T006 (the workflows run the script), T007.
- T004, T008: docs, any time after T001 ([P]); T008 finishes after T007.
- **T009** after T005 (CI artifact to test); last.

```text
T001 ─ T002 ─ T003 ─┬─ T005
                    ├─ T006
                    └─ T007 ─ T008
T004 (any time)              T009 (after T005)
```

## Parallel Example

```text
After T003: T005 (ci.yml) and T006 (release.yml) touch different files; T004 and T008 are docs.
```

## Implementation Strategy

1. **MVP (US1)**: T001–T004: the package carries a valid description; installed, the catalog
   shows MinuxKey; the release notes explain the download page.
2. **US2**: T005–T007: CI and the release check it every time.
3. **Finish**: T008–T009, then the next release carries it.
