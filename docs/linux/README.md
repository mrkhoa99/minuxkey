# MinuxKey on Linux (IBus)

MinuxKey runs as an **IBus** input method on Linux, in X11 and Wayland sessions, on x86_64 and
ARM64 (spec [014](../../specs/014-linux-input-method/spec.md)). It types through the same engine as
macOS and Windows. Tested on Ubuntu 26.04 (GNOME, Wayland); the automated test also runs against
the IBus of Ubuntu 22.04 and 24.04. Other desktops that use IBus should work too.

A `.deb` package (Ubuntu, Debian, Mint) comes with roadmap item 015. Until then, install from source.

## Install from source

Prerequisites (Ubuntu 24.04 shown):

```sh
sudo apt install build-essential git ibus    # ibus is already there on Ubuntu's GNOME desktop
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust, from https://rustup.rs
```

Then, as your normal user (the script asks for `sudo` itself):

```sh
git clone https://github.com/mrkhoa99/minuxkey && cd minuxkey
scripts/linux/dev-install.sh
```

The script builds MinuxKey, copies the program to `/usr/local/lib/minuxkey/` and IBus's
component file to `/usr/share/ibus/component/minuxkey.xml` (IBus reads its list of input methods
only from there), and restarts IBus.

Then add it: **Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey** (if it isn't listed
yet, log out and back in), and pick it with **Super+Space** or the indicator in the top bar.

Running the script again installs the new build; settings are kept.

## Use

- **Typing**: Telex by default. The word in progress is underlined until it ends (Space,
  punctuation, Enter). Until then it isn't in the field yet, so **search boxes and suggestion
  lists** (the Activities search, Settings, a browser's address bar) update only when the word
  ends; with **EN** they update with every letter. This is the same on macOS and Windows, and in
  other IBus input methods' default mode. Typing without the underline is roadmap 017.
- **On/off**: press and release **Ctrl+Shift** together, with no other key. The top bar shows
  **VI** or **EN**. You can also choose *Vietnamese (VI)* / *English (EN)* in the indicator's
  menu.
- **Settings**: the indicator's menu has **Telex** / **VNI** and **New style (hoà)** /
  **Old style (hòa)**. They apply from the next word, in every app, and are remembered.
- **About**: the last menu item, *MinuxKey 0.x.y*, shows the version, author, license and
  project link in a notification.

Settings live in `~/.config/minuxkey/settings` (three lines: `enabled`, `method`, `tone_style`).
Delete the file to go back to the defaults.

## Uninstall

```sh
scripts/linux/dev-install.sh --uninstall           # keeps your settings
scripts/linux/dev-install.sh --uninstall --purge   # also deletes ~/.config/minuxkey
```

Then remove MinuxKey from Settings → Keyboard if it is still listed.

## Privacy

MinuxKey never logs, stores or sends what you type and never connects to the network. It talks
only to IBus, over a local socket, and to the desktop's notification service when you choose
About. In fields that apps mark as password or PIN, MinuxKey passes
every key through unchanged.

## Known differences from macOS and Windows

- **Clicking away from a word in progress** commits it **as shown**, without the English-word
  check (004): IBus commits the underlined word itself when a field loses focus or is reset, and
  drops any text an input method sends after that (spec FR-005, research R6). Ending a word with
  a key (Space, punctuation, Enter, Ctrl+…, Ctrl+Shift) still runs the check.
- **Apps without IBus preedit support** (some X11 apps, some terminals) show the word in IBus's
  own small popup instead of underlined in place; the text is the same.
- **Ctrl+Shift conflicts**: GNOME doesn't use Ctrl+Shift, but some apps and desktops do. If
  Ctrl+Shift does something else, use the menu instead; a configurable shortcut is roadmap 016.

## Troubleshooting

- **MinuxKey isn't in Add Input Source**: log out and back in (or `ibus restart`). Check that
  `/usr/share/ibus/component/minuxkey.xml` exists and `ibus list-engine | grep -i minuxkey` shows
  it.
- **Nothing happens when typing**: make sure IBus is the input method framework (`im-config` on
  Ubuntu, "IBus"), and that MinuxKey is selected (top bar shows VI or EN).
- **Typing stops working** (the VI menu has no Telex/VNI or About items): seen in the device
  test after the screen blanked and locked by itself (not after Super+L); being investigated.
  Before fixing it, run `pgrep -af minuxkey; ibus engine` and `journalctl -b -t minuxkey` and
  report the output (it never contains typed text). Then switch to another input source and
  back, or run `ibus restart`.
- **Log**: MinuxKey writes short lines to the system journal: when it starts (version, process
  id), when it exits and why, and errors. Never typed text. Read them with
  `journalctl -b -t minuxkey`. (IBus discards an input method's own error output, so the journal
  is where they are.)
- **Trace** (for diagnosing): `touch ~/.config/minuxkey/trace` then `ibus restart` makes
  MinuxKey also log what IBus tells it: text fields created, focus in/out, enable/disable, the
  field's purpose (normal, password), and for the first key after each focus whether MinuxKey
  handled it or passed it through. Never which key, never text. Turn it off with
  `rm ~/.config/minuxkey/trace` and `ibus restart`.

## For developers

- Code: `crates/minuxkey-linux` (pure modules tested on every OS; the D-Bus part in `src/ibus/`).
- `cargo test -p minuxkey-linux` on Linux also tests the IBus wire format.
- `scripts/linux/ibus-smoke-test.sh target/debug/ibus-engine-minuxkey` types into the engine
  through a private ibus-daemon, without a desktop (needs `ibus python3-gi gir1.2-ibus-1.0 dbus`).
  CI runs it on every pull request (`linux (IBus)`). On a Mac, it runs in an `ubuntu:24.04`
  container.
- Manual checklist for real apps: [manual-test.md](manual-test.md).
