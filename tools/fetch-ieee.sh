#!/usr/bin/env bash
# Fetch the IEEE VHDL packages at the commit pinned in
# crates/downto-stdlib/ieee-2008.sha256 and verify every file against it.
#
# Usage: tools/fetch-ieee.sh [DEST]    (default: target/ieee-2008)
#
# Files are downloaded into a staging directory next to DEST. Only after all
# of them match does the staging directory replace DEST by rename, so DEST
# never holds stale or partially verified files. Any download failure or hash
# mismatch exits nonzero and leaves DEST untouched. An existing DEST is
# replaced only if an earlier run of this script wrote it. The upstream LICENSE is verified, printed and placed
# next to the files. Requires curl and sha256sum or shasum.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
manifest="$root/crates/downto-stdlib/ieee-2008.sha256"
dest=${1:-"$root/target/ieee-2008"}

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

marker="Fetched by tools/fetch-ieee.sh. Not part of the downto repository."
if [ -e "$dest" ] && ! grep -qxF "$marker" "$dest/SOURCE" 2>/dev/null; then
  echo "fetch-ieee: $dest exists and was not written by this script" >&2
  exit 1
fi
parent=$(dirname "$dest")
mkdir -p "$parent"
staging=$(mktemp -d "$parent/.fetch-ieee.XXXXXX")
chmod 755 "$staging"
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
  echo "fetch-ieee: verification failed; $dest was not modified" >&2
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
mv "$staging" "$dest"
echo "fetch-ieee: wrote ${#files[@]} verified files and SOURCE to $dest"
