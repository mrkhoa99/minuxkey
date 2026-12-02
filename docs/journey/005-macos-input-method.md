# 005 — macOS input method

**Branch:** `005-macos-input-method` · **Spec:** [specs/005-macos-input-method/spec.md](../../specs/005-macos-input-method/spec.md)

The first stable release: the engine from 001–004 becomes a real macOS input method.

## Step 1 — `/speckit-specify` (2026-12-01)

Prompt used: `for 005 macOS frontend: a macOS input method (InputMethodKit) using the
minuxkey-core engine with Telex, with an on/off toggle; type Vietnamese in TextEdit, Safari and
Terminal; first stable release`

What Spec Kit produced: 3 stories (type in any app, on/off toggle, install/uninstall from
source), 12 requirements, 6 success criteria, and 2 clarifications:

| Question | Answer |
|---|---|
| How is Vietnamese turned on/off? | **A**: shortcut ⌃⇧Space + an item in MinuxKey's menu-bar menu |
| How is the word being typed shown? | **A**: underlined while composing (standard macOS style), committed when the word ends |

Lessons:
- **"Stable release" needed a definition.** It means daily-usable when built from source; the
  signed, notarized installer stays a separate roadmap item, so this feature stays small.
- **004's `Engine::commit()` pays off already**: committing on focus loss or a click (FR-005) is
  exactly the case the review found.

## Step 2 — `/speckit-plan` (2026-12-01)

Generated: [plan.md](../../specs/005-macos-input-method/plan.md),
[research.md](../../specs/005-macos-input-method/research.md),
[data-model.md](../../specs/005-macos-input-method/data-model.md),
[contracts/](../../specs/005-macos-input-method/contracts/),
[quickstart.md](../../specs/005-macos-input-method/quickstart.md).

Key decisions:
- **All Rust, via `objc2`.** The frontend is a crate (`minuxkey-macos`) that subclasses
  `IMKInputController` with `objc2::define_class!`. The common alternative, a Swift app linking a
  Rust library, was rejected: a second language and an Xcode project for a learning project
  about Rust.
- **Two layers.** A pure `Session` (routes keys to the engine, returns "set marked text" / "insert"
  actions) is tested on every OS; only a thin `unsafe` adapter talks to InputMethodKit.
- **On/off = two input modes** of one input source, so the menu-bar icon is the system's own
  indicator. This is the least documented part, so the first task is a spike, with a fallback
  that would need the maintainer's OK.
- **No Xcode project**: a ~40-line shell script assembles `MinuxKey.app` and installs it per user.

Rust concepts this feature will introduce: FFI and `unsafe` with `// SAFETY:` comments,
`Retained<T>` (reference-counted Objective-C objects), `define_class!`, `MainThreadMarker`,
`#[cfg(target_os = "macos")]` and target-specific dependencies.

## Step 3 — `/speckit-tasks` (2026-12-01)

[tasks.md](../../specs/005-macos-input-method/tasks.md): **12 tasks**. New pattern: **a spike
gate** (T003). The least certain part (switching input modes from inside the controller) is
proven right after the bundle exists, before the session and adapter are written. If it fails,
work stops for a decision instead of building on a guess.

Other choices: installing is needed to try anything on a Mac, so a minimal bundle and install
script are foundational (T002), and US3 only adds update/uninstall/README. The manual checklist
(T007) is written before the adapter, the frontend version of test-first. SC-002 (5 days of daily
use) can only be checked after merge.

## Step 4 — `/speckit-implement` (2026-12-01)

The first feature that runs on a real Mac, and the first one where the plan met reality.

What was built: `crates/minuxkey-macos`, a Rust-only input method.
- `session.rs` and `keymap.rs`: pure Rust, unit-tested on every OS (routing keys to the engine,
  classifying key presses, the ⌃⇧ detector).
- `imk/`: the only place with `unsafe` (the crate sets `unsafe_code = "deny"`, and `imk` opts in
  with `#![allow(unsafe_code)]`). The controller subclasses `IMKInputController`, `status.rs`
  adds MinuxKey's own VI/EN menu-bar icon, `mode.rs` saves the on/off mode.
- `scripts/macos/install.sh` / `uninstall.sh`, `make-icons.py`, and the 25-row manual checklist.

**What the plan got wrong, and how it was found:**
1. **The spike passed for the wrong reason.** ⌃⇧Space "switched the icon", but MinuxKey never saw
   the key: macOS treats ⌃⇧Space as its own ⌃Space input-source switch. A temporary diagnostic
   (modifier flags and mode events only, never text) showed it. New shortcut, chosen by the
   maintainer: **⌃⇧ pressed and released alone**.
2. **macOS won't let an app enable its own second input mode** (`TISEnableInputSource` returns
   success and does nothing). The VI/EN indicator therefore became **MinuxKey's own menu-bar
   icon**, which is also what the maintainer wanted long-term (roadmap 010 keeps the Settings
   window).
3. A tester pressing ⌥⇧ instead of ⌃⇧ looked like a bug; the diagnostic showed the flags.

Lessons:
- **Make a spike observe the mechanism, not the symptom.** "The icon changed" was true; "our code
  switched it" was not.
- **Diagnostics can respect privacy.** Logging only modifier flags and mode names found three
  problems without ever recording typed text (constitution IV). They were removed before commit.
- **Keep the logic pure.** Every design change touched only the thin `imk/` layer and the pure,
  tested `keymap`/`session` modules; the engine didn't change at all.

Numbers: physical memory footprint 13 MB (SC-006: < 30 MB); a cold release build from a fresh
clone takes 25 s, so installing takes a few minutes (SC-005: < 10).

Rust concepts in this feature:
- **FFI and `unsafe`.** Objective-C methods are called with `msg_send!`; Carbon's C functions
  were briefly declared with `unsafe extern "C" { ... }` and `#[link(name = "Carbon", kind =
  "framework")]` (removed with the input-mode approach). Every `unsafe` block states, in a
  `// SAFETY:` comment, why the call is sound: the types match the declared signature, pointers
  are non-null, owned objects are released exactly once.
- **`define_class!`** declares an Objective-C subclass from Rust; `#[ivars = ...]` gives it Rust
  fields, set in the overridden initializer.
- **`Retained<T>`**: a reference-counted pointer to an Objective-C object (like `Rc<T>`, with
  the count kept by the Objective-C runtime).
- **`MainThreadMarker`**: a zero-size value that can only be created on the main thread, so
  "this needs the main thread" becomes a function parameter the compiler checks.
- **Interior mutability (`RefCell`)**: Objective-C methods get `&self`, never `&mut self`, so the
  session is borrowed mutably at run time with `borrow_mut()`.
- **`thread_local!`**: one value per thread; used to keep the status item alive on the main thread
  without a lock.
- **`#[cfg(target_os = "macos")]`** and `[target.'cfg(...)'.dependencies]`: macOS-only code and
  dependencies, so the workspace still builds on Linux and Windows.
- **Atomics** (`AtomicBool`): a `static` that can change without `unsafe`.
- **`std::mem::take`**: return a value and leave its default behind (`armed` → `false`), the
  heart of the ⌃⇧ detector.

**One more real-world bug: "MinuxKey switches back" after pressing fn (🌐) several times.**
MinuxKey hadn't crashed. macOS had dropped it from its *saved* list of enabled input sources
(`com.apple.HIToolbox`), so whenever it reloaded that list it fell back to the saved selection,
Apple's Simple Telex, which also shows a **VI** icon. The cause was `install.sh` deleting and
recopying `MinuxKey.app` on every update; it now updates the bundle in place with
`rsync --delete`. After re-adding MinuxKey once, it stays. A watcher that logged only input
source ids (never keys) found it; its first version polled without a run loop and showed stale
data, a second lesson in trusting the measuring tool only after checking it.

## Step 5 — code review (2026-12-01)

`/ship` ran a high-effort review: 7 findings, all fixed.
- **Linux/Windows lint would fail**: `keymap` and `session` are only used by the macOS adapter, so
  elsewhere they are dead code. `#[cfg_attr(not(target_os = "macos"), allow(dead_code))]` on
  the two modules: `cfg_attr` applies an attribute only when a condition holds.
- **Unwanted toggles**: the ⌃⇧ detector stayed armed when another app caught the key
  (a launcher's ⌃⇧K), on ⌃⇧-click, or on focus loss. Now it is cancelled by clicks (MinuxKey asks
  for mouse-down events) and focus loss, and ⌃⇧ only counts as a quick tap (≤ 0.6 s), using the
  event's timestamp, which keeps the detector pure and testable.
- **A discarded word came back**: when an app clears the marked text itself, IMK calls
  `cancelComposition`; MinuxKey now forgets the word there (`Session::cancel`).
- **`install.sh` ignored `CARGO_TARGET_DIR`**: it now asks `cargo metadata` where the build is.
- Docs: the session contract, data model and README matched the old design in places; the
  Cargo.toml comment about features was wrong (default features build most of each framework).
