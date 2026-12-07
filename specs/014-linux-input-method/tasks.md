---
description: "Task list for feature 014 — Linux input method (IBus)"
---

# Tasks: Linux Input Method (IBus)

**Input**: Design documents from `specs/014-linux-input-method/`

**Prerequisites**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/ibus-dbus.md](contracts/ibus-dbus.md),
[contracts/settings-file.md](contracts/settings-file.md),
[contracts/dev-install.md](contracts/dev-install.md), [quickstart.md](quickstart.md)

**Tests**:
- **Pure modules** (`keymap`, `settings_store`, `props`, `bus_address`): tests written **first**
  (constitution II), table-driven, run on every OS.
- **`wire`** (zvariant structures): tests written first, run on Linux (CI x86_64 and aarch64).
- **D-Bus glue** (`engine`, `factory`, `main`): checked by the manual checklist
  `docs/linux/manual-test.md` (quickstart Q1–Q12).
- All 001–013 tests keep passing; `minuxkey-core` and `minuxkey-frontend` behavior is unchanged.

**Organization**: grouped by user story. Budget ≤ 15 tasks (this list: 15; T015 added during implementation).

**Checking Linux code without Linux**:
- `rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu`;
- then `cargo check` / `cargo clippy -p minuxkey-linux --all-targets --target <t> -- -D warnings`.
  Checking needs no Linux linker, so it works from macOS. Running the `wire` tests and the
  engine needs Linux (CI, or the maintainer's Ubuntu VM).

**Rust concepts to explain** (CLAUDE.md; add each to `docs/journey/014-linux-input-method.md`
when first used): `#[cfg(target_os = "linux")]` and target-specific dependencies; `async fn`
and `.await` (zbus interface methods); attribute macros (`#[zbus::interface]`);
`Arc<Mutex<T>>` shared state; `std::sync::mpsc` channels and a worker thread; `Option`/`Result`
chaining in parsers (`?`, `and_then`); bit masks with `&` and `const`.

**Maintainer steps (not agent tasks)**: on Ubuntu 24.04, run quickstart Q1–Q12 and report the
results (T014).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: user story from spec.md (US1–US4)

---

## Phase 1: Setup

- [X] T001 Create the crate `crates/minuxkey-linux` (plan "Project Structure", research R1, R2, R12).
  - **Manifest** `crates/minuxkey-linux/Cargo.toml`: workspace package fields, `publish = false`,
    `description` "MinuxKey Vietnamese input method for Linux (IBus)", `[[bin]] name =
    "ibus-engine-minuxkey" path = "src/main.rs"`, a `[lib]` (`name = "minuxkey_linux"`) for the
    pure modules, dependencies `minuxkey-core`, `minuxkey-frontend`, and
    `[target.'cfg(target_os = "linux")'.dependencies] zbus = "5"` (comment why 5, not 6: MSRV
    1.85). `[lints] workspace = true` (`unsafe` stays forbidden).
  - **Sources**: `src/lib.rs` with `//!` docs (layers, privacy note, as in
    `crates/minuxkey-windows/src/lib.rs`) declaring `pub mod keymap; pub mod settings_store;
    pub mod props; pub mod bus_address;` and `#[cfg(target_os = "linux")] pub mod ibus;`
    (empty `ibus/mod.rs` for now); `src/main.rs` that on non-Linux prints "MinuxKey's IBus
    engine runs only on Linux" to stderr and exits 1.
  - **CI** `.github/workflows/ci.yml`: add job `linux-arm64` (`runs-on: ubuntu-24.04-arm`,
    same checkout/toolchain steps as the Linux `test` job) running
    `cargo build -p minuxkey-linux --release --locked` and `cargo test -p minuxkey-linux --locked`;
    add it to the final gate's `needs`.
  - Update `crates/minuxkey-frontend/Cargo.toml` description and `src/lib.rs` docs to mention
    `minuxkey-linux`.
  - **Check**: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`,
    `cargo deny check` (zbus tree licenses), `cargo check -p minuxkey-linux --target
    x86_64-unknown-linux-gnu` all pass.

---

## Phase 2: Foundational (pure modules, test-first; blocks all stories)

- [X] T002 [P] `keymap` in `crates/minuxkey-linux/src/keymap.rs` (data-model "Key handling",
  research R5, contracts/ibus-dbus.md "Values").
  - Constants for the masks and keysyms used (with doc comments).
  - `pub fn is_release(state: u32) -> bool`.
  - `pub fn modifier_bit(keyval: u32) -> Option<u32>`: the mask a modifier key sets
    (Shift_L/R → SHIFT, Control_L/R → CONTROL, Alt_L/R, Meta, Super_L/R, Hyper, Caps_Lock …).
  - `pub fn modifiers_after(keyval: u32, state: u32) -> Modifiers`: the held modifiers *after*
    the event (set the key's bit on press, clear it on release), mapped to
    `minuxkey_frontend::toggle::Modifiers` (`other` = Alt/MOD1, MOD4, SUPER, HYPER, META).
  - `pub fn key_input(keyval: u32, state: u32) -> KeyInput`: `a–z`/`A–Z`/`0–9` without
    Control/Alt/Super/Hyper/Meta → `Char`; `BackSpace` without them → `Backspace`; else `Other`.
  - **Tests first**: table cases for letters in both cases, digits, Ctrl+S, Alt+a, Super+a,
    Shift+BackSpace, Space, Return, Escape, F1; `modifiers_after` for Control press then Shift
    press (state=Control) → both held, release order, Alt press → `other`.

- [X] T003 [P] `settings_store` in `crates/minuxkey-linux/src/settings_store.rs`
  ([contracts/settings-file.md](contracts/settings-file.md), research R10).
  - `pub struct Stored { pub enabled: bool, pub settings: Settings }` (`Default`: on, Telex, new).
  - `pub fn settings_path(xdg_config_home: Option<&OsStr>, home: Option<&OsStr>) -> Option<PathBuf>`
    (XDG only if absolute; else `$HOME/.config`; `None` if neither).
  - `pub fn parse(text: &str) -> Stored` (comments, blanks, trimming, unknown keys/values →
    defaults, last duplicate wins; values via `Settings::from_saved`).
  - `pub fn format(stored: Stored) -> String` (header comment + three lines).
  - `pub fn load(path: &Path) -> Stored` (missing/unreadable → default) and
    `pub fn save(path: &Path, stored: Stored) -> io::Result<()>` (create folder 0700 on Unix,
    write `settings.tmp`, `rename`).
  - **Tests first**: parse/format round trip, every fallback rule, path rules, and `save`/`load`
    in a temp folder under `std::env::temp_dir()` (no new dev-dependency).

- [X] T004 [P] `props` in `crates/minuxkey-linux/src/props.rs` (data-model "Properties",
  research R8).
  - `pub enum PropType`, `pub struct Prop { key, prop_type, label, tooltip, state_checked,
    symbol }` (plain Rust, no zbus), `pub fn menu(enabled: bool, settings: Settings) -> Vec<Prop>`
    and `pub fn input_mode(enabled: bool) -> Prop`.
  - `pub enum Change { Toggle, Settings(Settings) }` and
    `pub fn activate(key: &str, state: u32, enabled: bool, settings: Settings) -> Option<Change>`.
  - About item: label `about::title()`, tooltip `about::details()`.
  - **Tests first**: menu order and checked radios for each settings combination; `InputMode`
    symbol `VI`/`EN`; every `activate` row in data-model, including UNCHECKED radio → `None`,
    re-choosing the current method → `None`, unknown key → `None`.

- [X] T005 [P] `bus_address` in `crates/minuxkey-linux/src/bus_address.rs` (research R4).
  - `pub fn socket_path(config_dir: &Path, machine_id: &str, wayland_display: Option<&str>,
    display: Option<&str>) -> PathBuf` and `pub fn parse_address_file(text: &str) ->
    Option<(String, Option<u32>)>` (address, pid).
  - **Tests first**: Wayland `wayland-0` → `<id>-unix-wayland-0`; `:0` → `<id>-unix-0`;
    `:1.0` → `-unix-1`; `host:2` → `<id>-host-2`; no display → `-unix-0`; file with comments,
    missing pid, missing address.

- [X] T006 `wire` in `crates/minuxkey-linux/src/ibus/wire.rs` (Linux only; research R9,
  contracts/ibus-dbus.md "Serialized objects"). Depends on T004 (`Prop`).
  - Builders returning `zbus::zvariant` owned values: `text(s)`, `underlined_text(s)` (attribute
    1/1 over `0..s.chars().count()`), `property(&Prop)`, `prop_list(&[Prop])`; empty `a{sv}`
    attachments; nested objects wrapped in `Value`.
  - **Tests first**: signatures `(sa{sv}sv)`, `(sa{sv}uuuu)`, `(sa{sv}av)`,
    `(sa{sv}suvsvbbuvv)`; field values for `"việt"` (end index 4, not byte length 7) and for an
    `InputMode` property.

---

## Phase 3: User Story 1 — Type Vietnamese in Linux apps (P1) 🎯 MVP

**Goal**: an IBus engine that types Telex through the shared `Session`, with underlined preedit.

**Independent test**: quickstart Q1–Q4, Q10 after T009's developer install.

- [X] T007 [US1] Engine object in `crates/minuxkey-linux/src/ibus/engine.rs` and settings writer
  in `crates/minuxkey-linux/src/ibus/writer.rs` (data-model "Engine", "Applying ClientActions",
  "Other engine methods"; contracts/ibus-dbus.md "Engine").
  - `Shared` (`enabled`, `settings`) in `Arc<Mutex<_>>`; `writer::spawn(path) -> Sender<Stored>`
    (thread writes the latest value with `settings_store::save`; one stderr line on error,
    no values).
  - `#[zbus::interface(name = "org.freedesktop.IBus.Engine")]` on `Engine`: every method in the
    contract (unused ones are no-ops), `ContentType`/`FocusId`/`ActiveSurroundingText`
    properties, the four signals.
  - `ProcessKeyEvent`: rows 3 and 5 of the key table now (modifier rows come in T010); apply
    actions by emitting `UpdatePreeditText`/`CommitText` **before** returning; track
    `preedit_shown`.
  - `FocusOut`, `Reset`, `Disable`: commit with restore check.
  - Lock `Shared` only to copy `enabled` and `settings.config()`; never across `.await`.

- [X] T008 [US1] Factory, service and program entry in
  `crates/minuxkey-linux/src/ibus/factory.rs`, `ibus/mod.rs`, `src/main.rs` (research R3, R4;
  contracts/ibus-dbus.md "Process", "Factory").
  - `Factory::create_engine(name)`: `minuxkey` → serve a new `Engine` at
    `/org/freedesktop/IBus/Engine/<n>` and return the path; else `Failed` error.
  - `org.freedesktop.IBus.Service` `Destroy` on the engine path → remove the object.
  - `ibus::run(stored, settings_path)`: address (`IBUS_ADDRESS`, else `bus_address` with
    `/var/lib/dbus/machine-id` → `/etc/machine-id`, `XDG_CONFIG_HOME`/`HOME`, `WAYLAND_DISPLAY`,
    `DISPLAY`, or `IBUS_ADDRESS_FILE`); `zbus::blocking::connection::Builder::address(…)`;
    serve the factory; request `org.freedesktop.IBus.MinuxKey`; block until the connection
    closes.
  - `main`: `--ibus` → load settings and `ibus::run`; `--version` → `about::title()`; else usage
    and exit 2. Errors: one stderr line, exit 1. No `unwrap`/`expect`.

- [X] T009 [US4] Developer install in `scripts/linux/dev-install.sh` and
  `crates/minuxkey-linux/data/minuxkey.xml.in` ([contracts/dev-install.md](contracts/dev-install.md),
  research R11). Placed here because US1 can't be tested without it.
  - Install, `--uninstall`, `--uninstall --purge` exactly as in the contract; `set -euo pipefail`;
    checks for `cargo` and `ibus`; `sudo` only for copying/removing the two files; version from
    `cargo metadata` or the workspace `Cargo.toml`; prints the Settings → Keyboard step.
  - `shellcheck`-clean (add a CI step `shellcheck scripts/linux/*.sh` to the Linux lint job).

---

## Phase 4: User Story 2 — Switch Vietnamese on and off (P1)

**Goal**: Ctrl+Shift toggles VI/EN, shown in GNOME's indicator, kept across log-outs.

**Independent test**: quickstart Q5, Q8 (on/off part).

- [X] T010 [US2] Toggle and mode indicator in `crates/minuxkey-linux/src/ibus/engine.rs`
  (data-model key table rows 1–2; research R5, R8).
  - Modifier press/release: `keymap::modifiers_after` → `ToggleDetector::modifiers_changed`
    with seconds from a process-wide `Instant`; on fire: `session.handle(Toggle, …)`, apply,
    flip `Shared.enabled`, send to writer, `UpdateProperty(InputMode)`. Return `false`.
  - Any other key press: `toggle.cancel()`. `FocusOut`/`Reset`: `toggle.cancel()`.
  - `FocusIn`/`Enable`: `RegisterProperties(prop_list(menu(…)))` (menu from T004; only
    `InputMode` is functional until T011).
  - `PropertyActivate("InputMode", _)`: same as the shortcut.

---

## Phase 5: User Story 3 — Choose the input method and tone style (P2)

**Goal**: Telex/VNI and new/old style from the indicator menu, from the next word, remembered.

**Independent test**: quickstart Q6–Q8.

- [X] T011 [US3] Menu choices in `crates/minuxkey-linux/src/ibus/engine.rs` (research R8;
  data-model "Properties").
  - `PropertyActivate(key, state)` → `props::activate` → `Change::Settings(new)`: update
    `Shared.settings`, send to writer, `UpdateProperty` for each radio item of the changed group.
    The word in progress keeps its old settings (shared `Session` rule).
  - `about`: nothing happens.

---

## Phase 6: Cross-cutting requirements

- [X] T012 Password and PIN fields in `crates/minuxkey-linux/src/ibus/engine.rs` (FR-011,
  research R7; data-model key table row 4).
  - `ContentType` setter stores the purpose; purpose 8 or 9 → commit any word (hide preedit) and
    from then on return `false` for every key without touching the session or toggle.
  - A pure helper `keymap::is_secret_purpose(purpose: u32) -> bool` with tests (8, 9 true;
    0, 10, unknown false).

- [X] T015 IBus end-to-end smoke test (added during implementation, research R14):
  `scripts/linux/ibus-smoke-test.sh` + `scripts/linux/ibus-smoke-test.py` (a private
  ibus-daemon and a test client), CI job `linux-ibus` in `.github/workflows/ci.yml`. It found the
  lost-word-on-focus-loss bug (research R6: now `PREEDIT_COMMIT`) and the `FocusId` type bug.

---

## Phase 7: Polish & device validation

- [X] T013 [P] Docs (FR-014, FR-015, constitution II, VII).
  - `docs/linux/README.md`: prerequisites (rustup, `build-essential`, IBus), install/uninstall,
    adding the input source on GNOME, Ctrl+Shift conflicts, where settings live, known
    limitations (apps without preedit support show IBus's popup; Electron/Snap notes).
  - `docs/linux/manual-test.md`: quickstart Q1–Q12 plus a Qt app (e.g. Kate), VS Code, Snap
    Firefox, caps lock, key repeat, Escape, Super+Space with a word in progress, IBus restart;
    columns Wayland / X11 / result.
  - `README.md`: Linux section (developer install; package coming in 015).
  - `ROADMAP.md`: 014 status → 🛠 implemented, device test pending.
  - `docs/journey/014-linux-input-method.md`: commands run, decisions (IBus, zbus 5, CLEAR
    preedit, settings file), and the Rust concepts listed above.

- [X] T014 Device test on Ubuntu 24.04 (maintainer runs; agent records results).
  - *Done 2026-12-07 on Ubuntu 26.04 (GNOME, Wayland) in VMware Fusion on an Apple Silicon Mac;
    results in `docs/linux/manual-test.md` "Results". X11 not tested: Ubuntu 26.04 has no X11
    session. Fixed on the way: About (notification), logging (journal). Open: row 35 (typing
    stopped once after an idle lock; trace added). R3 `Destroy` seen in the trace; R6 order
    seen in Text Editor.*
  - Quickstart Q1–Q12 in a Wayland and an X11 session; fill in `docs/linux/manual-test.md`.
  - Settle the research **verify** items: bus name request (R3), `Destroy` (R3), commit before a
    passed-through key (R6). Fix anything found; record outcomes in research.md and the journey.
  - Then `ROADMAP.md` 014 → ✅ and spec status → Implemented.

---

## Dependencies & Execution Order

- **T001** → everything.
- **T002–T005** in parallel after T001; **T006** after T004.
- **US1**: T007 (needs T002, T003, T006) → T008 (needs T005, T007) → T009 → quickstart Q1–Q4.
- **US2**: T010 after T008 (needs T004 menu).
- **US3**: T011 after T010 (same file).
- **T012** after T007 (same file; schedule after T011 to avoid conflicts).
- **T013** any time after T009; **T014** last.

```text
T001 ─┬─ T002 ─┐
      ├─ T003 ─┼─ T007 ─ T008 ─ T009 ─ T010 ─ T011 ─ T012 ─ T014
      ├─ T004 ─ T006 ─┘                         T013 ──────┘
      └─ T005 ───────────┘ (T008)
```

## Parallel examples

- After T001: T002, T003, T004, T005 (four different files).
- After T009: T013 (docs) alongside T010–T012 (engine).

## Implementation Strategy

1. **MVP (US1 + US4)**: T001–T009 → typing Telex in gedit with defaults, installed by the
   script. Stop and run quickstart Q1–Q4 on the VM if possible.
2. **US2**: T010 → Ctrl+Shift and VI/EN.
3. **US3**: T011 → Telex/VNI and tone style.
4. T012 password guard, T013 docs, T014 full device test.

Scope rule (research R13): if the list grows past 15, T011 (US3) moves to its own feature.
