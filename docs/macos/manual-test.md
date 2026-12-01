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

Also, once per release: log out and in with mode **EN**; it must still be **EN** (FR-008).

## Known macOS behavior (not bugs)

- **Spotlight shows an empty floating box** under its search field while typing. macOS shows this
  "input window" for any input method that composes text (the underlined word) in fields that
  don't draw it themselves; Apple's own Simple Telex shows the same box (checked 2026-12-01).

## Results

| Date | Version | Tester | TextEdit | Safari | Terminal | Notes |
|---|---|---|---|---|---|---|
| 2026-12-01 | 0.1.0 | maintainer | rows 1, 5, 7, 21–23, 26–27 pass | row 28 passes; rest not yet run | not yet run | Typing, restore, Backspace, ⌃⇧ toggle, status icon and menu checked in TextEdit; fn switching fixed (install in place). Full run in all three apps continues during dogfooding (SC-002). |
