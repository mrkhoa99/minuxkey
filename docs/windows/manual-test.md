# MinuxKey for Windows — manual test checklist

The Text Services Framework adapter (`crates/minuxkey-windows/src/tsf/`) can't be unit-tested,
so this checklist is its test (constitution II; spec 012, quickstart W3–W6). CI checks that the
DLLs build for x64, 32-bit and ARM64 and that registration works; typing needs a real Windows
desktop. Run it after every change to `tsf/`.

## Setup

1. Install with the installer (`MinuxKey-<version>-setup.exe`, from a release or CI's
   `windows-installer` artifact; see "Installer" below), or for development in an administrator
   PowerShell in the repository: `scripts\windows\dev-install.ps1`.
2. Pick **MinuxKey** in the taskbar's input indicator (or Win+Space). The indicator shows
   MinuxKey's **VI** icon next to the keyboard.

`Ctrl+Shift` = press and release Control and Shift together, with no other key.

Apps:
- **Notepad**;
- **WordPad**, or **Word** if installed;
- **Edge** or **Chrome**: a search field on any page, and the address bar where noted;
- **Windows Terminal**, at a PowerShell prompt; press Esc after each row to clear the line;
- a **32-bit app**, for example the 32-bit `C:\Windows\SysWOW64\notepad.exe` on Windows 10, or
  any 32-bit editor.

`␣` = Space, `⌫` = Backspace, `⏎` = Enter. "Expect" is the text in the field afterwards.

## Typing (User Story 1)

| # | Type | Expect | Notepad | WordPad/Word | Browser | Terminal | 32-bit |
|---|---|---|---|---|---|---|---|
| 1 | `Tieengs Vieetj laf mootj ngoon nguwx.` | `Tiếng Việt là một ngôn ngữ.` | 2026-12-03 | Windows 11 | ThinkPad T490 (x64) | Setup; MinuxKey listed under Vietnamese with its VI icon; 18–19 (Ctrl+Shift VI ↔ EN, after removing the other Vietnamese keyboards and a restart); 22 (left click), 25–25a (menu, About) | First device test. Ctrl+Shift reaches MinuxKey (research R6's fallback not needed). Remaining rows still to run. |
| 2026-12-03 | Windows 11 | ThinkPad T490 (x64) | Notepad++ (extra app, Scintilla): Vietnamese words with tones and marks correct; English words (`Test`, `Khoa`) restored; the word in progress shown boxed (Notepad++'s composition style) and plain after Space; bamboo-leaf keyboard icon after a restart | Rows 1–17 in Notepad, the browser, Terminal and a 32-bit app, and 26–30, still to run. |
| 2 | `dduowcj nguowif khuyur quoocs giuwax␣` | `được người khuỷu quốc giữa ` | | | | | |
| 3 | `VIEETJ NAM␣` (with Shift) | `VIỆT NAM ` | | | | | |
| 4 | Caps Lock on, `vieetj␣`, Caps Lock off | `VIỆT ` | | | | | |
| 5 | `text class fix address␣` | `text class fix address ` (restore) | | | | | |
| 6 | `tieeng⌫␣` | `tiên ` | | | | | |
| 7 | `xy␣ba⌫⌫⌫` | `xy` (two ⌫ empty the word; the 3rd reaches the app and deletes the space) | | | | | |
| 8 | While typing `vieetj` the word is underlined; after `␣` it isn't | underline only while composing | | | | | |
| 9 | `hoaf⏎` | `hoà` then a new line (Terminal: runs `hoà`) | | | | | |
| 10 | `ddi,` `hocj!` `(vaf)` | `đi,` `học!` `(và)` | | | | | |
| 11 | `nawm 2026␣` | `năm 2026 ` | | | | | |
| 12 | `keep` then click elsewhere in the text | `keep` (committed with restore, not `kêp`, not lost) | | | | n/a | |
| 13 | `vieetj` then Alt+Tab to another app and back | `việt` committed | | | | | |
| 14 | Notepad: `vieetj` then Ctrl+S | `việt` committed, then the Save dialog | | n/a | n/a | n/a | |
| 15 | `vieetj` then Esc | `việt` committed; Esc does what the app does with it | | | | | |
| 16 | A password field (for example a browser login page) | MinuxKey stays out of the way: plain letters | n/a | n/a | | n/a | n/a |
| 17 | Hold `a` (key repeat), then type fast: `tieengs vieetj` ×3 | no lost, doubled or reordered characters | | | | | |

## On/off and the indicator (User Story 2)

| # | Do | Expect |
|---|---|---|
| 18 | `Ctrl+Shift`, then type `vieetj␣` | indicator shows **EN**; text is `vieetj ` |
| 19 | `Ctrl+Shift` again, then `vieetj␣` | indicator shows **VI**; text is `việt ` |
| 20 | Type `vieetj` (no space), then `Ctrl+Shift` | `việt` committed first, then EN |
| 21 | Switch EN in Notepad, then click into the browser | EN there too (same mode in every app) |
| 22 | Left-click the VI/EN icon | toggles, like `Ctrl+Shift` |
| 23 | Ctrl+Shift+S (or any Ctrl+Shift+key) | the app's shortcut works; MinuxKey doesn't toggle |
| 24 | Choose EN, sign out and back in | still EN |

## Settings (User Story 3)

| # | Do | Expect |
|---|---|---|
| 25 | Right-click the VI/EN icon | menu: Turn Vietnamese Off, Telex ●/VNI, Tone style new ●/old, About MinuxKey… |
| 25a | Choose **About MinuxKey…** | a box titled `MinuxKey X.Y.Z` with "Made by Khoa Dinh Truong", the license and the project link; OK closes it |
| 26 | Choose **VNI**, type `tie6ng1 vie65t␣` | `tiếng việt ` |
| 27 | Choose **Tone style: old**, type `hoa2␣` (VNI) or `hoaf␣` (Telex) | `hòa ` |
| 28 | Open another app without touching the menu | same method and tone style there |
| 29 | Sign out and back in | still VNI and old style |
| 30 | Choose **Telex** and **new** again | back to the defaults |

## Engine options (spec 020)

Spec [020](../../specs/020-engine-options-windows-linux/quickstart.md), quickstart W1–W6.

| # | Do | Expect |
|---|---|---|
| E1 | Right-click VI → the menu | as [contracts/menus.md](../../specs/020-engine-options-windows-linux/contracts/menus.md): Restore ✓, Marks: free ●, Split vowels: first ●, the grayed hint |
| E2 | Uncheck **Restore English words**; Notepad: `text␣` | `tẽt ` |
| E3 | Switch to an app opened before E2 (WordPad, a browser field): `text␣` | `tẽt ` |
| E4 | **Marks: strict**; `dduongw␣` then `dduowngf␣` | `đuongw ` (restore off), `đường ` |
| E5 | **Split vowels: tone on last group**; `minus␣` | `minú ` |
| E6 | Sign out and in; the menu; then `reg query HKCU\Software\MinuxKey` | choices kept; `Restore`, `MarkPlacement`, `SplitTone` next to the older values |

Results line: `Engine options (020): E1–E6 <passed rows>; <installer>`.

Engine options (020): E1–E6 pass; `MinuxKey-0.3.0-setup.exe` from CI (PR #27, run 47955686668) (2026-12-08).

## ARM64 (quickstart W8, if an ARM64 PC is available)

| # | Do | Expect |
|---|---|---|
| 31 | `dev-install.ps1` on the ARM64 PC, rows 1–3 in Notepad (native ARM64) | as above |
| 32 | With the installer: an x64 app under emulation (e.g. an x64 build of Notepad++) | as above (the Arm64X forwarder loads the x64 build; CI checks this too) |

## Installer (spec 013, quickstart Q3)

Use a fresh PC or account, or remove a developer install first (`dev-uninstall.ps1`); one run
over a developer install checks FR-008. Before I1, note the three settings:
`Get-WinDefaultInputMethodOverride`, `Get-WinLanguageBarOption`,
`reg query "HKCU\Keyboard Layout\Toggle"`.

| # | Do | Expect |
|---|---|---|
| I1 | Open the setup `.exe` | SmartScreen may warn: More info → Run anyway; one UAC prompt |
| I2 | Finish with **"Use MinuxKey as my default keyboard"** ticked | MinuxKey listed under Vietnamese and selected |
| I3 | Restart and sign in; lock (Win+L) and unlock; open an administrator PowerShell (UAC) | still MinuxKey after each |
| I4 | Ctrl+Shift in Notepad, Chrome/Edge, an Electron app (Slack, VS Code) | VI ↔ EN in each |
| I5 | Choose VNI; with Notepad open, run the installer again | no "close apps" prompt; VNI kept; Notepad keeps typing |
| I6 | Settings → Apps → MinuxKey → Uninstall | keyboard gone; folder gone (after a restart if a file was in use); the three settings as noted before I1 |
| I7 | Install again with the box **unticked** | the three settings unchanged |
| I8 | Run an older installer over a newer one (when two versions exist) | refused with a message |

## If Ctrl+Shift switches keyboards instead

Windows has its own Ctrl+Shift shortcut that switches between keyboards *of the same language*.
If you have a second Vietnamese keyboard, Windows may act first. Turn that Windows shortcut off:
Settings → Time & language → Typing → Advanced keyboard settings → **Input language hot keys** →
"Between input languages" / "To Keyboard Layout…" → set the keyboard-layout switch to **Not
Assigned**.

## Known Windows behavior

- **Other Vietnamese keyboards take Ctrl+Shift.** With Microsoft's *Vietnamese Telex* or
  *Vietnamese* keyboard installed next to MinuxKey, Windows' own Ctrl+Shift ("switch keyboard
  layout") moves to the next Vietnamese keyboard before MinuxKey sees the keys. Remove the other
  Vietnamese keyboards, or set that Windows shortcut to *Not Assigned* (see above). Seen in the
  first device test. With *a different input method for each app window* on, Windows' shortcut
  takes Ctrl+Shift even with MinuxKey as the only Vietnamese keyboard; `dev-install.ps1
  -MakeDefault` sets it to *Not Assigned* (2026-12-03).
- **Chromium apps (Chrome, Edge, the Claude app) send keys to MinuxKey differently.** They skip
  the step where Windows asks the input method first. Until 2026-12-03 MinuxKey only watched
  Ctrl+Shift at that step, so the VI/EN toggle worked in Notepad but not in Chrome; fixed and
  checked in Chrome the same day. Test row 18 in a browser covers it.
- **A removed keyboard can stay in the taskbar list until a restart** (or sign-out). Windows'
  behavior, not MinuxKey's.
- **Each app draws the word in progress its own way.** Notepad, browsers and Word underline it;
  Notepad++ (Scintilla) draws it boxed. Either way it becomes plain text when the word ends.
- **A new keyboard icon may only appear after a restart** (Windows caches it).
- **After sign-in, after unlocking and after a UAC prompt, Windows switches to English
  (`ENG`)**, even when MinuxKey is the *default input method* and Vietnamese is first in the
  language list. Those screens have a password field (or are the UAC prompt) where no input
  method can run, so Windows switches the whole session to the plain keyboard and keeps it.
  MinuxKey's own VI/EN mode is kept. **Fix**: in Settings → Time & language → Typing → Advanced
  keyboard settings, set *Override for default input method* → Vietnamese – MinuxKey **and**
  turn on *Let me use a different input method for each app window* (or install with
  `dev-install.ps1 -MakeDefault`, which sets both). Then each window keeps its keyboard and new
  ones start with MinuxKey. Found in the device test of 2026-12-03 (research R10).
  - To see which keyboard the front window uses, run `scripts/windows/watch-keyboard.ps1`
    (`-KeepLogs` keeps one log per run): it logs layouts and app names to
    `%LOCALAPPDATA%\MinuxKey\`, never keys or text.
  - Run the scripts from a normal PowerShell window, not a packaged app's terminal (such as the
    Claude app's): Windows gives packaged apps their own copy of `HKCU` and `%LOCALAPPDATA%`.
- **Password fields (including the sign-in screen) can't use MinuxKey.** Windows turns every
  input method off there, so MinuxKey is listed but can't be picked. That's by design: passwords
  never pass through an input method.

## Results

| Date | Windows | PC | Rows passed | Notes |
|---|---|---|---|---|
| 2026-12-08 | Windows 11 | Lenovo laptop (x64) | Engine options (020): E1–E6 | `MinuxKey-0.3.0-setup.exe` from CI (PR #27, run 47955686668), installed over 0.3.0. Restore, Marks and Split vowels in the VI menu; a choice made in one app reached an app already open (E3); kept after signing out, with the `Restore`, `MarkPlacement` and `SplitTone` registry values (E6). |
| 2026-12-04 | Windows 11 | Lenovo laptop (x64) | I1–I7 | 013 installer from CI (PR #19, `MinuxKey-0.1.0-setup.exe`). "Publisher: Unknown" in the UAC prompt, as expected for an unsigned installer. The leaf icon shows in Explorer once the file is extracted from the zip (inside a zip, Explorer shows a generic icon). I8 needs two versions: run this 0.1.0 installer over v0.2.0 after the release |
