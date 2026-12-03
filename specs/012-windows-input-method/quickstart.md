# Quickstart: validating the Windows input method (012)

## Prerequisites

- The maintainer's Windows 10 or 11 laptop, with:
  - Rust (rustup, MSVC toolchain);
  - Visual Studio Build Tools, with "Desktop development with C++" (the MSVC linker and the
    Windows SDK's `rc.exe`);
  - Git;
  - Python 3 (only to redraw the icons).
- An administrator PowerShell for the install scripts.
- A clone of the repository on the 012 branch.
- For the ARM64 row (W8): an ARM64 Windows PC, if available.

## W1: Builds and tests on any OS (no Windows needed)

```bash
cargo test --workspace --locked      # minuxkey-frontend + minuxkey-windows pure modules
cargo clippy --workspace -- -D warnings
```

Expected: all tests pass. On macOS and Linux, `minuxkey-windows` builds as an empty stub.

## W2: Cross-build the three Windows targets (Windows)

```powershell
rustup target add x86_64-pc-windows-msvc i686-pc-windows-msvc aarch64-pc-windows-msvc
foreach ($t in 'x86_64','i686','aarch64') {
  cargo build -p minuxkey-windows --release --locked --target "$t-pc-windows-msvc"
}
```

Expected: three `minuxkey.dll` files, each exporting the four `Dll*` functions
(`dumpbin /exports`).

## W3: Developer install (admin PowerShell)

```powershell
scripts\windows\dev-install.ps1      # builds x64 + x86, copies to C:\Program Files\MinuxKey, regsvr32 both
```

Expected:
- Settings → Time & language → Language & region lists **Vietnamese** with the keyboard
  **MinuxKey**, added by the script.
- The taskbar indicator offers it.

## W4: Typing (spec US1; docs/windows/manual-test.md rows)

In Notepad, select MinuxKey and type:

| Keys | Expected |
|---|---|
| `tieesng vieetj` | `tiếng việt`; each word underlined until Space |
| `vieetj` then Backspace ×2 | engine-defined edit (003) |
| `class ` | `class ` (restored, 004) |
| Ctrl+S during a word | word committed, then Save dialog |

Repeat in WordPad (or Word), Edge or Chrome, Windows Terminal, and a 32-bit app (for example the
32-bit `C:\Windows\SysWOW64\notepad.exe` on Windows 10, or any 32-bit editor). In a password
field, MinuxKey must stay out of the way.

## W5: On/off and the indicator (US2)

- **Ctrl+Shift tap**: the indicator flips VI ↔ EN, and keys pass through unchanged when EN.
- **Another app**: switch apps, and the mode is the same there.
- **Sign out and back in**: the mode is kept.
- **Indicator**: click it to toggle, and open its menu (right-click on Windows 11).

## W6: Settings (US3)

- **VNI**: from the menu choose **VNI**, then type `tie6ng1` → `tiếng`. Choose **Tone style:
  old**, then type `hoa2` → `hòa`.
- **Across apps**: open a second app; the same settings apply there without touching the menu.
- **After a sign-out**: sign out and in; still VNI and old style.

## W7: Registration smoke test (what CI runs)

```powershell
regsvr32 /s target\x86_64-pc-windows-msvc\release\minuxkey.dll
cargo run -p minuxkey-windows --example check-profile    # prints "MinuxKey profile: registered"
regsvr32 /u /s target\x86_64-pc-windows-msvc\release\minuxkey.dll
cargo run -p minuxkey-windows --example check-profile    # prints "MinuxKey profile: not registered"
```

## W8: ARM64 (if an ARM64 PC is available; otherwise recorded as unverified)

Run the developer install with the ARM64 DLL, then type in Notepad (native ARM64). The x64-app
case on ARM64 needs the 013 forwarder.

## Cleanup

```powershell
scripts\windows\dev-uninstall.ps1    # regsvr32 /u both, delete the folder
reg delete HKCU\Software\MinuxKey /f # optional: forget the settings
```
