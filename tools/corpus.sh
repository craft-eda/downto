#!/usr/bin/env bash
# Analyse and elaborate every design in the VHDL corpus with the reference tools.
#
#   nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} \
#     -c tools/corpus.sh [design ...]
#
# TOOLS selects the reference tools (default "nvc ghdl") and MANIFEST an
# alternative manifest. Output lines are "PASS|FAIL <tool> <design> <step>".
# Exits non-zero if any analysis or elaboration fails.
set -u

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
  case $version in "$pinned"*) ;; *) echo "# warning: expected $pinned" >&2 ;; esac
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
    ghdl) ghdl --elab-run --std=08 --work="$lib" --workdir="$dir/ghdl" -P"$dir/ghdl" "$unit" ${generics[@]+"${generics[@]}"} --no-run >"$log" 2>&1 ;;
  esac
  report $? "$tool" "$design" "elaborate:$lib.$unit${*:+ $*}" "$log"
}

run_design() { # design, then the manifest lines of the design on stdin
  local design=$1 dir=$work/$1 kind lib rest
  [ "$selected" = "  " ] || case $selected in *" $design "*) ;; *) return ;; esac
  mkdir -p "$dir"
  while read -r kind lib rest; do
    for tool in $tools; do
      case $kind in
        file) (cd "$dir" && analyse "$tool" "$design" "$dir" "$lib" "$rest") ;;
        top) (cd "$dir" && elaborate "$tool" "$design" "$dir" "$lib" $rest) ;;
      esac
    done
  done
}

out=$work/results
current=
lines=
flush() { [ -n "$current" ] && printf '%s' "$lines" | run_design "$current"; }
{
  while read -r kind arg rest; do
    case $kind in
      ''|'#'*) continue ;;
      design) flush; current=$arg; lines= ;;
      file|top) lines+="$kind $arg $rest"$'\n' ;;
      *) echo "bad manifest line: $kind $arg $rest" >&2; exit 2 ;;
    esac
  done <"$manifest"
  flush
} | tee "$out"

pass=$(grep -c '^PASS' "$out")
fail=$(grep -c '^FAIL' "$out")
designs=$(grep -E '^(PASS|FAIL)' "$out" | awk '{print $3}' | sort -u | wc -l | tr -d ' ')
echo "# designs: $designs passed steps: $pass failed steps: $fail"
[ "$fail" = 0 ] && [ "$pass" -gt 0 ]
