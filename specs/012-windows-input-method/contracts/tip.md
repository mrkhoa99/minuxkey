# Contract: what Windows sees (the TSF text input processor)

## Identity (fixed forever, never reused)

The GUIDs are generated once during implementation and recorded here and in
`src/tsf/mod.rs`. Changing one would orphan existing installs.

| Item | Value |
|---|---|
| CLSID (COM class of the TIP) | `{…}` generated at implementation (T: "GUIDs") |
| Profile GUID | `{…}` generated |
| Display-attribute GUID (underline) | `{…}` generated |
| Global compartment GUIDs | three, generated: on/off, method, tone |
| Language | `0x042A` Vietnamese (Vietnam) |
| Profile description | `MinuxKey` |
| DLL file name | `minuxkey.dll` |

## DLL exports

| Export | Contract |
|---|---|
| `DllGetClassObject` | Returns the class factory for the CLSID; `CLASS_E_CLASSNOTAVAILABLE` otherwise. |
| `DllCanUnloadNow` | `S_OK` when no objects or locks are alive. |
| `DllRegisterServer` | Registers the COM class (its own path, `Apartment`), the profile (enabled), and the categories (data-model.md). Idempotent. Returns a failing `HRESULT` without leaving half the registration behind. |
| `DllUnregisterServer` | Removes the categories, the profile and the COM class. Succeeds if they're already gone. |

## Behavior (spec FRs)

| Situation | MinuxKey does |
|---|---|
| Activated in an app (`ActivateEx`) | Advises the key, thread-manager, text-edit and compartment sinks. Adds the input-mode item. Loads settings: the compartments, or the registry on first use. |
| Deactivated | Commits any word. Removes the item and all sinks. Drops the session. |
| Key down, MinuxKey on | `keymap::classify`, then `Session::handle`. Applies the actions in one edit session. `pfEaten = consumed`. |
| Key down, MinuxKey off | Not eaten, except Ctrl/Shift tracking for the toggle. |
| Ctrl+Shift tap | Commits the word. Flips on/off in the global compartment. Writes `Enabled`. Updates the icon. |
| Focus moves (`OnSetFocus`) or the selection leaves the composition | `Session::commit`, applied. |
| App ends the composition | `Session::cancel`. |
| Password field | Windows doesn't activate input methods there; MinuxKey does nothing special. |

## Input indicator item (`GUID_LBI_INPUTMODE`)

- **Icon**: **VI** when on, **EN** when off.
- **Tooltip**: "MinuxKey: Vietnamese (Telex)", "MinuxKey: English", and so on.
- **Click**: toggles.
- **Menu**:
  - `Turn Vietnamese Off` / `Turn Vietnamese On`;
  - separator;
  - `Telex` ● / `VNI`;
  - separator;
  - `Tone style: new (hoà)` ● / `Tone style: old (hòa)`;
  - separator;
  - `MinuxKey X.Y.Z` (disabled).
- **Choosing a menu item**: sets the global compartment (all apps follow from the next word),
  then writes the registry value (a failure is ignored, R8).

## Never

- **Network**: no network calls.
- **Logging**: no logging of keys or text.
- **Storage**: nothing written besides the three settings values.
- **Blocking**: no blocking calls in the key path.
