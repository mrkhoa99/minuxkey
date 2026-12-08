# Contract: Linux settings file

- **Path**: `$XDG_CONFIG_HOME/minuxkey/settings`, or `~/.config/minuxkey/settings` when
  `XDG_CONFIG_HOME` is unset or not absolute. The folder is created on first save (mode 0700).
- **Format**: UTF-8 text, one `key=value` per line, no quoting. Lines starting with `#` and blank
  lines are ignored; spaces around `key` and `value` are trimmed.

```text
# MinuxKey settings (typed text is never stored here)
enabled=true
method=telex
tone_style=new
restore=on
placement=free
split_tone=first
```

| Key | Values | Default |
|---|---|---|
| `enabled` | `true`, `false` | `true` |
| `method` | `telex`, `vni` | `telex` |
| `tone_style` | `new`, `old` | `new` |
| `restore` (020) | `on`, `off` | `on` |
| `placement` (020) | `free`, `strict` | `free` |
| `split_tone` (020) | `first`, `last`, `plain` | `first` |

- **Reading**: unknown keys, unknown values, duplicate keys (last wins) and a missing or
  unreadable file never fail; they fall back to the defaults above.
- **Writing**: the whole file, written to `settings.tmp` in the same folder and renamed over
  `settings`, by the writer thread, never from the key handler. A failed write is reported once
  on stderr (without values) and typing continues.
- **Removal**: deleting the file (or `dev-install.sh --uninstall --purge`) restores the defaults.
- These are the only things MinuxKey ever writes to disk (FR-012).
