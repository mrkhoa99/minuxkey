# Feature Specification: macOS Release

**Feature Branch**: `010-macos-release`

**Created**: 2026-12-02

**Status**: Implemented (2026-12-02; v0.1.0 tag pending)

**Input**: User description: "for 010 macOS release: make MinuxKey a downloadable macOS release. MinuxKey's menu-bar icon (from 005) gains a "Settings…" item that opens a Settings window where the user chooses the input method (Telex or VNI, from 008) and the tone style (new hoà or old hòa, from 009); changes apply from the next word and are remembered across restarts and logins. Defaults stay Telex and new style. The icon menu also shows the version. A Developer ID–signed and Apple-notarized installer (opens without Gatekeeper warnings on macOS 13+) is attached to a GitHub release created from a version tag, built by CI with the signing credentials kept as repository secrets; installing over an older version updates it, and there is a documented uninstall. The first release is v0.1.0. Out of scope (roadmap 013): changing the on/off shortcut, the restore switch, strict/free placement, the composing underline, the split-vowel tone target; Windows (011) and Linux (012)." (Renumbered in 011: Windows is now 012, Linux 013, settings 014; and in 012: Windows installer 013, Linux 014, settings 015.)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose the input method and tone style in Settings (Priority: P1) 🎯 MVP

A user who types with VNI, or who prefers the old tone style (`hòa`), opens Settings from
MinuxKey's menu-bar icon and picks their method and style. Until now both existed only in the
command-line demo (008, 009); the macOS input method always used Telex and new style.

| Settings | Keys typed in TextEdit | Result |
|---|---|---|
| Telex, new style (default) | `hoaf ` | `hoà ` |
| Telex, old style | `hoaf ` | `hòa ` |
| VNI, new style | `tieng61 hoa2 ` | `tiếng hoà ` |
| VNI, old style | `hoa2 ` | `hòa ` |
| VNI | `2024 ` | `2024 ` |

**Why this priority**: This is what makes the release more than the 005 build: everything the
engine can do becomes available to people who type in real apps, not only in a terminal.

**Independent Test**: Built and installed from source as in 005, choose each row's settings in
the Settings window, type the keys in TextEdit, and compare with the result column.

**Acceptance Scenarios**:

1. **Given** MinuxKey is selected, **When** the user clicks its menu-bar icon, **Then** the menu shows the on/off item, a "Settings…" item, and the version (e.g. "MinuxKey 0.1.0").
2. **Given** the menu is open, **When** the user chooses "Settings…", **Then** a Settings window opens in front showing the current method (Telex or VNI) and tone style (new `hoà` or old `hòa`); choosing it again while the window is open brings the same window to the front instead of opening a second one.
3. **Given** the Settings window, **When** the user switches the method to VNI and types `tieng61 ` in TextEdit, **Then** the document contains `tiếng `.
4. **Given** the user is in the middle of a word (`tiee`), **When** they change the method in Settings, **Then** the word in progress is finished under the old setting and the next word uses the new one; no characters are lost or doubled.
5. **Given** the user chose VNI and old style, **When** they log out and back in (or restart the Mac, or MinuxKey is restarted), **Then** Settings still shows VNI and old style and typing uses them.
6. **Given** a first install with no saved settings, **Then** Settings shows Telex and new style.

---

### User Story 2 - Download and install a trusted release (Priority: P1)

A user who has never built Rust code downloads MinuxKey from the project's GitHub releases page,
opens the installer, and starts typing, with no security warnings and no terminal.

**Why this priority**: Without it only developers can use MinuxKey. A download that macOS blocks
or warns about is not a release a normal user will trust with everything they type.

**Independent Test**: On a Mac that has never had MinuxKey (or a fresh user account), download
the installer from the v0.1.0 release page, open it, follow the steps, add MinuxKey in System
Settings › Keyboard › Input Sources, and type `Tieengs Vieetj ` in TextEdit to get `Tiếng Việt `.

**Acceptance Scenarios**:

1. **Given** the v0.1.0 release page, **Then** it offers one macOS installer file, its checksum, and release notes that say how to install, enable, and uninstall MinuxKey.
2. **Given** a downloaded installer on macOS 13 or later, **When** the user opens it, **Then** macOS shows no "unidentified developer" or "can't be checked for malicious software" warning, and the system's own check confirms the file is signed by the project's developer identity and approved by Apple.
3. **Given** the installer has finished, **When** the user opens Input Sources, **Then** MinuxKey appears under Vietnamese and, once added, types Vietnamese in TextEdit, Safari and Terminal as in 005.
4. **Given** the installer asks for anything, **Then** it is only what macOS requires for installing software (e.g. the user's password, if installing for all users); it never asks for Accessibility, Input Monitoring or network access.

---

### User Story 3 - Update and uninstall (Priority: P2)

A user who installed an earlier version (or the 005 source build) installs a newer release over
it; later, a user who no longer wants MinuxKey removes it completely.

**Why this priority**: Needed for the second release and for trust, but the first release can be
installed and used without it.

**Independent Test**: Install the 005 source build, choose VNI in Settings, install the release
over it; the menu shows the new version and Settings still says VNI. Then follow the documented
uninstall steps; MinuxKey disappears from Input Sources and from disk.

**Acceptance Scenarios**:

1. **Given** an older MinuxKey is installed and in use, **When** the user installs a newer release, **Then** after the installer finishes (and at most a log out and back in, if the installer says so) the menu shows the new version, and the saved settings are kept.
2. **Given** MinuxKey is installed from a release, **When** the user follows the documented uninstall steps, **Then** MinuxKey no longer appears in Input Sources, its files are gone, and other input sources keep working.
3. **Given** a source build (005's install script) and a release are both attempted, **Then** only one MinuxKey appears in Input Sources (the documentation says how to remove the other).

---

### User Story 4 - Publish a release from a version tag (Priority: P2)

The maintainer publishes a new version by pushing a version tag. The automated pipeline builds,
signs, notarizes and attaches the installer to a GitHub release; no signing step runs on the
maintainer's own Mac.

**Why this priority**: Makes every later release (and Windows' and Linux's, 013 and 014) repeatable and keeps the signing
credentials off personal machines, but v0.1.0 could in principle be published by hand.

**Independent Test**: Push the tag `v0.1.0`; within the pipeline's run the release page shows the
installer and checksum, and the downloaded file passes US2 scenario 2.

**Acceptance Scenarios**:

1. **Given** the signing credentials are stored as repository secrets, **When** the maintainer pushes a tag `vX.Y.Z` matching the workspace version, **Then** a GitHub release `vX.Y.Z` is created with the signed, notarized installer and its checksum.
2. **Given** a tag whose version differs from the version in the source (e.g. tag `v0.2.0`, source `0.1.0`), **Then** the pipeline fails before publishing anything and says why.
3. **Given** the secrets are missing or the notarization is rejected, **Then** the pipeline fails with a message naming the failed step, no release (or no installer) is published, and the secrets never appear in the logs.
4. **Given** an ordinary pull request or push to `main`, **Then** no release is made and no secret is used; the existing checks (006) are unchanged.

---

### Edge Cases

- **Settings window while typing**: opening Settings must not insert or lose any characters of the word being typed in another app; the word is committed under the setting it was started with.
- **MinuxKey off (EN)**: Settings can still be opened and changed; the new settings apply once Vietnamese is turned back on.
- **Several apps at once**: one setting for the whole Mac session; after a change, every app uses it from its next word.
- **Saved value unreadable** (e.g. left by a future version or edited by hand): MinuxKey falls back to the default for that item (Telex / new style) instead of failing.
- **Version shown**: the menu, the installer and the release all show the same version number.
- **Older macOS (12 or earlier)**: the installer refuses to install and says macOS 13 or later is required.
- **Privacy**: settings contain only the two choices and the on/off state; never typed text. Nothing is sent over the network, including update checks.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: MinuxKey's menu-bar menu MUST contain the on/off item (005), a "Settings…" item, and the version.
- **FR-002**: "Settings…" MUST open a single Settings window that lets the user choose the input method (Telex or VNI) and the tone style (new, shown as `hoà`, or old, shown as `hòa`), with the current values selected.
- **FR-003**: A change in Settings MUST take effect from the next word in every app, without restarting MinuxKey or logging out; the word in progress MUST be finished with the setting it started with.
- **FR-004**: The chosen method and tone style MUST be remembered across MinuxKey restarts, log out/in and Mac restarts; unreadable saved values MUST fall back to the defaults.
- **FR-005**: The defaults MUST stay Telex and new style, so a user who never opens Settings types exactly as in 005.
- **FR-006**: With VNI or old style chosen, typing in apps MUST give the same text as the command-line demo with `--method vni` / `--tone-style old` for the same keys.
- **FR-007**: Settings MUST store only the method, tone style and on/off state; never typed text. MinuxKey MUST make no network requests (constitution IV).
- **FR-008**: The project MUST publish a macOS installer for macOS 13 or later that is signed with the project's Developer ID and notarized by Apple, so it opens with no Gatekeeper warning. It MUST also be offered inside a disk image (`.dmg`), signed and notarized the same way, holding the installer and a read-me (maintainer request after the first review, 2026-12-02).
- **FR-009**: The installer MUST install MinuxKey where macOS finds input methods, replace an older installed version, keep the user's saved settings, and tell the user how to enable MinuxKey in Input Sources (and whether logging out is needed).
- **FR-010**: The installer MUST NOT request Accessibility, Input Monitoring, Full Disk Access or network permissions.
- **FR-011**: Uninstall MUST be documented (README and release notes) and remove MinuxKey's files; the documentation MUST also cover moving from the 005 source build to a release.
- **FR-012**: Pushing a tag `vX.Y.Z` MUST build, sign, notarize and publish a GitHub release `vX.Y.Z` with the disk image, the installer and a SHA-256 checksum for each, using credentials kept as repository secrets; a tag that doesn't match the source version MUST fail without publishing.
- **FR-013**: Signing credentials MUST never be committed, printed in logs, or used by pull-request runs.
- **FR-014**: The first release MUST be v0.1.0; the menu, the installer and the release MUST show the same version.
- **FR-015**: The source build (`scripts/macos/install.sh`) MUST keep working for developers.
- **FR-017**: MinuxKey's menu-bar icon MUST show only while MinuxKey is the selected input source (added during review: it stayed visible with other sources selected).
- **FR-018**: Each release MUST carry a build attestation (proof that the published files were built by the release workflow from the tagged commit) that users can check; workflows MUST pin third-party actions to commit SHAs, and release builds MUST use the committed `Cargo.lock` (added after merge: research R17).
- **FR-016**: All engine tests from 001–009 and the 006 checks MUST keep passing; the engine itself doesn't change.

### Key Entities

- **Settings**: input method (Telex | VNI), tone style (new | old); with the existing on/off state, the only things MinuxKey remembers.
- **Release**: a version number, a tag `vX.Y.Z`, one signed and notarized installer, a signed and notarized disk image holding it, a checksum for each, and release notes (install, enable, update, uninstall).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every row of the US1 table gives the result shown in TextEdit, Safari and Terminal.
- **SC-002**: A person who has never used MinuxKey goes from the release page to typing `Tiếng Việt` in TextEdit in under 5 minutes, using only the release notes, with no terminal and no security warning.
- **SC-003**: After choosing VNI and old style, 3 out of 3 log out/in cycles and 1 Mac restart keep both settings.
- **SC-004**: A settings change takes effect on the very next word in 10 out of 10 tries, with no lost or doubled characters.
- **SC-005**: The release pipeline, started by one tag push, publishes v0.1.0 with no manual signing step, and the downloaded installer passes macOS's signature and notarization checks.
- **SC-006**: Following the uninstall steps leaves no MinuxKey entry in Input Sources and no MinuxKey files in the install locations.

## Assumptions

- The maintainer has (or will get) a paid Apple Developer account with a Developer ID certificate and can store it, with the notarization credentials, as GitHub repository secrets before the first tag.
- One installer for Apple silicon and Intel Macs, macOS 13 or later (005's minimum).
- The installer is the standard macOS package format, the usual way to install input methods. The disk image only wraps it: a drag-to-folder image can't work, because input methods go into each user's own `~/Library/Input Methods`.
- Users enable MinuxKey in System Settings themselves; macOS doesn't let an installer do it silently (005 found the same for input modes).
- No automatic updates or update checks: constitution IV forbids network requests. Users update by downloading a newer release; the release page is the announcement.
- Settings has only the two choices in this feature; the other settings (on/off shortcut, restore switch, strict/free placement, composing underline, split-vowel tone target) and settings on Windows and Linux are roadmap 015. Windows is 012 (input method) and 013 (installer), Linux 014.
- English is the only interface language for the menu, the Settings window and the release notes in this feature.
- 005's five-day dogfooding finishes before v0.1.0 is tagged.
