# Contract: `scripts/windows/user-setup.ps1`

The per-user half of installing MinuxKey (research R3). One copy, used by the installer
(shipped as `{app}\user-setup.ps1`) and by `dev-install.ps1`/`dev-uninstall.ps1`.

## Usage

```powershell
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File user-setup.ps1 -Install [-MakeDefault]
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File user-setup.ps1 -Uninstall
```

- Runs as an ordinary user (no administrator rights needed) and changes only that user's `HKCU`.
- Windows PowerShell 5.1 (built into Windows 10 and 11); also works in PowerShell 7.
- Exit code 0 on success, 1 on failure (with a message on stderr). The installer treats a
  failure as a warning: the keyboard is still installed and can be added by hand (release
  notes).
- Never reads or writes typed text; no network.

## `-Install`

1. Adds tip `042A:{6176EC9D-CECE-41CF-BCE5-05C47D5DAECE}{A486F0D5-12E4-4619-8AC5-F3D661682E09}`
   to the user's `vi` language, adding Vietnamese if missing. Other languages keep their
   order. Already there: no change.

## `-MakeDefault` (with `-Install`)

2. `Set-WinDefaultInputMethodOverride` → MinuxKey.
3. If per-window input is off: turn it on (passing `IsLegacyLanguageBar` through) and write
   `TurnedOnPerWindowInput = 1` (data-model.md).
4. If `Layout Hotkey` isn't `3`: write its value (or `''`) to `PreviousLayoutHotkey` unless that
   value already exists, set it to `3`, and call `SPI_SETLANGTOGGLE`.
5. Remove a leftover `HKCU\…\Run\MinuxKey` value from an earlier developer build.

## `-Uninstall`

1. If the default input method is MinuxKey: clear it.
2. If `TurnedOnPerWindowInput = 1`: turn per-window input off; delete the value.
3. If `PreviousLayoutHotkey` exists: if `Layout Hotkey` is still `3`, put the old value back
   (`''` → delete `Layout Hotkey`) and call `SPI_SETLANGTOGGLE`; delete the record either way.
4. Remove MinuxKey's tip from the language list (Vietnamese itself stays).
5. Remove a leftover `Run\MinuxKey` value.

Each step that finds nothing to undo does nothing; running `-Uninstall` twice is safe.
