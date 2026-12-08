# MinuxKey for Linux — manual test checklist

The IBus adapter's behavior is checked automatically by `scripts/linux/ibus-smoke-test.sh` (CI job
`linux (IBus)`): a test client types into MinuxKey through a real ibus-daemon. What it can't check
is real apps on a real desktop: how they draw the word, when they commit it, and Ctrl+Shift
reaching MinuxKey. That is this checklist (constitution II; spec 014, quickstart Q1–Q12).
Run it after every change to `crates/minuxkey-linux/src/ibus/`.

## Setup

1. Ubuntu 24.04 or 26.04 LTS (GNOME), a VM is fine. Install with `scripts/linux/dev-install.sh`
   ([README](README.md)).
2. **Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey**, then pick it with
   Super+Space. The top bar shows **VI**.
3. Run each row in a **Wayland** session (Ubuntu's default) and, where marked, in an **X11**
   session ("Ubuntu on Xorg", chosen with the gear on the login screen). Ubuntu 26.04 has no X11
   session; test X11 on 24.04.

`Ctrl+Shift` = press and release Control and Shift together, with no other key.
`␣` = Space, `⌫` = Backspace, `⏎` = Enter. "Expect" is the text in the field afterwards.

Apps:
- **Text Editor** (GNOME Text Editor; or gedit if installed);
- **Firefox** (Ubuntu's is a Snap): a search field on any page, and the address bar where noted;
- **Terminal** (GNOME Terminal / Console), at a shell prompt; press Ctrl+C after each row;
- a **Qt app**, for example Kate (`sudo apt install kate`);
- **VS Code** (an Electron app), if installed.

## Typing (User Story 1)

| # | Type | Expect | Text Editor | Firefox | Terminal | Qt | VS Code |
|---|---|---|---|---|---|---|---|
| 2026-12-08 | Ubuntu 26.04, GNOME, Wayland | VMware Fusion VM, Apple Silicon Mac (ARM64) | Engine options (020): L1–L6. Software catalog (018): M1, M3; M2 not listed | `minuxkey_0.3.0_arm64.deb` built on the VM from the 020 branch (0efd33c), installed with apt (fresh install). **L1**: GNOME draws the Restore toggle as a switch; the "only when Restore is off" hint is a tooltip, which GNOME's menu doesn't show. **M2**: App Center finds nothing for "minuxkey" with either filter (Snap, Debian packages) although `appstreamcli` has the full description (M1): its search covers repository catalogs, so it waits for 019's catalog. |
| 1 | `Tieengs Vieetj laf mootj ngoon nguwx.` | `Tiếng Việt là một ngôn ngữ.` | | | | | |
| 2 | `dduowcj nguowif khuyur quoocs giuwax␣` | `được người khuỷu quốc giữa ` | | | | | |
| 3 | `VIEETJ NAM␣` (with Shift) | `VIỆT NAM ` | | | | | |
| 4 | Caps Lock on, `vieetj␣`, Caps Lock off | `VIỆT ` | | | | | |
| 5 | `text class fix address␣` | `text class fix address ` (restore) | | | | | |
| 6 | `tieeng⌫␣` | `tiên ` | | | | | |
| 7 | `xy␣ba⌫⌫⌫` | `xy` (two ⌫ empty the word; the 3rd reaches the app and deletes the space) | | | | | |
| 8 | While typing `vieetj` the word is underlined; after `␣` it isn't | underline only while composing | | | | | |
| 9 | `vieet` then Ctrl+S (Text Editor) / Ctrl+L (Firefox) | `vieet` committed **before** the shortcut acts (research R6) | | | | | |
| 10 | `vieetj`, then click elsewhere in the text | `việt` stays, once (committed as shown) | | | | | |
| 11 | `vieetj`, then Alt+Tab to another app and back | `việt` stays, once | | | | | |
| 12 | `vieetj` then Escape | `việt` committed, Escape reaches the app | | | | | |
| 13 | Hold `a` (key repeat), then `␣` | no lost or doubled letters | | | | | |
| 14 | Fast: `tieesng vieetj` at 10+ keys/s | `tiếng việt`, no delay | | | | | |
| 15 | Super+Space to another input source with `vieetj` in progress | `việt` stays, once | | | | | |
| 34 | In a search box (Activities, Settings, Firefox's address bar): `vieetj`, then `␣` | results don't follow the underlined word; they appear after `␣`, for `việt` (expected; roadmap 017) | | | | | |

## On/off (User Story 2)

| # | Do | Expect | Result |
|---|---|---|---|
| 16 | Ctrl+Shift | top bar **EN**; `tieesng␣` stays `tieesng ` | |
| 17 | Ctrl+Shift again | top bar **VI**; `tieesng␣` → `tiếng ` | |
| 18 | `vieetj`, then Ctrl+Shift | `việt` committed, mode EN | |
| 19 | Ctrl+Shift+T in Terminal (new tab) | a new tab; mode unchanged | |
| 20 | Indicator menu → *English (EN)* / *Vietnamese (VI)* | switches like Ctrl+Shift | |
| 21 | Set EN, log out and back in | still EN | |

## Settings (User Story 3)

| # | Do | Expect | Result |
|---|---|---|---|
| 22 | Menu → VNI; type `tie6ng1␣` | `tiếng ` | |
| 23 | Menu → Old style; Telex `hoaf␣` / VNI `hoa2␣` | `hòa ` | |
| 24 | Choose VNI while `vieetj` is in progress, then `␣` | `việt ` (the word finishes as Telex) | |
| 25 | Log out and back in | VNI and old style still chosen | |
| 26 | Menu → *MinuxKey 0.x.y* (About) | a notification shows the version, author, license and project link; nothing is typed | |

## Privacy and robustness

| # | Do | Expect | Result |
|---|---|---|---|
| 27 | Firefox, a password field (e.g. a login page): `aas` | `aas`, nothing underlined | |
| 28 | `ibus restart` while MinuxKey is selected | typing works again after a few seconds | |
| 35 | Lock (Super+L), unlock, type `vieetj␣`; then let the screen blank and lock by itself (Settings → Power → Screen Blank: 1 minute), unlock, type again | `việt ` both times; the VI menu still has Telex/VNI and About | |
| 29 | `grep -r . ~/.config/minuxkey/` | only `enabled`, `method`, `tone_style` | |
| 30 | `journalctl --user -b \| grep minuxkey` after typing | no typed text | |

## X11 session

Repeat rows 1, 8–11, 16–17 and 27 in an X11 session.

## Install and uninstall (User Story 4)

| # | Do | Expect | Result |
|---|---|---|---|
| 31 | `scripts/linux/dev-install.sh` on a fresh clone | builds, installs, says what to do next | |
| 32 | Run it again after a code change | the new build is used after the restart; settings kept | |
| 33 | `scripts/linux/dev-install.sh --uninstall --purge` | MinuxKey gone from Add Input Source; `~/.config/minuxkey` gone | |

## Package (015)

Spec [015](../../specs/015-linux-package/quickstart.md), quickstart Q1–Q10. Use the `.deb` for the
machine's architecture from a CI run's artifacts (`linux (package, …)`) or a release.

| # | Do | Expect | Result |
|---|---|---|---|
| Q1 | `scripts/linux/dev-install.sh --uninstall`, then download `minuxkey_<v>_<arch>.deb` | no MinuxKey left from the developer install | |
| Q2 | Open the `.deb` in the software installer (or `sudo apt install ./…deb`) | installs; asks only for the password | |
| Q3 | Log out and in; Settings → Keyboard → Add Input Source → Vietnamese | MinuxKey listed; add it | |
| Q4 | Type `Tieengs Vieetj␣` in Text Editor; Ctrl+Shift; the menu; About | `Tiếng Việt `, as in rows 1–33; About shows the package's version | |
| Q5 | Choose VNI and old style; install the next version's `.deb`; log out and in | settings kept; About shows the new version | |
| Q6 | Install the same `.deb` again | succeeds; one MinuxKey in Add Input Source | |
| Q8 | `dpkg -L minuxkey > ~/files.txt` (before Q7) | lists the program, the component, copyright, changelog | |
| Q7 | Remove MinuxKey from input sources; `sudo apt remove minuxkey`; log out and in | gone from Add Input Source; `~/.config/minuxkey` still there | |
| Q8 | After Q7: `while read f; do [ -f "$f" ] && echo "$f"; done < ~/files.txt` | prints nothing | |
| Q9 | Reinstall the package; `scripts/linux/dev-install.sh` | refuses ("remove it first"), changes nothing | |
| Q10 | `sudo apt install ./minuxkey_<v>_amd64.deb` on the ARM64 VM (or `arm64` on x86_64) | apt refuses (wrong architecture) | |

Results line: `Package (015): Q1–Q10 <passed rows>; <package file name>, from <CI run or release>`.

## Software catalog (018)

Spec [018](../../specs/018-appstream-metainfo/quickstart.md), quickstart M1–M3. A package built
from 018 or later, installed as in Q2.

| # | Do | Expect | Result |
|---|---|---|---|
| M1 | `appstreamcli get --details io.github.mrkhoa99.minuxkey` | Name MinuxKey, the summary, developer, license MIT OR Apache-2.0, homepage, icon | pass |
| M2 | Close and reopen App Center; search "MinuxKey", then "Vietnamese" | Best effort: MinuxKey listed with its name and leaf icon. If not, note what is shown (019 takes it up) | not listed (searched "minuxkey" with the Snap and the Debian packages filters); 019 |
| M3 | Open the downloaded `.deb` in App Center | As in Q2: "Potentially unsafe", "License unknown" (expected, a PackageKit limit); the release notes explain both | pass |

Results line: `Software catalog (018): M1–M3 <passed rows>; <package file name>`.

Software catalog (018): M1, M3 pass; M2 not listed (best effort, 019); `minuxkey_0.3.0_arm64.deb` built on the VM from the 020 branch (0efd33c) (2026-12-08).

## Engine options (020)

Spec [020](../../specs/020-engine-options-windows-linux/quickstart.md), quickstart L1–L6.

| # | Do | Expect | Result |
|---|---|---|---|
| L1 | Top bar VI → the menu | as [contracts/menus.md](../../specs/020-engine-options-windows-linux/contracts/menus.md): Restore is a switch, on; Marks: free; Split vowels: first group | pass |
| L2 | Turn **Restore English words** off; Text Editor: `text␣` | `tẽt ` | pass |
| L3 | **Marks: strict**; `dduongw␣` | `đuongw ` | pass |
| L4 | **Split vowels: tone key as a letter**; `bansi␣` | `bansi ` | pass |
| L5 | Log out and in; the menu | choices kept | pass |
| L6 | `cat ~/.config/minuxkey/settings` | six lines: `enabled`, `method`, `tone_style`, `restore`, `placement`, `split_tone` | pass |

If GNOME doesn't show Restore as a switch, note what it shows (research R5's fallback is two
radio items). Results line: `Engine options (020): L1–L6 <passed rows>; <package>`.

Engine options (020): L1–L6 pass; `minuxkey_0.3.0_arm64.deb` built on the VM from the 020 branch (0efd33c) (2026-12-08). GNOME draws Restore as a switch.

## Results

| Date | System | Machine | Rows passed | Notes |
|---|---|---|---|---|
| 2026-12-07 | Ubuntu 26.04, GNOME, Wayland | VMware Fusion VM, Apple Silicon Mac (ARM64) | 1, 9, 16, 17 (Text Editor); 26, 31, 32, 34; 35 with Super+L | **26** failed first (About showed nothing), fixed. **34**: search updates when the word ends, as expected. **35**: typing stopped once after the screen blanked and locked by itself (switching input sources fixed it); not reproduced in three more idle locks; trace on. Not run yet: other apps (Firefox, Terminal, Qt, VS Code) and rows 2–8, 10–15, 18–25, 27–30, 33. X11: not available on 26.04. |
| 2026-12-07 | Ubuntu 26.04, GNOME, Wayland | VMware Fusion VM, Apple Silicon Mac (ARM64) | Package (015): Q1–Q9; `minuxkey_0.3.0_arm64.deb` built on the VM with `scripts/linux/package.sh` (and a pretend 0.3.1 for Q5) | **Q2**: App Center shows "Potentially unsafe / Unknown publisher" (any downloaded .deb) and "License unknown" (corrected in 018: App Center reads a downloaded .deb only through PackageKit, which reports every such package's license as unknown; a description in the package can't change that, see [018 research R1](../../specs/018-appstream-metainfo/research.md)). **Q3**: MinuxKey listed after a restart (`ibus restart` works too). **Q6**: apt prints a harmless `Notice: Download is performed unsandboxed as root` for files in the home folder. **Q7**: removing the package left a lowercase "minuxkey" entry in Input Sources until removed there (as the notes say: remove it first); settings file kept. **Q10** not run: needs the release's amd64 file. |
