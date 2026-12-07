# Roadmap

Small, independently demonstrable features, delivered in order (see the constitution's
"Small features first" rule). Each one goes through the full Spec Kit flow in
`specs/NNN-name/`. Later items will be refined as we learn.

**Priority: a stable macOS release first.** Features 003–004 make the engine good enough for daily
typing (Backspace, English words left alone); 005 turns it into a real macOS input method; 010
makes it a downloadable release with its own settings, and 011 adds Homebrew. Windows and Linux
come after (reordered 2026-12-02).

Numbers are stable IDs used across specs and docs, and follow the order of work. When the order
changes, items are renumbered and every reference is updated in the same commit.

| # | Feature | Demo when done | Status |
|---|---|---|---|
| 001 | Telex letter marks: `aa→â`, `aw→ă`, `ee→ê`, `oo→ô`, `ow→ơ`, `uw→ư`, `dd→đ`, plus `uow→ươ` (adjacent keys only) | `cargo test` + CLI: type a word, see the result | ✅ done |
| 002 | Telex tone marks (`s f r x j`, `z` to remove) on a single syllable, new-style placement | CLI: `tieengs → tiếng` | ✅ done |
| 003 | Backspace & undo within a word; double key to cancel (`ss → s`, `aaa → aa`) | CLI | ✅ done |
| 004 | Restore raw keys for non-Vietnamese words (`text`, `class`, `fix`) | CLI | ✅ done |
| 005 | **macOS frontend** (InputMethodKit), Telex, on/off toggle: **first stable release** | Type Vietnamese in TextEdit, Safari, Terminal | 🧪 dogfooding (5 days, SC-002) |
| 006 | CI: format, lint, tests and dependency checks on Windows, macOS and Linux for every PR and push to `main` ([spec draft](docs/drafts/006-ci-three-os-spec.md)) | Green checks on a PR | ✅ done |
| 007 | Free mark placement (Telex): `w`/repeated vowel/`d` modifies a matching letter anywhere earlier in the word (`dduong`+`w` → `đương`, `did` → `đi`, `xuaw` → `xưa`, `muaw` → `mưa`, `cuawr` → `cửa`; reported while dogfooding 005; `quaw` stays `quă`). Also: `uo` + `w` with no final should horn only the `o` (`thuowr` → `thuở`, `huow` → `huơ`; today they give `thưở`, `hươ`, and 004 accepts open `ươ` as a stopgap to remove then. After `q` this already works: `quowr` → `quở`) | CLI | ✅ done |
| 008 | VNI input method (`1`–`5` tones, `0` remove, `6 7 8 9` marks, placed freely as in 007; digits that can't apply stay digits). macOS keeps Telex until the macOS release (010) | CLI with `--method vni` | ✅ done |
| 009 | Old-style tone placement option (`hòa` vs `hoà`): `--tone-style old`; macOS keeps new style until the macOS release (010) | CLI flag | ✅ done |
| 010 | **macOS release**: MinuxKey's own menu-bar icon (on/off, open Settings, version) and a Settings window (method Telex/VNI, tone style new/old; kept across restarts); a Developer ID–signed, notarized installer published as a GitHub release (maintainer request during 005; reordered ahead of Windows and Linux 2026-12-02) | Download the installer, install, switch to VNI in Settings, type in TextEdit | 🚀 v0.1.0 released 2026-12-03 (signed, notarized, attested); `.pkg`/`.dmg` manual rows P1–P6 still to run |
| 011 | **Homebrew cask** in the maintainer's own tap: `brew install --cask mrkhoa99/tap/minuxkey`, `brew upgrade`, `brew uninstall [--zap]`; each release adds a signed, notarized `.zip` of the app and updates the tap automatically (requested after 010) | `brew install --cask mrkhoa99/tap/minuxkey`, then type in TextEdit | ✅ released in v0.1.0 (fresh Intel Mac: works; its one-time "downloaded from the Internet" prompt is removed from the next release) |
| 012 | **Windows input method** (TSF) for Windows 10/11, x64, ARM64 and 32-bit apps: typing as on macOS, Ctrl+Shift on/off with a VI/EN input indicator, Telex/VNI and tone style in the indicator's menu; developer install script (split from the original "frontend and installer" item, 2026-12-03) | Type in Notepad | ✅ device-tested on the maintainer's laptop (with the 013 installer) |
| 013 | **Windows installer and release**: one per-machine installer for x64 and ARM64 PCs (Arm64X forwarder), on the same GitHub release as the macOS files, with checksum and attestation; unsigned (SmartScreen note) | Download, install, type in Notepad, uninstall from Settings → Apps | ✅ device-tested 2026-12-04 (installer rows I1–I7); first released in v0.2.0 |
| 014 | **Linux input method** (IBus) on X11 and Wayland: typing as on macOS and Windows, Ctrl+Shift on/off with a VI/EN indicator, Telex/VNI and tone style in the IBus menu; developer install script (split from the original "frontend and its package" item, 2026-12-05; Fcitx5 is a possible later feature) | Type in gedit / GNOME Text Editor | ✅ device-tested 2026-12-07 on Ubuntu 26.04 Wayland (VMware, ARM64): typing, Ctrl+S, Ctrl+Shift, menu, About; CI types into it through a real ibus-daemon on 24.04. X11 not tested (26.04 has no X11 session); one unexplained stop after an idle screen lock (manual-test row 35, trace on) |
| 015 | **Linux package and release**: a `.deb` for x86_64 and ARM64 (Ubuntu, Debian, Mint) on the same GitHub release as the macOS and Windows files, with checksum and attestation; first in v0.3.0 (Flatpak/Snap can't host an IBus input method; `.rpm` later) | Download, install, type in Text Editor, uninstall | 🔨 implemented 2026-12-07: CI builds, lints, installs, types into and removes the package on Ubuntu 22.04 (x86_64, ARM64), 24.04, 26.04 and Debian 12; device test (Q1–Q10) and v0.3.0 tag pending |
| 016 | More settings: on/off shortcut, restore switch (004), strict/free mark placement (007), composing underline (005; typing without it is 017), tone target when vowels are split by consonants (first group / last group / plain letter; default first, from 002 clarification); settings on Windows and Linux | Settings window / config file | |
| 017 | **Type without underline** (opt-in, all three OSes, per app): letters go into the app at once and MinuxKey corrects the word in place (Backspaces then the new text, or the app's own text where the OS lets MinuxKey read it), so search boxes and suggestion lists update with every letter. Today they update only when a word ends, because an underlined word isn't in the field yet: Chrome's address bar on macOS (reported 2026-12-07), GNOME search on Linux (014 device test); also iTerm, which draws its cursor at the start of an underlined word (010). Underlining stays the default: in apps whose text can't be read or corrected reliably (terminals, some browser fields) this mode can lose or double letters | Type in Chrome's address bar on macOS: suggestions follow each letter | |
