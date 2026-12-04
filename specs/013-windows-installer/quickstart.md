# Quickstart: validating 013

## Q1 — CI (every pull request)

Open the PR; the `windows` and `windows-arm64` jobs must pass (contracts/release.md). The
`windows` job's artifact `windows-installer` holds `MinuxKey-<version>-setup.exe` for the device
tests below.

## Q2 — Build the installer locally (Windows, optional)

From a "Developer PowerShell for VS 2022" (it has `cl`/`link`) at the repository root, with
Inno Setup 6 installed:

```powershell
scripts\windows\package.ps1
```

Expected: `target\MinuxKey-<version>-setup.exe`.

## Q3 — Device test (maintainer's Windows 11 x64 laptop)

Use the installer from Q1 or Q2. First remove the developer install
(`scripts\windows\dev-uninstall.ps1`, administrator) to test a fresh install, or keep it to test
FR-008.

1. Run the installer. SmartScreen may appear: More info → Run anyway. Approve UAC once.
2. Last page: leave **"Use MinuxKey as my default keyboard"** ticked → Finish.
3. Settings → Time & language → Language & region → Vietnamese → MinuxKey is listed.
4. Restart, sign in: the indicator shows MinuxKey. Lock (Win+L) and unlock: still MinuxKey.
   Open an administrator PowerShell (UAC prompt): still MinuxKey (spec SC-002).
5. Notepad, Chrome and an Electron app (e.g. Slack): `tieesng vieetj` → `tiếng việt`;
   Ctrl+Shift switches VI/EN in each.
6. Choose VNI from the menu. Install the same installer again (repair): VNI is kept.
7. Settings → Apps → MinuxKey → Uninstall. Afterwards: no MinuxKey keyboard, no
   `C:\Program Files\MinuxKey` (after a restart if a file was in use), and the three Windows
   settings are as before step 1 (`Get-WinDefaultInputMethodOverride`,
   `Get-WinLanguageBarOption`, `reg query "HKCU\Keyboard Layout\Toggle"`) (spec SC-003).
8. Install again with the box **unticked**: those three settings don't change.

Record the results in `docs/windows/manual-test.md` (installer rows).

## Q4 — Release (v0.2.0)

After merge and the version bump: `git tag v0.2.0 && git push origin v0.2.0`, approve the
`release` environment. Expected on the release page: the three macOS files, the setup `.exe`,
four `.sha256` files, and the Windows section in the notes. Then, on Windows:

```powershell
(Get-FileHash -Algorithm SHA256 MinuxKey-0.2.0-setup.exe).Hash  # equals the .sha256 value
gh attestation verify MinuxKey-0.2.0-setup.exe --repo mrkhoa99/minuxkey
```
