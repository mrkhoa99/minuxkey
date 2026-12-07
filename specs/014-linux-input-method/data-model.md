# Data Model: Linux Input Method (IBus)

No Vietnamese data here: the engine (`minuxkey-core`) and the shared adapter logic
(`minuxkey-frontend`) are reused unchanged. This file lists what the Linux crate adds.

## Settings (per Linux user)

| Field | Values | Default | Stored as |
|---|---|---|---|
| enabled | on / off | on | `enabled=true` / `enabled=false` |
| method | Telex / VNI | Telex | `method=telex` / `method=vni` (`settings::method_name`) |
| tone style | new / old | new | `tone_style=new` / `tone_style=old` (`settings::tone_style_name`) |

- File and format: contracts/settings-file.md. Never contains typed text (FR-012).
- Missing file, missing line or unknown value → that field's default (same rule as macOS and
  Windows, `Settings::from_saved`).
- Loaded once when the program starts; saved (by the writer thread) after every change.

## Shared state (one per engine process)

```text
Shared { enabled: bool, settings: Settings }      behind Arc<Mutex<…>>, locked only briefly
SettingsWriter                                     channel sender to the writer thread
```

All engine objects read it on each key, so a toggle or menu choice in one app reaches every
other app at its next key (FR-009, FR-010).

## Engine (one per IBus input context, i.e. per text field)

```text
Engine {
  session: Session,                 // minuxkey-frontend: the word in progress
  toggle: ToggleDetector,           // minuxkey-frontend: Ctrl+Shift
  modifiers: Modifiers,             // held modifiers after the last event (R5)
  preedit_shown: bool,              // a preedit is visible and must be hidden on commit
  purpose: u32,                     // ContentType purpose (R7)
  shared: Arc<Mutex<Shared>>, writer: SettingsWriter,
}
```

### Key handling (`ProcessKeyEvent`)

| # | Event | Action | Returns |
|---|---|---|---|
| 1 | Control or Shift press/release | update `modifiers`; if `toggle.modifiers_changed(…)` fires → `session.handle(Toggle)`, apply, flip `enabled`, save, `UpdateProperty(InputMode)` | `false` |
| 2 | other modifier press/release (Alt, Super, …) | update `modifiers`, `toggle.modifiers_changed(…)` (cancels it); Caps Lock: `toggle.cancel()` | `false` |
| 3 | any other release | nothing | `false` |
| 4 | press in a password/PIN field | `toggle.cancel()`; commit a leftover word | `false` |
| 5 | any other press | `toggle.cancel()`; `keymap::key_input(keyval, state)` → `session.handle(key, enabled, config)`; apply actions | `response.consumed` |

`keymap::key_input` (pure):

| keyval / state | `KeyInput` |
|---|---|
| `a–z`, `A–Z`, `0–9` with no Control/Alt/Super/Hyper/Meta | `Char(c)` |
| keypad `KP_0`–`KP_9` (Num Lock on), same condition | `Char('0'…'9')` (VNI from the keypad, as on macOS and Windows) |
| `BackSpace` (0xff08) with no modifiers except Shift/Lock | `Backspace` |
| anything else | `Other` |

### Applying `ClientAction`s

| Action | Signals |
|---|---|
| `SetMarked(s)`, `s` not empty | `UpdatePreeditText(IBusText(s, underline 0..len), len, true, 1 /* COMMIT */)`; `preedit_shown = true` |
| `SetMarked("")` | `UpdatePreeditText("", 0, false, 1)`; `preedit_shown = false` |
| `Insert(s)` | if `preedit_shown`: hide it first; then `CommitText(IBusText(s))` |

`len` counts `char`s (Unicode scalar values), as IBus attribute indices do.

### Other engine methods

| Method | Behavior |
|---|---|
| `FocusIn`, `Enable` | `RegisterProperties(menu)` |
| `FocusOut`, `Reset`, `Disable` | IBus already committed the shown word (COMMIT mode, research R6): `session.cancel()`, `toggle.cancel()`, `preedit_shown = false`; nothing sent |
| `PropertyActivate(key, state)` | `props::activate` → change → commit word, update `Shared`, save, `UpdateProperty` for changed items; About → notification |
| `ContentType` (write) | store `purpose`; if password/PIN, commit the word |
| `SetCapabilities`, `SetCursorLocation`, `SetSurroundingText`, `PageUp`, `PageDown`, `CursorUp`, `CursorDown`, `CandidateClicked`, `PropertyShow`, `PropertyHide`, `FocusInId`, `FocusOutId` | accepted and ignored (so the daemon gets no "unknown method" errors) |
| `Destroy` (`org.freedesktop.IBus.Service`) | remove this engine object |

## Properties (the menu, `props` module, pure)

| Key | Type | Label | State | Symbol |
|---|---|---|---|---|
| `InputMode` | NORMAL (0) | "Vietnamese (VI)" / "English (EN)" | — | `VI` / `EN` |
| `sep.1` | SEPARATOR (4) | | | |
| `method.telex` | RADIO (2) | "Telex" | CHECKED (1) if Telex | |
| `method.vni` | RADIO (2) | "VNI" | CHECKED if VNI | |
| `sep.2` | SEPARATOR | | | |
| `tone.new` | RADIO | "New style (hoà)" | CHECKED if new | |
| `tone.old` | RADIO | "Old style (hòa)" | CHECKED if old | |
| `sep.3` | SEPARATOR | | | |
| `about` | NORMAL | `about::title()` | — | — (activating it shows `about::details()` as a notification) |

`props::activate(key, state, current) -> Option<Change>`:

- `InputMode` → `Change::Toggle`;
- `method.*` / `tone.*` with state CHECKED → `Change::Settings(new)`, or `None` if unchanged;
- `about` → `Change::About` (the engine shows the About notification);
- a RADIO item with state UNCHECKED (GNOME also reports the one being unchecked), or an unknown
  key → `None`.

## Bus address (`bus_address` module, pure)

```text
socket_path(config_dir, machine_id, wayland_display, display) -> PathBuf
parse_address_file(text) -> Option<(address, pid)>
```

Rules in research R4.
