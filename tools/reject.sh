#!/usr/bin/env bash
# Check that both reference tools reject every case of the reject corpus for
# the recorded reason at the recorded phase, and accept every positive twin.
#
#   nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} \
#     -c tools/reject.sh [--disputed] [case ...]
#   tools/reject.sh --self-test
#
# Phases: analyse, elaborate, and for NVC initialise (`nvc -r --stop-time=0ns`,
# which reports multiple sources on unresolved signals). A case fails if a tool
# accepts it, rejects it at another phase or in another file, rejects it with a
# message that does not match its `expect` line, crashes (signal, internal
# error, bug report) or times out; if its `seeded` text is not the defect line;
# or if its twin is not accepted by both tools. --disputed checks that each tool
# still does what disputed.txt records (`accept`, `reject` or `crash`) and fails
# on any drift. --self-test runs the script against fake
# tools to show that crashes, wrong messages and acceptances fail.
#
# MANIFEST selects another manifest and REJECT_DIR another corpus directory.
# LOGS=DIR keeps each tool's log as DIR/CASE.TOOL.log (see tools/reject_record.py).
# TIMEOUT sets the per-command limit in seconds (default 60). Tool versions other
# than the pin are an error unless ALLOW_UNPINNED=1. Exits non-zero on a
# malformed manifest, an unknown case name or any failure.
#
# The script uses `set -u` without `-e`: tool failures are expected outcomes,
# so each step's status is captured and reported explicitly instead.
set -u -o pipefail

root=$(cd "$(dirname "$0")/.." && pwd)

self_test() {
  local tmp fake case_dir out status=0
  tmp=$(mktemp -d)
  fake=$tmp/bin
  case_dir=$tmp/reject
  mkdir -p "$fake" "$case_dir/demo"
  # A fake tool behaves as the `-- FAKE <tool> <mode>` comment in the analysed file says.
  for tool in nvc ghdl; do
    cat >"$fake/$tool" <<EOF
#!/usr/bin/env bash
case " \$* " in *" --version "*) [ $tool = nvc ] && echo "nvc 1.23.1" || echo "GHDL 6.1.0"; exit 0 ;; esac
for arg in "\$@"; do [ -f "\$arg" ] && file=\$arg; done
[ -n "\${file:-}" ] || exit 0
mode=\$(sed -n 's/.*-- FAKE $tool \([a-z-]*\).*/\1/p' "\$file" | head -n1)
case \$mode in
  reject) echo "** Error: no visible declaration for FOO"; echo "\$file:2:1:error: no declaration for \"foo\""; exit 1 ;;
  wrong) echo "** Error: something unrelated"; echo "\$file:2:1:error: something unrelated"; exit 1 ;;
  bug) echo "******************** GHDL Bug occurred ***"; echo "Please report this bug"; exit 1 ;;
  signal) kill -SEGV \$\$ ;;
  *) exit 0 ;;
esac
EOF
    chmod +x "$fake/$tool"
  done
  local -a cases=("good:reject:reject:PASS" "nvc-accepts:accept:reject:FAIL" "nvc-bug:bug:reject:FAIL"
                  "ghdl-signal:reject:signal:FAIL" "wrong-reason:reject:wrong:FAIL")
  : >"$case_dir/manifest.txt"
  for spec in "${cases[@]}"; do
    IFS=: read -r name nvc_mode ghdl_mode _ <<<"$spec"
    printf 'entity e is end;\n-- FAKE nvc %s -- FAKE ghdl %s\n' "$nvc_mode" "$ghdl_mode" >"$case_dir/demo/$name.vhd"
    cat >>"$case_dir/manifest.txt" <<EOF
case $name
stage bind
class undeclared-name
file work demo/$name.vhd
defect demo/$name.vhd 2
seeded -- FAKE nvc $nvc_mode -- FAKE ghdl $ghdl_mode
fix 2 -- FAKE nvc accept -- FAKE ghdl accept
reject nvc analyse
reject ghdl analyse
expect nvc no visible declaration for FOO
expect ghdl no declaration for "foo"

EOF
  done
  out=$(PATH=$fake:$PATH REJECT_DIR=$case_dir MANIFEST=$case_dir/manifest.txt TIMEOUT=10 bash "$0" 2>&1)
  for spec in "${cases[@]}"; do
    IFS=: read -r name _ _ want <<<"$spec"
    if grep -q "^$want $name " <<<"$out"; then
      echo "self-test: $name ${want} as expected"
    else
      echo "self-test: $name expected $want"; status=1
    fi
  done
  grep -q "^FAIL nvc-bug .*nvc crash" <<<"$out" || { echo "self-test: bug report not classified as crash"; status=1; }
  grep -q "^FAIL ghdl-signal .*ghdl crash" <<<"$out" || { echo "self-test: signal not classified as crash"; status=1; }
  grep -q "^FAIL wrong-reason .*message" <<<"$out" || { echo "self-test: wrong message not reported"; status=1; }
  if [ $status != 0 ]; then printf '%s\n' "$out"; fi
  rm -rf "$tmp"
  exit $status
}

[ "${1:-}" = --self-test ] && self_test

dir=${REJECT_DIR:-$root/crates/downto/tests/reject}
disputed=
if [ "${1:-}" = --disputed ]; then disputed=1; shift; fi
if [ -n "$disputed" ]; then default=$dir/disputed.txt; else default=$dir/manifest.txt; fi
manifest=${MANIFEST:-$default}
pinned_nvc="nvc 1.23.1"
pinned_ghdl="GHDL 6.1.0"
limit=${TIMEOUT:-60}
logs=${LOGS:-}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
[ -z "$logs" ] || mkdir -p "$logs"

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
    stage|class|file|top|defect|site|seeded|fix|reject|accept|crash|expect|note)
      [ "$current" -ge 0 ] || bad "line outside a case"
      case $kind in
        stage) case ${arg:-} in bind|types|eval|elab) ;; *) bad "unknown stage" ;; esac ;;
        file) [ -n "$rest" ] && [ -f "$dir/$rest" ] || bad "missing file" ;;
        defect) [ -f "$dir/${arg:-}" ] && [ "${rest:-0}" -gt 0 ] 2>/dev/null || bad "bad defect" ;;
        site) [ -f "$dir/${arg:-}" ] && [ "${rest:-0}" -gt 0 ] 2>/dev/null || bad "bad site" ;;
        fix) [ "${arg:-0}" -gt 0 ] 2>/dev/null || bad "bad fix line" ;;
        reject) case "${arg:-} ${rest:-}" in
            nvc\ analyse|nvc\ elaborate|nvc\ initialise|ghdl\ analyse|ghdl\ elaborate) ;;
            *) bad "bad reject" ;;
          esac ;;
        accept|crash) case ${arg:-} in nvc|ghdl) ;; *) bad "bad $kind" ;; esac
          [ -n "$disputed" ] || [ "$kind" = accept ] || bad "a gated case cannot crash a tool" ;;
        expect) case ${arg:-} in nvc|ghdl) [ -n "$rest" ] || bad "empty expect" ;; *) bad "bad expect" ;; esac ;;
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

# Classify the outcome of one tool command: ok, timeout, crash or reject.
outcome() { # status log
  if [ "$1" = 0 ]; then echo ok
  elif [ "$1" = 142 ]; then echo timeout
  elif [ "$1" -ge 128 ]; then echo crash
  elif grep -qE 'Bug occurred|INTERNAL_ERROR|Please report this bug|please report|Caught signal|STORAGE_ERROR|raised [A-Z_.]+ :' "$2"; then echo crash
  else echo reject
  fi
}

# run TOOL CASEDIR SRCROOT -> sets phase (accept|analyse|elaborate|initialise|
# timeout|crash|run-error), culprit (file that failed analysis) and log.
run() {
  local tool=$1 cdir=$2 src=$3 lib path status kind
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
    kind=$(outcome "$status" "$log")
    case $kind in
      ok) ;;
      reject) phase=analyse; culprit=$path; return ;;
      *) phase=$kind; return ;;
    esac
  done
  [ -n "$top" ] || return
  local tlib=${top%% *} rest=${top#* } unit generics=() g
  unit=${rest%% *}
  [ "$unit" = "$rest" ] || for g in ${rest#* }; do generics+=("-g$g"); done
  case $tool in
    nvc) (cd "$cdir" && with_limit nvc --std=2008 --work="$tlib:$lib_dir/$tlib" -L "$lib_dir" -e ${generics[@]+"${generics[@]}"} "$unit") >>"$log" 2>&1 ;;
    # `ghdl -e` with the LLVM JIT backend does not run elaboration; --elab-run does.
    ghdl) (cd "$cdir" && with_limit ghdl --elab-run --std=08 --work="$tlib" --workdir="$lib_dir" -P"$lib_dir" "$unit" ${generics[@]+"${generics[@]}"} --no-run) >>"$log" 2>&1 ;;
  esac
  status=$?
  kind=$(outcome "$status" "$log")
  case $kind in
    ok) ;;
    reject) phase=elaborate; return ;;
    *) phase=$kind; return ;;
  esac
  # NVC checks driver resolution when it initialises the design.
  if [ "$tool" = nvc ]; then
    local before
    before=$(wc -l <"$log")
    (cd "$cdir" && with_limit nvc --std=2008 --work="$tlib:$lib_dir/$tlib" -L "$lib_dir" -r "$unit" --stop-time=0ns) >>"$log" 2>&1
    status=$?
    kind=$(outcome "$status" "$log")
    case $kind in
      ok) ;;
      reject) if tail -n +"$((before + 1))" "$log" | grep -q '(init)'; then phase=initialise; else phase=run-error; fi ;;
      *) phase=$kind ;;
    esac
  fi
}

check_case() { # index
  local name=${names[$1]} cdir=$work/${names[$1]} kind arg rest line
  local stage= class= defect_path= defect_line= seeded= has_seeded= fix_line= fix_text= problems= detail= tool want expect actual
  local -a wants=() expects=()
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
      seeded) has_seeded=1; seeded=${line#seeded}; seeded=${seeded# } ;;
      fix) fix_line=$arg; fix_text=${line#fix }; fix_text=${fix_text#* } ;;
      reject) wants+=("$arg:$rest") ;;
      accept|crash) wants+=("$arg:$kind") ;;
      expect) expects+=("$arg:${line#expect $arg }") ;;
    esac
  done <<<"${bodies[$1]}"
  [ -n "$stage" ] && [ -n "$class" ] && [ ${#files[@]} -gt 0 ] && [ -n "$defect_path" ] || {
    echo "FAIL $name incomplete case"; return; }
  [ ${#wants[@]} = 2 ] || { echo "FAIL $name needs one verdict line per tool"; return; }
  actual=$(sed -n "${defect_line}p" "$dir/$defect_path")
  if [ -z "$has_seeded" ]; then
    problems+=" no seeded line;"
  elif [ "$actual" != "$seeded" ]; then
    problems+=" line $defect_line is not the seeded text;"
  fi
  if [ -n "$fix_line" ] && [ "$fix_line" != "$defect_line" ]; then
    problems+=" fix replaces line $fix_line, not defect line $defect_line;"
  elif [ -n "$fix_line" ] && [ "$fix_text" = "$seeded" ]; then
    problems+=" fix equals the seeded text;"
  fi

  mkdir -p "$cdir"
  for tool in nvc ghdl; do
    run "$tool" "$cdir/case" "$dir"
    [ -z "$logs" ] || cp "$log" "$logs/$name.$tool.log"
    want= expect=
    for w in "${wants[@]}"; do [ "${w%%:*}" != "$tool" ] || want=${w#*:}; done
    for e in ${expects[@]+"${expects[@]}"}; do [ "${e%%:*}" != "$tool" ] || expect=${e#*:}; done
    detail+=" $tool:$phase"
    local problem=
    if [ "$phase" != "$want" ]; then
      problem=" $tool $phase, expected $want;"
    elif [ "$phase" = analyse ] && [ "$culprit" != "$defect_path" ]; then
      problem=" $tool rejected $culprit, expected $defect_path;"
    elif [ "$phase" != accept ] && [ "$phase" != crash ]; then
      if [ -z "$expect" ]; then
        problem=" no expect line for $tool;"
      elif ! grep -qE -- "$expect" "$log"; then
        problem=" $tool message does not match expect;"
      fi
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
        problems+=" twin: $tool $phase;"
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
for tool in nvc ghdl; do
  echo "# $tool: $(grep -oE "^PASS .* $tool:[a-z-]+" "$out" | sed "s/.* $tool://" | sort | uniq -c | tr '\n' ' ')"
done
[ "$fail" = 0 ] && [ "$pass" -gt 0 ]
