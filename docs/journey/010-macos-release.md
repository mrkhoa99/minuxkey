# 010 — macOS release

**Branch:** `010-macos-release` · **Spec:** [specs/010-macos-release/spec.md](../../specs/010-macos-release/spec.md)

## Before the spec — reordering the roadmap (2026-12-02)

After 009 the next item was the Windows frontend. The maintainer chose to finish the Mac first:
a downloadable release, then Windows (now 011) and Linux (012). Asked what the Mac release
needs, they chose **one combined item**: the Settings window (so VNI and old style, until now
CLI-only, reach real apps) and a signed, notarized installer published from a tag. The other
settings (shortcut, restore switch, strict/free placement, underline, split-vowel tone target)
moved to 013. As agreed in 003, the reorder renumbered every reference in one commit (28 files).

## Step 1 — `/speckit-specify` (2026-12-02)

Looking at the 005 code first showed that MinuxKey **already has its own menu-bar icon** (the
VI/EN `NSStatusItem` added when macOS refused a second input mode), so the spec only adds a
"Settings…" item to it.

What Spec Kit produced: 4 stories (Settings window; download and install; update and uninstall;
publish from a tag), 16 requirements, 6 success criteria, **no clarifications** (scope and the
Apple Developer account were settled before the spec).

One constraint from the constitution shaped it: principle IV forbids network requests, so there
is **no automatic update check**; users update by downloading a newer release.

## Step 2 — `/speckit-plan` (2026-12-02)

Key decisions ([research.md](../../specs/010-macos-release/research.md)):
1. **No engine change.** The session keeps the `Config` its engine was built with and builds a
   new engine only when no word is in progress, so a change applies from the next word.
2. **Settings are two strings in `NSUserDefaults`** (`inputMethod` = `telex|vni`, `toneStyle` =
   `new|old`), next to 005's on/off mode, with the same names as the CLI options. Parsing lives
   in a pure `settings.rs` tested on every OS; a bad value falls back to the default.
3. **The installer goes into the user's own `~/Library/Input Methods`**, where the source build
   already lives: no admin password, and installing over the source build replaces it in place
   (005 found that replacing in place keeps MinuxKey enabled).
4. **Signing only happens in a tag-triggered workflow** whose secrets sit in a GitHub
   environment that only `v*` tags can use; pull requests never see them. Notarization uses an
   App Store Connect API key rather than an Apple ID password.
5. **One universal binary** (Apple silicon + Intel) joined with `lipo`.
6. **No new crates**; the window is built in code with `objc2-app-kit`.

What you need before tagging v0.1.0: a "Developer ID Application" and a "Developer ID Installer"
certificate (exported as .p12) and an App Store Connect API key, stored as six secrets in a
`release` environment (list in research R8).

## Step 3 — `/speckit-tasks` (2026-12-02)

[tasks.md](../../specs/010-macos-release/tasks.md): **13 tasks** (US1: 4, US2: 4, US3: 1, US4: 2,
polish: 2), within the 15-task budget, so the combined item didn't need splitting. Only the pure
Rust (`settings.rs`, the session's config switch) gets red-first unit tests; the window and the
installer are checked with new rows in the manual checklist and an unsigned package built
locally. Tagging v0.1.0 is the maintainer's step after merge.
