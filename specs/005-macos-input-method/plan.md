# Implementation Plan: macOS Input Method

**Branch**: `005-macos-input-method` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/005-macos-input-method/spec.md`

## Summary

A new crate, `crates/minuxkey-macos`, builds a macOS input method in **Rust** with the `objc2`
bindings to InputMethodKit (IMK). It is split in two layers:

1. **`Session` (pure Rust, every OS, unit-tested)**: one per text field. It owns a
   `minuxkey_core::Engine`, takes a platform-neutral key description (`KeyInput`) and the global
   on/off mode, and returns what to do: `SetMarked(text)`, `Insert(text)`, and whether the key was
   consumed. It contains **no Vietnamese rule** (constitution I): it only routes keys to the engine
   and turns `Composing`/`WordEnded`/`commit()` into client actions.
2. **IMK adapter (macOS only, `unsafe` FFI)**: an `IMKInputController` subclass defined with
   `objc2::define_class!`. It converts `NSEvent` → `KeyInput`, applies the actions to the client
   (`setMarkedText`, `insertText`), commits on `commitComposition`/`deactivateServer`, provides the
   menu, and stores the mode in `NSUserDefaults`.

Toggle (Q1): ⌃⇧Space is caught in the controller's key handler while MinuxKey is the active input
source (no global hotkey, no Accessibility permission), plus a menu item. The menu-bar indicator
uses two **input modes** of the one input source, "Vietnamese" and "English", each with its own
icon; toggling selects the other mode. Display (Q2): standard marked text (underlined).

Install: `scripts/macos/install.sh` builds a release binary, assembles `MinuxKey.app`
(Info.plist + icons), signs it ad hoc, and copies it to `~/Library/Input Methods/`;
`uninstall.sh` removes it.

> **Changed during implementation** (research.md R9): the shortcut is ⌃⇧ alone (⌃⇧Space never
> reaches an input method), and the on/off indicator is MinuxKey's own menu-bar icon (macOS won't
> let an app enable its second input mode). `imk/status.rs` replaces the input-menu items.

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85. Unchanged.

**Primary Dependencies** (new, macOS target only, justified in research R1):
`objc2` 0.6, `objc2-foundation` 0.3, `objc2-app-kit` 0.3, `objc2-input-method-kit` 0.3.
All MIT-licensed (checked by `cargo deny` in the tasks). The core stays dependency-free.

**Storage**: `NSUserDefaults` key `vietnameseEnabled` (bool). Nothing typed is stored (FR-009).

**Testing**: `Session` and key mapping are unit-tested on every OS (`cargo test --workspace`
keeps working on Linux/Windows). The IMK adapter has a documented manual checklist,
`docs/macos/manual-test.md` (25 lines, SC-001), as constitution II requires for frontends.

**Target Platform**: macOS 13+, Apple silicon and Intel (built for the host architecture).

**Project Type**: macOS background app bundle (`MinuxKey.app`) in `~/Library/Input Methods/`.

**Performance Goals**: no perceptible delay (SC-003). The engine takes < 1 µs per key (004 bench);
the adapter does one `setMarkedText`/`insertText` per key. Memory < 30 MB (SC-006).

**Constraints**: `unsafe` only in `minuxkey-macos`, each block with `// SAFETY:` (constitution IV);
no logging of keys or text; no blocking work in the key handler (constitution VI); IMK calls
arrive on the main thread.

**Scale/Scope**: ~600–800 lines (adapter ~350, session ~200 + tests, scripts, plist, docs);
≤ 15 tasks.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Gate | Status |
|---|---|---|---|
| I | Platform-agnostic core | All Telex rules stay in `minuxkey-core`. `Session` routes keys only; a test checks its output equals the engine's for a set of words. Core unchanged (it already has `commit()`) | ✅ |
| II | Test-first | `Session` and key mapping: table-driven unit tests first. IMK adapter: manual checklist (allowed for frontends), written before the adapter | ✅ |
| III | Correct Vietnamese, Unicode | Text comes from the engine (NFC); the adapter passes it through untouched | ✅ |
| IV | Privacy & safety | No logging, no network, only a bool in user defaults; `unsafe` confined to the macOS crate with `// SAFETY:` comments; secure input is handled by macOS (spec edge case) | ✅ |
| V | Idiomatic, learnable Rust | `define_class!` is a macro, which principle V asks to justify: it is the supported way to subclass an Objective-C class from Rust (R1). Everything else is plain enums and `match` | ✅ justified |
| VI | Responsive | Key handler does no I/O; the defaults write happens only on toggle | ✅ |
| VII | Spec-driven & transparent | Artifacts in `specs/005-…`; journey 005 with FFI/`unsafe` concepts | ✅ |
| — | Small features first | 3 stories, ≤ 15 tasks expected | ✅ |
| — | CI on 3 OSes | Roadmap 006. The new crate compiles to a stub on non-macOS so the workspace stays buildable there | ⚠ deferred, see Complexity Tracking |

**Post-design re-check (after Phase 1)**: ✅ No new violations. The one macro (`define_class!`)
and the `unsafe` blocks are confined to `crates/minuxkey-macos/src/imk/`.

## Project Structure

### Documentation (this feature)

```text
specs/005-macos-input-method/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1: Session, KeyInput, ClientAction, Mode, key-handling table
├── quickstart.md        # Phase 1
├── contracts/
│   ├── session.md       # pure Session API and behavior
│   └── bundle.md        # MinuxKey.app layout, Info.plist keys, install/uninstall scripts
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code

```text
crates/minuxkey-macos/            # NEW
├── Cargo.toml                    # objc2* deps under [target.'cfg(target_os = "macos")'.dependencies]
├── src/
│   ├── main.rs                   # macOS: start IMKServer + NSApplication run loop; other OS: stub
│   ├── session.rs                # pure: Session, KeyInput, ClientAction, Response (+ unit tests)
│   └── imk/                      # #[cfg(target_os = "macos")]
│       ├── mod.rs
│       ├── controller.rs         # define_class! MinuxKeyController: IMKInputController
│       ├── event.rs              # NSEvent → KeyInput
│       └── mode.rs               # NSUserDefaults on/off, input-mode ids, menu
└── bundle/
    ├── Info.plist
    └── Resources/                # menu-bar icons: vi + en (template PDFs/PNGs)
scripts/macos/
├── install.sh                    # build, assemble, codesign --sign -, copy, restart
└── uninstall.sh
docs/macos/manual-test.md         # 25-line checklist (SC-001)
docs/journey/005-macos-input-method.md
```

**Structure Decision**: One new crate per the constitution's layout. The pure `session.rs` is
compiled and tested on every OS; only `imk/` and the real `main` are macOS-only. No Xcode
project: the bundle is assembled by a script, so the whole frontend stays Rust (R2).

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| `unsafe` FFI code | Talking to InputMethodKit requires calling Objective-C | Allowed by constitution IV in platform crates; confined to `imk/` with `// SAFETY:` comments |
| A macro (`define_class!`) | Subclassing `IMKInputController` from Rust | Writing the class in Objective-C/Swift adds a second language and a build system (R1) |
| CI on Windows/macOS/Linux not set up | Roadmap 006 | Checks run locally; non-macOS stub keeps the workspace building |
