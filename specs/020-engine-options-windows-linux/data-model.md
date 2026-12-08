# Data Model: Engine Options on Windows and Linux

The options and their names are 016's (`specs/016-engine-options/data-model.md`):

| Option | Values (saved name) | Default |
|---|---|---|
| Restore English words | `on`, `off` | `on` |
| Mark placement | `free`, `strict` | `free` |
| Split-vowel tone target | `first`, `last`, `plain` | `first` |

## Windows

### Registry, `HKCU\Software\MinuxKey`

| Value | Type | Contents | Since |
|---|---|---|---|
| `Enabled` | `REG_DWORD` | 1 on, 0 off | 012 |
| `InputMethod` | `REG_SZ` | `telex`/`vni` | 012 |
| `ToneStyle` | `REG_SZ` | `new`/`old` | 012 |
| `Restore` | `REG_SZ` | `on`/`off` | **020** |
| `MarkPlacement` | `REG_SZ` | `free`/`strict` | **020** |
| `SplitTone` | `REG_SZ` | `first`/`last`/`plain` | **020** |

### Global compartments (numbers; `0` = unset → read the registry)

| Compartment | Numbers | Since |
|---|---|---|
| `GUID_COMPARTMENT_ENABLED` | 1 on, 2 off | 012 |
| `GUID_COMPARTMENT_METHOD` | 1 Telex, 2 VNI | 012 |
| `GUID_COMPARTMENT_TONE` | 1 new, 2 old | 012 |
| `GUID_COMPARTMENT_RESTORE` `fb92e021-b15f-4833-a84a-cc421c0ee8e1` | 1 on, 2 off | **020** |
| `GUID_COMPARTMENT_PLACEMENT` `7c753c31-e680-4901-8d42-54c565386cdb` | 1 free, 2 strict | **020** |
| `GUID_COMPARTMENT_SPLIT_TONE` `52aa7e8c-7612-4e00-9030-7972ba319a40` | 1 first, 2 last, 3 plain | **020** |

Load rule (as 012): a set compartment wins; the unset ones come from the registry and are then
published, so every app agrees.

## Linux settings file, `$XDG_CONFIG_HOME/minuxkey/settings`

```text
# MinuxKey settings (typed text is never stored here)
enabled=true
method=telex
tone_style=new
restore=on
placement=free
split_tone=first
```

The last three lines are new (020). Missing → default; unknown value → that option's default;
unknown keys ignored; last occurrence wins (014 contract unchanged).
