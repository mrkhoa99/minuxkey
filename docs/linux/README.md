# MinuxKey on Linux (IBus)

MinuxKey runs as an **IBus** input method on Linux, in X11 and Wayland sessions, on x86_64 and
ARM64 (spec [014](../../specs/014-linux-input-method/spec.md)). It types through the same engine as
macOS and Windows. Tested on Ubuntu 26.04 (GNOME, Wayland); the automated tests also run against
the IBus of Ubuntu 22.04, 24.04 and 26.04 and Debian 12. Other desktops that use IBus should work too.

## Install the package (Ubuntu, Debian, Linux Mint)

Each [release](https://github.com/mrkhoa99/minuxkey/releases/latest) has a `.deb` package for
Ubuntu 22.04, 24.04 and 26.04, Debian 12 or later, and systems based on them (spec
[015](../../specs/015-linux-package/spec.md)):

1. Download `minuxkey_<version>_amd64.deb` (most PCs) or `minuxkey_<version>_arm64.deb` (ARM64,
   e.g. a VM on an Apple Silicon Mac); `dpkg --print-architecture` tells which.
2. Open it in the software installer, or `sudo apt install ./minuxkey_<version>_amd64.deb`.
3. Log out and back in, then **Settings → Keyboard → Add Input Source → Vietnamese → MinuxKey**,
   and pick it with **Super+Space**.

To update, install the newer `.deb` the same way (settings are kept; the new version is used
after you log out and in). The release notes also show how to verify the download.

The package installs the program as `/usr/libexec/ibus-engine-minuxkey` and IBus's component
file as `/usr/share/ibus/component/minuxkey.xml`, plus its copyright and changelog in
`/usr/share/doc/minuxkey/`. It runs no scripts when installing or removing.

## Install from source (developers, other distributions)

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

The script refuses to run while the package is installed (`sudo apt remove minuxkey` first). If
you installed from source before and then install the package, the package takes over; remove
the old copy with `scripts/linux/dev-install.sh --uninstall`, which then leaves the package
alone.

## Use

- **Typing**: Telex by default. The word in progress is underlined until it ends (Space,
  punctuation, Enter). Until then it isn't in the field yet, so **search boxes and suggestion
  lists** (the Activities search, Settings, a browser's address bar) update only when the word
  ends; with **EN** they update with every letter. This is the same on macOS and Windows, and in
  other IBus input methods' default mode. Typing without the underline is roadmap 017.
- **On/off**: press and release **Ctrl+Shift** together, with no other key. The top bar shows
  **VI** or **EN**. You can also choose *Vietnamese (VI)* / *English (EN)* in the indicator's
  menu.
- **Settings**: the indicator's menu has **Telex** / **VNI**, **New style (hoà)** /
  **Old style (hòa)**, a **Restore English words** switch (on: `text` stays `text`; off:
  `tẽt`), **Marks: free / strict** (strict: a mark key only changes the letter right before it)
  and **Split vowels** (where the tone goes in words like `minus`, only with restore off). They
  apply from the next word, in every app, and are remembered.
- **About**: the last menu item, *MinuxKey 0.x.y*, shows the version, author, license and
  project link in a notification.

Settings live in `~/.config/minuxkey/settings` (`enabled`, `method`, `tone_style`, and since 020
`restore`, `placement`, `split_tone`).
Delete the file to go back to the defaults.

## Uninstall

First remove MinuxKey from **Settings → Keyboard** (otherwise GNOME keeps an entry that no longer
works).

The package: `sudo apt remove minuxkey` (or in the software installer). Your settings stay;
`rm -r ~/.config/minuxkey` removes them.

From source:

```sh
scripts/linux/dev-install.sh --uninstall           # keeps your settings
scripts/linux/dev-install.sh --uninstall --purge   # also deletes ~/.config/minuxkey
```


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
  Ctrl+Shift does something else, use the menu instead; a configurable shortcut is roadmap 021.

## Troubleshooting

- **A "minuxkey" entry (lowercase) is left in Input Sources after uninstalling**: GNOME keeps the
  input sources you added even when the input method is gone. Remove it: Settings → Keyboard →
  ⋮ next to it → Remove.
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
- `scripts/linux/package.sh` builds `target/minuxkey_<version>_<arch>.deb` for the machine it
  runs on (Debian/Ubuntu; needs `dpkg-dev`). Build on Ubuntu 22.04, the oldest supported system,
  so the program runs on all later ones. Its data files (copyright, changelog, lintian overrides)
  are in `crates/minuxkey-linux/data/`. `scripts/linux/ibus-smoke-test.sh --installed` types into
  the installed package; CI does both on every pull request (`linux (package, …)`).
- `cargo test -p minuxkey-linux` on Linux also tests the IBus wire format.
- `scripts/linux/ibus-smoke-test.sh target/debug/ibus-engine-minuxkey` types into the engine
  through a private ibus-daemon, without a desktop (needs `ibus python3-gi gir1.2-ibus-1.0 dbus`).
  CI runs it on every pull request (`linux (IBus)`). On a Mac, it runs in an `ubuntu:24.04`
  container.
- Manual checklist for real apps: [manual-test.md](manual-test.md).
