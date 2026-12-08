## MinuxKey @VERSION@ for macOS

Vietnamese typing for macOS 13 or later (Apple silicon and Intel), with **Telex** or **VNI**.

### Install

1. Download **MinuxKey-@VERSION@.dmg** below and open it, then double-click
   **Install MinuxKey.pkg** inside. (Or download **MinuxKey-@VERSION@.pkg**, the same installer
   on its own.) macOS checks Apple's signature and notarization when you open it; to check
   the download yourself too, see **Verify your download** below.
2. Follow the installer's steps. MinuxKey installs for you only, into
   `~/Library/Input Methods`; no administrator password is needed. You can then eject the
   disk image.
3. First install only: **System Settings → Keyboard → Text Input → Input Sources → Edit… → +**,
   choose **Vietnamese → MinuxKey**, then **Add**. If MinuxKey isn't listed, log out and back in
   once.
4. Pick **MinuxKey** in the input menu in the menu bar.

### Or with Homebrew

```bash
brew install --cask mrkhoa99/tap/minuxkey
```

Then step 3 above (Homebrew prints it too). `brew upgrade` brings later versions. Use one route,
the installer or Homebrew: if the installer's copy is already there, Homebrew stops; add
`--force` to let it take over (settings are kept). **MinuxKey-@VERSION@.zip** below is the app
alone, the file Homebrew downloads.

### Verify your download (optional)

- **Signed by the MinuxKey developer and notarized by Apple:**
  `pkgutil --check-signature MinuxKey-@VERSION@.pkg` names a "Developer ID Installer"
  certificate, and `spctl --assess --type open --context context:primary-signature -v MinuxKey-@VERSION@.dmg`
  says `accepted` with `source=Notarized Developer ID`.
- **Built from this repository's public source by its release workflow** (needs the GitHub CLI,
  `gh`): `gh attestation verify MinuxKey-@VERSION@.dmg --repo mrkhoa99/minuxkey` (or the
  `.pkg`, `.zip`) must end with a ✓ "Verification succeeded".
- **Not damaged in transit:** `shasum -a 256 -c MinuxKey-@VERSION@.dmg.sha256` (or `.pkg`,
  `.zip`) in the folder holding both files. (A checksum only catches a broken download: anyone
  who could replace the file could replace the checksum too. The two checks above are the ones
  that prove origin.)

Download MinuxKey only from this page.

### Use

- Type Telex (`tieesng vieetj` → `tiếng việt`) or VNI (`tie6ng1 vie65t` → `tiếng việt`). The word
  you're typing is underlined until it's finished; search boxes and suggestion lists (Chrome's
  address bar, for example) may update only then.
- Press and release **Control+Shift** (no other key) to switch Vietnamese on and off; MinuxKey's
  own **VI**/**EN** icon shows the mode.
- **Settings…** in that icon's menu: input method (Telex or VNI), tone style (new `hoà` or
  old `hòa`), **Restore English words** (on: `text` stays `text`), **Marks: free / strict** and
  where the tone goes when a word's vowels are split. Changes apply from the next word and are
  remembered.

### Update

Open the newer installer, or run `brew upgrade` if you used Homebrew. Either replaces the old
version in place and keeps your settings. Then switch to another input source and back to
MinuxKey.

### Uninstall

With Homebrew: `brew uninstall --cask minuxkey` (keeps your settings), or
`brew uninstall --zap --cask minuxkey` (removes them too). Otherwise, in Terminal:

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
