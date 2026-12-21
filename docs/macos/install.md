# Install MinuxKey on macOS

**English** · [Tiếng Việt](install.vi.md)

For macOS 13 or later, Apple silicon and Intel. Screenshots are from macOS 27; older versions
look slightly different but have the same steps.

## 1. Download and install

Pick one way:

- **Installer**: download **MinuxKey-&lt;version&gt;.dmg** from the
  [latest release](https://github.com/mrkhoa99/minuxkey/releases/latest), open it and
  double-click **Install MinuxKey.pkg**. Follow the steps. MinuxKey installs for your account
  only, so no administrator password is needed.
- **Homebrew**: run `brew install --cask mrkhoa99/tap/minuxkey` in Terminal.

## 2. Add MinuxKey as an input source (once)

1. Open **System Settings → Keyboard**. Under **Text Input**, click **Edit…** next to
   **Input Sources**.

   ![Keyboard settings: the Input Sources row with its Edit… button](../images/macos/keyboard-text-input.png)

2. Click **+** at the bottom left, choose **Vietnamese** in the language list, then
   **MinuxKey**, and click **Add**. If MinuxKey isn't in the list, log out and back in once,
   then try again.
3. MinuxKey now appears in the list of input sources. Click **Done**.

   ![The Input Sources list with ABC and MinuxKey](../images/macos/input-sources.png)

## 3. Start typing

1. Pick **MinuxKey** in the input menu in the menu bar (or press the 🌐 key / Control+Space to
   switch input sources). MinuxKey adds its own **VI**/**EN** icon to the menu bar.
2. Type Telex in any app: `tieengs vieetj` → **tiếng việt**. The word you're typing is
   underlined until it's finished.
3. Press and release **⌃⇧** (Control+Shift, no other key) to switch between Vietnamese (**VI**)
   and English (**EN**).
4. Click the **VI**/**EN** icon → **Settings…** to choose **Telex** or **VNI** and the tone style
   (new `hoà` or old `hòa`).

The keys for Telex and VNI are listed in the
[README](../../README.en.md#try-the-engine-in-a-terminal).

## Update and uninstall

- **Update**: open the newer installer, or run `brew upgrade`. Your settings are kept. Then
  switch to another input source and back to MinuxKey.
- **Uninstall**: see [Use it on macOS](../../README.en.md#use-it-on-macos) in the README.

## Something not working?

- **MinuxKey isn't in the Vietnamese list**: log out and back in once.
- **Typing doesn't change after an update**: switch to another input source and back.
- Anything else: [open an issue](https://github.com/mrkhoa99/minuxkey/issues).
