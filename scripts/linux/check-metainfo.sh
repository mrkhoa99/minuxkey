#!/usr/bin/env bash
# Checks MinuxKey's AppStream description once the package is installed
# (specs/018-appstream-metainfo/contracts/metainfo.md).
#
#   scripts/linux/check-metainfo.sh <version>
#
# Run where the .deb is installed and AppStream 1.0 or later is present (CI: an Ubuntu 26.04
# container with the `appstream` package; Ubuntu 22.04's 0.15 lacks `validate --strict`).
# Prints each failure as "error: …" and exits 1 if any check failed.
#
# The validator alone isn't enough: for an input method it accepts a file without a license
# (research R6), so the catalog entry is also compared, line by line, with what it must say.
set -euo pipefail

readonly id=io.github.mrkhoa99.minuxkey
readonly metainfo=/usr/share/metainfo/$id.metainfo.xml
readonly icon=/usr/share/icons/hicolor/scalable/apps/$id.svg

[[ $# -eq 1 && -n $1 ]] || {
  echo "usage: $0 <version>" >&2
  exit 2
}
version=$1

command -v appstreamcli >/dev/null 2>&1 || {
  echo "error: appstreamcli not found (install the 'appstream' package, 1.0 or later)" >&2
  exit 1
}

failures=0
fail() {
  echo "error: $*" >&2
  failures=$((failures + 1))
}

# 1. Both files are where the package puts them.
[[ -f $metainfo ]] || fail "missing $metainfo"
[[ -f $icon ]] || fail "missing $icon"

# 2. The AppStream rules. --strict: warnings fail too; --no-net: don't fetch the URLs (CI stays
# offline and doesn't depend on GitHub's pages being up).
if [[ -f $metainfo ]]; then
  appstreamcli validate --strict --no-net "$metainfo" || fail "appstreamcli validate failed"
fi

# 3. The system catalog, rebuilt now so it sees the newly installed file, knows MinuxKey and
# says what it must. `dump` prints the entry as the catalog holds it, one tag per line.
appstreamcli refresh-cache --force >/dev/null
entry="$(appstreamcli dump "$id" 2>/dev/null || true)"
if [[ -z $entry ]]; then
  fail "the software catalog has no entry for $id"
else
  expected=(
    '<component type="inputmethod">'
    '<name>MinuxKey</name>'
    '<summary>Vietnamese input method: Telex and VNI</summary>'
    '<project_license>MIT OR Apache-2.0</project_license>'
    "<icon type=\"stock\">$id</icon>"
    '<url type="homepage">https://github.com/mrkhoa99/minuxkey</url>'
    "version=\"$version\""
  )
  for line in "${expected[@]}"; do
    # -F: the expected text literally, not as a pattern.
    grep -qF -- "$line" <<<"$entry" || fail "the catalog entry lacks: $line"
  done
fi

# 4. A search finds it (what a software center does when someone types "Vietnamese").
appstreamcli search Vietnamese 2>/dev/null | grep -qF "$id" ||
  fail "searching the catalog for 'Vietnamese' doesn't find $id"

if ((failures > 0)); then
  echo "$failures check(s) failed" >&2
  exit 1
fi
echo "AppStream description OK: $id $version"
