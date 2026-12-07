#!/usr/bin/env bash
# Developer install of MinuxKey's IBus engine (specs/014-linux-input-method/contracts/dev-install.md).
#
#   scripts/linux/dev-install.sh                       build (release) and install
#   scripts/linux/dev-install.sh --uninstall           remove the program and the component file
#   scripts/linux/dev-install.sh --uninstall --purge   ... and the settings file
#
# Run it as your normal user: it uses sudo only to copy or remove the two installed files,
# because IBus reads its list of engines only from /usr/share/ibus/component/.
#
# The .deb package (spec 015) installs the same component file. So while the package is
# installed, installing refuses (the file belongs to the package), and uninstalling removes only
# this script's program in /usr/local/lib/minuxkey and leaves the packaged MinuxKey working.
set -euo pipefail

readonly PREFIX_DIR=/usr/local/lib/minuxkey
readonly PROGRAM="$PREFIX_DIR/ibus-engine-minuxkey"
readonly COMPONENT=/usr/share/ibus/component/minuxkey.xml
# As MinuxKey itself decides (settings_store::settings_path): XDG_CONFIG_HOME only if absolute.
if [[ "${XDG_CONFIG_HOME:-}" == /* ]]; then
  readonly SETTINGS_DIR="$XDG_CONFIG_HOME/minuxkey"
else
  readonly SETTINGS_DIR="$HOME/.config/minuxkey"
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

# True when the `minuxkey` .deb package is installed.
package_installed() {
  [[ "$(dpkg-query -W -f='${Status}' minuxkey 2>/dev/null)" == "install ok installed" ]]
}

# True when the component file belongs to the package (dpkg knows which package owns each file).
component_from_package() {
  dpkg -S "$COMPONENT" 2>/dev/null | grep -q '^minuxkey:'
}

die() {
  echo "error: $*" >&2
  exit 1
}

need() {
  command -v "$1" >/dev/null 2>&1 || die "$1 not found. $2"
}

restart_ibus() {
  ibus write-cache || true
  # `ibus restart` fails when no IBus is running (e.g. over SSH); that's fine.
  if ibus restart 2>/dev/null; then
    echo "IBus restarted."
  else
    echo "IBus is not running in this session; log out and back in to load the change."
  fi
}

do_install() {
  [[ $EUID -ne 0 ]] || die "run this as your normal user, not with sudo (it asks for sudo itself)."
  need cargo "Install Rust from https://rustup.rs"
  need ibus "Install IBus (sudo apt install ibus) and choose it as the input method framework."
  ! package_installed ||
    die "MinuxKey's package is installed; remove it first: sudo apt remove minuxkey"

  echo "Building MinuxKey (release)..."
  cargo build --release -p minuxkey-linux --manifest-path "$repo_root/Cargo.toml"
  local target_dir
  target_dir="$(cargo metadata --format-version 1 --no-deps --manifest-path "$repo_root/Cargo.toml" |
    sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
  target_dir="${target_dir:-$repo_root/target}"
  local built="$target_dir/release/ibus-engine-minuxkey"
  [[ -x $built ]] || die "build output not found at $built"
  local version
  version="$("$built" --version | awk '{print $2}')"

  # Not `local`: the EXIT trap runs after this function has returned.
  component_tmp="$(mktemp)"
  trap 'rm -f "$component_tmp"' EXIT
  sed -e "s|@EXEC@|$PROGRAM|" -e "s|@VERSION@|$version|" \
    "$repo_root/crates/minuxkey-linux/data/minuxkey.xml.in" >"$component_tmp"

  echo "Installing (sudo asks for your password)..."
  sudo install -d -m 0755 "$PREFIX_DIR"
  sudo install -m 0755 "$built" "$PROGRAM"
  sudo install -m 0644 "$component_tmp" "$COMPONENT"
  restart_ibus

  cat <<MSG

MinuxKey $version is installed.
Next: Settings -> Keyboard -> Add Input Source -> Vietnamese -> MinuxKey
(if it isn't listed yet, log out and back in), then pick it with Super+Space.
Ctrl+Shift (pressed and released alone) switches between VI and EN.
MSG
}

do_uninstall() {
  local purge=$1
  need ibus "Nothing to restart without IBus."
  echo "Removing MinuxKey (sudo asks for your password)..."
  if component_from_package; then
    # The component now belongs to the package and points to its program: keep both.
    sudo rm -f "$PROGRAM"
    sudo rmdir "$PREFIX_DIR" 2>/dev/null || true
    echo "Removed the developer copy in $PREFIX_DIR; the packaged MinuxKey stays installed."
    [[ $purge == no ]] || { rm -rf "$SETTINGS_DIR"; echo "Removed the settings in $SETTINGS_DIR."; }
    return
  fi
  sudo rm -f "$PROGRAM" "$COMPONENT"
  sudo rmdir "$PREFIX_DIR" 2>/dev/null || true
  if [[ $purge == yes ]]; then
    rm -rf "$SETTINGS_DIR"
    echo "Removed the settings in $SETTINGS_DIR."
  else
    echo "Settings kept in $SETTINGS_DIR (use --uninstall --purge to remove them)."
  fi
  restart_ibus
  echo "MinuxKey is uninstalled. You can remove it from Settings -> Keyboard if it is still listed."
}

case "${1:-}" in
  "") do_install ;;
  --uninstall)
    case "${2:-}" in
      "") do_uninstall no ;;
      --purge) do_uninstall yes ;;
      *) die "unknown option: $2" ;;
    esac
    ;;
  -h | --help) sed -n '2,14p' "$0" ;;
  *) die "unknown option: $1 (try --help)" ;;
esac
