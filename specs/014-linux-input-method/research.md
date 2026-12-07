# Research: Linux Input Method (IBus)

Decisions taken while planning 014. Wire-format facts were checked against IBus's own source
(`ibus/ibus` main branch: `src/ibusengine.c`, `ibusproperty.c`, `ibustext.c`,
`ibusserializable.c`, `ibusattribute.h`, `ibustypes.h`, `ibusproperty.h`, `ibusshare.c/.h`,
`ibusfactory.c`, `bus/component.c`) and GNOME Shell's `js/ui/status/keyboard.js`, on 2026-12-05.
Items marked **verify** were not found in those files and are checked on the device (T-device in
tasks).

## R1. How MinuxKey talks to IBus

- **Decision**: a standalone Rust program, `ibus-engine-minuxkey`, that speaks IBus's D-Bus
  protocol directly with **`zbus`** (pure Rust). No `libibus`, no C, no `unsafe`.
- **Rationale**:
  - An IBus engine is just a D-Bus service: ibus-daemon starts the program, calls
    `CreateEngine` on its factory object, then calls methods such as `ProcessKeyEvent` on the
    engine object it returns. The engine answers with signals (`CommitText`,
    `UpdatePreeditText`, …). This is how `ibus-bamboo` (Go, via `goibus`) works.
  - Pure Rust keeps the crate free of `unsafe` (constitution IV is satisfied trivially: the
    Linux frontend keeps the workspace's `forbid(unsafe_code)`), needs no system headers in CI,
    and builds the same way on x86_64 and aarch64.
- **Alternatives considered**:
  - *`libibus` through FFI and GObject subclassing*: an `IBusEngine` subclass needs GObject type
    registration from Rust; no maintained Rust bindings exist for IBus, so this means
    hand-written `unsafe` bindings, `libibus-1.0-dev` in CI, and the hardest Rust in the project.
  - *A small C (or Python) engine calling a Rust library*: two languages and an FFI boundary for
    a thin adapter; the logic would still be in Rust.
  - *Fcitx5 first*: out of scope (spec); Fcitx5 also speaks the IBus frontend protocol for apps,
    but its engines are C++ plugins.

## R2. `zbus` version

- **Decision**: `zbus` **5.x** (5.13 today), default features (`async-io`, `blocking-api`),
  Linux-only dependency.
- **Rationale**: zbus 6 needs Rust 1.89, but the workspace MSRV is 1.85 and CI's `msrv` job
  builds the whole workspace with 1.85 on Linux. zbus 5 has MSRV 1.85 and the same interface
  macro. Moving to zbus 6 comes with the next MSRV bump (noted in the journey).
- **License**: MIT; its dependency tree is MIT/Apache-2.0 and passes `cargo deny check` (checked
  in T1).
- **Alternatives**: `dbus` crate (binds `libdbus`, C dependency); `zbus` with `tokio` (pulls a
  large runtime for one connection).

## R3. Engine process lifecycle

- ibus-daemon starts the program from the component file's `<exec>` with `g_spawn_async` and
  **no extra environment** (`bus/component.c`); the program finds the bus itself (R4).
- The program:
  1. connects to the IBus bus (a private D-Bus daemon, not the session bus);
  2. serves `org.freedesktop.IBus.Factory` at `/org/freedesktop/IBus/Factory`
     (`IBUS_PATH_FACTORY`);
  3. requests the bus name from the component file, `org.freedesktop.IBus.MinuxKey`
     (confirmed by the smoke test: ibus-daemon starts the program and creates engines);
  4. on `CreateEngine("minuxkey")` serves a new engine object at
     `/org/freedesktop/IBus/Engine/<n>` and returns that path;
  5. removes an engine object when the daemon calls `Destroy` on it
     (`org.freedesktop.IBus.Service`; the smoke test destroys its input context and checks the
     logs stay free of errors);
  6. exits when the bus connection closes (ibus restart or log-out).
- One engine object per input context, so each text field has its own `Session` (spec edge
  case "several windows and fields"); the on/off mode and settings are shared by all engines in
  the process.

## R4. Finding the IBus bus address

Same algorithm as `ibus_get_address()` (`src/ibusshare.c`):

1. `IBUS_ADDRESS` if set.
2. Otherwise the file `$XDG_CONFIG_HOME/ibus/bus/<machine-id>-<host>-<display>` (or
   `IBUS_ADDRESS_FILE` if set):
   - machine id from `/var/lib/dbus/machine-id`, else `/etc/machine-id`;
   - Wayland (`WAYLAND_DISPLAY` set): host `unix`, display = the whole `WAYLAND_DISPLAY`
     (e.g. `wayland-0`);
   - X11: `DISPLAY` = `host:N.screen` → host (empty → `unix`) and `N` (default `0`);
   - the file has `IBUS_ADDRESS=…` and `IBUS_DAEMON_PID=…` lines.
3. Fails with a clear error (stderr) if nothing is found.

The path building and file parsing are pure functions (`bus_address` module, unit-tested on
every OS); only reading the env and files happens in `main`.

## R5. Key events and modifiers

- `ProcessKeyEvent(keyval u, keycode u, state u) -> b`. `keyval` is an X keysym that already
  reflects Shift and Caps Lock (`a` vs `A`), so the case rules (001) come for free.
- Masks (`ibustypes.h`): Shift `1<<0`, Lock `1<<1`, Control `1<<2`, Mod1/Alt `1<<3`, Mod4
  `1<<6`, Super `1<<26`, Hyper `1<<27`, Meta `1<<28`, Release `1<<30`.
- **Modifier state is the state *before* the event** (X11 convention): pressing Shift while
  Control is held arrives as `keyval=Shift_L, state=Control`. The adapter computes the state
  *after* the event (set the key's own bit on press, clear it on release) before calling
  `ToggleDetector::modifiers_changed`. "Other" = Alt, Super, Hyper, Meta or Mod4.
- Time for the toggle's 0.6 s limit: a monotonic `Instant` taken when the event arrives (IBus
  key events carry no timestamp).
- Returning `false` lets the app handle the key; `true` consumes it.

## R6. Preedit and commit

- Word in progress: `UpdatePreeditText(text, cursor_pos = char count, visible = true,
  mode = 1 /* PREEDIT_COMMIT */)` with an underline attribute (`type 1 = UNDERLINE`,
  `value 1 = SINGLE`) over the whole text.
- Word end: `UpdatePreeditText("", 0, false, 0)` to hide it, then `CommitText(text)`.
- **COMMIT mode, decided during implementation (2026-12-05)**. The plan was CLEAR mode, with
  MinuxKey committing the word itself on `FocusOut`/`Reset`/`Disable` so the restore check (004)
  always runs. The container test against a real ibus-daemon (`scripts/linux/ibus-smoke-test.sh`)
  showed that this **loses the word on focus loss**: IBus drops text an engine sends once the
  field has lost focus. IBus's source (`bus/inputcontext.c`, `client/gtk2/ibusimcontext.c`)
  shows the intended way: in `PREEDIT_COMMIT` mode the daemon (or the GTK client) commits the
  shown preedit itself on focus-out and before `Reset`. So:
  - the preedit is sent with `PREEDIT_COMMIT`;
  - on `FocusOut`, `Reset` and `Disable` MinuxKey only forgets the word (`Session::cancel`):
    committing it as well would type it twice;
  - **consequence**: a word ended by a click or a focus change is committed as shown, without
    the restore check. A word ended by a key (Space, punctuation, Ctrl+…, the toggle) still gets
    it. Documented in docs/linux/README.md "Known differences"; FR-005 notes it.
- A key that ends a word and is passed through: emit `CommitText` *before* returning `false`.
  zbus sends signals emitted inside a method before the method's reply on the same connection,
  so the app gets the text before it handles the key. The smoke test confirms the commit arrives
  (Ctrl+S case); the order as seen by a real app is **verified** on device (gedit, Firefox, a
  terminal). *Device test 2026-12-07 (Ubuntu 26.04, Text Editor): `vieet` then Ctrl+S puts
  `vieet` in the document before the Save dialog. Firefox and a terminal not yet checked.*
- Apps without preedit support (`SetCapabilities` without `PREEDIT_TEXT`, bit 0): IBus shows the
  preedit in its own popup; typing still works. Documented in the checklist.

## R7. Password and PIN fields

- The daemon writes the engine property `ContentType (uu)` = (purpose, hints). Purpose `8` =
  PASSWORD, `9` = PIN (`ibustypes.h`).
- In those fields MinuxKey commits any word left over, then returns `false` for every key and
  shows no preedit (FR-011). Unknown purposes count as free form.
- Most GTK and Qt password fields also disable input methods themselves; this is a second
  guard.

## R8. Mode indicator and menu (properties)

- GNOME Shell sets the panel label from a property with key **`InputMode`**, using its
  `symbol` (1–2 grapheme clusters): MinuxKey publishes `InputMode` with symbol `VI` or `EN`.
  Without it, GNOME shows the component's `<symbol>` (`VI`) — not a mode.
- GNOME builds menu items for property types NORMAL (0), TOGGLE (1), RADIO (2), MENU (3) and
  SEPARATOR (4), and calls `PropertyActivate(key, state)` when one is used.
- MinuxKey's menu (data-model.md "Properties"): `InputMode` (NORMAL; activating it toggles
  VI/EN), a separator, RADIO items `method.telex` / `method.vni`, a separator, RADIO items
  `tone.new` / `tone.old`, a separator, NORMAL `about`. Flat rather than sub-menus: fewer
  clicks and simpler to test.
- **About** has no window on Linux (no GUI toolkit dependency): its menu label shows
  `about::title()`, and activating it shows `about::details()` as a desktop notification
  (`org.freedesktop.Notifications.Notify` on the session bus, sent with `zbus` from a short-lived
  thread). *Changed in the device test (2026-12-07):* the first design put the text in the item's
  tooltip, but GNOME Shell's input menu shows no tooltips, so the text was never visible.
- Sent with `RegisterProperties` on `FocusIn` and `Enable` (the indicator belongs to the focused
  engine), and `UpdateProperty` for each changed property after a toggle or a menu choice.

## R9. Wire format of IBus objects

Every IBus object is a struct `(s type_name, a{sv} attachments, …fields)`, and nested objects
are wrapped in `v` (`ibusserializable.c`). MinuxKey always sends empty attachments.

| Object | Layout |
|---|---|
| IBusText | `("IBusText", a{sv}, s text, v attrs)` — `attrs` is always present (IBusAttrList) |
| IBusAttrList | `("IBusAttrList", a{sv}, av attributes)` |
| IBusAttribute | `("IBusAttribute", a{sv}, u type, u value, u start, u end)` (char indices) |
| IBusProperty | `("IBusProperty", a{sv}, s key, u type, v label, s icon, v tooltip, b sensitive, b visible, u state, v sub_props, v symbol)` — `symbol` is last |
| IBusPropList | `("IBusPropList", a{sv}, av properties)` |

The `wire` module builds these as `zvariant` structures; its tests compare the D-Bus signature
of each (`(sa{sv}sv)`, …) and the field values.

## R10. Settings storage

- **Decision**: a small text file, `$XDG_CONFIG_HOME/minuxkey/settings`
  (`~/.config/minuxkey/settings`), `key=value` lines: `enabled`, `method`, `tone_style`
  (contracts/settings-file.md). Same value names as macOS and Windows.
- **Rationale**: no schema to install (GSettings needs a compiled schema in a system folder),
  no new dependency (our own ~30-line parser), per user, easy to inspect and delete.
- **Writes off the key path** (constitution VI): the engine sends the new settings over a
  channel to a writer thread, which writes a temp file and renames it (atomic). Reads happen
  once at start.
- **Alternatives**: GSettings/dconf (schema install, GIO dependency); TOML via `serde` + `toml`
  (two dependencies for three values).

## R11. Developer install

- ibus-daemon reads component files only from `/usr/share/ibus/component/` (and
  `IBUS_COMPONENT_PATH`, which would have to be set for the daemon GNOME starts), so the
  developer install needs `sudo` once:
  - `/usr/local/lib/minuxkey/ibus-engine-minuxkey` (the program);
  - `/usr/share/ibus/component/minuxkey.xml` (generated with the program's path and version).
- Then `ibus write-cache` and `ibus restart`; the user adds **Vietnamese → MinuxKey** in
  Settings → Keyboard (the script prints how; it doesn't change the user's input sources).
- `--uninstall` removes both files and restarts IBus; settings are kept unless `--purge`.
- Script: `scripts/linux/dev-install.sh` (bash, `set -euo pipefail`), like
  `scripts/windows/dev-install.ps1`. Prerequisites: Rust (rustup), IBus (preinstalled on Ubuntu
  GNOME). No `-dev` packages are needed (R1).

## R12. CI

- The existing Linux `lint`, `test` and `msrv` jobs already build and test every workspace crate
  on x86_64, including the new one.
- **Add** a `linux-arm64` job (`ubuntu-24.04-arm`): `cargo build -p minuxkey-linux --release` and
  `cargo test -p minuxkey-linux` (FR-001 aarch64, FR-016), listed in the final gate's `needs`.

## R14. Automated end-to-end test (added during implementation)

- `scripts/linux/ibus-smoke-test.sh` starts a private ibus-daemon (own D-Bus session, temporary
  `HOME`, `IBUS_COMPONENT_PATH`) and runs `ibus-smoke-test.py`, which plays the app through
  IBus's own client library: Telex, restore, Backspace, uppercase, Ctrl+S, the toggle and
  indicator, VNI and old style from the menu, focus loss, reset, a password field, and the
  settings file.
- CI job `linux-ibus` (Ubuntu 24.04, IBus 1.5.29) runs it on every PR; locally it runs in an
  `ubuntu:24.04` container. It replaces most of what the manual checklist would otherwise have
  to cover; the checklist keeps what needs real apps and a desktop.
- It found two bugs before any device test: the lost word on focus loss (R6) and
  `FocusId`/`ActiveSurroundingText` typed `(b)` instead of `b` (ibus-daemon logged
  `g_variant_get_boolean` assertions).

## R13. Scope check

Expected ~14 tasks (plan "Task outline"), within the constitution's ~15. If it grows, the menu
(US3: Telex/VNI and tone style) moves to its own feature, keeping typing, on/off and the
developer install in 014 (spec "Assumptions").
