# Research: Engine Options on Windows and Linux

Sources: the 016 code (core options, `minuxkey_frontend::settings` with `with_engine_options`
and the name functions), the Windows text service (`settings_store.rs`, `tsf/compartments.rs`,
`tsf/indicator.rs`, `tsf/mod.rs`) and the Linux engine (`settings_store.rs`, `props.rs`,
`ibus/wire.rs`, `ibus/engine.rs`), and 012/014's contracts (`tip.md`, `settings-file.md`,
`ibus-dbus.md`). Items marked **verify** are checked on the devices.

## R1. One meaning for the saved names, shared with macOS

- **Decision**: both platforms read and write the three options with
  `minuxkey_frontend::settings` (016): `with_engine_options(restore, placement, split_tone)`
  and `restore_name` / `placement_name` / `split_tone_name`. Values: `on`/`off`,
  `free`/`strict`, `first`/`last`/`plain`.
- **Rationale**: one place decides what a saved string means (016 R7); a hand-edited or
  newer value falls back per option exactly as on macOS (spec FR-004).

## R2. Windows: three more global compartments and registry values

- **Finding**: Windows runs a MinuxKey instance in every app. The method and tone style reach
  all of them through TSF *global compartments* (numbers Windows shares across the user's
  processes, with an `OnChange` notification) and survive a sign-out in
  `HKCU\Software\MinuxKey`; a compartment still unset (`0`) is filled from the registry by the
  first app after sign-in (012 research R8).
- **Decision**: the same for each new option: a new compartment GUID each
  (`GUID_COMPARTMENT_RESTORE` `fb92e021-b15f-4833-a84a-cc421c0ee8e1`, `GUID_COMPARTMENT_PLACEMENT`
  `7c753c31-e680-4901-8d42-54c565386cdb`, `GUID_COMPARTMENT_SPLIT_TONE`
  `52aa7e8c-7612-4e00-9030-7972ba319a40`), numbers `1`/`2`(/`3`) with `0` = unset, and three
  `REG_SZ` values `Restore`, `MarkPlacement`, `SplitTone` holding the shared names. Number
  encodings live in `settings_store.rs` (pure, tested on every OS); `compartments.rs` opens,
  watches, reads and writes them as it does today.
- **Refactor**: `Compartments` holds the five settings compartments; `load` treats "any of the
  five unset" like today's "method or tone unset": read the registry, keep what another app
  already set, publish the rest. `settings()` and `current_settings()` carry all five (016
  completed their literals with defaults; this replaces the defaults with the stored values).
  `OnChange` follows any of the five.
- **Alternatives**: one compartment packing all five numbers into bits (fewer GUIDs, but harder
  to read and debug, and a change to one would rewrite all); a registry-change watcher instead of
  compartments (another mechanism next to the one that already works).

## R3. Windows menu

- **Finding**: the menu exists twice with the same list `MENU` and `entry()`: the language bar's
  `ITfMenu` (`InitMenu`/`OnMenuSelect`, radio check `TF_LBMENUF_RADIOCHECKED`) and the Windows
  8+ input indicator's pop-up (`AppendMenuW`, `MF_CHECKED`).
- **Decision**: new commands after the tone style: separator; "Restore English words (text
  stays text)" with a plain check mark (`TF_LBMENUF_CHECKED` / `MF_CHECKED`, so `Entry` gains a
  `check` kind beside `radio`); separator; "Marks: free (dduongw → đương)", "Marks: strict (only
  right after a letter)"; separator; "Split vowels: tone on first group (minus → mínu)",
  "Split vowels: tone on last group (minus → minú)", "Split vowels: tone key as a letter (minus →
  minus)", and a grayed "Split vowels apply only when restore is off" line. `run()` maps each
  command to the `Settings` field, as for Telex/VNI. 18 entries with separators.
- **Rationale**: one flat menu, the 012 pattern; prefixes ("Marks:", "Split vowels:") group the
  radios where submenus would need more COM code. **verify** on the ThinkPad that both menu
  paths show the checks and the grayed line.

## R4. Linux settings file: three more lines

- **Decision**: `restore=on|off`, `placement=free|strict`, `split_tone=first|last|plain` after the
  existing three lines; `parse` reads them through `with_engine_options`; `format` writes all
  six. A file from 014/015 (three lines) reads with the defaults (spec FR-004).
- **Rationale**: same file, same rules (unknown keys ignored, last one wins, atomic save) as
  014's contract; older MinuxKey versions ignore the new keys.

## R5. Linux menu: a toggle and two radio groups

- **Finding**: GNOME Shell turns IBus properties into menu items: `PROP_TYPE_RADIO` (2) as radio
  items, `PROP_TYPE_TOGGLE` (1) as a switch, separators between groups. MinuxKey sends only
  normal, radio and separator today (`ibus/wire.rs`).
- **Decision**: `PropType::Toggle = 1` for "Restore English words" (its `checked` is the state;
  GNOME reports the new state on activation); radio groups `placement.free/strict` and
  `split.first/last/plain` with the same labels as Windows, and the "only when restore is off"
  hint as the split items' tooltip plus a short label suffix. `activate` maps the keys to
  `Settings` like the method and tone items. ~16 entries.
- **verify** on the Ubuntu 26.04 VM that GNOME shows the toggle as a switch and reports its
  state; fallback (if not): two radios "Restore: on / off".
- **Alternatives**: submenus (`PROP_TYPE_MENU` with sub-properties): shorter top level, but
  `wire.rs` would need nested property lists and GNOME's handling is less tested by us.

## R6. Cross-platform compile checks (lesson from 016)

- **Finding**: 016 broke Windows CI: `tsf/compartments.rs` builds only on Windows, and the
  macOS checks never compiled it.
- **Decision**: every task that touches Windows or Linux code runs `cargo clippy --workspace
  --all-targets -- -D warnings` with `--target x86_64-pc-windows-msvc`,
  `aarch64-pc-windows-msvc`, `i686-pc-windows-msvc` and `x86_64-unknown-linux-gnu` (all installed
  here; `clippy` type-checks without linking). Also noted in `CONTRIBUTING.md`.

## R7. Tests

- Pure code, tested on every OS: `settings_store.rs` (Windows: names, number encodings round
  trip, unset/unknown → `None`), `settings_store.rs` (Linux: parse/format with the new lines, an
  old three-line file, unknown values), `props.rs` (menu order and checks, `activate` for each new
  key, toggle state).
- The typing behavior is 016's, covered by its engine tests (spec SC-002).
- CI: the Linux `ibus-smoke-test` keeps passing (it types with the defaults).
- Manual: Windows rows in `docs/windows/manual-test.md`, Linux rows in `docs/linux/manual-test.md`
  (quickstart W1–W6, L1–L6).

## R8. Privacy

Three more names per platform, next to the existing ones; nothing typed, no logging, no network.
New `unsafe` only in `compartments.rs`'s existing COM patterns (each with `// SAFETY:`).
