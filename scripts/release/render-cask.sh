#!/usr/bin/env bash
# Prints the MinuxKey Homebrew cask for one release: packaging/homebrew/minuxkey.rb.in with its
# version and checksum filled in (spec: specs/011-homebrew-cask, contracts/release.md).
#
# Usage: scripts/release/render-cask.sh VERSION SHA256
#   VERSION  e.g. 0.1.0 (no leading "v")
#   SHA256   the SHA-256 of MinuxKey-VERSION.zip, 64 lowercase hex digits
# Exit codes: 0 printed the cask; 2 bad arguments (nothing printed); 1 a placeholder was left.
set -euo pipefail

usage() {
    echo "usage: $0 VERSION SHA256   (e.g. $0 0.1.0 <64 hex digits>)" >&2
    exit 2
}

[[ $# -eq 2 ]] || usage
version="$1"
sha256="$2"
# `=~` matches a regular expression; quoting the pattern would make it a plain string.
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || usage
[[ "$sha256" =~ ^[0-9a-f]{64}$ ]] || usage

template="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/packaging/homebrew/minuxkey.rb.in"
cask="$(sed -e "s/@VERSION@/$version/g" -e "s/@SHA256@/$sha256/g" "$template")"
if grep -q '@[A-Z0-9_]*@' <<< "$cask"; then
    echo "render-cask.sh: a placeholder was left in the cask" >&2
    exit 1
fi
printf '%s\n' "$cask"
