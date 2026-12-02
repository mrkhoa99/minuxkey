# Implementation Plan: macOS Release

**Branch**: `010-macos-release` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/010-macos-release/spec.md`

## Summary

Two halves. **Settings (US1)**: MinuxKey's existing VI/EN menu (005) gets "Settings…", which
opens one AppKit window with two radio groups (Telex/VNI, new/old tone style). Choices are saved
as strings in the `NSUserDefaults` domain that already holds the on/off mode, kept in a
main-thread `Config`, and passed to each `Session`, which rebuilds its engine only when no word
is in progress (R3). The engine doesn't change. **Release (US2–US4)**: `install.sh`'s bundle
assembly becomes `build-app.sh`; a new `package.sh` builds a universal app, signs it with
Developer ID (hardened runtime), wraps it in a home-folder `.pkg`, notarizes and staples it; a
tag-only `release.yml` workflow runs it with secrets from a `release` environment and publishes
a GitHub release v0.1.0 with a checksum.

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85; bash for scripts; GitHub Actions YAML.

**Primary Dependencies**: none new. `objc2`, `objc2-foundation`, `objc2-app-kit`,
`objc2-input-method-kit` (005). Apple tools: `codesign`, `pkgbuild`, `productbuild`,
`notarytool`, `stapler`, `lipo`; `gh` on the runner.

**Storage**: `NSUserDefaults` (`inputMethod`, `toneStyle`, plus 005's `vietnameseEnabled`).

**Testing**: unit tests for the pure `settings.rs` (parse/name, defaults on bad values) and for
`Session` config switching (US1 table through the session, mid-word change) on every OS; manual
checklist rows for the window and the installer (constitution II: frontends need a documented
manual checklist); `check-version.sh` run in the quickstart; `package.sh --unsigned` as the
layout test.

**Target Platform**: macOS 13+, Apple silicon and Intel (universal binary).

**Project Type**: desktop input method + release tooling.

**Performance Goals**: < 1 ms per key unchanged; the config check costs one short `String` per
word (R3).

**Constraints**: no network (constitution IV: no update check); secrets only in the tag-triggered
job; `unsafe` only in `imk/` with `// SAFETY:` comments; no core change.

**Scale/Scope**: ~150 lines Rust (window ~100), ~200 lines shell/YAML/XML, docs; ≤ 14 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | Core untouched; settings are plain `Config` data passed in; no Vietnamese rule in the frontend | ✅ |
| II | Test-first | `settings.rs` and session tests red first; window and installer covered by the manual checklist | ✅ |
| III | Correct Vietnamese | Makes old/new style selectable in real apps | ✅ |
| IV | Privacy & safety | Stores only 3 settings; no network (no update check); new `unsafe` only in `imk/` with `// SAFETY:`; no new crates; signing secrets never in PR runs or logs | ✅ |
| V | Idiomatic Rust | Enums ↔ strings with `match`, `Cell<Config>` (`Copy`), no `unwrap` | ✅ |
| VI | Responsive | No I/O in the key path (defaults written only on clicks) | ✅ |
| VII | Spec-driven | Artifacts + journey 010 | ✅ |
| — | Small features first | 4 stories, one combined item chosen by the maintainer; ≤ 15 tasks | ✅ (watch the budget) |
| — | CI on 3 OSes | `ci.yml` unchanged; release workflow is additional and tag-only | ✅ |

**Post-design re-check**: ✅ No violations. The only risk to the task budget is the window code;
if `/speckit-tasks` exceeds 15, split release (US2–US4) into its own item.

## Project Structure

### Documentation (this feature)

```text
specs/010-macos-release/
├── plan.md, research.md, data-model.md, quickstart.md
├── contracts/settings-ui.md, contracts/release.md
└── tasks.md                     # /speckit-tasks
```

### Source Code (repository root)

```text
crates/minuxkey-macos/
├── src/settings.rs              # NEW, pure: Settings {method, tone_style} ↔ "telex"/"vni", "new"/"old"; config()
├── src/session.rs               # CHANGED: config field; handle(key, enabled, config); rebuild engine between words
├── src/main.rs                  # declares mod settings
├── src/imk/preferences.rs       # NEW: load/save in NSUserDefaults; thread_local Cell<Config>
├── src/imk/settings_window.rs   # NEW: the window, radio actions
├── src/imk/status.rs            # CHANGED: "Settings…" menu item
├── src/imk/controller.rs        # CHANGED: passes preferences::current() to the session
├── src/imk/mod.rs               # CHANGED: load preferences at startup
└── pkg/                         # NEW: distribution.xml, scripts/postinstall, resources/welcome.html, conclusion.html
scripts/macos/build-app.sh       # NEW (from install.sh)
scripts/macos/install.sh         # CHANGED: uses build-app.sh
scripts/macos/package.sh         # NEW
scripts/macos/uninstall.sh       # CHANGED: pkgutil --forget
scripts/release/check-version.sh # NEW
.github/workflows/release.yml    # NEW
docs/macos/release-notes.md      # NEW: install, enable, update, uninstall
docs/macos/manual-test.md        # CHANGED: Settings and installer rows
README.md, ROADMAP.md, docs/journey/010-macos-release.md
```

**Structure Decision**: Everything stays in the existing `minuxkey-macos` crate, split as in 005:
pure logic (`settings.rs`, `session.rs`) tested on all OSes, AppKit glue in `imk/`. Packaging is
scripts plus XML templates; no new crate.

## Complexity Tracking

None.
