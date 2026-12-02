#!/usr/bin/env bash
# Removes MinuxKey.app for the current user. Safe to run when it isn't installed.
# Contract: specs/005-macos-input-method/contracts/bundle.md
set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "MinuxKey's input method only exists on macOS." >&2
    exit 1
fi

dest="$HOME/Library/Input Methods/MinuxKey.app"

pkill -x minuxkey-macos || true

if [[ -d "$dest" ]]; then
    rm -rf "$dest"
    echo "Removed $dest"
else
    echo "MinuxKey is not installed (nothing at $dest)."
fi

# The installer (010) leaves a receipt in ~/Library/Receipts; forget it too.
package_id="io.github.mrkhoa99.inputmethod.MinuxKey"
if pkgutil --volume "$HOME" --pkg-info "$package_id" >/dev/null 2>&1; then
    pkgutil --volume "$HOME" --forget "$package_id" >/dev/null
    echo "Forgot the installer receipt ($package_id)"
fi

cat <<'EOF'
If "MinuxKey" is still listed in System Settings → Keyboard →
Text Input → Input Sources, select it and click −. The saved settings (on/off, input method,
tone style) can be removed with:
  defaults delete io.github.mrkhoa99.inputmethod.MinuxKey
EOF
