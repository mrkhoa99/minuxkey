#!/usr/bin/env bash
# Checks that a release tag matches the version in the source (specs/010-macos-release, US4).
#
# Usage: scripts/release/check-version.sh vX.Y.Z
# Exit 0 if the tag is "v" + the [workspace.package] version in Cargo.toml, 1 if not, 2 on
# wrong usage. Runs on macOS and Linux.
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "usage: $0 vX.Y.Z" >&2
    exit 2
fi
tag="$1"

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
# The first `version = "…"` line is the one under [workspace.package] (as in install.sh).
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$repo/Cargo.toml" | head -1)"

if [[ -z "$version" ]]; then
    echo "could not read the version from Cargo.toml" >&2
    exit 1
fi
if [[ "$tag" != "v$version" ]]; then
    echo "tag $tag does not match version $version in Cargo.toml (expected v$version)" >&2
    exit 1
fi
echo "tag $tag matches version $version"
