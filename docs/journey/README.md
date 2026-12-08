# Development Journey

A chronological log of how MinuxKey is built with Spec Kit, written for people learning
Spec Kit and/or Rust. Each entry records: the commands run, the decisions made (and why),
and the Rust concepts encountered.

| # | Entry | Spec Kit step |
|---|---|---|
| 000 | [Project setup & constitution](000-project-setup.md) | `specify init`, `/speckit-constitution` |
| 001 | [Telex letter marks](001-telex-letter-marks.md) | full cycle: specify → plan → tasks → analyze → implement ✅ |
| 002 | [Telex tone marks](002-telex-tone-marks.md) | full cycle incl. clarify: specify → clarify → plan → tasks → analyze → implement ✅ |
| 003 | [Backspace & cancel](003-backspace-cancel.md) | full cycle: specify (2 clarifications) → plan → tasks → analyze → implement ✅ |
| 004 | [Restore English words](004-restore-english-words.md) | specify (1 clarification) → plan → tasks → implement ✅ |
| 005 | [macOS input method](005-macos-input-method.md) | specify (2 clarifications) → plan → tasks → implement (dogfooding) |
| 006 | [CI on three OSes](006-ci-three-os.md) | specify (2 clarifications, from the shelved draft) → plan → tasks → implement ✅ |
| 007 | [Free mark placement](007-free-mark-placement.md) | specify → plan → tasks → implement (1 decision) ✅ |
| 008 | [VNI input method](008-vni-input-method.md) | specify → plan → tasks → implement ✅ |
| 009 | [Old-style tone placement](009-old-style-tone.md) | specify → plan → tasks → implement ✅ |
| 010 | [macOS release](010-macos-release.md) | specify → plan → tasks → implement ✅ (v0.1.0 tag pending) |
| 011 | [Homebrew cask](011-homebrew-cask.md) | specify → plan → tasks → implement → released in v0.1.0 |
| 012 | [Windows input method](012-windows-input-method.md) | specify → plan → tasks (split: installer → 013) → implement |
| 013 | [Windows installer and release](013-windows-installer.md) | specify → plan → tasks → implement → device test → v0.2.0 |
| 014 | [Linux input method (IBus)](014-linux-input-method.md) | specify → plan → tasks → implement (+ CI test through a real ibus-daemon) |
| 015 | [Linux package and release (`.deb`)](015-linux-package.md) | specify → plan → tasks → implement → device test → v0.3.0 |
| 016 | [Engine options on macOS](016-engine-options.md) | specify (scope split) → plan → tasks → analyze → implement (+ a bug found by property tests) |
| 020 | [Engine options on Windows and Linux](020-engine-options-windows-linux.md) | specify (scope split: shortcut → 021) → plan (found a Windows build break in 016) → tasks → implement |
| 018 | [AppStream description for the Linux package](018-appstream-metainfo.md) | specify → plan (narrowed: 1 decision) → tasks → implement |

## Roadmap decisions

| Date | Decision | Why |
|---|---|---|
| 2026-12-01 | Ran `/speckit-specify` for CI (as 003), then **shelved it**. New order: 003 Backspace & cancel → 004 restore English words → **005 macOS frontend (first stable release)** → 006 CI → … | Priority is a stable, usable macOS IME first. Backspace and leaving English words alone are needed for daily typing. The CI spec is kept in [docs/drafts/](../drafts/006-ci-three-os-spec.md) |
| 2026-12-01 | Roadmap numbers follow the order of work; reordering **renumbers** items and updates every reference in one commit | Keeps "roadmap number = spec folder number" for people following the journey |
| 2026-12-02 | After 009: **macOS release first** (010: Settings window + signed, notarized installer + GitHub release, one item), then Windows (011), Linux (012); remaining settings become 013 (renumbered on the next row) | A real release for Mac users before starting another platform |
| 2026-12-02 | During the 010 follow-ups: **011 Homebrew cask** (own tap `mrkhoa99/homebrew-tap`, updated by the release workflow); Windows → 012, Linux → 013, settings → 014. Not the Mac App Store | Easier install and updates for Mac users who use Homebrew; an input method can't live in the App Store's sandbox |
| 2026-12-03 | Planning 012 (Windows) came to ~19 tasks, over the constitution's ~15: **012 Windows input method** (typing, Ctrl+Shift, Telex/VNI and tone style, developer install) and **013 Windows installer and release**; Linux → 014, settings → 015 | Small features first: each half ends with something runnable (typing in Notepad; an installer on a release) |
| 2026-12-05 | Linux split like Windows: **014 Linux input method** (IBus, typing, Ctrl+Shift, Telex/VNI and tone style, developer install) and **015 Linux package and release**; settings → 016. IBus rather than Fcitx5 first | IBus is the default on GNOME (Ubuntu, Fedora), the shortest path to typing in gedit; small features first |
| 2026-12-07 | 015 ships a **`.deb` only** (x86_64 and ARM64), not Flatpak; first in v0.3.0. Also **017 type without underline** added (search boxes update only when a word ends) | Flatpak/Snap can't host an IBus input method; `.deb` covers Ubuntu, Debian and Mint, the tested desktop. `.rpm` and an APT repository later |
| 2026-12-07 | **018 narrowed** while planning: App Center's page for a downloaded `.deb` reads only PackageKit (license always "unknown"), so 018 ships the AppStream description for the installed catalog entry and CI checks; the download page's listing moves to 019 (APT repository with a catalog) | A package can't change that page; the description is still needed, and 019's catalog is built from it |
| 2026-12-07 | **016 split**: 016 = restore switch, strict/free placement and split-vowel tone target in the core, CLI and macOS Settings window; settings on Windows and Linux plus the on/off shortcut → **020** (appended, not renumbered: 018 was in flight); the underline option dropped (017 covers it) | Small features first; one platform's settings window first, as with 010 |
| 2026-12-07 | **017 (type without underline) deferred**; next is **020** (settings on Windows and Linux, on/off shortcut) | Typing straight into the app needs synthetic Backspaces per OS (Accessibility permission on macOS), risks lost or doubled letters in terminals and some fields, and complicates the privacy promise, for a benefit limited to search boxes. Kept in the roadmap with the reasons, not deleted |
| 2026-12-07 | **020 split**: 020 = the three 016 options in the Windows and Linux menus; the configurable on/off shortcut → **021** (all three OSes) | 020 as written was 16–18 tasks; small features first |
| 2026-12-08 | **022 added**: add MinuxKey to the user's input sources on Linux (GNOME), from the source install and a release-notes command; not from the `.deb` | The Windows installer already does it; on macOS the system ignores it (010 R15); a root-run package must not change users' settings |

Lesson: running `/speckit-specify` is cheap, and a spec you don't build yet isn't wasted. Writing
down what CI would need made it clear it protects the code but doesn't make the product usable.
