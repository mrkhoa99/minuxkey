# Data model: Windows input method (012)

## Settings (shared, `minuxkey-frontend`)

| Field | Values | Default | Stored as (Windows) | Stored as (macOS, unchanged) |
|---|---|---|---|---|
| on/off | on, off | on | `HKCU\Software\MinuxKey\Enabled` DWORD 1/0 | 005's mode key |
| input method | Telex, VNI | Telex | `…\InputMethod` REG_SZ `telex`/`vni` | `inputMethod` |
| tone style | new, old | new | `…\ToneStyle` REG_SZ `new`/`old` | `toneStyle` |

- **Reading**: `Settings::from_saved(Option<&str>, Option<&str>)`, unchanged from 010. A
  missing or unknown value gives that field's default. A missing `Enabled` means on.
- **Across processes**: three TSF global compartments carry the same values while Windows runs:
  - `on/off`: 1 = on, 2 = off;
  - `method`: 1 = Telex, 2 = VNI;
  - `tone`: 1 = new, 2 = old.

  The value 0 means the compartment was never set (read the registry instead), so no setting
  uses it (R8).
- **Never stored**: typed text, words in progress, key history.

## KeyInput (shared) and the Windows classification

`KeyInput` (moved from macOS, unchanged): `Char(char)`, `Backspace`, `Toggle`, `Other`.

Windows `keymap::classify(vk, typed: Option<char>, mods)`, where `typed` is the character the
key produces on the current layout with Shift and Caps Lock applied:

| Input | Modifiers | → KeyInput |
|---|---|---|
| `typed` is an ASCII letter or digit | none of Ctrl, Alt, Win | `Char(typed)` |
| `VK_BACK` | none | `Backspace` |
| anything else (Space, punctuation, Enter, Tab, Esc, arrows, F-keys, AltGr, any key with Ctrl, Alt or Win) | any | `Other` |

`Toggle` never comes from `classify`. It comes from the shared `ToggleDetector`, fed with
modifier key-down and key-up events and the event time in seconds.

## Session (shared): what the Windows adapter does with each `ClientAction`

| ClientAction | TSF effect (inside one edit session) |
|---|---|
| `SetMarked(s)`, s ≠ "" | Start a composition at the selection if there is none; set its range to `s`; apply the underline attribute. |
| `SetMarked("")` | Clear the composition range's text and end the composition. |
| `Insert(s)` | Set the composition (or the selection) to `s`, without the attribute; end the composition; caret after it. |

`Response.consumed` maps to `*pfEaten`. `Response.toggled` flips the on/off compartment.

## Composition lifecycle (one per text field)

```text
(no word) --letter--> composing --letter/Backspace--> composing
composing --word end (Other, Toggle, focus change, click outside)--> commit → (no word)
composing --app ends composition (OnCompositionTerminated)--> reset session → (no word)
```

## Keyboard registration (created by `DllRegisterServer`, removed by `DllUnregisterServer`)

| Item | Value |
|---|---|
| CLSID | one fixed GUID for MinuxKey's TIP (contracts/tip.md) |
| `InprocServer32` | full DLL path, `ThreadingModel=Apartment`. In the 64-bit view for x64/ARM64 DLLs, the 32-bit view for x86. |
| Profile | language `0x042A` (Vietnamese), profile GUID (fixed), description "MinuxKey", icon = DLL path + index 0, the bamboo leaf (as on macOS: no letters in the keyboard lists) |
| Categories | `GUID_TFCAT_TIP_KEYBOARD`, `…DISPLAYATTRIBUTEPROVIDER`, `…TIPCAP_IMMERSIVESUPPORT`, `…TIPCAP_SYSTRAYSUPPORT`, `…TIPCAP_UIELEMENTENABLED` |

## Installer (013)

| Item | Value |
|---|---|
| File | `MinuxKey-<version>-setup.exe` (+ `.sha256`, attestation) |
| Install location | `C:\Program Files\MinuxKey\` (`x64\`, `arm64\`, `x86\` as needed) |
| Program entry | "MinuxKey" in Settings → Apps, fixed `AppId` |
| Left on uninstall | `HKCU\Software\MinuxKey` (settings only), documented |
