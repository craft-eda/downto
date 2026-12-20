#!/usr/bin/env bash
# Check that both reference tools reject every case of the reject corpus at the
# recorded phase and accept every positive twin.
#
#   nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} \
#     -c tools/reject.sh [--disputed] [case ...]
#
# Output lines are "PASS|FAIL <case> <detail>". A case fails if a tool accepts
# it, rejects it at another phase or in another file than recorded, times out,
# or if its twin is not accepted by both tools. --disputed instead reports what
# each tool does with the cases of disputed.txt and never fails on them.
# MANIFEST selects another manifest. Tool versions other than the pin are an
# error unless ALLOW_UNPINNED=1. Exits non-zero on a malformed manifest, an
# unknown case name or any failure.
#
# The script uses `set -u` without `-e`: tool failures are expected outcomes,
# so each step's status is captured and reported explicitly instead.
set -u -o pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
dir=$root/crates/downto/tests/reject
disputed=
if [ "${1:-}" = --disputed ]; then disputed=1; shift; fi
if [ -n "$disputed" ]; then default=$dir/disputed.txt; else default=$dir/manifest.txt; fi
manifest=${MANIFEST:-$default}
pinned_nvc="nvc 1.23.1"
pinned_ghdl="GHDL 6.1.0"
limit=${TIMEOUT:-60}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for tool in nvc ghdl; do
  case $tool in
    nvc) version=$(nvc --version | head -n1); pinned=$pinned_nvc ;;
    ghdl) version=$(ghdl --version | head -n1); pinned=$pinned_ghdl ;;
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
    case)
      [ -n "${arg:-}" ] && [ -z "$rest" ] || bad "expected case NAME"
      for name in ${names[@]+"${names[@]}"}; do [ "$name" != "$arg" ] || bad "duplicate case"; done
      current=$((current + 1)); names[current]=$arg; bodies[current]= ;;
    stage|class|file|top|defect|fix|reject|accept|note)
      [ "$current" -ge 0 ] || bad "line outside a case"
      case $kind in
        stage) case ${arg:-} in bind|types|eval|elab) ;; *) bad "unknown stage" ;; esac ;;
        file) [ -n "$rest" ] && [ -f "$dir/$rest" ] || bad "missing file" ;;
        defect) [ -f "$dir/${arg:-}" ] && [ "${rest:-0}" -gt 0 ] 2>/dev/null || bad "bad defect" ;;
        fix) [ "${arg:-0}" -gt 0 ] 2>/dev/null || bad "bad fix line" ;;
        reject) case "${arg:-} ${rest:-}" in nvc\ analyse|nvc\ elaborate|ghdl\ analyse|ghdl\ elaborate) ;; *) bad "bad reject" ;; esac ;;
        accept) case ${arg:-} in nvc|ghdl) ;; *) bad "bad accept" ;; esac ;;
      esac
      bodies[current]+="$line"$'\n' ;;
    *) bad "unknown keyword" ;;
  esac
done <"$manifest"

for wanted in "$@"; do
  found=
  for name in ${names[@]+"${names[@]}"}; do [ "$name" != "$wanted" ] || found=1; done
  [ -n "$found" ] || { echo "unknown case $wanted" >&2; exit 2; }
done
selected=" $* "

with_limit() { perl -e 'alarm shift @ARGV; exec @ARGV or exit 127' "$limit" "$@"; }

# run TOOL CASEDIR SRCROOT -> sets phase (accept|analyse|elaborate|timeout),
# culprit (file that failed analysis) and log
run() {
  local tool=$1 cdir=$2 src=$3 lib path status
  local lib_dir=$cdir/$tool
  mkdir -p "$lib_dir"
  log=$cdir/$tool.log
  : >"$log"
  phase=accept
  culprit=
  for entry in "${files[@]}"; do
    lib=${entry%% *}; path=${entry#* }
    case $tool in
      nvc) (cd "$cdir" && with_limit nvc --std=2008 --work="$lib:$lib_dir/$lib" -L "$lib_dir" -a "$src/$path") >>"$log" 2>&1 ;;
      ghdl) (cd "$cdir" && with_limit ghdl -a --std=08 --work="$lib" --workdir="$lib_dir" -P"$lib_dir" "$src/$path") >>"$log" 2>&1 ;;
    esac
    status=$?
    if [ $status = 142 ]; then phase=timeout; return; fi
    if [ $status != 0 ]; then phase=analyse; culprit=$path; return; fi
  done
  [ -n "$top" ] || return
  local tlib=${top%% *} rest=${top#* } unit generics=() g
  unit=${rest%% *}
  [ "$unit" = "$rest" ] || for g in ${rest#* }; do generics+=("-g$g"); done
  case $tool in
    nvc) (cd "$cdir" && with_limit nvc --std=2008 --work="$tlib:$lib_dir/$tlib" -L "$lib_dir" -e ${generics[@]+"${generics[@]}"} "$unit" --no-save) >>"$log" 2>&1 ;;
    # `ghdl -e` with the LLVM JIT backend does not run elaboration; --elab-run does.
    ghdl) (cd "$cdir" && with_limit ghdl --elab-run --std=08 --work="$tlib" --workdir="$lib_dir" -P"$lib_dir" "$unit" ${generics[@]+"${generics[@]}"} --no-run) >>"$log" 2>&1 ;;
  esac
  status=$?
  if [ $status = 142 ]; then phase=timeout; elif [ $status != 0 ]; then phase=elaborate; fi
}

check_case() { # index
  local name=${names[$1]} cdir=$work/${names[$1]} kind arg rest line
  local stage= class= defect_path= defect_line= fix_line= fix_text= problems= detail= tool want
  local -a wants=()
  files=()
  top=
  while IFS= read -r line; do
    read -r kind arg rest <<<"$line"
    case $kind in
      stage) stage=$arg ;;
      class) class=$arg ;;
      file) files+=("$arg $rest") ;;
      top) top="$arg $rest" ;;
      defect) defect_path=$arg; defect_line=$rest ;;
      fix) fix_line=$arg; fix_text=${line#fix }; fix_text=${fix_text#* } ;;
      reject) wants+=("$arg:$rest") ;;
      accept) wants+=("$arg:accept") ;;
    esac
  done <<<"${bodies[$1]}"
  [ -n "$stage" ] && [ -n "$class" ] && [ ${#files[@]} -gt 0 ] && [ -n "$defect_path" ] || {
    echo "FAIL $name incomplete case"; return; }
  [ ${#wants[@]} = 2 ] || { echo "FAIL $name needs one reject or accept line per tool"; return; }

  mkdir -p "$cdir"
  for tool in nvc ghdl; do
    run "$tool" "$cdir/case" "$dir"
    want=
    for w in "${wants[@]}"; do [ "${w%%:*}" != "$tool" ] || want=${w#*:}; done
    detail+=" $tool:$phase"
    if [ -n "$disputed" ]; then
      [ "$phase" = accept ] || detail+="($(grep -m1 -iE 'error|fatal|failure' "$log" | cut -c1-120))"
      continue
    fi
    local problem=
    if [ "$phase" != "$want" ]; then
      problem=" $tool $phase, expected $want;"
    elif [ "$phase" = analyse ] && [ "$culprit" != "$defect_path" ]; then
      problem=" $tool rejected $culprit, expected $defect_path;"
    fi
    if [ "$phase" != accept ] && grep -qE "$(basename "$defect_path"):$defect_line([^0-9]|$)" "$log"; then
      detail+="@line"
    fi
    if [ -n "$problem" ]; then
      problems+=$problem
      cp "$log" "$work/$name.$tool.log"
    fi
  done

  if [ -n "$fix_line" ] && [ -z "$disputed" ]; then
    local twin=$cdir/twin-src entry
    for entry in "${files[@]}"; do
      mkdir -p "$twin/$(dirname "${entry#* }")"
      cp "$dir/${entry#* }" "$twin/${entry#* }"
    done
    FIX_TEXT=$fix_text awk -v n="$fix_line" 'NR == n { print ENVIRON["FIX_TEXT"]; next } { print }' \
      "$dir/$defect_path" >"$twin/$defect_path"
    local twin_state=ok
    for tool in nvc ghdl; do
      run "$tool" "$cdir/twin" "$twin"
      if [ "$phase" != accept ]; then
        problems+=" twin rejected by $tool at $phase;"
        twin_state=bad
        cp "$log" "$work/$name.twin.$tool.log"
      fi
    done
    detail+=" twin:$twin_state"
  fi

  if [ -n "$problems" ]; then
    echo "FAIL $name $stage $class$detail --$problems"
    for log in "$work/$name".*log; do [ -f "$log" ] && sed 's/^/    /' "$log" | head -20; done
  else
    echo "PASS $name $stage $class$detail"
  fi
}

out=$work/results
for i in "${!names[@]}"; do
  case $selected in "  "|*" ${names[i]} "*) check_case "$i" ;; esac
done | tee "$out" || exit 2

pass=$(grep -c '^PASS' "$out")
fail=$(grep -c '^FAIL' "$out")
lines=$(grep '^PASS' "$out" | grep -c '@line')
twins=$(grep -c 'twin:ok' "$out")
echo "# cases: $((pass + fail)) passed: $pass failed: $fail twins accepted: $twins tool rejections citing the defect line: $lines"
for stage in bind types eval elab; do
  echo "# stage $stage: $(grep -E "^(PASS|FAIL) [^ ]+ $stage " "$out" | wc -l | tr -d ' ')"
done
[ -n "$disputed" ] && exit 0
[ "$fail" = 0 ] && [ "$pass" -gt 0 ]
