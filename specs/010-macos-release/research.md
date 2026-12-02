# Research: macOS Release (010)

All unknowns resolved; no open clarifications.

## R1 — What the 005 code already has

- **Decision**: Build on it; don't redo it.
- **Findings**: `imk/status.rs` already puts MinuxKey's own VI/EN `NSStatusItem` in the menu bar
  with a menu: the on/off item, a separator, and a disabled "MinuxKey 0.1.0" item
  (`CARGO_PKG_VERSION`). `imk/mode.rs` stores the on/off mode in `NSUserDefaults`
  (`vietnameseEnabled`, `~/Library/Preferences/io.github.mrkhoa99.inputmethod.MinuxKey.plist`).
  `Session::new()` always uses `Engine::new()` (Telex, new style). The workspace version is
  already `0.1.0`; `install.sh` writes it into `Info.plist` (`@VERSION@`).
- **Consequence**: FR-001's version item exists; the feature adds one menu item ("Settings…"),
  a window, two saved values, and passes a `Config` into the session.

## R2 — Where the settings live and how they are stored

- **Decision**: Two new `NSUserDefaults` keys next to `vietnameseEnabled`: `inputMethod`
  (`"telex"` | `"vni"`) and `toneStyle` (`"new"` | `"old"`), saved as strings. Parsing and
  naming live in a **pure** module `crates/minuxkey-macos/src/settings.rs` (no `objc2`, tested on
  every OS like `session.rs`); `imk/preferences.rs` only reads and writes the strings.
- **Rationale**: Strings are readable with `defaults read io.github.mrkhoa99.inputmethod.MinuxKey`
  and survive reordering enums (integers wouldn't). A missing or unknown string falls back to the
  default for that item only (spec edge case "Saved value unreadable"). The same names as the CLI
  (`--method telex|vni`, `--tone-style new|old`) keep one vocabulary. `NSUserDefaults` lives in
  the user's home, so installing a new version never touches it (FR-009, US3).
- **Alternatives considered**: A TOML file in `~/Library/Application Support` (needs a parser
  dependency, and the mode is already in defaults); storing a serialized `Config` (couples the
  file format to the core's struct).

## R3 — Applying a change "from the next word"

- **Decision**: The current `Config` is a main-thread global in `imk/preferences.rs`
  (`thread_local!` + `Cell<Config>`; `Config` is `Copy`). `Session::handle` gets the config with
  each key, next to `enabled`. In `Session::edit`, before feeding a key: if the engine has **no
  word in progress** (`preedit()` is empty) and the session's config differs, the session
  replaces its engine with `Engine::with_config(config)`. A word in progress always finishes
  with the engine it started with.
- **Rationale**: FR-003 and US1 scenario 4 without touching `minuxkey-core` (FR-016). Opening the
  Settings window activates MinuxKey's app, so IMK commits the word in the other app first
  (`deactivateServer`/`commitComposition`, 005); the check is a safety net for a change made while
  a word is open elsewhere. Every controller reads the global on its next key, so all apps follow
  one setting (edge case "Several apps").
- **Cost**: one `preedit()` (a short `String`) per letter while the word is empty, i.e. once per
  word in practice; far below the 1 ms budget (constitution VI).
- **Alternatives considered**: A `set_config` on `Engine` in the core (a core API change for a
  frontend need); notifying every live controller (IMK gives no list of them).

## R4 — The Settings window

- **Decision**: One `NSWindow` built in code (no nib, no Xcode project), titled "MinuxKey
  Settings", closable, not resizable, ~360×190 pt, created on first use and kept in a
  `thread_local!` (`setReleasedWhenClosed(false)`), so "Settings…" again only brings it to the
  front (US1 scenario 2). Two radio groups, each a pair of radio buttons with its own action (AppKit groups radio buttons that share a superview **and** an action):
  - "Input method:" → **Telex** / **VNI** (`chooseMethod:`, tag 0/1)
  - "Tone style:" → **New (hoà, thuý)** / **Old (hòa, thúy)** (`chooseToneStyle:`, tag 0/1)
  A click saves at once (no OK button: the macOS settings convention) and updates the global.
  Opening calls `NSApplication.activateIgnoringOtherApps(true)` + `makeKeyAndOrderFront`,
  because MinuxKey is a background (`LSUIElement`) app.
- **Rationale**: ~120 lines of `objc2-app-kit`, all already-enabled default features; no new
  crate. Examples on the buttons show the difference better than the words "new/old".
- **Alternatives considered**: Two submenus in the status menu (no window, but the maintainer
  asked for a separate Settings window, roadmap 010); SwiftUI (needs Swift and an Xcode build).

## R5 — Installer format and location

- **Decision**: A flat **`.pkg`** (`pkgbuild` + `productbuild`) that installs
  `MinuxKey.app` into **the user's own `~/Library/Input Methods`** (distribution
  `<domains enable_currentUserHome="true" enable_localSystem="false" enable_anywhere="false"/>`;
  the component's install location `/Library/Input Methods` is placed under the home folder).
  The component plist sets `BundleIsRelocatable = false` (otherwise Installer may "upgrade" a
  copy it finds elsewhere, such as `target/MinuxKey.app` on a developer's Mac). A
  `postinstall` script stops a running `minuxkey-macos` so the next use starts the new binary.
  `<allowed-os-versions><os-version min="13.0"/>` refuses older macOS;
  `hostArchitectures="arm64,x86_64"`. Welcome and conclusion pages (plain text/HTML) say how to
  enable MinuxKey in Input Sources and that logging out once may be needed.
- **Rationale**: Same location as 005's `install.sh`, so (a) a release installed over the source
  build replaces it in place and there is only ever one MinuxKey (US3 scenario 3), (b) 005's
  lesson holds: replacing the bundle in place keeps MinuxKey in the enabled input sources,
  (c) no administrator password (US2 scenario 4), (d) uninstall needs no `sudo`.
- **Fallback**: If the quickstart shows the home-folder domain misbehaving on macOS 13–15, switch
  to `enable_localSystem` (`/Library/Input Methods`, admin password) and make `uninstall.sh`
  remove both locations; record it in the journey.
- **Alternatives considered**: A `.dmg` with drag-to-folder (users don't know where input methods
  go); a zip (Gatekeeper quarantine, no install step); Homebrew cask (later, can point at the
  release).

## R6 — One binary for Apple silicon and Intel

- **Decision**: Build `aarch64-apple-darwin` and `x86_64-apple-darwin` and join them with
  `lipo -create` into a universal binary.
- **Rationale**: One download for every Mac on macOS 13+ (spec assumption). `rustup target add`
  for the two targets is the only extra setup; it works on Apple silicon and Intel hosts.

## R7 — Signing and notarization

- **Decision**:
  1. `codesign --force --options runtime --timestamp --sign "Developer ID Application" MinuxKey.app`
     (hardened runtime and a secure timestamp are required for notarization; no entitlements are
     needed: the input method uses no protected resource).
  2. `productbuild … --sign "Developer ID Installer"` signs the package.
  3. `xcrun notarytool submit MinuxKey-X.Y.Z.pkg --key AuthKey.p8 --key-id … --issuer … --wait`
     (App Store Connect **API key**, not an Apple ID password: it can be revoked alone and needs
     no 2FA).
  4. `xcrun stapler staple` the package, so Gatekeeper accepts it offline.
  5. Verify: `pkgutil --check-signature`, `spctl --assess --type install -vv`,
     `codesign --verify --strict --deep` on the app, `stapler validate`.
- **Local dry run**: `package.sh --unsigned` builds the same `.pkg` with an ad hoc–signed app and
  no installer signature or notarization, so the layout can be tested without credentials (it
  shows Gatekeeper warnings, as expected).

## R8 — The release pipeline and its secrets

- **Decision**: A new workflow `.github/workflows/release.yml`, triggered **only** by
  `push: tags: ['v*']` (and nothing else), one job on `macos-latest` in a GitHub **environment
  named `release`** that holds the secrets and allows only `v*` tags. Steps: checkout;
  `scripts/release/check-version.sh "$GITHUB_REF_NAME"` (tag must be `v` + workspace version,
  US4 scenario 2); `cargo test --workspace`; import the two certificates into a temporary
  keychain that is deleted at the end (`if: always()`); `scripts/macos/package.sh`; checksum;
  `gh release create "$tag" --verify-tag --notes-file …` with the `.pkg` and `.sha256`.
  `permissions: contents: write` on this job only. `ci.yml` is not changed (US4 scenario 4).
- **Secrets** (environment `release`):

  | Secret | Content |
  |---|---|
  | `MACOS_APP_CERT_P12` | base64 of the "Developer ID Application" certificate + key (.p12) |
  | `MACOS_INSTALLER_CERT_P12` | base64 of the "Developer ID Installer" certificate + key (.p12) |
  | `MACOS_CERT_PASSWORD` | the password of both .p12 files |
  | `APPLE_API_KEY_P8` | base64 of the App Store Connect API key (`AuthKey_XXXX.p8`) |
  | `APPLE_API_KEY_ID` | its key ID |
  | `APPLE_API_ISSUER_ID` | its issuer ID |

- **Rationale**: Secrets in an environment restricted to tags are unavailable to pull requests
  and branch pushes (FR-013); GitHub masks secret values in logs, and the scripts never `echo`
  them or run with `set -x`. Missing secrets fail the import step with a named error before any
  build (US4 scenario 3). The release is created only after notarization and stapling succeed,
  so a failed run publishes nothing.
- **Release notes**: `docs/macos/release-notes.md` (install, enable, update, uninstall), with the
  version substituted; GitHub's generated changelog is appended (`--generate-notes`).
- **Alternatives considered**: `softprops/action-gh-release` (a third-party action with write
  access; `gh` is preinstalled on runners); `apple-actions/import-codesign-certs` (third-party
  code touching the private keys: ~10 lines of `security` commands are easy to read instead).

## R9 — Shared bundle assembly

- **Decision**: Move the "build and assemble `MinuxKey.app`" part of `install.sh` into
  `scripts/macos/build-app.sh [--universal]`, which prints the bundle path. `install.sh` (ad hoc
  sign, copy in place, unchanged behavior, FR-015) and `package.sh` (Developer ID sign, pkg,
  notarize) both call it.
- **Rationale**: One definition of the bundle (contracts/bundle.md of 005), so a source build and
  a release are the same app.

## R10 — Uninstall

- **Decision**: Uninstall stays "stop it, delete `~/Library/Input Methods/MinuxKey.app`, remove
  the Input Sources entry"; now also `pkgutil --forget io.github.mrkhoa99.inputmethod.MinuxKey`
  (forgets the package receipt; a home-folder install keeps it in `~/Library/Receipts`, so the
  command needs `--volume "$HOME"`, found during T007) and optionally `defaults delete …` for settings. `uninstall.sh`
  does the first two; the release notes and README list the commands for people without the
  repository (FR-011).

## R11 — Dependencies

- **Decision**: No new crates. The window and menu use `objc2-app-kit` / `objc2-foundation`
  (already dependencies with default features). Packaging uses Apple's command-line tools
  (`pkgbuild`, `productbuild`, `codesign`, `notarytool`, `stapler`, `lipo`) from Xcode, and the
  workflow uses only `actions/checkout` (already used) and the preinstalled `gh`.

## R12 — Found during implementation: digits never reached the engine

- **Finding**: 005's `keymap::classify` sent only letters to the session; digits were `Other`
  and ended the word. VNI types tones with digits, so `tieng61` would have given `tieng61`.
- **Decision**: `KeyInput::Letter` became `KeyInput::Char` (an ASCII letter **or digit**, no
  ⌘⌃⌥), and the session now honors the engine's `WordEnded` for any key: it commits the word and
  lets the app type the key. Whether a digit belongs to the word stays the engine's decision
  (constitution I): in Telex it ends the word exactly as before (`nawm2` → `năm` then `2`).

## R13 — Found during implementation: the home-folder install, checked

`installer -pkg target/MinuxKey-0.1.0.pkg -target CurrentUserHomeDirectory` (no `sudo`) installed
at base path `$HOME`, replaced the source build's `~/Library/Input Methods/MinuxKey.app` in
place, kept the saved settings, stopped the running copy (postinstall), and wrote its receipt to
`~/Library/Receipts`. No R5 fallback needed.

## R14 — Found during review: the icon stayed when another input source was selected

- **Finding**: With ABC or Simple Telex selected, MinuxKey's VI/EN icon (005) stayed in the menu
  bar, suggesting MinuxKey was typing. macOS keeps the input method's process running, and 005
  never hid the icon.
- **First attempt (rejected)**: show on `activateServer:`, hide 0.5 s after `deactivateServer:`.
  It hid the icon whenever no text field had focus (desktop, Finder), although MinuxKey was still
  the selected source: activation follows focus, not the input menu.
- **Decision**: Ask macOS which source is selected (`TISCopyCurrentKeyboardInputSource`, its
  bundle ID compared with ours; Carbon FFI in `imk/input_source.rs`), at startup, on every
  `com.apple.Carbon.TISNotifySelectedKeyboardInputSourceChanged` distributed notification
  (observed with `DeliverImmediately`, since AppKit holds distributed notifications back for
  inactive apps), and again on `activateServer:` as a safety net. Checked by the maintainer: the
  icon stays with no text field focused, disappears with ABC, reappears at once.

## R15 — Found during review: an installer can't add MinuxKey to Input Sources

- **Question**: Could the installer (or `install.sh`) add MinuxKey to Input Sources, as some
  open-source input methods do with `TISRegisterInputSource` + `TISEnableInputSource`?
- **Spike** (macOS 27.2, a Swift script, 2026-12-02): after the maintainer removed MinuxKey in
  System Settings, `TISRegisterInputSource` and `TISEnableInputSource` on both MinuxKey sources
  returned `noErr`, yet MinuxKey did not come back in the input menu or System Settings.
  `kTISPropertyInputSourceIsEnabled` read `1` even while it was removed, so that property can't be
  used to check either. The same silent no-op as 005's research R5 for a second input mode.
- **Decision**: Keep the manual step (installer conclusion page, release notes, README). No code.

## R16 — A disk image around the installer (added after merge)

- **Request**: The maintainer asked for a `.dmg`, the download format Mac users expect.
- **Decision**: `package.sh` puts the finished (notarized, stapled) `.pkg` and a plain-text
  `Read Me.txt` into a compressed read-only image (`hdiutil create -format UDZO`), volume name
  "MinuxKey <version>". Signed builds sign the image with the **Developer ID Application**
  identity (disk images take the application certificate, not the installer one), notarize and
  staple it, and check it with `spctl --assess --type open --context context:primary-signature`.
  The release offers both the `.dmg` and the bare `.pkg` (for scripted installs), each with its
  own `.sha256`.
- **Alternatives considered**: a drag-to-folder image (input methods go into each user's own
  `~/Library/Input Methods`, which a disk image can't link to); replacing the `.pkg` with the
  `.dmg` (scripted installs, e.g. `installer -pkg`, want the package itself).
- **Cost**: a second notarization per release (a few minutes); no new secrets or tools.
- **Checked**: `package.sh --unsigned` builds `MinuxKey-0.1.0.dmg` (≈0.9 MB); mounted, it holds
  `Install MinuxKey.pkg` (payload `./MinuxKey.app`) and `Read Me.txt`.

## R17 — Distributing safely: attestations, pinned actions, locked builds (added after merge)

- **Question**: The maintainer asked how to distribute MinuxKey safely. Signing and notarization
  (R5–R7) prove *who* signed a file and that Apple scanned it, not *what source* it was built
  from, and the `.sha256` files only catch damaged downloads.
- **Decision**:
  - The release workflow runs `actions/attest-build-provenance` on the `.pkg` and the `.dmg`
    before publishing. GitHub signs a statement (SLSA provenance, recorded in the public
    Sigstore log) that the files came from `release.yml` at the tag's commit. Users check it
    with `gh attestation verify <file> --repo mrkhoa99/minuxkey`. Needs `id-token: write` and
    `attestations: write` on the release job only; no new secrets; free for public repositories.
  - Every `uses:` in both workflows names a commit SHA (version in a comment): a moved or
    hijacked tag of a third-party action can't change what runs with the signing secrets.
  - `cargo test --locked` in the release workflow and `cargo build --locked` in `build-app.sh`:
    builds use exactly the dependency versions in `Cargo.lock` (already checked by `cargo deny`)
    and fail instead of silently resolving newer ones.
  - Repository settings the maintainer makes (CONTRIBUTING): a required reviewer on the
    `release` environment, a tag ruleset for `v*`, two-factor sign-in, a key-leak plan.
  - The release notes gain "Verify your download" (signature, attestation, checksum, in order of
    strength); manual row P6 checks the attestation.
- **Alternatives considered**:
  - The Mac App Store: an input method can't be sandboxed the way the store requires
    (it must live in `~/Library/Input Methods` or `/Library/Input Methods` and be loaded by
    the system's input-method server), and Apple's review rules don't list input methods as an
    allowed kind of app. Not pursued; Developer ID distribution is Apple's intended path for it.
  - A Homebrew cask: a later convenience (after a few releases), still serving these same files.
  - Reproducible builds (anyone rebuilds the same bytes): a larger project; the attestation
    covers most of the need.
