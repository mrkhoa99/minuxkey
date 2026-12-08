# Feature Specification: AppStream Description for the Linux Package

**Feature Branch**: `018-appstream-metainfo`

**Created**: 2026-12-07

**Status**: Implemented (2026-12-07; narrowed while planning, see Clarifications); device test 2026-12-08: M1, M3 pass; M2 (best effort) not listed, left to 019

**Builds on**: 015 Linux package and release. In 015's device test (Ubuntu 26.04, App Center),
opening the downloaded `.deb` showed the package name in lowercase ("minuxkey"), "License
unknown" and a generic icon (`docs/journey/015-linux-package.md`, Step 3). **Prepares** 019 (APT
repository): software centers describe repository packages from the AppStream catalog, which is
built from the description file this feature adds.

**Input**: User description: "018 App Center listing for the Linux package: an AppStream
metainfo file (/usr/share/metainfo/, component type inputmethod) in the .deb, so Ubuntu's App
Center and GNOME Software show "MinuxKey" with its license (MIT OR Apache-2.0), icon, summary and
project link instead of "minuxkey", "License unknown" and a generic icon (seen in the 015 device
test); checked with appstreamcli validate in CI. The "Potentially unsafe" warning for downloaded
packages stays (only a store or APT repository removes it). Demo: open the .deb in App Center and
see the name, license and icon."

## Clarifications

### Session 2026-12-07

- Finding during planning (research R1): App Center's page for a **downloaded** `.deb` takes
  everything from PackageKit's details of the file, which never read a description file inside
  the package, and PackageKit's apt backend reports every package's license as "unknown". No
  file in the package can change that page; only a package from a repository (019), described by
  the AppStream catalog, gets a proper page.
- Q: Narrow 018, merge it into 019, or drop it? → A: **Narrow 018**: ship a validated AppStream
  description and the icon (groundwork for 019, visible once installed), check them in CI, and
  say plainly that the download page keeps "License unknown". The demo becomes the installed
  MinuxKey in the system's software catalog.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The system knows MinuxKey by its proper name once installed (Priority: P1) 🎯 MVP

A Linux user installs the MinuxKey package. From then on, the system's software catalog (what
App Center, GNOME Software and the `appstreamcli` tool search) describes it as "MinuxKey", with
the leaf icon, a one-line summary ("Vietnamese input method: Telex and VNI"), a short
description, the license "MIT OR Apache-2.0", the developer and links to the project and its
issue tracker. A search for "Vietnamese", "Telex" or "VNI" finds it.

**Why this priority**: it is the part of the listing a package can fix on its own, and the same
description is what 019's repository catalog will show before installing.

**Independent Test**: install a package built from this branch on Ubuntu 26.04 (the device-test
VM or a container), refresh the system's software catalog, and ask it for MinuxKey by its ID and
by searching "Vietnamese": the entry has the right name, summary, license, icon and links.

**Acceptance Scenarios**:

1. **Given** the package installed, **When** the system's software catalog is queried for
   MinuxKey, **Then** it returns one entry named "MinuxKey" (capital M and K), of the input
   method kind, with the one-line summary, the license "MIT OR Apache-2.0", the developer name,
   the home page and issue tracker links, and the release version equal to the package version.
2. **Given** the same, **When** the catalog is searched for "Vietnamese", "Telex" or "VNI",
   **Then** MinuxKey is among the results.
3. **Given** the same, **When** a software center shows the entry, **Then** it uses the MinuxKey
   leaf icon (installed with the package), not a generic one.
4. **Given** the description, **When** a user reads it, **Then** it says in plain words what
   MinuxKey is (a Vietnamese input method with Telex and VNI), that it works where IBus is the
   input framework, that it never sends or stores typed text, and the one step after installing
   (add it in Settings → Keyboard).
5. **Given** a user opens the **downloaded** `.deb` in App Center before installing, **When**
   they read the page, **Then** it still says "License unknown" (a PackageKit limit, research
   R1), and the release notes say so next to the existing "Potentially unsafe" note.

---

### User Story 2 - Catch a broken description before it ships (Priority: P2)

When the maintainer changes the description or the package, CI validates the description against
the AppStream rules and checks that the package carries it and the icon, so a typo or a missing
file is caught on the pull request, not on a user's screen or in 019's catalog.

**Why this priority**: the description only helps if it stays valid release after release; it
comes second because the first file can be checked by hand.

**Independent Test**: on a pull request, CI's Linux package job validates the description taken
from the built package and checks the installed catalog entry; break the description on purpose
(for example, remove the license) and see the job fail.

**Acceptance Scenarios**:

1. **Given** a pull request, **When** CI builds the Linux packages, **Then** it validates the
   description from the package with the standard validator and fails on any error or warning.
2. **Given** a built package, **When** CI inspects it, **Then** the description and the icon are
   at their standard locations, and the description's release version matches the package
   version.
3. **Given** a release tag, **When** the release workflow builds the packages, **Then** the same
   checks run before anything is published.

---

### Edge Cases

- **The App Center page of a downloaded `.deb`** keeps the lowercase package name, "License
  unknown", the generic icon and "Potentially unsafe … Unknown publisher": out of reach of the
  package (R1); 019 is the fix. The summary and description on that page already come from the
  package's own metadata (015) and stay as they are.
- **Software centers read the catalog when they start**: a software center that was open during
  the install may only show MinuxKey after it is reopened.
- **Terminal installs** (`apt`, `dpkg`): unchanged; the description is simply there.
- **Updating from 0.3.x**: the description and icon arrive with the update and leave with the
  package (015's "nothing is left after removal" check still holds).
- **The 014 developer install** (`dev-install.sh`) installs no description; nothing changes for
  developers.
- **The input source list in GNOME Settings** shows the name IBus gives; not changed here.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Linux package MUST include a software description in the AppStream standard,
  at the standard system location, describing MinuxKey as an input method component with a
  stable, globally unique ID.
- **FR-002**: The description MUST give: the name "MinuxKey"; a one-line summary; a short
  description (what it is, Telex and VNI, works where IBus is the input framework, no network and
  no stored typed text, the "add it in Settings → Keyboard" step); the license of the
  description itself and of the program (MIT OR Apache-2.0); the developer; the home page and
  issue tracker links; search keywords (Vietnamese, Telex, VNI, IBus); the release version and
  date; and the icon.
- **FR-003**: The package MUST include the MinuxKey leaf icon at the standard system icon
  location, under the name the description refers to.
- **FR-004**: The description's version and date MUST come from the same single source as the
  package's (the workspace version and its changelog entry), so they can't fall out of date.
- **FR-005**: CI MUST validate the description from the built package with the standard
  validator on every pull request and in the release workflow, and fail on errors and warnings.
- **FR-006**: CI MUST check that the built package contains the description and the icon, and
  that after installing it the system's software catalog returns MinuxKey with the expected name
  and version.
- **FR-007**: The 015 package checks (lintian, install, type, reinstall, remove, nothing left)
  MUST stay green; no new package dependency is added.
- **FR-008**: The release notes and the Linux manual test MUST say that the downloaded package's
  App Center page shows "License unknown" because of PackageKit, and correct 015's note that
  blamed the missing description.
- **FR-009**: The description MUST NOT promise anything MinuxKey doesn't do (no features from
  later roadmap items). Nothing here may make network requests, log or store typed text
  (constitution); the description is static data.

### Key Entities

- **Software description (AppStream metainfo)**: one static file per package: ID, kind (input
  method), name, summary, description, licenses, developer, links, keywords, icon, releases.
- **Icon**: the existing MinuxKey leaf (`docs/images/minuxkey-leaf.svg`), installed as a system
  icon under the description's icon name.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After installing the package on Ubuntu 26.04, the system's software catalog
  returns MinuxKey with 6 of 6 items right: name, summary, license, icon, home page and version;
  checked automatically in CI and by hand on the device-test VM.
- **SC-002**: The standard validator reports zero errors and zero warnings on the description,
  on every pull request and release.
- **SC-003**: A deliberately broken description (missing license or summary) makes CI fail.
- **SC-004**: All 015 package checks keep passing on every supported system, with no new
  package dependency.
- **SC-005**: Best effort, by hand on the VM: App Center or GNOME Software finds the installed
  MinuxKey by searching "MinuxKey" or "Vietnamese" and shows its name and icon. If neither
  does, the result is recorded in the manual test and 019 takes it up.

## Assumptions

- The "Potentially unsafe" warning, "Unknown publisher" and the download page's "License
  unknown" are out of scope (R1); 019 (APT repository with an AppStream catalog) is the fix.
- Screenshots are optional for input methods and left out (no window to show).
- The existing leaf SVG is the icon; no new artwork.
- English only; a Vietnamese translation of the description is a possible later addition.
- Ubuntu 26.04 is the hand-tested system; other software centers are not tested.
- This feature doesn't cut a release; the next release after v0.3.0 carries it.
