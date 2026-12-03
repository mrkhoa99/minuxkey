---
description: "Task list for feature 010 — macOS release"
---

# Tasks: macOS Release

**Input**: Design documents from `specs/010-macos-release/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/settings-ui.md](contracts/settings-ui.md), [contracts/release.md](contracts/release.md), [quickstart.md](quickstart.md)

**Tests**: REQUIRED for pure Rust (constitution II), written red first: `settings.rs` and `session.rs`. The AppKit window and the installer are covered by the manual checklist (`docs/macos/manual-test.md`) and the quickstart. No engine (`minuxkey-core`) change; no 001–009 expectation changes.

**Organization**: Grouped by user story. Budget ≤ 15 tasks.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US4)

---

## Phase 1: Setup

None (no new crates, R11).

## Phase 2: Foundational

None: US1 (settings) and US2–US4 (release) touch different files and can start independently.

---

## Phase 3: User Story 1 — Choose the input method and tone style in Settings (Priority: P1) 🎯 MVP

**Goal**: "Settings…" in MinuxKey's menu opens a window; Telex/VNI and new/old style apply from the next word and survive restarts.

**Independent Test**: Source build (`scripts/macos/install.sh`), each row of the spec's US1 table in TextEdit after choosing its settings.

- [X] T001 [US1] Tests first. Create `crates/minuxkey-macos/src/settings.rs` (declared in `crates/minuxkey-macos/src/main.rs` with the same `cfg_attr(not(target_os = "macos"), allow(dead_code, …))` as `session`) containing only signatures that `todo!()` and a `#[cfg(test)] mod tests` per [data-model.md](data-model.md#settings-pure-cratesminuxkey-macossrcsettingsrs): `Settings::default()` is Telex + New; `Settings::from_saved(method: Option<&str>, tone_style: Option<&str>)` parses `"telex"`/`"vni"`, `"new"`/`"old"`; `None`, `""`, `"foo"`, `"VNI"` give that field's default only (the other field still parsed); `method_name(InputMethod)`/`tone_style_name(ToneStyle)` round-trip; `config()` keeps `restore: true`. In `crates/minuxkey-macos/src/session.rs` tests, change `handle(key, enabled)` call sites to `handle(key, enabled, config)` (add a `TELEX` = `Config::default()` const for old tests) and add: the US1 table through the session (VNI new `tieng61` → marked `tiếng`; Telex old `hoaf` → `hòa`; VNI old `hoa2` → `hòa`; VNI `2024` → `Other` keys, nothing marked); **mid-word change** (`tiee` with Telex, then `n` with VNI config → still Telex: `tiên`; after `commit()`, `tieng61` with VNI → `tiếng`); a change with an empty word applies to the very next letter. Confirm they fail (`cargo test -p minuxkey-macos`)
- [X] T002 [US1] Implement `settings.rs` (a `match` per field, no `unwrap`) and the session change ([research R3](research.md#r3--applying-a-change-from-the-next-word)): `Session { engine, config }`, `handle(key, enabled, config: Config)`, and in `edit` rebuild the engine with `Engine::with_config(config)` when `engine.preedit().is_empty()` and `config != self.config`. Update `crates/minuxkey-macos/src/imk/controller.rs` to pass `Config::default()` for now so it compiles. T001 MUST pass; `cargo clippy --workspace --all-targets -- -D warnings` clean on macOS
- [X] T003 [US1] Create `crates/minuxkey-macos/src/imk/preferences.rs` ([data-model](data-model.md#current-config-macos-only-imkpreferencesrs)): `thread_local!` `Cell<Config>`; `load()` reads `inputMethod`/`toneStyle` from `NSUserDefaults::standardUserDefaults()` (`stringForKey`, missing → `None`) through `Settings::from_saved`; `current() -> Config`; `set_method(InputMethod)` / `set_tone_style(ToneStyle)` update the cell and write one key (`setObject_forKey` with an `NSString`; only on clicks, never per key). Call `preferences::load()` next to `mode::load()` in `crates/minuxkey-macos/src/imk/mod.rs`; in `controller.rs` pass `preferences::current()`. Module doc: what is stored, never typed text (FR-007)
- [X] T004 [US1] Create `crates/minuxkey-macos/src/imk/settings_window.rs` per [contracts/settings-ui.md](contracts/settings-ui.md) and [research R4](research.md#r4--the-settings-window): a `define_class!` target (`chooseMethod:`, `chooseToneStyle:` reading the sender's `tag`), one `NSWindow` kept in a `thread_local!` (`setReleasedWhenClosed(false)`, centered on first open), labels + 2×2 radio buttons with the current values selected, the note "Changes apply from the next word."; `pub(super) fn show(mtm)` activates the app (`activateIgnoringOtherApps(true)`) and `makeKeyAndOrderFront`. In `crates/minuxkey-macos/src/imk/status.rs` add a "Settings…" item (`openSettings:`) between the toggle and the separator. Every `unsafe` has a `// SAFETY:` comment. Add rows to `docs/macos/manual-test.md` (menu shows Settings…; one window only; each US1 table row; mid-word change; works while EN; log out/in ×3 + restart keeps VNI/old, SC-003; a bad `defaults write … inputMethod foo` → Telex). Install with `scripts/macos/install.sh` and run the new rows in TextEdit

**Checkpoint**: MVP: VNI and old style usable in real apps from the source build.

---

## Phase 4: User Story 2 — Download and install a trusted release (Priority: P1)

**Goal**: `MinuxKey-0.1.0.pkg`, universal, signed and notarized, installs into `~/Library/Input Methods` with no warning.

**Independent Test**: [quickstart §3](quickstart.md#3-package-without-credentials-layout) (unsigned layout), then §4 once the certificates exist.

- [X] T005 [P] [US2] Move the build-and-assemble part of `scripts/macos/install.sh` into `scripts/macos/build-app.sh [--universal]` ([research R9](research.md#r9--shared-bundle-assembly)): `set -euo pipefail`, macOS only, prints the bundle path on the last line of stdout; `--universal` does `rustup target add aarch64-apple-darwin x86_64-apple-darwin` if missing, builds both with `--release`, and `lipo -create` into `Contents/MacOS/minuxkey-macos`. `install.sh` calls it (no `--universal`), then ad hoc signs and copies in place exactly as before (FR-015). Run `install.sh`: same output, MinuxKey still works
- [X] T006 [P] [US2] Create the package templates in `crates/minuxkey-macos/pkg/` per [contracts/release.md](contracts/release.md#installer-minuxkey-xyzpkg) and [research R5](research.md#r5--installer-format-and-location): `distribution.xml` (title "MinuxKey @VERSION@", `<domains enable_currentUserHome="true" enable_localSystem="false" enable_anywhere="false"/>`, `<allowed-os-versions><os-version min="13.0"/></allowed-os-versions>`, `hostArchitectures="arm64,x86_64"`, welcome + conclusion, one choice with the component `io.github.mrkhoa99.inputmethod.MinuxKey`), `scripts/postinstall` (executable; `pkill -x minuxkey-macos || true; exit 0`), `resources/welcome.html` (what MinuxKey is; privacy: nothing typed is stored or sent) and `resources/conclusion.html` (enable in System Settings → Keyboard → Input Sources → + → Vietnamese → MinuxKey; log out once if it isn't listed; ⌃⇧ and Settings…)
- [X] T007 [US2] Create `scripts/macos/package.sh [--unsigned]` per [contracts/release.md](contracts/release.md#scripts) and [research R7](research.md#r7--signing-and-notarization): `build-app.sh --universal`; sign the app (`--unsigned`: ad hoc; else `codesign --force --options runtime --timestamp --sign "Developer ID Application"`); `pkgbuild --analyze` → set `BundleIsRelocatable` false with `plutil` → `pkgbuild --root … --component-plist … --install-location "/Library/Input Methods" --scripts pkg/scripts --identifier io.github.mrkhoa99.inputmethod.MinuxKey --version X.Y.Z`; `productbuild --distribution` (version substituted) `--resources` `--package-path` (signed: `--sign "Developer ID Installer"`); signed only: require `APPLE_API_KEY_PATH`/`APPLE_API_KEY_ID`/`APPLE_API_ISSUER_ID` (clear error naming the missing one), `xcrun notarytool submit --wait` (fail on status ≠ Accepted, print `notarytool log` on rejection), `xcrun stapler staple`, then verify (`pkgutil --check-signature`, `spctl --assess --type install`, `stapler validate`); print the `.pkg` path `target/MinuxKey-X.Y.Z.pkg`. Never `set -x`. Run `package.sh --unsigned` and the quickstart §3 checks: `lipo -archs` shows both, payload is `./MinuxKey.app`, installing over the source build lands in `~/Library/Input Methods/MinuxKey.app` and MinuxKey stays enabled. If the home-folder domain misbehaves, apply the R5 fallback and record it
- [X] T008 [US2] Create `docs/macos/release-notes.md` (`@VERSION@` placeholder): download, verify the checksum, open, enable in Input Sources, use (⌃⇧, Settings…), update, uninstall commands (R10), privacy, macOS 13+. Rewrite the README "Use it on macOS" section: download the installer from Releases first; building from source with `install.sh` second (for developers)

**Checkpoint**: A locally built package installs correctly; the signed path is ready for credentials.

---

## Phase 5: User Story 3 — Update and uninstall (Priority: P2)

**Goal**: A newer package replaces an older install and keeps the settings; uninstall removes everything.

**Independent Test**: Source build with VNI chosen → install the package → menu shows the version, Settings still VNI → uninstall → nothing left (SC-006).

- [X] T009 [US3] `scripts/macos/uninstall.sh`: also `pkgutil --forget io.github.mrkhoa99.inputmethod.MinuxKey` when the receipt exists (`pkgutil --pkg-info … >/dev/null 2>&1`), and mention `defaults delete io.github.mrkhoa99.inputmethod.MinuxKey` removes the three settings. Add manual-test rows to `docs/macos/manual-test.md` ("Installer" section: install over the source build keeps settings and the enabled input source; install the same version twice; uninstall leaves nothing in Input Sources or `~/Library/Input Methods`). Run them with the `--unsigned` package

---

## Phase 6: User Story 4 — Publish a release from a version tag (Priority: P2)

**Goal**: Pushing `v0.1.0` publishes the signed, notarized package and its checksum; nothing else uses the secrets.

**Independent Test**: `check-version.sh` locally; the workflow on the real tag after merge (quickstart §5).

- [X] T010 [P] [US4] Create `scripts/release/check-version.sh <tag>`: reads `version` from `[workspace.package]` in `Cargo.toml` (same `sed` as 005's `install.sh`), exit 0 if `<tag>` = `v<version>`, else exit 1 with `tag vX does not match version Y in Cargo.toml`; usage error (exit 2) without an argument. Portable bash (runs on the macOS runner and Linux). Run the quickstart §1 checks (`v0.1.0` → 0, `v0.2.0` → 1)
- [X] T011 [US4] Create `.github/workflows/release.yml` per [contracts/release.md](contracts/release.md#workflow-githubworkflowsreleaseyml) and [research R8](research.md#r8--the-release-pipeline-and-its-secrets), commented for a reader new to Actions like `ci.yml`: `on: push: tags: ['v*']` only; top-level `permissions: contents: read`, the job `contents: write`; `environment: release`; `runs-on: macos-latest`; steps: checkout → `check-version.sh "$GITHUB_REF_NAME"` → `cargo test --workspace` → import certificates (fail with a named message if a secret is empty; temporary keychain with a random password, `security import` both .p12 with `-T /usr/bin/codesign -T /usr/bin/productbuild`, `set-key-partition-list`, add to the search list; write the .p8 to `$RUNNER_TEMP`) → `scripts/macos/package.sh` → `shasum -a 256 MinuxKey-X.Y.Z.pkg > ….sha256` (run in `target/` so the file name has no path) → notes from `docs/macos/release-notes.md` with the version substituted → `gh release create "$GITHUB_REF_NAME" --verify-tag --title "MinuxKey X.Y.Z" --notes-file … --generate-notes` with both files → cleanup step `if: always()` deleting the keychain and key file. Secrets only via `env:` on the steps that need them. Check the YAML with `actionlint` if installed, else `python3 -c 'import yaml…'`; `ci.yml` untouched

- [X] T014 [US1] Added during review (FR-017, [research R14](research.md#r14--found-during-review-the-icon-stayed-when-another-input-source-was-selected)): show MinuxKey's icon only while it is the selected input source: `crates/minuxkey-macos/src/imk/input_source.rs` (Carbon `TISCopyCurrentKeyboardInputSource`), a distributed-notification observer in `crates/minuxkey-macos/src/imk/status.rs`, a re-check on `activateServer:` in `crates/minuxkey-macos/src/imk/controller.rs`; manual rows S13–S16. Also tried adding MinuxKey to Input Sources automatically: macOS ignores it ([research R15](research.md#r15--found-during-review-an-installer-cant-add-minuxkey-to-input-sources)), so no code

- [X] T015 [US2] Added after merge ([research R16](research.md#r16--a-disk-image-around-the-installer-added-after-merge), FR-008): a disk image around the installer: `crates/minuxkey-macos/pkg/dmg/Read Me.txt`; in `scripts/macos/package.sh` a `notarize` function used for both files and step 6 (`hdiutil create`, sign with the Application identity, notarize, staple, `spctl`, `hdiutil verify`); `.github/workflows/release.yml` publishes the `.dmg` and a `.sha256` per file; release notes, README, CONTRIBUTING, manual rows P0 and P4
- [X] T016 [US4] Added after merge ([research R17](research.md#r17--distributing-safely-attestations-pinned-actions-locked-builds-added-after-merge), FR-018): build attestation step and its two permissions in `.github/workflows/release.yml`; every action pinned to a commit SHA in `release.yml` and `ci.yml`; `--locked` in the release tests and `scripts/macos/build-app.sh`; "Verify your download" in `docs/macos/release-notes.md`, README line, CONTRIBUTING (release protections, updating pins), manual row P6

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T012 [P] Docs: `ROADMAP.md` (010 ✅ once merged and released, until then 🚧 "merged, v0.1.0 tag pending"), `README.md` privacy line (stores three settings: on/off, method, tone style), `CONTRIBUTING.md` (how to cut a release: secrets, tag), `docs/journey/010-macos-release.md` (steps 3–4, surprises, Rust concepts: `Cell` for `Copy` values, `define_class!` targets with `tag`, string ↔ enum with `match`, plus the macOS packaging and notarization steps), `docs/journey/README.md` row
- [X] T013 Run every gate in [quickstart.md](quickstart.md) §1–3 (fmt, clippy, deny, tests, `check-version.sh`, `package.sh --unsigned`, manual rows); §4 too if the maintainer's certificates and API key are available locally; install the result on the Mac; check off every task; set the spec status to Implemented; commit, and (with the maintainer's go-ahead) push and open a PR (`ci` must be green). Tagging `v0.1.0` (quickstart §5) is the maintainer's step after merge and after 005's dogfooding

---

## Dependencies & Execution Order

```text
US1: T001 → T002 → T003 → T004                 (settings, MVP)
US2: T005 ∥ T006 → T007 → T008                 (package)
US3: T009  (after T007)
US4: T010 ∥ … → T011 (after T007)
Polish: T012 → T013
```

- US1 and US2 are independent (different files); T004 and T009 both edit `docs/macos/manual-test.md`: sequential.
- T005 and T007 depend on each other's script (`build-app.sh`), so T007 waits for T005.

## Parallel Opportunities

| Together | Why safe |
|---|---|
| T001–T004 ∥ T005, T006, T010 | Rust frontend vs scripts and templates |
| T005 ∥ T006 | `scripts/macos/` vs `crates/minuxkey-macos/pkg/` |
| T010 ∥ T007 | different scripts |

## Implementation Strategy

1. **MVP = US1** (T001–T004) → commit; usable from the source build.
2. US2 (T005–T008) → commit; the package installs locally.
3. US3 (T009), US4 (T010–T011) → commit.
4. Polish (T012–T013) → PR. After merge: secrets, dogfooding done, tag `v0.1.0`.

## Notes

- Total: **16 tasks** (US1: 5 incl. T014 added during review, US2: 5 incl. T015 added after merge, US3: 1, US4: 3 incl. T016 added after merge, polish: 2).
- Don't add the other settings (shortcut, restore, strict/free, underline, split-vowel target: 015), an update check (constitution IV), or Windows/Linux packaging (013, 014).
- Don't change `minuxkey-core`, or `ci.yml` beyond pinning its actions (T016).
