#!/usr/bin/env bash
# Analyse and elaborate every design in the VHDL corpus with the reference tools.
#
#   nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} \
#     -c tools/corpus.sh [design ...]
#
# TOOLS selects the reference tools (default "nvc ghdl") and MANIFEST an
# alternative manifest. A tool whose version differs from the pin below is an
# error unless ALLOW_UNPINNED=1. A design with a `tools` line is checked only
# with the tools it names. Output lines are "PASS|FAIL|SKIP <tool> <design> <step>".
# Exits non-zero on a malformed manifest, an unknown design name or any failed
# analysis or elaboration.
#
# The script uses `set -u` without `-e`: tool failures are expected outcomes,
# so each step's status is captured and reported explicitly instead.
set -u -o pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
corpus=$root/crates/downto/tests/corpus
manifest=${MANIFEST:-$corpus/manifest.txt}
tools=${TOOLS:-nvc ghdl}
pinned_nvc="nvc 1.23.1"
pinned_ghdl="GHDL 6.1.0"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for tool in $tools; do
  case $tool in
    nvc) version=$(nvc --version | head -n1); pinned=$pinned_nvc ;;
    ghdl) version=$(ghdl --version | head -n1); pinned=$pinned_ghdl ;;
    *) echo "unknown tool $tool" >&2; exit 2 ;;
  esac
  echo "# $version"
  case $version in
    "$pinned"*) ;;
    *) if [ "${ALLOW_UNPINNED:-0}" = 1 ]; then
         echo "# warning: expected $pinned" >&2
       else
         echo "error: expected $pinned; set ALLOW_UNPINNED=1 to override" >&2; exit 2
       fi ;;
  esac
done

# Parse and validate the whole manifest before running anything.
names=()
bodies=()
current=-1
number=0
while IFS= read -r line || [ -n "$line" ]; do
  number=$((number + 1))
  read -r kind arg rest <<<"$line"
  bad() { echo "$manifest:$number: $1: $line" >&2; exit 2; }
  case ${kind:-} in
    ''|'#'*) continue ;;
    design)
      [ -n "${arg:-}" ] && [ -z "$rest" ] || bad "expected design NAME"
      for name in ${names[@]+"${names[@]}"}; do [ "$name" != "$arg" ] || bad "duplicate design"; done
      current=$((current + 1)); names[current]=$arg; bodies[current]= ;;
    file|top|tools)
      [ "$current" -ge 0 ] || bad "line outside a design"
      [ -n "${arg:-}" ] || bad "missing field"
      case $kind in
        file) [ -n "$rest" ] && [ -f "$corpus/$rest" ] || bad "missing file" ;;
        top) [ -n "$rest" ] || bad "missing unit" ;;
        tools) for t in $arg $rest; do case $t in nvc|ghdl) ;; *) bad "unknown tool $t" ;; esac; done ;;
      esac
      bodies[current]+="$kind $arg $rest"$'\n' ;;
    *) bad "unknown keyword" ;;
  esac
done <"$manifest"
[ "$current" -ge 0 ] || { echo "$manifest: no designs" >&2; exit 2; }

for wanted in "$@"; do
  found=
  for name in "${names[@]}"; do [ "$name" != "$wanted" ] || found=1; done
  [ -n "$found" ] || { echo "unknown design $wanted" >&2; exit 2; }
done
selected=" $* "

report() { # status tool design step log
  if [ "$1" = 0 ]; then
    echo "PASS $2 $3 $4"
  else
    echo "FAIL $2 $3 $4"; sed 's/^/    /' "$5"
  fi
}

analyse() { # tool design dir lib file
  local log=$1.log
  case $1 in
    nvc) mkdir -p "$3/nvc"
      nvc --std=2008 --work="$4:$3/nvc/$4" -L "$3/nvc" -a "$corpus/$5" >"$log" 2>&1 ;;
    ghdl) mkdir -p "$3/ghdl"
      ghdl -a --std=08 --work="$4" --workdir="$3/ghdl" -P"$3/ghdl" "$corpus/$5" >"$log" 2>&1 ;;
  esac
  report $? "$1" "$2" "analyse:$5" "$log"
}

elaborate() { # tool design dir lib unit generics...
  local tool=$1 design=$2 dir=$3 lib=$4 unit=$5 log=$1.log
  shift 5
  local generics=() g
  for g in "$@"; do generics+=("-g$g"); done
  case $tool in
    nvc) nvc --std=2008 --work="$lib:$dir/nvc/$lib" -L "$dir/nvc" -e ${generics[@]+"${generics[@]}"} "$unit" --no-save >"$log" 2>&1 ;;
    # `ghdl -e` with the LLVM JIT backend does not run elaboration; --elab-run does.
    ghdl) ghdl --elab-run --std=08 --work="$lib" --workdir="$dir/ghdl" -P"$dir/ghdl" "$unit" ${generics[@]+"${generics[@]}"} --no-run >"$log" 2>&1 ;;
  esac
  report $? "$tool" "$design" "elaborate:$lib.$unit${*:+ $*}" "$log"
}

run_design() { # index
  local design=${names[$1]} dir=$work/${names[$1]} allowed=" nvc ghdl " use= kind lib rest tool
  while read -r kind lib rest; do
    [ "$kind" = tools ] && allowed=" $lib $rest "
  done <<<"${bodies[$1]}"
  for tool in $tools; do
    case $allowed in
      *" $tool "*) use+=" $tool" ;;
      *) echo "SKIP $tool $design not-applicable" ;;
    esac
  done
  mkdir -p "$dir"
  while read -r kind lib rest; do
    for tool in $use; do
      case $kind in
        file) (cd "$dir" && analyse "$tool" "$design" "$dir" "$lib" "$rest") ;;
        top) (cd "$dir" && elaborate "$tool" "$design" "$dir" "$lib" $rest) ;;
      esac
    done
  done <<<"${bodies[$1]}"
}

out=$work/results
for i in "${!names[@]}"; do
  case $selected in "  "|*" ${names[i]} "*) run_design "$i" ;; esac
done | tee "$out" || exit 2

pass=$(grep -c '^PASS' "$out")
fail=$(grep -c '^FAIL' "$out")
skip=$(grep -c '^SKIP' "$out")
designs=$(grep -E '^(PASS|FAIL)' "$out" | awk '{print $3}' | sort -u | wc -l | tr -d ' ')
echo "# designs: $designs passed steps: $pass failed steps: $fail single-tool skips: $skip"
[ "$fail" = 0 ] && [ "$pass" -gt 0 ]
