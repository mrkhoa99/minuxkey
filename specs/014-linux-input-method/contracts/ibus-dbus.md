# Contract: MinuxKey ↔ IBus (D-Bus)

What `ibus-engine-minuxkey` exports on the IBus bus and what it sends. Source of truth: IBus
`src/ibusengine.c`, `ibusfactory.c`, `ibusshare.h` (research R3, R9). Behavior per method:
data-model.md.

## Process

- Started by ibus-daemon as `ibus-engine-minuxkey --ibus` (component file, contracts/dev-install.md).
- `--version` prints `about::title()`; any other use prints usage to stderr and exits 2.
- Connects to the address from research R4; exits non-zero with a short error message (no
  typed text, ever) if it can't.
- **Log** (`log` module): each line goes to stderr and to the systemd journal (native socket
  `/run/systemd/journal/socket`, `SYSLOG_IDENTIFIER=minuxkey`), because ibus-daemon sends an
  engine's stderr to `/dev/null` unless it runs with `--verbose`. Errors (priority 3, stderr
  prefix `minuxkey: error:`); start with version and pid, and exit with the reason (priority 6). A
  panic logs only its file and line. Read with `journalctl -b -t minuxkey`.
- **Trace**: when `trace` exists next to the settings file at start, each engine also logs
  `created`, `focus in (purpose n)`, `focus out`, `reset`, `enable`, `disable`, `content type`,
  `destroyed`, and how the first key after a focus-in or content-type change was handled (not
  which key). Off by default.
- Bus name: `org.freedesktop.IBus.MinuxKey`, requested after the factory is served.

## Factory — `/org/freedesktop/IBus/Factory`, interface `org.freedesktop.IBus.Factory`

| Method | In | Out |
|---|---|---|
| `CreateEngine` | `s name` | `o path` — `/org/freedesktop/IBus/Engine/<n>`, `n` = 1, 2, … |

Any name other than `minuxkey` → D-Bus error `org.freedesktop.DBus.Error.Failed`.

## Engine — `/org/freedesktop/IBus/Engine/<n>`

### Interface `org.freedesktop.IBus.Engine`

Methods (all implemented; the ones MinuxKey doesn't need do nothing):

| Method | Signature |
|---|---|
| `ProcessKeyEvent` | `(u keyval, u keycode, u state) → b` |
| `SetCursorLocation` | `(i x, i y, i w, i h)` |
| `ProcessHandWritingEvent` | `(ad coordinates)` |
| `CancelHandWriting` | `(u n_strokes)` |
| `SetCapabilities` | `(u caps)` |
| `PropertyActivate` | `(s name, u state)` |
| `PropertyShow`, `PropertyHide` | `(s name)` |
| `CandidateClicked` | `(u index, u button, u state)` |
| `FocusIn`, `FocusOut`, `Reset`, `Enable`, `Disable`, `PageUp`, `PageDown`, `CursorUp`, `CursorDown` | `()` |
| `FocusInId` | `(s object_path, s client)` |
| `FocusOutId` | `(s object_path)` |
| `SetSurroundingText` | `(v text, u cursor_pos, u anchor_pos)` |
| `PanelExtensionReceived` | `(v event)` |
| `PanelExtensionRegisterKeys` | `(v data)` |

Properties:

| Property | Type | Access | Use |
|---|---|---|---|
| `ContentType` | `(uu)` purpose, hints | write (readwrite in zbus) | password/PIN detection (R7) |
| `FocusId` | `b` | read | `false` |
| `ActiveSurroundingText` | `b` | read | `false` |

Signals MinuxKey emits:

| Signal | Signature | When |
|---|---|---|
| `UpdatePreeditText` | `(v text, u cursor_pos, b visible, u mode)` | word shown / hidden; `mode` always `1` (COMMIT: IBus commits the shown word on focus loss and reset, research R6) |
| `CommitText` | `(v text)` | word committed |
| `RegisterProperties` | `(v props)` | `FocusIn`, `Enable` |
| `UpdateProperty` | `(v prop)` | mode or setting changed |

Never emitted: `ForwardKeyEvent`, lookup-table and auxiliary-text signals.

### Interface `org.freedesktop.IBus.Service`

| Method | Effect |
|---|---|
| `Destroy` `()` | commit nothing, drop the engine's state, remove the object |

## About notification (session bus)

Choosing the menu's About item calls, on the user's session bus:

| Destination | Path | Method | Arguments |
|---|---|---|---|
| `org.freedesktop.Notifications` | `/org/freedesktop/Notifications` | `Notify` `(susssasa{sv}i)` | `"MinuxKey"`, `0`, `"input-keyboard"`, `about::title()`, `about::details()`, `[]`, `{}`, `-1` |

This is MinuxKey's only call outside IBus's bus. It carries no typed text. If it fails, one line
is logged.

## Values

| Name | Value |
|---|---|
| `SHIFT` / `LOCK` / `CONTROL` / `MOD1` (Alt) / `MOD4` | `1<<0` / `1<<1` / `1<<2` / `1<<3` / `1<<6` |
| `SUPER` / `HYPER` / `META` / `RELEASE` | `1<<26` / `1<<27` / `1<<28` / `1<<30` |
| Input purpose PASSWORD / PIN | `8` / `9` |
| Attribute UNDERLINE type / SINGLE value | `1` / `1` |
| Prop type NORMAL / TOGGLE / RADIO / MENU / SEPARATOR | `0` / `1` / `2` / `3` / `4` |
| Prop state UNCHECKED / CHECKED | `0` / `1` |
| Preedit mode CLEAR / COMMIT | `0` / `1` |
| Keysyms: `BackSpace` / `Shift_L` / `Shift_R` / `Control_L` / `Control_R` | `0xff08` / `0xffe1` / `0xffe2` / `0xffe3` / `0xffe4` |

## Serialized objects

Layouts in research R9. Examples (GVariant text form):

```text
IBusText "việt", underlined:
("IBusText", {}, "việt", <("IBusAttrList", {}, [<("IBusAttribute", {}, 1, 1, 0, 4)>])>)

IBusProperty InputMode, Vietnamese on:
("IBusProperty", {}, "InputMode", 0, <IBusText "Vietnamese (VI)">, "", <IBusText "">,
 true, true, 0, <("IBusPropList", {}, [])>, <IBusText "VI">)
```

The `wire` tests assert these signatures: IBusText `(sa{sv}sv)`, IBusAttribute
`(sa{sv}uuuu)`, IBusAttrList and IBusPropList `(sa{sv}av)`, IBusProperty
`(sa{sv}suvsvbbuvv)`.
