## MinuxKey @VERSION@ for macOS

Vietnamese typing for macOS 13 or later (Apple silicon and Intel), with **Telex** or **VNI**.

### Install

1. Download **MinuxKey-@VERSION@.dmg** below and open it, then double-click
   **Install MinuxKey.pkg** inside. (Or download **MinuxKey-@VERSION@.pkg**, the same installer
   on its own.) Optional: check the download with its checksum file, e.g.
   `shasum -a 256 -c MinuxKey-@VERSION@.dmg.sha256` (in the folder holding both files).
2. Follow the installer's steps. MinuxKey installs for you only, into
   `~/Library/Input Methods`; no administrator password is needed. You can then eject the
   disk image.
3. First install only: **System Settings → Keyboard → Text Input → Input Sources → Edit… → +**,
   choose **Vietnamese → MinuxKey**, then **Add**. If MinuxKey isn't listed, log out and back in
   once.
4. Pick **MinuxKey** in the input menu in the menu bar.

### Use

- Type Telex (`tieesng vieetj` → `tiếng việt`) or VNI (`tie6ng1 vie65t` → `tiếng việt`).
- Press and release **Control+Shift** (no other key) to switch Vietnamese on and off; MinuxKey's
  own **VI**/**EN** icon shows the mode.
- **Settings…** in that icon's menu: input method (Telex or VNI) and tone style (new `hoà` or
  old `hòa`). Changes apply from the next word and are remembered.

### Update

Open the newer installer. It replaces the old version in place and keeps your settings. Then
switch to another input source and back to MinuxKey.

### Uninstall

In Terminal:

```bash
pkill -x minuxkey-macos
rm -rf ~/Library/Input\ Methods/MinuxKey.app
pkgutil --volume "$HOME" --forget io.github.mrkhoa99.inputmethod.MinuxKey
defaults delete io.github.mrkhoa99.inputmethod.MinuxKey   # optional: forget the settings
```

Then remove MinuxKey from **System Settings → Keyboard → Text Input → Input Sources** (select it,
click **−**).

### Privacy

MinuxKey never logs, stores or sends what you type and never connects to the network (no update
checks: watch this page for new versions). It remembers only on/off, input method and tone
style. macOS turns third-party input methods off in password fields.
