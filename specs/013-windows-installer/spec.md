# Feature Specification: Windows Installer and Release

**Feature Branch**: `013-windows-installer`

**Created**: 2026-12-03

**Status**: Draft

**Builds on**: 012 Windows input method, whose User Stories 4–5 and FR-013–FR-016a moved here
(012 research R14). 012's `contracts/installer.md` and research R5 (three architectures), R10
(installer, default keyboard) and R11 (release workflow) are this feature's starting point.

**Input**: User description: "013 Windows installer and release: each version tag publishes a Windows installer (MinuxKey-<version>-setup.exe) on the same GitHub release as the macOS files, with a SHA-256 checksum file and a build attestation, built from the tagged source by the release workflow; if either platform's build fails, nothing is published. One installer works on x64 and ARM64 Windows 10/11 PCs (all three DLL builds inside: x64, x86 for 32-bit apps, ARM64 via an Arm64X forwarder so emulated x64 apps work too). It asks for administrator approval once, installs to C:\Program Files\MinuxKey, registers MinuxKey as a Vietnamese keyboard and adds it to the user's language list, and offers a "Use MinuxKey as my default keyboard" checkbox (ticked by default) that sets the default input method, turns on per-window input and unassigns Windows' Ctrl+Shift layout hot key, undoing only what it changed on uninstall. Upgrading over an older version replaces in-use DLLs safely and keeps settings. Uninstalls cleanly from Settings → Apps. Release notes explain the SmartScreen warning for the unsigned installer and how to verify the download. Builds on 012's contracts/installer.md and research R5, R10, R11. Out of scope: code signing, Microsoft Store, winget, Linux. Target release: v0.2.0, the first with both Mac and Windows downloads."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install MinuxKey and start typing (Priority: P1) 🎯 MVP

A Windows user downloads one installer from the project's GitHub release page, runs it, approves
the administrator prompt once, and MinuxKey is ready: it's listed under Vietnamese, selected
after the next sign-in, unlock or UAC prompt, and Ctrl+Shift switches VI/EN. No command line, no
Rust, no manual registration.

**Why this priority**: until now only the maintainer, with the developer scripts, could use
MinuxKey on Windows. This is what makes it usable by anyone.

**Independent Test**: on a Windows 10 or 11 PC that never had MinuxKey (x64, and ARM64 where
available), run the installer with the checkbox ticked, sign out and in, open Notepad and type
the 012 manual test words; then repeat on another PC (or after uninstalling) with the checkbox
unticked.

**Acceptance Scenarios**:

1. **Given** a PC without MinuxKey, **When** the user runs the installer and approves the
   administrator prompt, **Then** MinuxKey is installed, listed as a keyboard under Vietnamese
   (Vietnamese is added to the user's languages if missing), and can be picked at once.
2. **Given** the last page's **"Use MinuxKey as my default keyboard"** checkbox, ticked by
   default, **When** the user finishes with it ticked, **Then** MinuxKey is the default input
   method, each app window keeps its own keyboard, and Windows' own Ctrl+Shift layout shortcut
   is off, so after a sign-in, an unlock or a UAC prompt the user is still on MinuxKey and
   Ctrl+Shift switches VI/EN. The page says that choosing a keyboard then affects only the
   current window.
3. **Given** the same page, **When** the user unticks the checkbox, **Then** none of those three
   Windows settings change.
4. **Given** Windows shows "Windows protected your PC" (SmartScreen) for the unsigned installer,
   **When** the user follows the release notes ("More info → Run anyway"), **Then** the install
   proceeds. The release notes say why the warning appears and how to verify the download
   instead (checksum and build attestation).
5. **Given** an x64 PC or an ARM64 PC, **When** the user runs the same installer, **Then**
   MinuxKey works in that PC's apps: native 64-bit, 32-bit, and on ARM64 also x64 apps running
   under emulation.
6. **Given** a 32-bit Windows or Windows older than 10, **When** the user runs the installer,
   **Then** it refuses with a clear message and changes nothing.

---

### User Story 2 - Update and uninstall (Priority: P2)

A user with MinuxKey installed runs a newer installer; it replaces the old version in place and
keeps their settings. Later they remove MinuxKey from **Settings → Apps** like any other program,
and Windows is left as it was before, apart from the documented settings.

**Why this priority**: people only try software they can update and remove cleanly; but a first
release can ship with install alone if this slips.

**Independent Test**: install version N, choose VNI and the old tone style, type in an open
Notepad, install N+1 without closing Notepad, check the version and settings; then uninstall from
Settings → Apps and check that no keyboard, file or program entry remains and that the three
Windows settings are back to what they were.

**Acceptance Scenarios**:

1. **Given** version N installed and in use by running apps, **When** the user installs N+1,
   **Then** the install succeeds without closing apps, apps started afterwards use N+1, already
   running apps switch to N+1 when they restart (or the user signs in again), and Telex/VNI and
   the tone style are kept.
2. **Given** MinuxKey installed with the checkbox ticked, **When** the user uninstalls from
   Settings → Apps, **Then** the files, keyboard registration and program entry are removed,
   MinuxKey is removed from the language list, Windows switches to another keyboard, and the
   default input method, per-window input and Ctrl+Shift shortcut are restored **only where the
   installer changed them**.
3. **Given** the user already had per-window input on (or had already turned off Windows'
   Ctrl+Shift shortcut) before installing, **When** they uninstall, **Then** that setting stays
   as they had it.
4. **Given** a file still in use by a running app at uninstall, **When** the uninstall finishes,
   **Then** that file is removed at the next restart and nothing else is left.
5. **Given** an uninstall, **When** it finishes, **Then** the saved settings remain, and the
   release notes say how to remove them too.

---

### User Story 3 - Publish Mac and Windows from one version tag (Priority: P2)

When the maintainer pushes a version tag, the release workflow builds the Windows installer
alongside the macOS files and publishes all of them on the same GitHub release, each with a
SHA-256 checksum file and a build attestation. If either platform fails, nothing is published.
v0.2.0 is the first such release.

**Why this priority**: without it there's no download for User Story 1; it's P2 only because a
first installer could be attached by hand in an emergency.

**Independent Test**: push the next version tag: the release contains the macOS files and
`MinuxKey-<version>-setup.exe`, each with a `.sha256`; the checksums match;
`gh attestation verify MinuxKey-<version>-setup.exe --repo mrkhoa99/minuxkey` succeeds; the
installer's version matches the tag.

**Acceptance Scenarios**:

1. **Given** a version tag, **When** the release workflow runs, **Then** the Windows installer
   is built from the tagged source, carries the same version as the macOS files, and appears on
   the same release with its checksum file and attestation.
2. **Given** the Windows build fails (or the macOS one does), **When** the workflow stops,
   **Then** no release, files or tap update are published.
3. **Given** a pull request, **When** CI runs, **Then** it builds the installer too (without
   publishing), so a broken installer is caught before a tag.
4. **Given** a published release, **When** a user reads its notes, **Then** they find a Windows
   section: install, the SmartScreen step, verifying the download, adding the keyboard by hand
   if needed, and uninstalling.

---

### Edge Cases

- **The developer build is installed** (`dev-install.ps1`, same folder and registration): the
  installer takes over and the result is one working MinuxKey; the developer uninstall script is
  no longer needed.
- **The administrator who approves the prompt is a different account** from the signed-in user
  (a standard user with an admin's password): per-user changes (language list, default keyboard
  settings) must apply to the signed-in user, not the admin account.
- **Installing the same version again** (repair): succeeds and leaves one working MinuxKey.
- **Installing an older version over a newer one**: refused with a message, or documented.
- **Another Vietnamese keyboard is installed** (e.g. Microsoft's Vietnamese Telex): MinuxKey is
  added alongside it; the docs explain the Ctrl+Shift clash if the checkbox is unticked.
- **Vietnamese isn't one of the user's languages**: it's added, with only the MinuxKey keyboard,
  and without changing the Windows display language or the order of existing languages.
- **The user changed the default keyboard after installing** (to another keyboard): uninstall
  leaves their new choice alone.
- **Uninstall while MinuxKey is selected**: Windows falls back to another keyboard; no "unknown
  keyboard" entry is left behind.
- **ARM64 Windows 10** (no x64 emulation): MinuxKey works in ARM64 and 32-bit apps.
- **Silent install** (`/VERYSILENT`, used by IT and later by winget): works, with the checkbox's
  default (ticked) unless a documented option says otherwise.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Each version tag MUST publish one Windows installer, `MinuxKey-<version>-setup.exe`,
  on the same GitHub release as the macOS files, with a `.sha256` checksum file in the same
  format as the macOS ones and a build attestation, built from the tagged source by the release
  workflow.
- **FR-002**: The release MUST be all-or-nothing: if the Windows or macOS build fails, no release,
  file or Homebrew tap update is published.
- **FR-003**: One installer MUST work on x64 and ARM64 PCs running Windows 10 or 11, making
  MinuxKey available in native 64-bit apps, 32-bit apps, and (on ARM64) emulated x64 apps. It
  MUST refuse 32-bit Windows and Windows older than 10 without changing anything.
- **FR-004**: The installer MUST ask for administrator approval once, install to
  `C:\Program Files\MinuxKey`, register MinuxKey as a Vietnamese keyboard, add it to the
  signed-in user's language list (adding Vietnamese if missing, without reordering languages or
  changing the display language), and create a Settings → Apps entry "MinuxKey" with its version.
- **FR-005**: The installer MUST offer **"Use MinuxKey as my default keyboard"**, ticked by
  default. Ticked, it MUST set MinuxKey as the signed-in user's default input method, turn on
  *Let me use a different input method for each app window*, and set Windows' *Switch Keyboard
  Layout* shortcut to *Not assigned*, recording which of these it actually changed. Unticked, it
  MUST change none of them. The page MUST say that each window then keeps its own keyboard.
- **FR-006**: Installing over an older version MUST succeed while apps have MinuxKey loaded,
  without asking to close them, and MUST keep the user's settings (input method, tone style,
  on/off). In-use old files MUST be removed by the next restart at the latest.
- **FR-007**: Uninstalling from Settings → Apps MUST remove the files (in-use ones at the next
  restart), the keyboard registration, the language-list entry and the program entry; and MUST
  restore the default input method, per-window input and the layout shortcut **only where the
  installer changed them and the user hasn't changed them since**. Saved settings MAY remain;
  the release notes MUST say how to remove them.
- **FR-008**: The installer MUST replace a developer install (012's `dev-install.ps1`) cleanly.
- **FR-009**: The release notes MUST include a Windows section: install, the SmartScreen warning
  ("More info → Run anyway") and why it appears, verifying the download (checksum and
  attestation), adding the keyboard by hand if it isn't listed, the Ctrl+Shift note, uninstall,
  and removing the settings.
- **FR-010**: CI MUST build the installer on every pull request (without publishing) and run an
  automated install, check and uninstall on a Windows runner.
- **FR-011**: The installer is not code-signed (out of scope); nothing else may depend on
  signing.
- **FR-012**: Neither the installer nor MinuxKey may log, store or send typed text, or connect
  to the network (constitution); the installer downloads nothing.

### Key Entities

- **Installer**: one file per release; carries the version, the three DLL builds plus the ARM64
  forwarder, the license, and the default-keyboard option.
- **Install record**: what the installer changed for the user (default input method, per-window
  input, previous layout shortcut), kept with MinuxKey's settings so that uninstall restores
  only those.
- **Release**: one GitHub release per tag, with the macOS files, the Windows installer, a
  checksum file for each, and attestations for all.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user who has never used MinuxKey goes from the release page to typing Vietnamese
  in Notepad in under 5 minutes, following the release notes (012 SC-002).
- **SC-002**: With the checkbox ticked, MinuxKey is still the active keyboard after each of: a
  restart and sign-in, a lock and unlock, and a UAC prompt (3 of 3), and Ctrl+Shift switches
  VI/EN in Notepad, a browser and an Electron app.
- **SC-003**: After uninstalling from Settings → Apps, no MinuxKey keyboard, file or program
  entry remains, and the three Windows settings match their state before the install (settings
  file excepted, as documented) (012 SC-004).
- **SC-004**: A version tag produces the macOS and Windows files together on one release, and
  every file passes its checksum and attestation check (012 SC-005). v0.2.0 is published this
  way.
- **SC-005**: An update from one version to the next keeps 100% of the user's settings and needs
  no app to be closed.

## Assumptions

- The 012 device findings hold: the default input method alone isn't enough; per-window input
  plus the unassigned Ctrl+Shift shortcut kept MinuxKey after sign-in, unlock and UAC (012
  research R10).
- Inno Setup on GitHub's Windows runner builds the installer (012 research R10); the MSVC
  toolsets there can build the ARM64 forwarder (012 research R5). The ARM64 path is verified in
  CI's automated install where possible and on an ARM64 PC if one is available; otherwise its
  limitation is documented.
- The maintainer tests the installer on the Windows 11 x64 laptop used for 012. A Windows 10 PC
  is used if available.
- No code-signing certificate is available; the SmartScreen warning is accepted and documented.
  Signing, the Microsoft Store and winget are possible later features.
- The release workflow's existing approval (`release` environment) and macOS signing stay as
  they are; the Windows job needs no secrets.
- The workspace version becomes 0.2.0 for the first release with both platforms.
- The constitution limits a feature to about 15 tasks; if planning produces more, the CI/release
  part (User Story 3) is split off.
