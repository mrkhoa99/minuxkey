# Data Model: Windows Installer and Release (013)

## Installed files (machine-wide, `C:\Program Files\MinuxKey`)

| PC | Folder | Files | Registered (`regserver`) |
|---|---|---|---|
| x64 | `x64\` | `minuxkey.dll` (x86_64 build) | `minuxkey.dll`, 64-bit |
| Arm64 | `arm64\` | `minuxkey.dll` (Arm64X forwarder), `minuxkey_arm64.dll` (aarch64 build), `minuxkey_x64.dll` (x86_64 build) | the forwarder, 64-bit (Arm64) |
| both | `x86\` | `minuxkey.dll` (i686 build) | `minuxkey.dll`, 32-bit |
| both | `.` | `user-setup.ps1`, `LICENSE-MIT`, `LICENSE-APACHE`, `unins000.exe`/`.dat` (Inno) | — |

The folder names match 012's developer install, so the installer replaces it in place
(research R5). Old copies renamed during an upgrade (`*.dll.<n>.old`) are deleted at the next
restart (research R4).

## Machine-wide registration (written by `DllRegisterServer`, 012 contracts/tip.md)

- `HKLM\Software\Classes\CLSID\{6176EC9D-…}\InprocServer32` = the registered DLL's path, in the
  64-bit and 32-bit registry views. On Arm64: the **forwarder's** path (research R2).
- The TSF profile (Vietnamese, `{A486F0D5-…}`, "MinuxKey", icon = the real DLL, index 0) and
  the five categories.
- Inno's uninstall entry: `HKLM\…\Uninstall\{AppId}_is1` ("MinuxKey", version, publisher).

## Per-user state (`HKCU`, the signed-in user)

| Where | Value | Written by | Meaning |
|---|---|---|---|
| language list (`Set-WinUserLanguageList`) | `vi` with tip `042A:{CLSID}{profile}` | `user-setup.ps1 -Install` | MinuxKey listed as a Vietnamese keyboard |
| `Control Panel\International\User Profile\InputMethodOverride` | `042A:{CLSID}{profile}` | `-MakeDefault` | default input method |
| `Set-WinLanguageBarOption` → `IsLegacySwitchingMode` | `True` | `-MakeDefault` | each window keeps its own keyboard |
| `Keyboard Layout\Toggle\Layout Hotkey` | `3` (not assigned) | `-MakeDefault` | Windows' Ctrl+Shift layout switch off |
| `Software\MinuxKey\Enabled`, `InputMethod`, `ToneStyle` | (012 data-model) | MinuxKey | user settings; never touched by the installer |

### Install record (`HKCU\Software\MinuxKey`)

What `-MakeDefault` changed, so that `-Uninstall` restores only that (FR-007). Same names as
012's `dev-install.ps1` (`d3a76c9`), so either route can undo the other.

| Value | Type | Written when | Uninstall does |
|---|---|---|---|
| `TurnedOnPerWindowInput` | DWORD `1` | per-window input was off and `-MakeDefault` turned it on | turns it off (if still on), deletes the value |
| `PreviousLayoutHotkey` | string (`''` = Windows' default) | the layout hot key wasn't `3` and `-MakeDefault` set it | if it's still `3`: puts the old value back (`''` → deletes `Layout Hotkey`); deletes the value |

The default input method needs no record: uninstall clears it only if it still names MinuxKey.

### Rules

- `-Install` and `-MakeDefault` are idempotent: running them again changes nothing and never
  overwrites an existing record (the first "before" state is the one to restore).
- Vietnamese is added if missing; existing languages keep their order; the display language is
  never changed.
- After changing the hot key, `SystemParametersInfo(SPI_SETLANGTOGGLE)` makes Windows reread it.

## Release assets (one GitHub release per tag `vX.Y.Z`)

| File | Built by | Checksum | Attested |
|---|---|---|---|
| `MinuxKey-X.Y.Z.dmg`, `.pkg`, `.zip` | macOS job (010, 011) | `.sha256` each | yes |
| `MinuxKey-X.Y.Z-setup.exe` | Windows job (013) | `.sha256` (`shasum -a 256` format) | yes |

State: the macOS job publishes only after the Windows job succeeded and its own build and
notarization succeeded; otherwise nothing exists for the tag (FR-002).
