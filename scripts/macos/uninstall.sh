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

cat <<'EOF'
If "MinuxKey" is still listed in System Settings → Keyboard →
Text Input → Input Sources, select it and click −. The saved on/off mode can be removed with:
  defaults delete io.github.mrkhoa99.inputmethod.MinuxKey
EOF
