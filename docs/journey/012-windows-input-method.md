# 012 — Windows input method

Spec: [specs/012-windows-input-method](../../specs/012-windows-input-method/spec.md)

## Before the spec: three decisions (2026-12-03)

With the macOS release out (v0.1.0, 010–011), the maintainer started Windows. Three questions
first:

- **Scope**: the maintainer chose the input method *and* an installer in one spec, rather than
  the macOS-style split (005 then 010).
- **Test machine**: the maintainer's own Windows laptop. CI builds and checks, but typing needs a
  real desktop.
- **Targets**: Windows 10 and 11, x64 and ARM64, and (clarification Q2) 32-bit apps too.

The spec's other clarification, Q1: the on/off shortcut stays **Ctrl+Shift**, the same as macOS.
Windows has its own Ctrl+Shift for switching keyboards of one language; the docs show how to turn
that off where it clashes.

## Steps 1–3: specify, plan, tasks, and a split

- **`/speckit-specify`**: five stories. Typing (P1), on/off with the VI/EN indicator (P1),
  Telex/VNI and tone style (P2), install/update/uninstall (P2), release from a tag (P3).
- **`/speckit-plan`** checked Microsoft's IME requirements, the Arm64X build guide, Inno Setup's
  documentation and GitHub's Windows runner image. The main decisions:
  - **Text Services Framework (TSF)**. Windows' input-method API (R1). The keyboard-hook approach
    of Unikey/EVKey can't show an underlined word and races with fast typing.
  - **A shared crate, `minuxkey-frontend`** (R3). The macOS adapter already had pure, tested
    modules for key routing, the Ctrl+Shift detector and the settings names. Windows needs exactly
    that behavior, so it moved into a crate both frontends use.
  - **Per-machine install in Program Files** (R4). Modern apps and the search box can only load
    an input method from there, and TSF's registration is machine-wide.
  - **Settings across apps**. TSF *global compartments* share them live; the registry keeps them
    (R8).
- **`/speckit-tasks`** came to about 19 tasks, over the constitution's ~15. As the spec had
  planned for, it was split: **012** keeps typing, on/off and settings with a developer install
  script; the installer and release become **013**. Linux became 014 and settings 015.

## Step 4: implement

- **T001**: `minuxkey-frontend`. `git mv` moved `session.rs` and `settings.rs`, so their history
  follows. The toggle detector got an OS-neutral `Modifiers { control, shift, other }`; on macOS
  "other" means ⌘ or ⌥, on Windows Alt or Win. Still 178 tests.
- **T002–T005**: the `minuxkey-windows` crate, with two pure modules written with their tests
  (virtual keys → `KeyInput`; settings encodings), and the VI/EN icons, drawn by a small Python
  script with no image library.
- **T006–T012**: the TSF glue. All of it was type-checked from the Mac with
  `cargo clippy --target x86_64-pc-windows-msvc` (and the 32-bit and ARM64 targets), before any
  Windows machine ran it.

### For newcomers: Rust concepts in this feature

- **COM objects with `#[implement]`.** Windows talks to an input method through COM *interfaces*
  (tables of functions). The `windows` crate's `#[implement(ITfKeyEventSink, …)]` turns a Rust
  struct into a COM object: it generates the tables, the reference counting and
  `QueryInterface`. We write `impl ITfKeyEventSink_Impl for TextService_Impl { fn OnKeyDown(…) }`,
  ordinary Rust methods.
- **Interior mutability, and why `RefCell` needed a wrapper.** COM methods get `&self`, never
  `&mut self`, so the state that changes lives in a `RefCell`, which allows mutation behind a
  shared reference and checks borrows while running. But the `windows` crate requires COM
  objects to be `Send + Sync` (usable from any thread), and `RefCell` isn't. MinuxKey registers
  as *apartment-threaded*: COM then only calls each object on the thread that created it. So
  `tsf::ApartmentCell` wraps the `RefCell` and promises `Send + Sync` with `unsafe impl`, with a
  `// SAFETY:` comment saying why that holds. COM interface pointers needed the same wrapper.
  - The one rule this brings: never hold a borrow while calling into Windows, which may call us
    straight back. A second `borrow_mut` would panic. The code copies what it needs out of the
    state first (`Compartments` is `Clone` for that reason).
- **`cdylib` and `rlib`.** `crate-type = ["cdylib", "rlib"]` builds the crate twice: as a DLL
  with a C-style interface for Windows (`minuxkey.dll`), and as a normal Rust library so the tests
  and the `check-profile` example can use its modules.
- **Exports: `extern "system"` and `#[unsafe(no_mangle)]`.**
  - `DllRegisterServer` and the other three entry points are called by Windows, not by Rust.
  - `extern "system"` uses Windows' calling convention.
  - `#[unsafe(no_mangle)]` keeps the name as written, so Windows can find it. The `unsafe(...)`
    marks that a fixed symbol name could clash with another one.
- **`unsafe` and `// SAFETY:`.** Every call into Windows is `unsafe`: the compiler can't check what
  the other side does with our pointers. `unsafe` is only allowed in `src/tsf/`
  (`#![allow(unsafe_code)]` there, `deny` elsewhere), and each block says why it is sound.
- **`ManuallyDrop`.** A `TF_SELECTION` from Windows holds its range in `ManuallyDrop`, because
  C structs don't run destructors. We take it out with `ManuallyDrop::into_inner` so its reference
  is released, or it would leak.
- **`cfg(windows)` stubs.** `#[cfg(windows)] pub mod tsf;` compiles the TSF glue only for Windows.
  On macOS and Linux the crate is just its two pure modules, so `cargo test --workspace` runs
  their tests everywhere.
- **Checking other targets.** `rustup target add x86_64-pc-windows-msvc` installs the standard
  library for that target. `cargo check`/`clippy --target …` then type-check without a Windows
  linker. Only building the DLL and running it needs Windows.

## Finding: Windows keeps switching to English (2026-12-03)

On the laptop, sign-ins started on `ENG` even with MinuxKey as the default input method and
Vietnamese first. A small watcher (`scripts/windows/watch-keyboard.ps1`) logged the keyboard
of the front window every 0.3 s, never what was typed. What it showed, one step at a time:

1. **Sign-in**: English from the first second. The sign-in screen's password field can't use an
   input method, so Windows switches the session to the plain keyboard and keeps it.
2. **First fix, a sign-in entry**: a `rundll32` export calling TSF's `ActivateProfile` "for the
   whole session". Sign-ins went to VI, about 35 s late. (A Rust note from that version: a
   `rundll32` export is an `extern "system" fn` with the fixed shape `(window, instance,
   command line, show flag)`.)
3. **Unlock**: `ENG` again later. The lock screen does the same as the sign-in screen, and the
   entry only ran at sign-in. A Task Scheduler task at sign-in *and* unlock fixed that…
4. **UAC prompt**: …but opening an administrator PowerShell went to `ENG` too. The UAC prompt
   is on the same protected desktop, and nothing triggers on it.
5. **Windows' own setting**: *Let me use a different input method for each app window*. With
   it on, every window keeps its keyboard and new ones start with the default. All three cases
   stayed on VI, with nothing of MinuxKey's running. So `-MakeDefault` turns it on, and the
   export and the task were removed again.
6. **Ctrl+Shift stopped toggling.** With per-window input on, Windows' own "Switch Keyboard
   Layout" hot key (Ctrl+Shift) took the key first; `-MakeDefault` now sets it to Not Assigned.
   That fixed Notepad but not Chrome or the Claude app, with or without the setting: Chromium
   apps hand keys to MinuxKey's `OnKeyDown`/`OnKeyUp` without the `OnTestKey…` question first,
   and MinuxKey only watched Ctrl and Shift in the question. It now watches them in all four.

Rust note from that fix: TSF passes the text field as `Ref<ITfContext>`, a *borrowed* COM pointer
that may be null (the windows crate's version of a nullable `&T`). `context.as_ref()` turns it
into an `Option<&ITfContext>`, so the compiler makes us handle "no text field" before using it,
and nothing is released when the callback returns, because we never owned it.

**A trap on the way: packaged apps.** The first sign-in watcher never ran: its `RunOnce` entry
was added from the Claude desktop app's terminal, and that app is an MSIX package. Windows gives
packaged apps (and everything they start) their own copy of `HKCU` and `%LOCALAPPDATA%`, which
the sign-in never reads. Task Scheduler is a system service, so tasks registered from inside the
package are real.

## Status

Built. CI checks the three targets and registers and unregisters the DLLs. Typing in real apps:
[docs/windows/manual-test.md](../windows/manual-test.md), on the maintainer's laptop.
