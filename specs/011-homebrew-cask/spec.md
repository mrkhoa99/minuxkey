# Feature Specification: Homebrew cask

**Feature Branch**: `011-homebrew-cask`

**Created**: 2026-12-02

**Status**: Released in v0.1.0 (2026-12-03)

**Input**: User description: "for 011 Homebrew cask: Mac users can install MinuxKey with Homebrew: `brew install --cask mrkhoa99/tap/minuxkey`, update it with `brew upgrade`, and remove it with `brew uninstall --cask minuxkey` (`--zap` also removes its settings). The cask lives in the maintainer's own tap, a new public repository mrkhoa99/homebrew-tap (not the official homebrew-cask list yet). Each release additionally attaches a Developer ID–signed, notarized and stapled MinuxKey-<version>.zip of the app (alongside the existing .dmg and .pkg), which the cask installs into the user's ~/Library/Input Methods with no administrator password; an upgrade restarts MinuxKey so the new version is used, and the user's settings are kept. When a version tag is released, the release workflow updates the cask's version and checksum in the tap automatically, using a fine-grained token limited to the tap repository kept as a secret in the release environment; a failed tap update must not unpublish the release. The first-install step of adding MinuxKey in Input Sources stays manual and the cask's caveats tell the user how. README and release notes document the Homebrew route. The roadmap is renumbered: 011 Homebrew cask, 012 Windows, 013 Linux, 014 more settings. Out of scope: submitting to the official homebrew-cask repository, a Homebrew formula building from source, Windows/Linux packaging."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install MinuxKey with Homebrew (Priority: P1)

A Mac user who manages apps with Homebrew installs MinuxKey with one command instead of
downloading an installer. MinuxKey lands in their own Input Methods folder without an
administrator password. Homebrew then shows them the one manual step left: adding MinuxKey in
Input Sources.

**Why this priority**: This is the feature. Without install there is nothing to update or remove.

**Independent Test**: On a Mac without MinuxKey, run the install command. MinuxKey's app is
in the user's Input Methods folder, Homebrew printed the Input Sources instructions, and after
following them, Vietnamese typing works exactly as with the `.pkg` install.

**Acceptance Scenarios**:

1. **Given** a Mac (macOS 13+) with Homebrew and no MinuxKey, **When** the user runs
   `brew install --cask mrkhoa99/tap/minuxkey`, **Then** MinuxKey is installed for that user
   only, no administrator password is asked, and no Gatekeeper warning appears when it runs. *(v0.1.0: not met. macOS showed its one-time "downloaded from the Internet" confirmation (research R7). Fixed for the next release: the cask checks the app and clears the mark, R15.)*
2. **Given** the install just finished, **When** the user reads Homebrew's output, **Then** it
   tells them how to add MinuxKey in System Settings → Keyboard → Text Input → Input Sources
   (and to log out and back in if it isn't listed).
3. **Given** MinuxKey added in Input Sources, **When** the user picks it and types Telex,
   **Then** it behaves the same as the release installed from the `.pkg` (same version in its
   menu).
4. **Given** a Mac older than macOS 13, **When** the user runs the install command, **Then**
   Homebrew refuses with a message naming the minimum macOS version.

---

### User Story 2 - Update with `brew upgrade` (Priority: P1)

After a new MinuxKey release, the user's usual `brew upgrade` brings the new version. MinuxKey
restarts so the new version is used right away, and the user's settings stay as they were.

**Why this priority**: Easy updates are the main reason to offer Homebrew next to the installer.

**Independent Test**: With an older version installed through Homebrew and VNI + old style
chosen in Settings, publish a newer version and run `brew upgrade`. MinuxKey's menu shows the
new version, Settings still show VNI + old style, and MinuxKey is still in Input Sources.

**Acceptance Scenarios**:

1. **Given** version N installed with Homebrew, **When** version N+1 is released and the
   user runs `brew update && brew upgrade`, **Then** version N+1 is installed in the same place.
2. **Given** the upgrade finished, **When** the user switches to another input source and back
   (or simply keeps typing), **Then** MinuxKey N+1 is the one running, not N.
3. **Given** settings chosen before the upgrade, **When** the upgrade finishes, **Then** the
   input method, tone style and on/off state are unchanged, and MinuxKey stays in Input
   Sources.

---

### User Story 3 - Remove MinuxKey with Homebrew (Priority: P2)

The user removes MinuxKey with Homebrew. A plain uninstall removes the app and keeps their
settings for a later reinstall. The "zap" uninstall also removes MinuxKey's settings.

**Why this priority**: A clean exit is expected from any package manager, but it matters only
after install works.

**Independent Test**: Uninstall, then check the Input Methods folder, the MinuxKey process and
(after zap) its saved settings.

**Acceptance Scenarios**:

1. **Given** MinuxKey installed with Homebrew and running, **When** the user runs
   `brew uninstall --cask minuxkey`, **Then** MinuxKey stops running and its app is removed;
   other input sources keep working.
2. **Given** the plain uninstall above, **When** the user reinstalls, **Then** their earlier
   settings are back.
3. **Given** MinuxKey installed with Homebrew, **When** the user runs
   `brew uninstall --zap --cask minuxkey`, **Then** its saved settings are removed too.
4. **Given** either uninstall, **When** it finishes, **Then** Homebrew reminds the user to
   remove the MinuxKey entry from Input Sources (Homebrew can't do that step).

---

### User Story 4 - The tap updates itself on each release (Priority: P2)

When the maintainer pushes a version tag, the release workflow already publishes the GitHub
release (010). It now also publishes the app archive the cask uses and updates the cask in
the tap to the new version and checksum. The maintainer does nothing extra.

**Why this priority**: Without it, every release needs a manual tap edit. That can be done by
hand at first, so it ranks after the user stories.

**Independent Test**: Push a version tag. After the workflow finishes, the release lists the
app archive, the tap's cask names the new version and the archive's checksum, and
`brew upgrade` (US2) picks it up.

**Acceptance Scenarios**:

1. **Given** the `release` environment holds a token limited to the tap repository, **When**
   tag `vX.Y.Z` is released, **Then** the release includes `MinuxKey-X.Y.Z.zip` (signed,
   notarized, stapled, with its `.sha256` and covered by the build attestation), and the tap's
   cask names version X.Y.Z and that file's checksum.
2. **Given** the tap update fails (token missing, expired, or the tap rejects the change),
   **When** the workflow ends, **Then** the GitHub release stays published, the run reports
   the tap failure clearly, and the maintainer can update the tap afterwards with one
   documented command.
3. **Given** the token, **When** anyone reads the workflow logs, **Then** the token never
   appears in them and can't write to any repository except the tap.

---

### Edge Cases

- **Already installed from the `.pkg`**: Homebrew finds MinuxKey already in the Input Methods
  folder and refuses to overwrite it, with a message. The README says to remove the `.pkg`
  install first or to repeat the command with `--force`. Settings survive either way.
- **Installed with Homebrew, then the `.pkg` opened**: the `.pkg` replaces the app in place;
  Homebrew still lists MinuxKey and a later `brew upgrade` replaces it again. Documented as
  "pick one install route".
- **MinuxKey selected while uninstalling**: it stops running; macOS falls back to another input
  source; nothing hangs.
- **A release without the app archive** (for example, built before this feature): the tap is
  not updated, and the workflow fails before publishing (the 010 rule: a failed build publishes
  nothing).
- **Downloaded archive damaged or swapped**: Homebrew checks the archive against the checksum in
  the cask and refuses to install on a mismatch.
- **Intel and Apple silicon Macs**: one archive serves both (the app is universal, as in 010).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Each release MUST include `MinuxKey-<version>.zip`, an archive of the same app the
  `.pkg` installs, signed with the Developer ID, notarized and stapled. It MUST be published
  with a `.sha256` and covered by the release's build attestation, next to the `.dmg` and `.pkg`.
- **FR-002**: A public tap repository `mrkhoa99/homebrew-tap` MUST hold a cask named `minuxkey`,
  installable with `brew install --cask mrkhoa99/tap/minuxkey`.
- **FR-003**: The cask MUST install MinuxKey into the current user's `~/Library/Input Methods`,
  with no administrator password, and MUST refuse macOS versions older than 13.
- **FR-004**: The cask MUST download only from the project's GitHub releases and MUST verify the
  archive's SHA-256 before installing.
- **FR-005**: After install, Homebrew MUST show instructions for adding MinuxKey in Input
  Sources (the step stays manual: research R15 of 010).
- **FR-006**: An upgrade MUST replace the app in place, MUST make the new version the running
  one without a log-out, and MUST keep the user's settings and the Input Sources entry.
- **FR-007**: `brew uninstall --cask minuxkey` MUST stop MinuxKey and remove its app;
  `--zap` MUST also remove its saved settings. Both MUST remind the user to remove the Input
  Sources entry.
- **FR-008**: When a version tag is released, the release workflow MUST update the cask's
  version and checksum in the tap with no manual step, only after the GitHub release is
  published.
- **FR-009**: The tap credential MUST be a token that can write only to the tap repository,
  stored in the `release` environment (never committed, printed, or available to pull-request
  runs).
- **FR-010**: A failed tap update MUST NOT unpublish or change the GitHub release. It MUST make
  the run's result show the failure, and the maintainer MUST have a documented command to
  update the tap by hand.
- **FR-011**: The cask MUST also be verified in CI on every pull request that changes it (style
  and syntax checks that need no release), so a broken cask isn't published to the tap.
- **FR-012**: README and release notes MUST document the Homebrew route (install, update,
  uninstall, the Input Sources step, "pick one install route"). CONTRIBUTING MUST document
  creating the tap repository and the token.
- **FR-013**: The roadmap MUST be renumbered: 011 Homebrew cask, 012 Windows, 013 Linux, 014 more
  settings, with references in specs, docs and the journey updated in the same change.
- **FR-014**: MinuxKey itself MUST NOT change behavior: no network access, no update checks
  (constitution IV); Homebrew does the updating.
- **FR-015**: All existing tests and checks MUST keep passing; the `.pkg` and `.dmg` routes
  MUST keep working unchanged.

### Key Entities

- **App archive**: `MinuxKey-<version>.zip`, the signed, notarized app; attributes: version,
  SHA-256, attestation.
- **Cask**: the Homebrew description of MinuxKey in the tap; attributes: version, archive URL,
  SHA-256, minimum macOS, install location, caveats, uninstall and zap rules.
- **Tap**: the public repository `mrkhoa99/homebrew-tap` that holds the cask.
- **Tap token**: a secret in the `release` environment allowing writes to the tap only.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A Homebrew user goes from nothing to typing Vietnamese in under 3 minutes: one
  command, plus the Input Sources step.
- **SC-002**: Install, upgrade and uninstall show zero password prompts and zero Gatekeeper
  warnings. *(v0.1.0: zero password prompts, but one first-run "downloaded from the Internet"
  confirmation, research R7; removed from the next release, research R15.)*
- **SC-003**: Within 30 minutes of pushing a version tag, with no manual step, `brew upgrade`
  offers the new version.
- **SC-004**: After upgrade, 100% of settings (on/off, input method, tone style) are kept, and
  the running version matches the installed one.
- **SC-005**: After `--zap` uninstall, no MinuxKey app, process or saved setting remains on the
  Mac (the Input Sources entry is removed by the user, as instructed).
- **SC-006**: A failed tap update leaves the GitHub release downloadable 100% of the time.

## Assumptions

- The maintainer creates the public repository `mrkhoa99/homebrew-tap` and a fine-grained token
  limited to it. Agents only do this after asking.
- Homebrew's built-in support for input methods installs into the user's
  `~/Library/Input Methods` without a password. This is to be confirmed in planning.
- The official homebrew-cask list is out of scope until the project meets its notability rules;
  the same archive can serve it later.
- Users with the `.pkg` install who switch to Homebrew follow the README's "pick one route"
  instructions; there is no automatic migration.
- The first real end-to-end run happens on the first signed release (v0.1.0 or later). Before
  that, the cask is checked locally against an unsigned archive.
- Dependencies: 010 (signed release workflow, attestation, `release` environment) and its
  follow-up PR #13.
