#!/usr/bin/env bash
# Fetch the IEEE VHDL packages at the commit pinned in
# crates/downto-stdlib/ieee-2008.sha256 and verify every file against it.
#
# Usage:
#   tools/fetch-ieee.sh [DEST]          fetch into DEST (default target/ieee-2008)
#   tools/fetch-ieee.sh --check-vendored
#                                       fetch into a temporary directory and
#                                       compare with crates/downto-stdlib/vendor/ieee
#
# Files are downloaded into a staging directory next to DEST. DEST is replaced
# by rename only after every file matches its recorded SHA-256, so it never
# holds stale or partially verified files. A download failure or mismatch
# exits nonzero and leaves DEST untouched. DEST may be absent, an empty
# directory, or a directory written by an earlier run of this script; anything
# else is refused. If the final rename fails, the previous DEST is restored.
#
# The upstream LICENSE is checked to be the Apache License 2.0, printed, and
# placed next to the files. Requires curl and sha256sum or shasum.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
manifest="$root/crates/downto-stdlib/ieee-2008.sha256"
vendored="$root/crates/downto-stdlib/vendor/ieee"
marker="Fetched by tools/fetch-ieee.sh. Not part of the downto repository."

check_vendored=0
case "${1:-}" in
  --check-vendored) check_vendored=1 ;;
  -*) echo "fetch-ieee: unknown option $1" >&2; exit 2 ;;
esac

repository=$(sed -n 's/^# repository: //p' "$manifest")
commit=$(sed -n 's/^# commit: \([0-9a-f]\{40\}\).*/\1/p' "$manifest")
if [ -z "$repository" ] || [ -z "$commit" ]; then
  echo "fetch-ieee: $manifest lacks a repository or commit line" >&2
  exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
  sha256() { sha256sum "$1" | cut -d' ' -f1; }
else
  sha256() { shasum -a 256 "$1" | cut -d' ' -f1; }
fi

if [ "$check_vendored" -eq 1 ]; then
  staging=$(mktemp -d)
else
  dest=${1:-"$root/target/ieee-2008"}
  if [ -e "$dest" ] && ! grep -qxF "$marker" "$dest/SOURCE" 2>/dev/null \
    && ! { [ -d "$dest" ] && [ -z "$(ls -A "$dest")" ]; }; then
    echo "fetch-ieee: $dest is not empty and was not written by this script" >&2
    exit 1
  fi
  parent=$(dirname "$dest")
  mkdir -p "$parent"
  staging=$(mktemp -d "$parent/.fetch-ieee.XXXXXX")
  chmod 755 "$staging"
fi
previous=""
cleanup() {
  rm -rf "$staging"
  if [ -n "$previous" ]; then rm -rf "$previous"; fi
}
trap cleanup EXIT

echo "fetch-ieee: $repository at $commit"
failed=0
files=()
while read -r expected path; do
  case "$expected" in '#'* | '') continue ;; esac
  name=$(basename "$path")
  url="$repository/-/raw/$commit/$path"
  if ! curl --fail --silent --show-error --location --proto '=https' \
    --output "$staging/$name" "$url"; then
    echo "fetch-ieee: download failed: $url" >&2
    failed=1
    continue
  fi
  actual=$(sha256 "$staging/$name")
  if [ "$actual" != "$expected" ]; then
    echo "fetch-ieee: SHA-256 mismatch for $path" >&2
    echo "  expected $expected" >&2
    echo "  actual   $actual" >&2
    failed=1
    continue
  fi
  echo "ok $actual  $path"
  files+=("$name")
done < "$manifest"

if [ "$failed" -ne 0 ]; then
  echo "fetch-ieee: verification failed; nothing was written" >&2
  exit 1
fi

license="$staging/LICENSE"
if [ ! -f "$license" ] || ! grep -q 'Apache License' "$license" \
  || ! grep -q 'Version 2.0' "$license"; then
  echo "fetch-ieee: upstream LICENSE is not the expected Apache License 2.0" >&2
  exit 1
fi
echo "fetch-ieee: upstream licence:"
sed -n '1,3p' "$license" | sed 's/^ */  /'

if [ "$check_vendored" -eq 1 ]; then
  differ=0
  for name in "${files[@]}"; do
    if ! cmp -s "$staging/$name" "$vendored/$name"; then
      echo "fetch-ieee: vendored $name differs from upstream" >&2
      differ=1
    fi
  done
  for path in "$vendored"/*; do
    name=$(basename "$path")
    case " ${files[*]} NOTICE PROVENANCE.md " in
      *" $name "*) ;;
      *) echo "fetch-ieee: unexpected vendored file $name" >&2; differ=1 ;;
    esac
  done
  if [ "$differ" -ne 0 ]; then
    exit 1
  fi
  echo "fetch-ieee: ${#files[@]} vendored files are identical to upstream"
  exit 0
fi

printf '%s\n' \
  "$marker" \
  "repository: $repository" \
  "commit: $commit" \
  "licence: see LICENSE (Apache License 2.0, as published upstream)" \
  > "$staging/SOURCE"

if [ -e "$dest" ]; then
  previous="$staging.previous"
  mv "$dest" "$previous"
fi
if ! mv "$staging" "$dest"; then
  echo "fetch-ieee: could not move the verified files to $dest" >&2
  if [ -n "$previous" ] && ! mv "$previous" "$dest"; then
    echo "fetch-ieee: the previous copy remains at $previous" >&2
  fi
  previous=""
  exit 1
fi
echo "fetch-ieee: wrote ${#files[@]} verified files and SOURCE to $dest"
