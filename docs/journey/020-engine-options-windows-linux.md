# 020 — Engine options on Windows and Linux

Spec: [specs/020-engine-options-windows-linux](../../specs/020-engine-options-windows-linux/spec.md)

## Step 1: what came before (2026-12-07)

- **017 deferred.** The next item was 017, typing without the underline. Thinking it through
  before specifying it: letters would go into the app at once and be corrected with synthetic
  Backspaces, which needs the Accessibility permission on macOS and a different mechanism on each
  OS, can lose or double letters in terminals and some fields, and is harder to square with the
  privacy promise, for a benefit limited to search boxes. The maintainer stopped it ("our app is
  more complicated with this feature"); it stays in the roadmap as ⏸ with the reasons.
- **020 split.** "Settings on Windows and Linux + a configurable on/off shortcut" came to 16–18
  tasks. The maintainer chose **020 = the three 016 options in the Windows and Linux menus**;
  the shortcut became **021**.
- **`/speckit-specify`**: restore (P1), mark placement (P2), split-vowel tone target (P3) in
  each OS's menu, saved by the same names as macOS. No questions.

## Step 2: plan, and a bug in 016 found by reading the Windows code (2026-12-07)

- Reading `tsf/compartments.rs` to plan the Windows side showed four `Settings { … }` literals
  without 016's new fields. That file only compiles on Windows, so every check on the Mac had
  passed, and PR #26 (016) was failing `test (Windows)` and `lint (Windows)`. Fixed on 016's
  branch and checked with `cargo clippy --target x86_64-pc-windows-msvc` (and ARM64, 32-bit),
  which type-checks Windows code from a Mac without a Windows linker. The lesson went into
  CONTRIBUTING: run that loop for every change to shared code, not only to the Windows crate.
- Design: no engine change. Windows follows 012's pattern for method and tone style (a TSF
  global compartment per setting, shared by every app; a registry value per setting, kept across
  sign-outs); Linux adds three lines to the settings file and an IBus *toggle* property for
  restore next to radio groups.

## Step 3: implement (2026-12-07)

- **Windows storage** (`settings_store.rs`): three registry names and number encodings.
  `settings_from_registry` now takes a function that reads one value by name instead of five
  string parameters, and `settings_to_registry` returns `(name, value)` pairs, so writing is a
  loop and the order can't be mixed up.
- **Windows compartments**: six compartments, sinks on all; a small `Shared` struct holds what
  they contain (`None` = unset) with `all_set()` and `or(fallback)`, which replaced the old
  two-value `match`. An update from 0.3 leaves the new compartments unset, so the first app reads
  the registry (no values: defaults) and shares them: nothing changes until the user chooses.
- **Windows menu**: 19 entries. `Entry.checked: bool` became `Entry.mark: Mark { None, Radio,
  Check }`, because the language bar draws a radio dot and a check mark differently
  (`TF_LBMENUF_RADIOCHECKED` vs `TF_LBMENUF_CHECKED`); the pop-up menu uses a check for both.
- **Linux**: `PropType::Toggle` (IBus number 1), its state is the switch position; `activate`
  sets `restore` from the reported state. The IBus wire code only compiles on Linux, so its
  tests ran in an Ubuntu container (34 pass).
- Checks: 261 tests on the Mac; clippy clean on macOS, Windows x64/ARM64/32-bit and Linux.

## Step 4: device tests (2026-12-08)

- L1–L6 passed on the Ubuntu 26.04 VM (ARM64) with a `.deb` built there. GNOME draws the
  restore toggle as a real switch, so research R5's fallback (two radio items) isn't needed.
- The split-vowel hint is the items' tooltip on Linux, and GNOME's menu doesn't show tooltips;
  the item labels themselves say what each choice does.
- E1–E6 passed on the ThinkPad (Windows 11, x64) with the installer from #27's CI run: the
  menu items, a choice reaching an app that was already open (the global compartments), and
  the three new registry values after signing out and in.

## Concepts

- **TSF global compartments**: on Windows, MinuxKey is loaded into every app separately, so a
  choice made in one app must reach the others. A global compartment is a small value Windows
  shares across the user's apps and announces when it changes (`OnChange`); the registry keeps it
  after a sign-out.
- **IBus property types**: GNOME draws each property MinuxKey sends: normal items, radio items
  (one choice of a group) and, new here, toggles (a switch). The menu is a flat list; separators
  group the items.
- **Rust: a function parameter instead of many**: `impl Fn(&str) -> Option<String>` accepts any
  closure that turns a name into a value: the real registry reader in the app, a small lookup
  over test data in the tests.
- **Rust: an enum instead of a `bool`**, again: `Mark::{None, Radio, Check}` says what a menu
  entry shows, where `checked: bool` couldn't tell a radio from a check box.
- **`#[cfg(...)]` code is invisible to other platforms' builds**: type-checking with
  `--target` is the cheap way to see it from one machine.
