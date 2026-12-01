# Data Model: macOS Input Method

The core (`minuxkey-core`) is unchanged. Everything below lives in `crates/minuxkey-macos`.

## KeyInput (enum): pure, `session.rs`

What the adapter tells the session about one key press. Built from an `NSEvent` in `imk/event.rs`.

| Variant | Built when | Example |
|---|---|---|
| `Letter(char)` | ASCII letter typed, no ⌘/⌃/⌥ (⇧ and Caps Lock allowed; the char already has its case) | `a`, `D` |
| `Backspace` | keyCode 51 (Delete), no modifiers | |
| `Toggle` | ⌃⇧ pressed and released with no other key (`keymap::ToggleDetector`, from modifier-change events; R6) | |
| `Other` | everything else: space, digits, punctuation, Return, Tab, Escape, arrows, any key with ⌘/⌃/⌥ | `.`, `⌘S`, `é` (⌥e) |

## ClientAction (enum): pure

| Variant | Adapter does |
|---|---|
| `SetMarked(String)` | `setMarkedText` with the text (underlined); `""` clears it |
| `Insert(String)` | `insertText` (commits; replaces the marked text) |

## Response (struct): pure

| Field | Type | Meaning |
|---|---|---|
| `actions` | `Vec<ClientAction>` | applied in order |
| `consumed` | `bool` | `true`: the app never sees the key; `false`: the app handles it after the actions |
| `toggled` | `bool` | the mode must flip (the adapter selects the other input mode and saves it) |

## Session (struct): pure, one per input controller (= per text field client)

| Field | Type | Meaning |
|---|---|---|
| `engine` | `minuxkey_core::Engine` | the word in progress (default `Config`: restore on, FR-010) |

Methods: `handle(&mut self, key: KeyInput, enabled: bool) -> Response`, `commit(&mut self) -> Response`.

### Key-handling table (`handle`)

| `enabled` | `KeyInput` | Engine call | Actions | consumed | toggled |
|---|---|---|---|---|---|
| any | `Toggle` | `commit()` | `Insert(w)` if `w` ≠ "" | yes | **yes** |
| off | anything else | `commit()` | `Insert(w)` if a word was left in progress (turned off from the icon's menu), else none | no | no |
| on | `Letter(c)` | `process_key(c)` → `Composing` | `SetMarked(preedit)` | yes | no |
| on | `Backspace`, word in progress | `process_key(BACKSPACE)` → `Composing` | `SetMarked(preedit)` (may be `""`) | yes | no |
| on | `Backspace`, no word | `process_key(BACKSPACE)` → `WordEnded{"",_}` | — | no (app deletes) | no |
| on | `Other` | `commit()` | `Insert(w)` if `w` ≠ "" | no (app handles the key) | no |

`commit()` (focus loss, `deactivateServer`, mode change): `engine.commit()` → `Insert(w)` if non-empty.

Invariant (tested): for any letters-only word `w` followed by `Other`, the inserted text equals
`minuxkey_core::transform_text(w)`. The session adds no rule of its own (constitution I).

## Mode (global, `imk/mode.rs`)

| Item | Value |
|---|---|
| Stored in | `NSUserDefaults.standard`, key `vietnameseEnabled` (bool, default `true`) |
| Input mode id | `io.github.mrkhoa99.inputmethod.MinuxKey.Vietnamese` (one mode; shown as "MinuxKey") |
| Shown by | MinuxKey's own menu-bar icon (`imk/status.rs`): VI / EN |
| Changed by | ⌃⇧ alone (`ToggleDetector` → `Response.toggled`) or the status-icon menu item |
| Read by | every controller on each key (`enabled` argument) |

### State transitions

```text
          ⌃⇧ alone / status-icon menu item
Vietnamese ─────────────────────────────────────▶ English
    ▲          (commit word, save, refresh icon)     │
    └────────────────────────────────────────────────┘
startup: load the saved mode (FR-008, survives restarts)
turning off from the icon's menu: the next key commits any word left in progress
```

## Lifetimes (IMK)

| Event (IMK calls) | Controller does |
|---|---|
| `initWithServer:delegate:client:` | create its `Session` |
| `handleEvent:client:` | `KeyInput` → `Session::handle` → apply actions; toggle if asked |
| `commitComposition:` | `Session::commit` → apply |
| `deactivateServer:` | `Session::commit` → apply |
| `recognizedEvents:` | key presses and modifier changes (for ⌃⇧) |

**Changed during implementation**: the plan used two input modes (Vietnamese/English) with the
system's input-menu icon as the indicator, and ⌃⇧Space as the shortcut. Both failed on a real Mac
(research.md R5, R6), so the mode is now MinuxKey's own status icon and the shortcut is ⌃⇧ alone.
