# MinuxKey for macOS — manual test checklist

The InputMethodKit adapter can't be unit-tested, so this checklist is its test (constitution II,
spec SC-001). Run it after every change to `crates/minuxkey-macos/src/imk/`, in each app.

## Setup

1. `scripts/macos/install.sh`
2. First time only: System Settings → Keyboard → Text Input → Input Sources → Edit… → **+** →
   Vietnamese → **MinuxKey** → Add.
3. Pick **MinuxKey** in the menu-bar input menu. MinuxKey's own icon shows **VI**.

`⌃⇧` = press and release Control+Shift together, with no other key.

Apps: **TextEdit** (a new document), **Safari** (a search field on any page, and the address bar
where noted), **Terminal** (at the shell prompt; press ⌃C after each row to clear the line).

`␣` = Space, `⌫` = Delete, `⏎` = Return. "Expect" is the text in the field afterwards.

## Checklist

| # | Type | Expect | TextEdit | Safari | Terminal |
|---|---|---|---|---|---|
| 1 | `Tieengs Vieetj laf mootj ngoon nguwx.` | `Tiếng Việt là một ngôn ngữ.` | | | |
| 2 | `dduowcj nguowif khuyur quoocs giuwax␣` | `được người khuỷu quốc giữa ` | | | |
| 3 | `VIEETJ NAM␣` (with Shift) | `VIỆT NAM ` | | | |
| 4 | Caps Lock on, `vieetj␣`, Caps Lock off | `VIỆT ` | | | |
| 5 | `text class fix address␣` | `text class fix address ` (restore) | | | |
| 6 | `hass bosss cofffee␣` | `has boss coffee ` (cancel keeps what you see) | | | |
| 7 | `tieeng⌫␣` | `tiên ` | | | |
| 8 | `xy␣ba⌫⌫⌫` | `xy` (two ⌫ empty the word; the 3rd reaches the app and deletes the space) | | | |
| 9 | While typing `vieetj` the word is underlined; after `␣` it isn't | underline only while composing | | | |
| 10 | `hoaf⏎` | `hoà` then a new line (Terminal: runs `hoà`) | | | |
| 11 | `hoaf` then Tab | `hoà` then the app's Tab behavior | | | |
| 12 | `hoaf` then ← | `hoà`, caret moved left by one | | | |
| 13 | `ddi,` `hocj!` `(vaf)` | `đi,` `học!` `(và)` | | | |
| 14 | `nawm 2026␣` | `năm 2026 ` | | | |
| 15 | `keep` then click elsewhere in the text | `keep` (committed with restore, not `kêp`, not lost) | | n/a | n/a |
| 16 | `vieetj` then ⌘Tab to another app and back | `việt` committed | | | |
| 17 | TextEdit: `vieetj` then ⌘S | `việt` committed, save dialog opens | | n/a | n/a |
| 18 | `vieetj␣` then ⌘Z | the app's undo removes text as usual; no crash, no garbage | | | n/a |
| 19 | ⌥e then e (US layout) | `é`, passed through untouched | | | |
| 20 | Hold `a` for 2 s (key repeat) | a run of `a`/`â`/cancel letters, nothing dropped, no lag | | | |
| 21 | ⌃⇧; `vieetj␣`; ⌃⇧; `vieetj␣` | `vieetj việt `; MinuxKey's icon **EN** then **VI** | | | |
| 22 | `vieetj` then ⌃⇧ | `việt` committed, icon **EN** | | | |
| 23 | Click the VI icon → **Turn Vietnamese Off**, type `vieetj␣`; then ⌃⇧Tab (or ⌃⇧A) | `vieetj `, icon **EN**; ⌃⇧ with another key does **not** toggle | | | |
| 24 | Mode **EN**, ⌘Tab to another app, type `vieetj␣` | `vieetj ` (mode is global) | | | |
| 25 | A password field (Safari login page, or Terminal `sudo -k; sudo true`) | typed as-is; macOS disables MinuxKey there | n/a | | |

| 26 | Hold ⌃⇧ for 2 s, then release | no toggle (only a quick tap of ⌃⇧ counts) | | | |
| 27 | Hold ⌃⇧ and click in the text, then release | no toggle | | | |
| 28 | Safari: type `chaof` in a search field, then clear it with the field's ✕ button; type `b` | the field shows only `b` (the discarded word doesn't come back) | n/a | | n/a |

### Settings (feature 010)

Open **Settings…** from MinuxKey's VI/EN icon. Reset to defaults before starting:
`defaults delete io.github.mrkhoa99.inputmethod.MinuxKey inputMethod; defaults delete io.github.mrkhoa99.inputmethod.MinuxKey toneStyle`, then switch input source away and back.

| # | Do | Expect | TextEdit | Safari | Terminal |
|---|---|---|---|---|---|
| S1 | Click the VI icon | menu: Turn Vietnamese Off (⌃⇧), **Settings…**, **About MinuxKey…** | | n/a | n/a |
| S1a | Choose **About MinuxKey…** | an alert titled `MinuxKey X.Y.Z` with "Made by Khoa Dinh Truong", the license and the project link, in front of other windows | | n/a | n/a |
| S2 | Settings… twice (the second time while it is open, behind another window) | one Settings window, brought to the front; Telex and New selected | | n/a | n/a |
| S3 | Telex, New: `hoaf␣` | `hoà ` | | | |
| S4 | Telex, Old: `hoaf␣` | `hòa ` | | | |
| S5 | VNI, New: `tieng61 hoa2␣` | `tiếng hoà ` | | | |
| S6 | VNI, Old: `hoa2␣` | `hòa ` | | | |
| S7 | VNI: `2024 h2o abc1␣` | `2024 h2o abc1 ` | | | |
| S8 | Telex: type `tiee`, open Settings, choose VNI, click back in the text, `n␣tieng61␣` | `tiê` committed when Settings opened, then `n tiếng ` (no lost or doubled letters) | | | |
| S9 | Mode **EN**, change to VNI in Settings, ⌃⇧, `a1␣` | `á ` | | | |
| S10 | VNI + Old, log out and in (×3), then restart the Mac once | Settings still VNI + Old; `hoa2␣` → `hòa ` | | | |
| S11 | `defaults write io.github.mrkhoa99.inputmethod.MinuxKey inputMethod foo`, switch input source away and back (or `pkill -x minuxkey-macos`) | Settings shows Telex; typing is Telex | | n/a | n/a |
| S12 | `defaults read io.github.mrkhoa99.inputmethod.MinuxKey` | only `vietnameseEnabled`, `inputMethod`, `toneStyle` | n/a | n/a | n/a |
| S13 | Switch the input menu to ABC (or another source) | MinuxKey's VI/EN icon disappears | n/a | n/a | n/a |
| S14 | Switch back to MinuxKey (no need to click a text field) | the icon reappears at once | | | |
| S15 | With MinuxKey selected: click between text fields, ⌘Tab between apps, click the desktop, use Finder | the icon stays the whole time | | | |
| S16 | Open Settings… from the icon | the icon stays while the window is open |  | n/a | n/a |

### Installer (feature 010)

Build it with `scripts/macos/package.sh --unsigned` (or use the signed one from a release).

| # | Do | Expect |
|---|---|---|
| P0 | Open `MinuxKey-0.1.0.dmg` | a "MinuxKey 0.1.0" window with **Install MinuxKey.pkg** and **Read Me.txt**; the read-me's steps match the release notes |
| P1 | With the source build installed and VNI chosen in Settings, open the `.pkg` (from the disk image) | no administrator password asked; never asks for Accessibility, Input Monitoring or network; "The installation was successful" |
| P2 | After P1: `ls ~/Library/Input\ Methods`; Input Sources; the VI/EN menu; Settings | one `MinuxKey.app`; one MinuxKey listed, still enabled; About shows 0.1.0; still VNI |
| P3 | Open the same `.pkg` again | installs again, nothing duplicated |
| P4 | Signed release only: download the `.dmg` and the `.pkg` from the release page and open them | no Gatekeeper warning for either; `spctl --assess --type install -vv` on the `.pkg` and `spctl --assess --type open --context context:primary-signature -vv` on the `.dmg` say `Notarized Developer ID` |
| P5 | `scripts/macos/uninstall.sh` (or the release-notes commands), then remove the Input Sources entry | no MinuxKey in Input Sources, `~/Library/Input Methods` or `pkgutil --volume ~ --pkgs`; other input sources still work |
| P6 | Signed release only: `gh attestation verify` on the downloaded `.dmg` and `.pkg` with `--repo mrkhoa99/minuxkey` | "Verification succeeded" for both, naming `.github/workflows/release.yml` and the release tag |

Also, once per release: log out and in with mode **EN**; it must still be **EN** (FR-008).

### Homebrew (feature 011)

Use a **separate macOS user account** for these rows (installing and removing an input method in
your daily account can confuse its Input Sources list). Before the first signed release, follow
[quickstart Q3](../../specs/011-homebrew-cask/quickstart.md) to install from a local test tap.

| # | Do | Expect |
|---|---|---|
| H1 | `brew install --cask mrkhoa99/tap/minuxkey`; add MinuxKey in Input Sources; type `tieengs` in TextEdit | no password; caveats show the Input Sources step; signed release: no "downloaded from the Internet" prompt when MinuxKey first runs (0.1.0 still asked once; research R15); `tiếng`; About MinuxKey… shows the cask's version |
| H2 | With the `.pkg` install present: the same command, then again with `--force` | first: "there is already an Input Method"; with `--force`: installed, settings unchanged |
| H3 | With version N from Homebrew and VNI + old style chosen: release N+1, then `brew upgrade` | without logging out, About MinuxKey… shows N+1; still VNI + old style; MinuxKey still in Input Sources |
| H4 | `brew uninstall --cask minuxkey` while MinuxKey is selected | MinuxKey stops, macOS switches to another source; no `MinuxKey.app` in `~/Library/Input Methods`; `defaults read io.github.mrkhoa99.inputmethod.MinuxKey` still shows the settings |
| H5 | Reinstall, then `brew uninstall --zap --cask minuxkey` | settings gone (`defaults read …` fails) |
| H6 | A release run without `HOMEBREW_TAP_TOKEN`, then `scripts/release/update-tap.sh vX.Y.Z` by hand, twice | the run fails at the tap step but the release and its six files are published; the script updates the tap, the second run prints "tap already at X.Y.Z" |

Results for v0.1.0 (2026-12-03):
- **H1 passed** on an Intel Mac new to MinuxKey: no password; macOS showed the one-time
  "downloaded from the Internet" confirmation (research R7); after Open, Telex typing works.
- **H2, first half, seen** in the maintainer's daily account (an earlier copy was present):
  "It seems there is already an Input Method at …", nothing changed.
- **H6, in effect**: the tap step failed for a different reason (GitHub API rate limit, research
  R14), the release stayed published, and `update-tap.sh v0.1.0` by hand updated the tap.
- H3–H5 still to run (H3 needs the next release).
- Next release: rerun H1 on a fresh Mac or account to confirm the prompt is gone (research R15).

### Settings (feature 016)

Spec [016](../../specs/016-engine-options/quickstart.md), quickstart S1–S8. A build from 016 or
later (`scripts/macos/install.sh`), in TextEdit.

| # | Do | Expect | Result |
|---|---|---|---|
| S1 | Menu-bar icon → Settings… | five choices with today's values (defaults: Telex, New, Restore on, Free, First group); "Only when Restore is off." under Split vowels; fits the screen | pass |
| S2 | Uncheck Restore; type `text ` | `tẽt ` | pass |
| S3 | Choose Strict; type `dduongw ` then `dduowngf ` (Restore still off) | `đuongw ` (the `w` is a plain letter), `đường ` | pass |
| S4 | Choose Tone on last group; type `minus ` | `minú ` | pass |
| S5 | Choose Tone key as a letter; type `bansi ` | `bansi ` | pass |
| S6 | Quit MinuxKey (or log out and in); open Settings | the choices from S2–S5 are kept | pass |
| S7 | `defaults read io.github.mrkhoa99.inputmethod.MinuxKey` | MinuxKey's six keys at most: `vietnameseEnabled`, `inputMethod`, `toneStyle`, `restore`, `markPlacement`, `splitTone` (macOS also adds `NSStatusItem VisibleCC Item-0` for the menu-bar icon) | pass |
| S8 | Back to the defaults; type `dduongw text minus ` | `đương text minus ` | pass |

Results line: `Settings (016): S1–S8 <passed rows>; <build>`.

Settings (016): S1–S8 pass; source build of `main` at 188a95e (2026-12-08).

## Known macOS behavior (not bugs)

- **Spotlight shows an empty floating box** under its search field while typing. macOS shows this
  "input window" for any input method that composes text (the underlined word) in fields that
  don't draw it themselves; Apple's own Simple Telex shows the same box (checked 2026-12-01).
- **iTerm draws its cursor at the start of the word being typed** (`|hoà` instead of `hoà|`).
  MinuxKey asks for the caret after the word, as Apple's Terminal and TextEdit show; iTerm
  places its own cursor while a word is underlined. The text is correct, and the cursor is
  back to normal once the word ends (reported 2026-12-02). Avoiding it would need inserting
  directly instead of underlining, roadmap 017.

## Results

| Date | Version | Tester | TextEdit | Safari | Terminal | Notes |
|---|---|---|---|---|---|---|
| 2026-12-08 | 0.3.0 + 016 (`main` 188a95e) | maintainer | Settings (016) S1–S8 pass | not run | S7 only | Restore off `text` → `tẽt`, strict `dduongw` → `đuongw`, last group `minus` → `minú`, plain `bansi` → `bansi`; choices kept after quitting MinuxKey. `defaults` also shows macOS's own `NSStatusItem VisibleCC Item-0` (menu-bar icon), not a MinuxKey key. |
| 2026-12-02 | 0.1.0 (010) | maintainer | Settings window S1–S2; VNI `tieng61` → `tiếng`, old style `hoa2` → `hòa`; settings kept after switching input source | not yet run | not yet run | 010 Settings checked; `.pkg` installed with `installer -target CurrentUserHomeDirectory`, no password. iTerm (not in the list) shows its cursor at the start of the composing word: known behavior. |
| 2026-12-02 | 0.1.0 (010, review) | maintainer | S13–S16 pass (icon follows the selected input source) | not yet run | not yet run | First icon fix (activate/deactivate) hid it whenever no text field had focus; replaced by the selected-source check. |
| 2026-12-01 | 0.1.0 | maintainer | rows 1, 5, 7, 21–23, 26–27 pass | row 28 passes; rest not yet run | not yet run | Typing, restore, Backspace, ⌃⇧ toggle, status icon and menu checked in TextEdit; fn switching fixed (install in place). Full run in all three apps continues during dogfooding (SC-002). |
