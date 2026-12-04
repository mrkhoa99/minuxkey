# 013 — Windows installer and release

**Goal**: anyone can download one installer from a release and type Vietnamese on Windows. One
version tag publishes the macOS files and the Windows installer together, or nothing.
Spec: [specs/013-windows-installer](../../specs/013-windows-installer/spec.md).

## Before the spec (2026-12-03)

- 012 shipped typing with a developer install (`dev-install.ps1`). Its device test found that
  Windows drops to English at the sign-in screen, the lock screen and administrator (UAC)
  prompts. The fix needs three Windows settings: the default input method, per-window input, and
  Windows' Ctrl+Shift layout switch turned off. The installer's checkbox applies them.
- The same day, **v0.1.1** went out for macOS only (the About menu from 012), so Windows could
  take the time it needed. **v0.2.0** is planned as the first release with both platforms.

## Steps

1. `/speckit-specify`: three stories. Install (P1), update and uninstall (P2), and one tag for
   both platforms (P2). No clarifications: 012's device test had already answered the hard
   questions.
2. `/speckit-plan`: research R1–R8. Before writing, four facts were checked in official docs:
   - the runner's tools (Inno Setup 6.7.1 and the MSVC Arm64/Arm64EC tools on `windows-2025`);
   - Microsoft's Arm64X pure forwarder recipe;
   - Inno Setup's `runasoriginaluser`, which exists in `[Run]` but not in `[UninstallRun]`;
   - GitHub's `windows-11-arm` runner.
3. `/speckit-tasks`: 14 tasks, within the constitution's budget.
4. `/speckit-implement`: the code was written on a Mac. Rust was type-checked for all three
   Windows targets, and the workflows were checked with `actionlint`. PowerShell, Inno Setup and
   the forwarder first ran in CI.
5. CI, on x64 (`windows-2025`) and Arm64 (`windows-11-arm`): five reruns before it was green.
   One was a real bug: `link /lib` must be link's first argument, or it builds a DLL instead of
   an import library. The others were the test script being too strict or reading the language
   list wrongly. The installer itself didn't change.
6. Device test on the maintainer's Windows 11 laptop (2026-12-04): installer rows I1–I7 pass.
   Two findings, both fixed or explained:
   - The installer's icon had only 16 and 32 px images, which Explorer's larger views stretch.
     `make-icons.py` now draws the leaf at 16–256 px (64 px and up stored as PNG inside the
     `.ico`, 37 KB in all).
   - Inside a downloaded zip, Explorer shows every `.exe` with a generic icon. Extract first.

## Decisions

- **Inno Setup**, as planned in 012. It is one readable script, preinstalled on GitHub's
  Windows runner. MSI is heavier, and MSIX can't register an input method.
- **One installer for x64 and Arm64.** On Arm64, Arm64 apps and emulated x64 apps read the
  same registered path. A code-free **Arm64X forwarder** `minuxkey.dll` sends each to its own
  build. Registration runs inside `minuxkey_arm64.dll`, so it must register the forwarder's
  path, not its own. That is the one Rust change.
- **The per-user steps run as the signed-in user.** The installer is elevated. If a standard
  user types an administrator's password, `HKCU` would be the administrator's. Inno's
  `runasoriginaluser` runs `user-setup.ps1` as the signed-in user. The developer scripts call
  the same script, so the device-tested logic has one copy.
- **Two fixes to the 012 logic, found while moving it:**
  - Adding Vietnamese brings Windows' own Vietnamese keyboard along, which brings back the
    Ctrl+Shift clash. So when the script adds Vietnamese, MinuxKey is its only keyboard.
  - Uninstall removes Vietnamese again only if the script added it and nothing else uses it.
- **Upgrades never ask to close apps.** A DLL that an app has loaded can't be overwritten, but
  it can be renamed. The installer renames it to `*.old` and asks Windows to delete it at the
  next restart (`MoveFileEx`). Inno's own restart-replace and Restart Manager would both prompt.
- **Release order:** a Windows job without secrets first, then the existing macOS job
  (`needs: windows`), which alone publishes. A Windows failure asks for no approval and
  publishes nothing.

## For newcomers: Rust concepts in this feature

- **Pure functions for testability.** The rule "register the forwarder when running as
  `minuxkey_arm64.dll`" lives in `forwarder.rs`, outside the Windows-only `tsf` module. It takes
  the path as a `&str` and asks a closure whether a file exists. The tests run on every OS and
  can pretend any file exists. On Windows the closure is
  `|file| std::path::Path::new(file).exists()`.
- **`impl Fn(&str) -> bool`.** This parameter type means "any function or closure that takes a
  `&str` and returns `bool`". Each caller passes its own: the tests a list lookup, Windows a
  file-system check.
- **Why not `Path` for Windows paths?** On macOS and Linux, `std::path::Path` doesn't treat `\`
  as a separator. The code splits on `\` and `/` itself (`rfind(['\\', '/'])`), so the same
  tests mean the same thing everywhere.
- **Lifetimes in a test helper.** `fn only<'a>(files: &'a [&'a str]) -> impl Fn(&str) -> bool
  + 'a`. The returned closure borrows `files`, and `'a` tells the compiler it must not outlive
  them. The first version said `'static` (lives forever), and the compiler rejected the
  short-lived arrays the tests passed (error E0716, "temporary value dropped while borrowed").
- **`unsafe` stays in one module.** The CI tool `load-tip` needs a COM call. Rather than
  allowing `unsafe` in an example, the call is `tsf::register::create_object()`, and the example
  just calls it.

## Status

Done: CI green on x64 and Arm64, device-tested. Version 0.2.0, the first release with both
macOS and Windows downloads. Row I8 (refusing an older installer) can only run once two versions
exist: run the 0.1.0 test installer over v0.2.0.
