# Contract: Windows installer and release files

**Delivered by feature 013**, after the split (research R14). It's recorded here so that 012's
registration (contracts/tip.md) is designed for it. **Superseded by
[013's contracts](../../013-windows-installer/contracts/installer.md)**, which are what was built.

## Release files (added to the existing GitHub release of a tag)

| File | Contents |
|---|---|
| `MinuxKey-<version>-setup.exe` | Inno Setup installer for x64 and ARM64 PCs (all three DLL builds inside) |
| `MinuxKey-<version>-setup.exe.sha256` | `shasum -a 256` format, same as the macOS files |

- **Attestation**: the installer is attested by the same `attest-build-provenance` step as the
  macOS files (one `subject-path` list).
- **Publishing**: the release is created once, by the macOS job, after the Windows job
  succeeded. Either both platforms' files are published, or neither (FR-015).

## Installer behavior

| Case | Result |
|---|---|
| Fresh install (x64) | Asks for administrator approval once. Installs `x64\` and `x86\minuxkey.dll` to `C:\Program Files\MinuxKey`, runs `DllRegisterServer` for both, and creates the Settings → Apps entry "MinuxKey". |
| Fresh install (ARM64) | Same, with the Arm64X forwarder (`minuxkey.dll`), `minuxkey_arm64.dll` and `minuxkey_x64.dll` instead of `x64\`. |
| Windows older than 10, or 32-bit Windows | Refuses with Inno's standard message. |
| Newer version over an older one | Renames the loaded DLLs to `*.old` (deleted at the next restart), installs and registers the new ones, keeps `HKCU\Software\MinuxKey`. |
| Last page: **"Use MinuxKey as my default keyboard"** (checkbox, ticked by default) | When ticked: sets MinuxKey as the user's default input method (`SetDefaultLayoutOrTip`, the same as Settings → *Override for default input method*), and turns on *Let me use a different input method for each app window* if it's off (the same as `Set-WinLanguageBarOption -UseLegacySwitchMode`), noting that in `HKCU\Software\MinuxKey\TurnedOnPerWindowInput`, and sets Windows' "Switch Keyboard Layout" hot key to Not Assigned (`HKCU\Keyboard Layout\Toggle\Layout Hotkey` = `3`, old value noted in `PreviousLayoutHotkey`, then `SPI_SETLANGTOGGLE`), because with per-window input Windows' Ctrl+Shift takes MinuxKey's toggle. Without the second, Windows switches to English after sign-in, unlock and UAC prompts (research R10, device finding). The checkbox's text says each window then keeps its own keyboard. Unticked: Windows' choices are left alone. Requested after the 012 device test. |
| Uninstall (Settings → Apps) | Runs `DllUnregisterServer` for each DLL, deletes the files (any in-use file is deleted at restart), keeps the settings. Clears the default-input-method override if it points at MinuxKey, and turns the per-window setting off if `TurnedOnPerWindowInput` says the installer turned it on, and puts back the layout hot key from `PreviousLayoutHotkey`. |

## Release notes additions

- A "Windows" install section, with the SmartScreen "More info → Run anyway" step and why it
  appears.
- Verification:
  - `Get-FileHash -Algorithm SHA256` compared with the `.sha256`;
  - `gh attestation verify MinuxKey-<v>-setup.exe --repo mrkhoa99/minuxkey`.
- Adding the keyboard if it isn't already listed: Settings → Time & language → Language & region
  → Vietnamese → Language options → Add a keyboard → MinuxKey.
- The Ctrl+Shift note: how to turn off Windows' own Ctrl+Shift keyboard switch if it clashes.
- Uninstall, and removing the settings: `reg delete HKCU\Software\MinuxKey /f`.
