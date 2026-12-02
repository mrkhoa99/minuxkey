# Research: macOS Input Method

## R1 — Rust with `objc2`, not a Swift/Objective-C shell

- **Decision**: Write the frontend in Rust with `objc2` + `objc2-foundation` + `objc2-app-kit` +
  `objc2-input-method-kit` (0.3.x). Subclass `IMKInputController` with `objc2::define_class!`.
- **Rationale**: The constitution's layout is "one crate per platform frontend" in a Rust
  workspace, and the project is a Rust learning journey. `objc2` is the maintained Objective-C
  bridge (it backs `winit`'s macOS support) and has generated InputMethodKit bindings, so no
  hand-written `extern` declarations are needed. Everything builds with `cargo`.
- **Alternatives considered**:
  - **Swift app + Rust static library** (C ABI via `cbindgen` or UniFFI): the most common way to
    ship a Rust IME on macOS, with Xcode tooling. Rejected for now: a second language, an Xcode
    project and an FFI layer to maintain, and the frontend would no longer be a Rust crate.
  - **Raw `objc` / hand-written `extern "C"` to the runtime**: more `unsafe`, less checked.
- **Rust concepts**: FFI, `unsafe` and `// SAFETY:`, `Retained<T>` (a reference-counted
  Objective-C pointer, like `Rc` but managed by the Objective-C runtime), `define_class!`,
  `MainThreadMarker` (a value that proves code runs on the main thread).

## R2 — App bundle assembled by a script

- **Decision**: `scripts/macos/install.sh`:
  1. `cargo build --release -p minuxkey-macos`;
  2. create `target/MinuxKey.app/Contents/{MacOS,Resources}`, copy the binary, `Info.plist`, icons;
  3. `codesign --force --sign - target/MinuxKey.app` (ad hoc);
  4. stop a running MinuxKey (`pkill -x minuxkey-macos`), copy the bundle to
     `~/Library/Input Methods/` (replacing the old one);
  5. print the next step: add "MinuxKey" in System Settings → Keyboard → Input Sources →
     Vietnamese (first install), or nothing (update: macOS restarts it on next use).
  `uninstall.sh` stops it and removes the bundle.
- **Rationale**: ~40 lines of shell; no Xcode project; per-user install needs no `sudo`.
  Ad hoc signing is enough for a locally built input method; Developer ID signing and
  notarization belong to roadmap 010 (macOS release).
- **Alternatives considered**: `cargo-bundle` (unmaintained, no IMK keys); an Xcode project
  (rejected in R1).

## R3 — Info.plist keys an input method needs

| Key | Value | Why |
|---|---|---|
| `CFBundleIdentifier` | `io.github.mrkhoa99.inputmethod.MinuxKey` | IMK requires `.inputmethod.` in the id |
| `CFBundleExecutable` | `minuxkey-macos` | the binary |
| `InputMethodConnectionName` | `MinuxKey_Connection` | passed to `IMKServer` |
| `InputMethodServerControllerClass` | `MinuxKeyController` | the `define_class!` name |
| `LSBackgroundOnly` | `true` | no Dock icon, no main window |
| `LSMinimumSystemVersion` | `13.0` | constitution |
| `TISIntendedLanguage` | `vi` | listed under Vietnamese (FR-001) |
| `tsInputMethodCharacterRepertoireKey` | `[Latn]` | |
| `tsInputMethodIconFileKey` | `vi.pdf` | icon in System Settings |
| `ComponentInputModeDict` | two modes: `…MinuxKey.Vietnamese` (icon `vi`), `…MinuxKey.English` (icon `en`), both `TISIntendedLanguage = vi`, both visible | menu-bar indicator per mode (R5) |

The exact keys are verified against Apple's IMK sample/template during the spike task; any
difference is recorded in the journey.

## R4 — Key handling: `handle(_:client:)` and marked text

- **Decision**: Override `handleEvent:client:` (receives every `NSEvent`; return `true` when the
  key was consumed). Convert the event to `KeyInput` (data-model.md), call `Session::handle`, then
  apply its actions to the client:
  - `SetMarked(text)` → `client.setMarkedText(text, selectionRange: (len, 0),
    replacementRange: NSNotFound)` (empty text clears the marked text);
  - `Insert(text)` → `client.insertText(text, replacementRange: NSNotFound)`.
  When the response is "not consumed", returning `false` lets the app handle the key after our
  insert (Return, space, punctuation, arrows, shortcuts).
- Commit points: `commitComposition:` (IMK calls it on focus loss, clicks, app switches) and
  `deactivateServer:` both call `Session::commit()` → `Insert` (FR-005, uses 004's
  `Engine::commit()`).
- **Rationale**: Marked text is the standard IMK path (Q2) and matches the engine's preedit model
  from 001. Returning `false` for non-letters keeps every app's own key behavior.
- **Alternatives considered**: `inputText:client:` (gets only text, not key codes, so no reliable
  Backspace/modifier detection); `didCommandBySelector:` (too late for Backspace).

## R5 — On/off: one input source, two input modes

- **Decision**: The input method declares two input modes, Vietnamese and English (R3). The mode
  shown in the menu bar is the mode's icon. Toggling (⌃⇧Space, or the menu item) calls
  `client.selectInputMode(otherModeId)`; IMK then calls `setValue:forTag:client:` with the new
  mode, where the controller updates the global flag and saves it to `NSUserDefaults`. At
  activation (`activateServer:`), the controller re-selects the saved mode, so the mode survives
  restarts and is the same in every app (FR-008).
- **Rationale**: Uses the system's own indicator, so it always matches the real state, and needs
  no menu-bar app (`NSStatusItem`) or extra process.
- **Risk**: mode switching from inside the controller is less documented than the rest of IMK.
  The first task is a **spike** that proves it (toggle + icon change in TextEdit). Fallback if it
  fails: keep one mode, show the state as the menu's first item ("✓ Vietnamese"), and record that
  FR-008's menu-bar indicator becomes "visible in the input menu". That would be a spec change,
  raised with the maintainer before continuing.
- **Alternatives considered**: two separate input sources (macOS's own switching — that's Q1
  option B, not chosen); `NSStatusItem` (a second icon next to the input menu, more code).
- **Spike result (T003, 2026-12-01): works.** `selectInputMode:` from `handleEvent:client:`
  switches the menu-bar icon between VI and EN in TextEdit; the fallback isn't needed and FR-008
  stands. macOS registered the bundle as soon as it was copied to `~/Library/Input Methods/`
  (no logout). Users add the two modes in System Settings → Input Sources → + → Vietnamese.

## R6 — ⌃⇧Space handling

- **Decision**: In the key handler, a keyDown with keyCode 49 (Space) and modifiers exactly
  Control+Shift is the toggle; it's consumed and never reaches the app.
- **Rationale**: The handler only runs while MinuxKey is the active input source, which is the only
  time the toggle is meaningful. No `CGEventTap` and no Accessibility permission.
- **Clash check**: ⌃⇧Space isn't a default macOS shortcut (⌃Space and ⌃⌥Space switch input
  sources; ⌃⌘Space is the character viewer). An app that binds ⌃⇧Space itself loses it while
  MinuxKey is active. Accepted trade-off; changing the shortcut is roadmap 013.

## R7 — Testable `Session`, compiled on every OS

- **Decision**: `session.rs` has no `objc2` imports and no `cfg`. `main.rs` and `imk/` are
  `#[cfg(target_os = "macos")]`; on other systems `main` prints "MinuxKey's input method runs on
  macOS only" and exits 1.
- **Rationale**: `cargo test --workspace` (and CI 006) keeps running everywhere, and the routing
  logic, where most frontend bugs would hide, is tested without a Mac.
- **Rust concepts**: `#[cfg(...)]` conditional compilation, target-specific dependencies.

## R8 — No logging, even for debugging

- **Decision**: No `println!`/`NSLog` in the key path. Errors that can happen (e.g. `IMKServer`
  failing to start) are reported once with a fixed message, never with key data.
- **Rationale**: Constitution IV.

## R9 — Changed during implementation (2026-12-01)

The spike (T003) seemed to pass, but for the wrong reason. Diagnostics (mode events and modifier
flags only, never text; removed afterwards) showed:

1. **⌃⇧Space never reaches an input method.** macOS treats it as its own ⌃Space ("select the
   previous input source") with Shift held, so it switched between MinuxKey and the previous
   source, which is why the icon changed during the spike. **Decision (maintainer)**: ⌃⇧ pressed
   and released alone, the OpenKey/EVKey default. A pure `keymap::ToggleDetector` state machine
   arms on exactly ⌃⇧, disarms on any other key or ⌘/⌥, and fires when both are released; the
   controller asks IMK for modifier-change events (`recognizedEvents:`).
2. **macOS won't let an app enable its second input mode.** `TISEnableInputSource` returns
   success but the "English" mode stays disabled unless the user adds it in System Settings, and
   `selectInputMode:` to a disabled mode silently falls back. **Decision (maintainer)**: one input
   mode, and MinuxKey's own `NSStatusItem` icon (VI/EN) with a small menu as the indicator
   (`imk/status.rs`). The bundle is `LSUIElement` (may show UI, no Dock icon) instead of
   `LSBackgroundOnly`. The mode is saved in `NSUserDefaults` (one bool).
3. When the mode is turned off from the icon's menu there is no text field to commit into, so the
   pure `Session` commits a left-over word on the next key (tested).

Lesson: a spike's pass criterion must observe the *mechanism* (our code ran), not only the
*symptom* (the icon changed).
