<p align="center">
  <img src="docs/images/minuxkey-leaf.svg" width="112" alt="MinuxKey logo: a bamboo leaf">
</p>

# MinuxKey

**English** · [Tiếng Việt](README.md)

[![CI](https://github.com/mrkhoa99/minuxkey/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mrkhoa99/minuxkey/actions/workflows/ci.yml)

A cross-platform Vietnamese input method (IME) for **Windows, macOS and Linux**, written in **Rust**.

> ✅ Stable. MinuxKey is ready for everyday typing and is used daily as a real input method.
> Found a problem? Please [open an issue](https://github.com/mrkhoa99/minuxkey/issues).
>
> The project is built in the open with [GitHub Spec Kit](https://github.com/github/spec-kit)
> (spec-driven development), and it is also a Rust learning journey. Every step is recorded so
> you can follow along.

## Install

| Platform | Download | Guide |
|---|---|---|
| **macOS** 13+ | `.dmg` from the [latest release](https://github.com/mrkhoa99/minuxkey/releases/latest), or `brew install --cask mrkhoa99/tap/minuxkey` | [Step by step, with screenshots](docs/macos/install.md) · [Use it on macOS](#use-it-on-macos) |
| **Windows** 10 / 11 | `-setup.exe` from the [latest release](https://github.com/mrkhoa99/minuxkey/releases/latest) | [Use it on Windows](#use-it-on-windows) |
| **Linux** (IBus) | `.deb` from the [latest release](https://github.com/mrkhoa99/minuxkey/releases/latest) | [Use it on Linux](#use-it-on-linux) |

Then type Telex (`tieengs vieetj` → `tiếng việt`) or VNI in any app; a quick reference of the
keys is in [Try the engine in a terminal](#try-the-engine-in-a-terminal).

## Use it on macOS

MinuxKey runs as a real macOS input method (macOS 13+, Apple silicon and Intel).
First time? Follow the [step-by-step guide with screenshots](docs/macos/install.md).

**Install**: download `MinuxKey-<version>.dmg` from the
[latest release](https://github.com/mrkhoa99/minuxkey/releases/latest), open it and
double-click **Install MinuxKey.pkg** (the bare `.pkg` is there too). Both are signed and
notarized by Apple, and each release carries a GitHub build attestation proving it was built
from this repository (`gh attestation verify MinuxKey-<version>.dmg --repo mrkhoa99/minuxkey`;
the release notes show every check). MinuxKey installs for you only (no administrator
password), and the release notes explain each step. Then, once: System Settings → Keyboard → Text Input → Input
Sources → Edit… → **+** → Vietnamese → **MinuxKey** → Add, and pick **MinuxKey** in the input
menu in the menu bar. MinuxKey adds its own **VI**/**EN** icon to the menu bar.

**Or with Homebrew**: `brew install --cask mrkhoa99/tap/minuxkey` (the same signed app, from
the maintainer's own tap), then the same Input Sources step, which Homebrew prints for you.
(MinuxKey 0.1.0 from Homebrew asks once, the first time it runs, whether to open "an app
downloaded from the Internet": choose **Open**. Later versions check the app and don't ask.)
`brew upgrade` updates it. Pick one route: if you installed from the `.pkg` before, Homebrew
stops with "there is already an Input Method"; add `--force` to let Homebrew take over (your
settings are kept).

**Use**: type Telex (or VNI) in any app. The word you're typing is underlined until it's finished.
Search boxes and suggestion lists (Chrome's address bar, for example) may update only when the
word ends, because the underlined word isn't in the field yet; typing without the underline is
roadmap 017.
Press and release **⌃⇧** (Control+Shift, no other key), or choose "Turn Vietnamese Off" in the
VI/EN icon's menu, to switch to English (icon **EN**) and back. **Settings…** in the same menu
chooses the input method (Telex or VNI) and the tone style (new `hoà` or old `hòa`); changes
apply from the next word. Everything is remembered across apps and restarts.

**Update**: open the newer installer (or `brew upgrade`); your settings are kept. Then switch
to another input source and back to MinuxKey.

**Uninstall**: `scripts/macos/uninstall.sh`, or the commands in the release notes
([docs/macos/release-notes.md](docs/macos/release-notes.md)); with Homebrew,
`brew uninstall --cask minuxkey` (keeps your settings) or `brew uninstall --zap --cask minuxkey`
(removes them too). Then remove the MinuxKey entry from Input Sources.

**Build from source** (developers; needs Rust and the Xcode Command Line Tools,
`xcode-select --install`): `scripts/macos/install.sh` builds MinuxKey and installs it in the
same place as the release, so the two replace each other. Run it again to update.
`scripts/macos/package.sh --unsigned` builds the installer and the disk image locally; how releases are signed and
published is in [CONTRIBUTING.md](CONTRIBUTING.md).

**Privacy**: MinuxKey never logs, stores or sends what you type, and never connects to the
network. It stores three settings: on/off, input method and tone style. macOS turns third-party
input methods off in password fields, so passwords never reach it.

## Use it on Windows

MinuxKey also runs as a Windows input method (Windows 10 and 11; x64 and Arm64 PCs; 64-bit and
32-bit apps), with the same engine as on macOS.

1. Download **MinuxKey-<version>-setup.exe** from the
   [latest release](https://github.com/mrkhoa99/minuxkey/releases/latest) and open it. The
   installer isn't code-signed yet, so Windows may say "Windows protected your PC": click
   **More info → Run anyway** (the release notes show how to verify the file first).
2. Approve the administrator prompt. On the last page, keep **"Use MinuxKey as my default
   keyboard"** ticked to stay on MinuxKey after restarts, unlocking and administrator prompts:
   each app window then keeps its own keyboard, and Windows' own Ctrl+Shift keyboard switch is
   turned off so Ctrl+Shift reaches MinuxKey.
3. Pick **MinuxKey** in the taskbar's input indicator (or Win+Space) and type Telex.

**Use**:
- **Typing**: the word you're typing is underlined until it's finished, as on macOS (search boxes
  may update only when the word ends; roadmap 017).
- **On/off**: press and release **Ctrl+Shift** (no other key), or left-click the **VI**/**EN**
  icon in the taskbar, to switch between Vietnamese and English.
- **Settings**: right-click the icon to choose **Telex** or **VNI** and the tone style (new `hoà`
  or old `hòa`). They apply in every app and are remembered.

**Update**: run the newer installer; no need to close apps, settings are kept.

**Uninstall**: Settings → Apps → MinuxKey → Uninstall. It also puts back the Windows settings
the installer changed. Your MinuxKey settings stay in `HKCU\Software\MinuxKey`;
`reg delete HKCU\Software\MinuxKey /f` removes them.

**Privacy**: the same as on macOS. MinuxKey never logs, stores or sends what you type, and never
connects to the network. Windows turns input methods off in password fields.

**Developers**: to build and install from source instead, see
[CONTRIBUTING.md](CONTRIBUTING.md#windows-develop-and-build-the-installer).

## Use it on Linux

MinuxKey also runs as an **IBus** input method on Linux (X11 and Wayland; x86_64 and ARM64),
with the same engine as macOS and Windows. GNOME (Ubuntu) is the tested desktop.

1. On Ubuntu 22.04, 24.04, 26.04, Debian 12 or later and Linux Mint: download
   **minuxkey_<version>_amd64.deb** (most PCs) or **…_arm64.deb** (ARM64) from the
   [latest release](https://github.com/mrkhoa99/minuxkey/releases/latest), and open it in the
   software installer or run `sudo apt install ./minuxkey_<version>_amd64.deb`.
2. Log out and back in.
3. **Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey**, and pick it with
   Super+Space.

**Ctrl+Shift** switches between **VI** and **EN** (shown in the top bar); the indicator's menu has
Telex/VNI and the tone style. **Update**: install the newer `.deb`; settings are kept.
**Uninstall**: remove MinuxKey in Settings → Keyboard, then `sudo apt remove minuxkey`; your
settings stay in `~/.config/minuxkey` (`rm -r ~/.config/minuxkey` removes them).

Other distributions (Fedora, Arch, …) and developers: install from source with
`scripts/linux/dev-install.sh` (needs Rust and IBus), see [docs/linux/README.md](docs/linux/README.md).

As on macOS and Windows, the word you're typing is underlined until it ends, and search boxes
may update only then (roadmap 017).

Details, privacy and known differences: [docs/linux/README.md](docs/linux/README.md).

## Try the engine in a terminal

The same typing engine also runs as a command-line demo, handy for trying the Telex and VNI
rules without installing anything (needs Rust). The tables below are a quick reference for
typing in any app.

```bash
# 1. Install Rust (once): https://rustup.rs
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Clone and run the demo. Type words, press Enter, Ctrl-D to quit
cargo run -q -p minuxkey-cli
```

```text
tieengs vieetj   →  tiếng việt
dduowcj nguowif  →  được người
hoaf muaf        →  hoà mùa       (new-style tone placement; --tone-style old gives hòa)
CHAAN            →  CHÂN
```

Or pipe text through it: `printf 'ddaau\n' | cargo run -q -p minuxkey-cli`.

| Telex keys | `aa` | `aw` | `ee` | `oo` | `ow` | `uw` | `uow` | `dd` |
|---|---|---|---|---|---|---|---|---|
| Result | â | ă | ê | ô | ơ | ư | ươ | đ |

| Tone keys | `s` | `f` | `r` | `x` | `j` | `z` |
|---|---|---|---|---|---|---|
| Tone | sắc `á` | huyền `à` | hỏi `ả` | ngã `ã` | nặng `ạ` | remove |

Type the tone key anywhere after the vowel, usually at the end of the word. The tone is placed
on the correct vowel automatically and moves if needed as you keep typing.

Marks can be typed later too, like Unikey's free typing: `xuaw` → `xưa`, `nguoiwf` → `người`,
`dongd` → `đong`, `tienes` → `tiến`. A repeated vowel reaches back only before the tone key, so
type the tone last (`tienes`, not `tiesne`).

**Old-style tones**: `--tone-style old` puts the tone on the first vowel of `oa`, `oe`, `uy`
when nothing follows (`hòa`, `khỏe`, `thủy` instead of `hoà`, `khoẻ`, `thuỷ`); other words don't
change (`hoàn`, `ngoài`). New style stays the default.

**VNI** works in the demo with `--method vni`:
digits are the tone and mark keys, anywhere after the letter, and digits that can't apply stay
digits (`2024`, `mp3`; `a11` → `a1` types a digit after a vowel).

```bash
printf 'tieng61 vie65t nguoi72 d9uong7 2024\n' | cargo run -q -p minuxkey-cli -- --method vni
# tiếng việt người đương 2024
```

| VNI keys | `1` | `2` | `3` | `4` | `5` | `0` | `6` | `7` | `8` | `9` |
|---|---|---|---|---|---|---|---|---|---|---|
| Result | sắc `á` | huyền `à` | hỏi `ả` | ngã `ã` | nặng `ạ` | remove | `â ê ô` | `ơ ư` | `ă` | `đ` |

**English words come out as typed.** As soon as a word can't be Vietnamese, you get back the
keys you typed, so you don't need to switch Telex off for English:

| Keys | `text` | `class` | `fix` | `address` | `keep` |
|---|---|---|---|---|---|
| Result | text | class | fix | address | keep |

This uses Vietnamese spelling rules, not a dictionary, so English words that are also valid
Vietnamese spelling stay Vietnamese (`mix` → `mĩ`). Run the demo with `--no-restore` to see the
Telex rules alone (`text` → `tẽt`).

**More options** (also in the macOS Settings window): restore can be turned off;
`--placement strict` lets a mark key change only the letter right before it (`dduongw` stays
`dduongw`; free placement, the default, gives `đương`); and with restore off,
`--split-tone last` or `plain` decides where the tone goes when a word's vowels are split
(`minus` → `minú` or `minus`; the default first group gives `mínu`).

**Changed your mind?** Press the same key again to cancel a mark or tone and type the letter.
After a cancel, the word is kept exactly as you see it:

| Keys | `ass` | `aaa` | `ddd` | `hass` | `bosss` | `cofffee` |
|---|---|---|---|---|---|---|
| Result | as | aa | dd | has | boss | coffee |

**Backspace** removes the last character of the word you're typing (`hoà` → `hò`). The demo runs
in a terminal, which handles the real Backspace key itself, so type `\b` instead:
`hoaf\b` → `hò`.

Run the tests: `cargo test --workspace`. The full list of checks CI runs on Windows, macOS and
Linux is in [CONTRIBUTING.md](CONTRIBUTING.md).

## Goals

- Telex and VNI typing, Unicode (NFC) output, old/new tone placement styles
- One shared engine (`minuxkey-core`) with thin native frontends:
  Windows TSF, macOS InputMethodKit, Linux IBus / Fcitx5
- Private by design: no network, no telemetry, never logs what you type

The non-negotiable rules are in the [constitution](.specify/memory/constitution.md).

## Follow the journey

| Where | What you'll find |
|---|---|
| [`ROADMAP.md`](ROADMAP.md) | Ordered list of small features and their status |
| [`docs/journey/`](docs/journey/) | Step-by-step log: Spec Kit commands run, decisions, Rust concepts learned |
| [`.specify/memory/constitution.md`](.specify/memory/constitution.md) | Project principles that every plan is checked against |
| `specs/NNN-feature/` | `spec.md` → `plan.md` → `tasks.md` for each feature |

## The Spec Kit workflow used here

```
/speckit-constitution   project principles (done once, amended rarely)
/speckit-specify        WHAT and WHY of a feature  → specs/NNN-x/spec.md
/speckit-clarify        resolve ambiguities        (optional)
/speckit-plan           HOW: tech, architecture    → plan.md, research.md, data-model.md
/speckit-tasks          ordered task list          → tasks.md
/speckit-analyze        consistency check          (optional)
/speckit-implement      execute the tasks
```

## License

Dual-licensed under MIT or Apache-2.0, at your option.
