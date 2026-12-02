#!/usr/bin/env bash
# Builds MinuxKey.app and installs it for the current user (no sudo).
# Contract: specs/005-macos-input-method/contracts/bundle.md (build: build-app.sh, 010)
#
# Usage: scripts/macos/install.sh   (from anywhere inside the repository)
set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "MinuxKey's input method can only be installed on macOS." >&2
    exit 1
fi

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo"

dest_dir="$HOME/Library/Input Methods"
dest="$dest_dir/MinuxKey.app"

# Build and assemble the bundle (shared with package.sh); the last line printed is its path.
app="$(scripts/macos/build-app.sh | tail -1)"

# Ad hoc signature ("-"): enough for a locally built app. A Developer ID signature and
# notarization are done by package.sh for releases (010).
codesign --force --sign - "$app"

updating=false
[[ -d "$dest" ]] && updating=true

# Stop a running copy so the new binary is used next time macOS starts the input method.
pkill -x minuxkey-macos || true

mkdir -p "$dest_dir"
# Update in place: deleting and recopying the bundle can make macOS drop MinuxKey from its saved
# list of enabled input sources (it then falls back to another source later). `rsync --delete`
# replaces the files inside the existing MinuxKey.app and removes ones that no longer exist.
rsync -a --delete "$app/" "$dest/"
echo "Installed $dest"

if $updating; then
    echo "Updated. Switch to another input source and back to MinuxKey to start the new version."
    echo "If the input menu shows old names, run: killall TextInputMenuAgent (it restarts by itself)."
else
    cat <<'EOF'

Next step (first install only):
  System Settings → Keyboard → Text Input → Input Sources → Edit… → +
  → Vietnamese → MinuxKey → Add.
Then pick "MinuxKey" in the input menu. Press Control+Shift to switch Vietnamese on/off.
If MinuxKey isn't listed yet, log out and in once.
EOF
fi
