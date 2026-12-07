# Feature Specification: Linux Package and Release

**Feature Branch**: `015-linux-package`

**Created**: 2026-12-07

**Status**: Implemented (2026-12-07); device-tested 2026-12-07 on Ubuntu 26.04 (Q1–Q9; Q10 on the release)

**Builds on**: 014 Linux input method (IBus), which ships with a developer install script that
builds from source. 014's `contracts/dev-install.md` (what gets installed where) and the CI job
`linux (IBus)` (typing into the engine through a real ibus-daemon) are this feature's starting
point; 013 is the model for adding a platform to the release.

**Input**: User description: "015 Linux package and release"

## Clarifications

### Session 2026-12-07

- Q: Which package formats? → A: `.deb` only (Ubuntu, Debian, Linux Mint and derivatives), for
  x86_64 and ARM64. Flatpak/Snap can't host an IBus input method; `.rpm` (Fedora) and other
  formats are possible later features.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install MinuxKey from a download and start typing (Priority: P1) 🎯 MVP

A Linux user (Ubuntu, Debian, Linux Mint) downloads one package for their PC from the project's
GitHub release page, installs it with the system's usual tools (double-click in the software
installer, or one terminal command), adds MinuxKey in Settings → Keyboard, and types Vietnamese.
No Rust, no compiler, no cloning the repository.

**Why this priority**: until now only someone who builds from source can use MinuxKey on Linux.
This makes it usable by anyone, as 013 did for Windows.

**Independent Test**: on a fresh Ubuntu 24.04 (and 26.04) machine or VM that never had MinuxKey,
install the package for its architecture, log out and in, add MinuxKey under Settings →
Keyboard, and type the 014 manual test words in Text Editor.

**Acceptance Scenarios**:

1. **Given** a supported system without MinuxKey, **When** the user installs the package for
   their architecture, **Then** it installs without asking for anything beyond the system's
   usual administrator password, and pulls in nothing but what the system already offers.
2. **Given** the package installed, **When** the user logs out and in (or restarts IBus) and
   opens **Settings → Keyboard → Add Input Source → Vietnamese**, **Then** MinuxKey is listed and,
   once added, works as in 014: Telex/VNI, Ctrl+Shift, the VI/EN indicator and its menu.
3. **Given** an x86_64 PC or an ARM64 PC (including a VM on an Apple Silicon Mac), **When** the
   user picks the package named for that architecture, **Then** it installs and works; the
   package for the other architecture is refused by the system with its usual message.
4. **Given** the install finishes, **When** the user reads the release notes, **Then** they say
   what to do next (log out and in, add the input source, pick it with Super+Space).

---

### User Story 2 - Update and uninstall (Priority: P2)

A user with MinuxKey installed installs a newer package over it; their settings are kept and the
new version is used after they log out and in. Later they remove MinuxKey with the system's
usual tools, and nothing of it is left except, if they choose, their settings.

**Why this priority**: people only keep software they can update and remove cleanly; a first
release could ship with install alone if this slips.

**Independent Test**: install version N, choose VNI and the old tone style, install N+1, log out
and in, check the version (About) and the settings; then remove the package and check that
MinuxKey is gone from Add Input Source and no MinuxKey file remains outside the user's settings.

**Acceptance Scenarios**:

1. **Given** version N installed, **When** the user installs N+1, **Then** it succeeds, the
   settings (on/off, Telex/VNI, tone style) are kept, and N+1 is used after the next log-in or
   IBus restart.
2. **Given** MinuxKey installed, **When** the user removes the package, **Then** its program and
   IBus registration are gone, and MinuxKey no longer appears in Add Input Source.
3. **Given** the user removed the package, **When** they look in their home folder, **Then**
   their settings file is still there, and the release notes say how to delete it.
4. **Given** the developer install from 014 is present, **When** the user installs the package,
   **Then** the result is one working MinuxKey, and the docs say how to remove the developer
   copy.

---

### User Story 3 - Publish Linux with Mac and Windows from one version tag (Priority: P2)

When the maintainer pushes a version tag, the release workflow builds the Linux packages
alongside the macOS and Windows files and publishes all of them on the same GitHub release, each
with a SHA-256 checksum file and a build attestation. If any platform fails, nothing is
published. The next release (v0.3.0) is the first with all three systems.

**Why this priority**: without it there's no download for User Story 1; P2 only because a first
package could be attached by hand in an emergency.

**Independent Test**: push the next version tag: the release holds the macOS and Windows files
plus one Linux package per architecture, each with a `.sha256`; the checksums match;
`gh attestation verify <package> --repo mrkhoa99/minuxkey` succeeds; the package's version
matches the tag.

**Acceptance Scenarios**:

1. **Given** a version tag, **When** the release workflow runs, **Then** the Linux packages are
   built from the tagged source, carry the same version as the other files, and appear on the
   same release with their checksum files and attestations.
2. **Given** any platform's build fails, **When** the workflow stops, **Then** no release, file
   or Homebrew tap update is published.
3. **Given** a pull request, **When** CI runs, **Then** it builds the Linux packages too (without
   publishing), installs one on a clean system, checks that IBus lists MinuxKey and that typing
   works through it, and removes it, so a broken package is caught before a tag.
4. **Given** a published release, **When** a user reads its notes, **Then** they find a Linux
   section: which file to pick, install, adding the input source, verifying the download,
   update, uninstall, removing the settings, and privacy.

---

### Edge Cases

- **Desktop not using IBus** (for example KDE Plasma, which often uses Fcitx5): the package
  installs, but MinuxKey only appears where IBus is the input framework; the release notes say
  so and how to check.
- **Removing the package while MinuxKey is the selected input source**: GNOME may keep an entry
  that no longer works until the user removes it in Settings → Keyboard; the release notes say
  to remove it there first.
- **Installing the same version again** (reinstall/repair): succeeds, one working MinuxKey.
- **Installing an older version over a newer one**: allowed by the system's own tools as a
  downgrade; settings are kept.
- **An older system than supported** (for example Ubuntu 20.04): the package refuses to install
  with a clear message rather than installing something that won't start.
- **Upgrade while typing**: the running MinuxKey keeps working until IBus restarts; nothing
  typed is lost.
- **Several users on one PC**: one install serves all; each user adds MinuxKey and keeps their
  own settings.
- **The 014 issue of typing stopping after an idle screen lock** (manual-test row 35) is not in
  scope here; the package ships with the same behavior and the same trace option.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Each version tag MUST publish Linux packages on the same GitHub release as the
  macOS and Windows files: one `.deb` per architecture (x86_64 and ARM64), named with the version and
  architecture, each with a `.sha256` file in the same format as the others and a build
  attestation, built from the tagged source by the release workflow.
- **FR-002**: The release MUST stay all-or-nothing: if the Linux, Windows or macOS build fails,
  no release, file or Homebrew tap update is published.
- **FR-003**: The packages MUST be `.deb` packages, installable with the system's standard tools
  (the software installer, `apt`), and MUST work on Ubuntu 22.04, 24.04 and 26.04 and on
  Debian 12 or later. Other distributions (Fedora, Arch, …) keep the 014 build-from-source path,
  and the release notes say so.
- **FR-004**: Installing MUST put the program and IBus's registration where IBus finds them
  system-wide, declare IBus as a dependency, and need no build tools, network access at install
  time (beyond the system's own package download) or extra steps besides adding the input source.
- **FR-005**: Installing over an older version MUST keep each user's settings and MUST NOT need
  anyone to stop typing; the new version is used after the next log-in or IBus restart, and the
  release notes say so.
- **FR-006**: Removing the package MUST remove everything it installed. Users' settings files
  (in their home folders) MAY remain; the release notes MUST say how to delete them.
- **FR-007**: The package MUST replace a 014 developer install cleanly (one working MinuxKey);
  the docs MUST say how to remove the developer copy's leftover program.
- **FR-008**: The packages' metadata MUST name the version, the license (MIT OR Apache-2.0), the
  maintainer and the project page, and describe MinuxKey in one line.
- **FR-009**: The release notes MUST include a Linux section: which file to pick
  (architecture), install, log out and in, add the input source, verify the download (checksum
  and attestation), update, uninstall, removing the settings, the non-IBus-desktop note and
  privacy.
- **FR-010**: CI MUST build the packages on every pull request (without publishing), install one
  on a clean supported system, check that IBus lists MinuxKey and that the 014 end-to-end typing
  test passes against the installed program, then remove it and check nothing is left.
- **FR-011**: The packages are not signed by a distribution or a package repository (out of
  scope); the checksum and the build attestation are how a user verifies them.
- **FR-012**: Neither the package nor MinuxKey may log, store or send typed text, or connect to
  the network (constitution); installing runs no download of its own.

### Key Entities

- **Linux package**: one `.deb` per architecture per release; carries the program, the
  IBus registration, the license, the version and the dependency on IBus.
- **Release**: one GitHub release per tag, with the macOS files, the Windows installer, the Linux
  packages, a checksum file for each, and attestations for all.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user who has never used MinuxKey goes from the release page to typing Vietnamese
  in Text Editor in under 5 minutes, following the release notes, without a compiler.
- **SC-002**: The package installs and MinuxKey types correctly on at least Ubuntu 24.04 and
  26.04 (x86_64 or ARM64), checked by hand, and on every supported release checked automatically
  in CI.
- **SC-003**: After removing the package, no MinuxKey file remains outside users' home folders,
  and MinuxKey is not offered in Add Input Source.
- **SC-004**: A version tag produces the macOS, Windows and Linux files together on one release,
  and every file passes its checksum and attestation check. v0.3.0 is published this way.
- **SC-005**: An update from one version to the next keeps 100% of the user's settings.

## Assumptions

- Flatpak and Snap are out of scope: IBus finds input methods only among the system's own
  installed files, which a sandboxed app can't provide. `.rpm` (Fedora), an APT repository
  (automatic updates), a PPA, the Debian/Ubuntu archives and Fcitx5 are possible later features;
  until then users update by downloading the next package.
- The packages are built on the oldest supported system (or one compatible with it), so the
  program runs on all supported releases.
- GitHub's Linux runners (x86_64 and ARM64) build the packages; the release workflow's existing
  approval step and the macOS signing stay as they are; the Linux jobs need no secrets.
- The maintainer tests by hand on the Ubuntu 26.04 VM (ARM64) used for 014's device test, and
  on an x86_64 system where available.
- Adding MinuxKey to a user's input sources stays a manual step (Settings → Keyboard): a system
  package shouldn't change each user's desktop settings.
- The workspace version becomes 0.3.0 for the first release with all three systems.
- The constitution limits a feature to about 15 tasks; if planning produces more, the CI install
  test on older releases is split off.
