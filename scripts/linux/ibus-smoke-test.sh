#!/usr/bin/env bash
# End-to-end test of MinuxKey's IBus engine against a real, private ibus-daemon
# (spec 014). Used by CI; also runs in a container or VM.
#
#   scripts/linux/ibus-smoke-test.sh path/to/ibus-engine-minuxkey
#
# Needs: ibus, python3-gi, gir1.2-ibus-1.0, dbus (dbus-run-session). No desktop or display: the
# test client plays the app. Never touches the user's own IBus setup: it uses a temporary
# HOME and its own D-Bus session.
set -euo pipefail

engine="$(realpath "${1:?usage: $0 path/to/ibus-engine-minuxkey}")"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$here/../.." && pwd)"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/component" "$work/home"
sed -e "s|@EXEC@|$engine|" -e "s|@VERSION@|test|" \
  "$repo_root/crates/minuxkey-linux/data/minuxkey.xml.in" >"$work/component/minuxkey.xml"

export HOME="$work/home"
export XDG_CONFIG_HOME="$work/home/.config"
export XDG_CACHE_HOME="$work/home/.cache"
export IBUS_COMPONENT_PATH="$work/component"
unset DISPLAY WAYLAND_DISPLAY IBUS_ADDRESS

# Inside a private D-Bus session: start ibus-daemon (--verbose, or it sends the engine's stderr
# to /dev/null), wait for its address file, run the client,
# then show any errors the engine or the daemon printed. (Single quotes on purpose: the inner
# shell expands the variables.)
# shellcheck disable=SC2016
dbus-run-session -- bash -c '
  set -u
  ibus-daemon --verbose --panel=disable --config=disable --cache=none >"$0/daemon.log" 2>&1 &
  daemon=$!
  for _ in $(seq 50); do
    ls "$XDG_CONFIG_HOME"/ibus/bus/* >/dev/null 2>&1 && break
    sleep 0.1
  done
  status=0
  timeout 120 python3 "$1" || status=$?
  kill "$daemon" 2>/dev/null || true
  if grep -E "CRITICAL|minuxkey: error" "$0/daemon.log"; then
    echo "FAIL errors in the ibus-daemon/engine log (above)"
    status=1
  fi
  # The menu test changed the settings and changed them back: the file must hold the defaults.
  settings="$XDG_CONFIG_HOME/minuxkey/settings"
  if grep -qx "enabled=true" "$settings" && grep -qx "method=telex" "$settings" &&
    grep -qx "tone_style=new" "$settings"; then
    echo "ok   settings saved to the settings file"
  else
    echo "FAIL settings file: $(cat "$settings" 2>&1)"
    status=1
  fi
  exit "$status"
' "$work" "$here/ibus-smoke-test.py"
