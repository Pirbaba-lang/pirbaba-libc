#!/bin/sh
# pirbaba-libc Step 9: libc-check fixture verdicts.
# Builds the C fixtures in tools/libc-check/fixtures/ with
# known hardening flags and asserts libc-check's verdict,
# exit code and key findings for each, plus JSON mode,
# malformed-input handling, a readelf differential
# cross-check, real-world samples (/bin/true, libc.so.6,
# optional demo binary) and an aarch64 build when a cross
# compiler is present.
# Exit codes under test: 0 SAFE, 1 WARNING, 2 UNSAFE,
# 3 MALFORMED. The static and aarch64 fixtures are soft:
# when the toolchain cannot build them the script says so
# explicitly and does not count them as passes.
# Usage: TOOL=/path/to/libc-check [DEMO=/path/to/demo] \
#        sh scripts/check_fixtures.sh
set -eu

if [ -z "${TOOL:-}" ]; then
  echo "check_fixtures: TOOL must point to the built libc-check binary" >&2
  exit 1
fi
DEMO="${DEMO:-}"
CONSUMER="${CONSUMER:-}"
# Resolve relative paths before cd so callers may pass paths
# relative to their own working directory. A bare name (no
# slash) is left for PATH lookup.
case "$TOOL" in
  /*) ;;
  */*) TOOL="$PWD/$TOOL" ;;
esac
case "$DEMO" in
  ""|/*) ;;
  */*) DEMO="$PWD/$DEMO" ;;
esac
case "$CONSUMER" in
  ""|/*) ;;
  */*) CONSUMER="$PWD/$CONSUMER" ;;
esac
if [ ! -x "$TOOL" ] && ! command -v "$TOOL" >/dev/null 2>&1; then
  echo "check_fixtures: TOOL not executable: $TOOL" >&2
  exit 1
fi

cd "$(dirname "$0")/.."
FIX=tools/libc-check/fixtures
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
checks=0
failures=0
RC=0

pass() {
  checks=$((checks + 1))
  echo "ok $1"
}

fail() {
  checks=$((checks + 1))
  failures=$((failures + 1))
  echo "FAIL $1"
}

dump_cur() {
  echo "-- tool stdout:"
  cat "$TMP/cur.out"
  echo "-- tool stderr:"
  cat "$TMP/cur.err"
}

# Expected-nonzero tool runs must not trip set -e: capture
# stdout/stderr and the exit code, assert afterwards.
run_tool() {
  set +e
  "$TOOL" "$@" >"$TMP/cur.out" 2>"$TMP/cur.err"
  RC=$?
  set -e
}

expect_rc() { # name want
  if [ "$RC" = "$2" ]; then
    pass "$1 exit=$2"
  else
    fail "$1 exit=$RC want=$2"
    dump_cur
  fi
}

expect_rc_in() { # name "rc rc ..."
  case " $2 " in
    *" $RC "*)
      pass "$1 exit=$RC (allowed: $2)"
      ;;
    *)
      fail "$1 exit=$RC want one of: $2"
      dump_cur
      ;;
  esac
}

expect_contains() { # name fixed-string [file]
  file=${3:-"$TMP/cur.out"}
  if grep -qF -- "$2" "$file"; then
    pass "$1 contains '$2'"
  else
    fail "$1 missing '$2'"
    echo "-- $file:"
    cat "$file"
  fi
}

expect_matches() { # name extended-regex [file]
  file=${3:-"$TMP/cur.out"}
  if grep -qE -- "$2" "$file"; then
    pass "$1 matches '$2'"
  else
    fail "$1 no match for '$2'"
    echo "-- $file:"
    cat "$file"
  fi
}

expect_not_contains() { # name fixed-string [file]
  file=${3:-"$TMP/cur.out"}
  if grep -qF -- "$2" "$file"; then
    fail "$1 unexpectedly contains '$2'"
    echo "-- $file:"
    cat "$file"
  else
    pass "$1 lacks '$2'"
  fi
}

echo_verdict() { # label
  verdict_line=$(grep '^verdict:' "$TMP/cur.out" | head -n 1)
  echo "  $1 $verdict_line (exit=$RC)"
}

build_fixture() { # name output cc-flags...
  name=$1
  out=$2
  shift 2
  # Source before flags: -l<lib> must follow the object that
  # references it, or ld --as-needed drops the library and
  # the link fails with undefined references (Step 10
  # libmain/libfn, CI 51283766734).
  if cc -o "$out" "$FIX/$name.c" "$@" 2>"$TMP/build-$name.log"; then
    pass "build $name.c"
    if [ -s "$TMP/build-$name.log" ]; then
      sed 's/^/  build: /' "$TMP/build-$name.log"
    fi
  else
    fail "build $name.c"
    cat "$TMP/build-$name.log"
    echo "check_fixtures: $checks checks, $failures failed"
    echo "check_fixtures: FAIL"
    exit 1
  fi
}

# --- safe: PIE + NX + full RELRO + canary + fortify -------
build_fixture safe "$TMP/safe" \
  -O2 -fPIE -pie -fstack-protector-strong \
  -D_FORTIFY_SOURCE=2 -Wl,-z,relro,-z,now
run_tool "$TMP/safe"
expect_rc "safe" 0
expect_contains "safe" "verdict: SAFE"
expect_contains "safe" "pie=1"
expect_contains "safe" "nx=1"
expect_contains "safe" "relro=2"
expect_contains "safe" "canary=1"
expect_matches "safe" 'fortify=[1-9]'

# --- warning: one CRITICAL import, PIE + NX, no canary ----
build_fixture warning "$TMP/warning" \
  -O2 -fPIE -pie -fno-stack-protector \
  -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0
run_tool "$TMP/warning"
expect_rc "warning" 1
expect_contains "warning" "verdict: WARNING"
expect_contains "warning" "strcpy"
expect_contains "warning" "pie=1"
expect_contains "warning" "nx=1"
expect_contains "warning" "canary=0"

# --- unsafe: dangerous imports, every mitigation off ------
build_fixture unsafe "$TMP/unsafe" \
  -w -O0 -no-pie -fno-stack-protector \
  -Wl,-z,execstack -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0
run_tool "$TMP/unsafe"
expect_rc "unsafe" 2
expect_contains "unsafe" "verdict: UNSAFE"
expect_contains "unsafe" "gets"
expect_contains "unsafe" "strcpy"
expect_contains "unsafe" "strcat"
expect_contains "unsafe" "sprintf"
expect_contains "unsafe" "system"
expect_contains "unsafe" "pie=0"
expect_contains "unsafe" "nx=0"
expect_contains "unsafe" "canary=0"

# --- static: no dynamic imports, verdict capped (soft) ----
if cc -static -O2 -o "$TMP/staticbin" "$FIX/static.c" \
     2>"$TMP/build-static.log"; then
  pass "build static.c (-static)"
  run_tool "$TMP/staticbin"
  expect_rc "static" 1
  expect_contains "static" "verdict: WARNING"
else
  echo "static-build-unavailable: cc -static failed;" \
       "static fixture skipped (soft, not counted as pass)"
  sed 's/^/  /' "$TMP/build-static.log"
fi

# --- JSON mode ---------------------------------------------
run_tool --json "$TMP/safe"
expect_rc "json safe" 0
expect_contains "json safe" '"verdict":"SAFE"'
run_tool --json "$TMP/unsafe"
expect_rc "json unsafe" 2
expect_contains "json unsafe" '"verdict":"UNSAFE"'

# --- malformed inputs: exit exactly 3, never a crash ------
# (101 would be a Pirbaba trap, 139 a segfault; 3 proves the
# parser rejected the input cleanly.)
head -c 20 "$TMP/safe" >"$TMP/trunc"
printf 'not an elf at all........' >"$TMP/notelf"
: >"$TMP/empty"
for bad in trunc notelf empty; do
  run_tool "$TMP/$bad"
  expect_rc "malformed $bad" 3
  expect_contains "malformed $bad" "verdict: MALFORMED"
done

# --- readelf differential cross-check ----------------------
if command -v readelf >/dev/null 2>&1; then
  readelf -lW "$TMP/safe" >"$TMP/safe.phdrs"
  stack_line=$(grep 'GNU_STACK' "$TMP/safe.phdrs" || true)
  case "$stack_line" in
    *RWE*)
      fail "readelf safe GNU_STACK executable, tool said nx=1"
      echo "  $stack_line"
      ;;
    *GNU_STACK*)
      pass "readelf agrees safe GNU_STACK non-executable (nx=1)"
      ;;
    *)
      fail "readelf safe has no GNU_STACK header"
      ;;
  esac
  expect_contains "readelf agrees safe" "GNU_RELRO" "$TMP/safe.phdrs"
  readelf --dyn-syms -W "$TMP/unsafe" >"$TMP/unsafe.syms"
  expect_matches "readelf agrees unsafe imports" \
    '[[:space:]]gets(@|$)' "$TMP/unsafe.syms"
else
  echo "readelf unavailable: differential cross-check" \
       "skipped (soft, not counted)"
fi

# --- real-world samples ------------------------------------
run_tool /bin/true
expect_rc_in "real /bin/true" "0 1"
expect_contains "real /bin/true" "verdict: "
echo_verdict "/bin/true"

LIBC=""
if [ -f /lib/x86_64-linux-gnu/libc.so.6 ]; then
  LIBC=/lib/x86_64-linux-gnu/libc.so.6
elif command -v ldconfig >/dev/null 2>&1; then
  LIBC=$(ldconfig -p |
    awk '/libc\.so\.6 \(libc6,x86-64\)/ { print $NF; exit }')
  if [ -z "$LIBC" ]; then
    LIBC=$(ldconfig -p |
      awk '/libc\.so\.6/ { print $NF; exit }')
  fi
fi
if [ -n "$LIBC" ] && [ -f "$LIBC" ]; then
  run_tool "$LIBC"
  expect_rc_in "real libc.so.6 ($LIBC)" "0 1 2"
  expect_contains "real libc.so.6" "verdict: "
  echo_verdict "libc.so.6"
else
  echo "libc.so.6 not found: real-world libc check" \
       "skipped (soft, not counted)"
fi

# --- Step 10: own-binary dangerous-import report ---------
# Measurement, not a gate: Pirbaba splice builds import
# the whole wrapper surface (LC29, no dead-import
# pruning), so our own binaries verdict UNSAFE. Report
# counts + names honestly; never allowlist ourselves.
for own in "libc-check:$TOOL" "demo:$DEMO" "consumer:$CONSUMER"; do
  own_name=${own%%:*}
  own_path=${own#*:}
  if [ -n "$own_path" ] && [ -f "$own_path" ]; then
    run_tool "$own_path"
    expect_rc_in "own-binary $own_name" "0 1 2"
    own_verdict=$(sed -n 's/^verdict: //p' "$TMP/cur.out" | head -n 1)
    own_crit=$(sed -n 's/^imports:.* critical=\([0-9]*\).*/\1/p' "$TMP/cur.out")
    own_high=$(sed -n 's/^imports:.* high=\([0-9]*\).*/\1/p' "$TMP/cur.out")
    own_names=$(grep -E '^- \[(CRITICAL|HIGH)\]' "$TMP/cur.out" |
      sed 's/^- \[[A-Z]*\] \([^:]*\):.*/\1/' | tr '\n' ' ')
    echo "own-binary $own_name verdict=$own_verdict critical=$own_crit high=$own_high dangerous: $own_names"
    pass "own-binary report $own_name"
  fi
done

# --- Step 10: needed-library graph (one level) -----------
# Hardened libmain + $ORIGIN RUNPATH against a safe .so
# (SAFE), a dangerous .so gets/system (WARNING from the
# graph alone), and a missing .so (WARNING, MISSING).
if cc -shared -fPIC -O2 -fstack-protector-strong \
     -D_FORTIFY_SOURCE=2 -o "$TMP/libsafe.so" \
     "$FIX/libsafe.c" 2>"$TMP/build-libsafe.log" &&
   cc -shared -fPIC -w -O0 -fno-stack-protector \
     -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0 \
     -o "$TMP/libdanger.so" "$FIX/libdanger.c" \
     2>"$TMP/build-libdanger.log"; then
  pass "build libsafe.so + libdanger.so"
else
  fail "build libsafe.so + libdanger.so"
  cat "$TMP/build-libsafe.log" "$TMP/build-libdanger.log"
fi
build_fixture libmain "$TMP/need-safe" \
  -O2 -fPIE -pie -fstack-protector-strong \
  -D_FORTIFY_SOURCE=2 -Wl,-z,relro,-z,now \
  -L"$TMP" -lsafe -Wl,-rpath,'$ORIGIN'
run_tool "$TMP/need-safe"
expect_rc "graph safe-lib" 0
expect_contains "graph safe-lib" "verdict: SAFE"
expect_contains "graph safe-lib" "graph:"
expect_matches "graph safe-lib" 'libsafe\.so -> .*crit=0 high=0'
run_tool --json "$TMP/need-safe"
expect_rc "graph safe-lib json" 0
expect_contains "graph safe-lib json" '"missing":0'
expect_contains "graph safe-lib json" '"graph_critical":0'
build_fixture libmain "$TMP/need-danger" \
  -O2 -fPIE -pie -fstack-protector-strong \
  -D_FORTIFY_SOURCE=2 -Wl,-z,relro,-z,now \
  -L"$TMP" -ldanger -Wl,-rpath,'$ORIGIN'
run_tool "$TMP/need-danger"
expect_rc "graph danger-lib" 1
expect_contains "graph danger-lib" "verdict: WARNING"
expect_matches "graph danger-lib" 'libdanger\.so -> .*crit=1 high=1'
expect_contains "graph danger-lib" \
  "dangerous imports inside needed library"
run_tool --json "$TMP/need-danger"
expect_rc "graph danger-lib json" 1
expect_contains "graph danger-lib json" '"graph_critical":1'
expect_contains "graph danger-lib json" '"graph_high":1'
build_fixture libmain "$TMP/need-missing" \
  -O2 -fPIE -pie -fstack-protector-strong \
  -D_FORTIFY_SOURCE=2 -Wl,-z,relro,-z,now \
  -L"$TMP" -lsafe -Wl,-rpath,'$ORIGIN/nowhere'
run_tool "$TMP/need-missing"
expect_rc "graph missing-lib" 1
expect_contains "graph missing-lib" "verdict: WARNING"
expect_contains "graph missing-lib" "libsafe.so -> MISSING"
run_tool --json "$TMP/need-missing"
expect_rc "graph missing-lib json" 1
expect_contains "graph missing-lib json" '"missing":1'

# --- Step 10: recursive scan ------------------------------
# Tree: safe + warning + unsafe + text + sub/safe-copy +
# sub/note + symlink-to-sub (counted, not followed).
mkdir -p "$TMP/tree/sub"
cp "$TMP/safe" "$TMP/tree/safe"
cp "$TMP/warning" "$TMP/tree/warning"
cp "$TMP/unsafe" "$TMP/tree/unsafe"
printf 'not a binary\n' >"$TMP/tree/readme.txt"
cp "$TMP/safe" "$TMP/tree/sub/safe-copy"
printf 'note\n' >"$TMP/tree/sub/note.md"
ln -s sub "$TMP/tree/linkdir"
run_tool -r "$TMP/tree"
expect_rc "recursive tree" 2
expect_contains "recursive tree" \
  "summary: safe=2 warning=1 unsafe=1 malformed=0 skipped=2 excluded=0 symlink_dirs=1 capped=0 audited=4 strict=0 worst=UNSAFE"
expect_contains "recursive tree" "worst offenders:"
expect_matches "recursive tree" "^- UNSAFE risk=[0-9]+ $TMP/tree/unsafe\$"
run_tool --json --recursive "$TMP/tree"
expect_rc "recursive tree json" 2
expect_contains "recursive tree json" \
  '"summary":{"safe":2,"warning":1,"unsafe":1,"malformed":0,"skipped":2,"excluded":0,"symlink_dirs":1,"capped":0,"audited":4,"strict":0,"worst":"UNSAFE"}'
run_tool --quiet -r "$TMP/tree"
expect_rc "recursive quiet" 2
expect_contains "recursive quiet" "summary: safe=2"
expect_not_contains "recursive quiet" "verdict: SAFE"
expect_not_contains "recursive quiet" "file: $TMP/tree/safe"

# --- Step 10: strict + quiet + help -----------------------
run_tool --strict "$TMP/warning"
expect_rc "strict warning" 2
expect_contains "strict warning" "verdict: WARNING"
run_tool --strict "$TMP/safe"
expect_rc "strict safe" 0
run_tool --strict --quiet "$TMP/warning"
expect_rc "strict quiet warning" 2
expect_contains "strict quiet warning" "strict=1"
run_tool --quiet "$TMP/safe"
expect_rc "quiet safe" 0
expect_contains "quiet safe" "summary: safe=1"
expect_not_contains "quiet safe" "verdict:"
run_tool --help
expect_rc "help" 0
expect_contains "help" "--recursive"
expect_contains "help" "--strict"
expect_contains "help" "--quiet"
run_tool --bogus-option
expect_rc "unknown option" 3
expect_contains "unknown option" "unknown option: --bogus-option"

# --- Step 11: transitive graph (chain + cycle) ----------
# main -> libchain (safe) -> libdanger (gets/system)
# (+ libc -> ld-linux system nodes: graph_nodes=4,
# graph_depth=4 on the CI runner):
# WARNING at default depth, SAFE at --depth 1 and 0.
if cc -shared -fPIC -O2 -fstack-protector-strong \
     -D_FORTIFY_SOURCE=2 -o "$TMP/libchain.so" \
     "$FIX/libchain.c" -L"$TMP" -ldanger \
     -Wl,-rpath,'$ORIGIN' 2>"$TMP/build-libchain.log"; then
  pass "build libchain.so"
else
  fail "build libchain.so"
  cat "$TMP/build-libchain.log"
fi
build_fixture libchainmain "$TMP/need-chain" \
  -O2 -fPIE -pie -fstack-protector-strong \
  -D_FORTIFY_SOURCE=2 -Wl,-z,relro,-z,now \
  -L"$TMP" -lchain -Wl,-rpath,'$ORIGIN'
run_tool "$TMP/need-chain"
expect_rc "graph chain depth-default" 1
expect_contains "graph chain depth-default" "verdict: WARNING"
expect_matches "graph chain depth-default" \
  '\[d1\] libchain\.so -> .*crit=0 high=0'
expect_matches "graph chain depth-default" \
  '\[d2\] libdanger\.so -> .*crit=1 high=1'
run_tool --json "$TMP/need-chain"
expect_rc "graph chain json" 1
expect_contains "graph chain json" '"graph_critical":1'
expect_contains "graph chain json" '"graph_high":1'
expect_contains "graph chain json" '"graph_nodes":4'
expect_contains "graph chain json" '"graph_depth":4'
expect_contains "graph chain json" '"missing":0'
run_tool --depth 1 "$TMP/need-chain"
expect_rc "graph chain depth1" 0
expect_contains "graph chain depth1" "verdict: SAFE"
expect_not_contains "graph chain depth1" "libdanger"
run_tool --depth 0 "$TMP/need-chain"
expect_rc "graph chain depth0" 0
expect_contains "graph chain depth0" "verdict: SAFE"
expect_not_contains "graph chain depth0" "graph:"
# Cycle A <-> B (B imports system): terminates via the
# visited-set guard, WARNING from depth-2 danger.
if cc -shared -fPIC -w -O0 -fno-stack-protector \
     -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0 \
     -o "$TMP/libcyc_b.so" "$FIX/libcyc_b.c" \
     2>"$TMP/build-libcyc_b.log" &&
   cc -shared -fPIC -O2 -fstack-protector-strong \
     -D_FORTIFY_SOURCE=2 -o "$TMP/libcyc_a.so" \
     "$FIX/libcyc_a.c" -L"$TMP" -lcyc_b \
     -Wl,-rpath,'$ORIGIN' 2>"$TMP/build-libcyc_a.log" &&
   cc -shared -fPIC -w -O0 -fno-stack-protector \
     -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0 \
     -o "$TMP/libcyc_b.so" "$FIX/libcyc_b.c" \
     -L"$TMP" -lcyc_a -Wl,-rpath,'$ORIGIN' \
     2>"$TMP/build-libcyc_b2.log"; then
  pass "build libcyc_a.so + libcyc_b.so (cycle)"
else
  fail "build libcyc_a.so + libcyc_b.so (cycle)"
  cat "$TMP/build-libcyc_b.log" "$TMP/build-libcyc_a.log" \
      "$TMP/build-libcyc_b2.log" 2>/dev/null || true
fi
build_fixture libcycmain "$TMP/need-cycle" \
  -O2 -fPIE -pie -fstack-protector-strong \
  -D_FORTIFY_SOURCE=2 -Wl,-z,relro,-z,now \
  -L"$TMP" -lcyc_a -Wl,-rpath,'$ORIGIN'
run_tool "$TMP/need-cycle"
expect_rc "graph cycle" 1
expect_contains "graph cycle" "verdict: WARNING"
expect_matches "graph cycle" \
  '\[d2\] libcyc_b\.so -> .*crit=0 high=1'
expect_contains "graph cycle" "already visited (cycle guard)"

# --- Step 11: --exclude in recursive scan -----------------
run_tool -r --exclude unsafe --exclude '*.md' "$TMP/tree"
expect_rc "exclude tree" 1
expect_contains "exclude tree" \
  "summary: safe=2 warning=1 unsafe=0 malformed=0 skipped=1 excluded=2 symlink_dirs=1 capped=0 audited=3 strict=0 worst=WARNING"
run_tool -r --exclude sub "$TMP/tree"
expect_rc "exclude dir" 2
expect_contains "exclude dir" \
  "summary: safe=1 warning=1 unsafe=1 malformed=0 skipped=1 excluded=1 symlink_dirs=1 capped=0 audited=3 strict=0 worst=UNSAFE"
run_tool --json -r --exclude unsafe "$TMP/tree"
expect_rc "exclude json" 1
expect_contains "exclude json" '"excluded":1'

# --- Step 11: SARIF output --------------------------------
run_tool --format sarif "$TMP/unsafe"
expect_rc "sarif unsafe" 2
expect_contains "sarif unsafe" '"version":"2.1.0"'
expect_contains "sarif unsafe" '"name":"libc-check"'
expect_contains "sarif unsafe" '"ruleId":"libc-check/unsafe"'
expect_contains "sarif unsafe" '"level":"error"'
expect_contains "sarif unsafe" "\"uri\":\"$TMP/unsafe\""
run_tool --format sarif "$TMP/safe"
expect_rc "sarif safe" 0
expect_contains "sarif safe" '"results":['
expect_not_contains "sarif safe" '"ruleId":"libc-check/unsafe","level"'
run_tool --format sarif -r "$TMP/tree"
expect_rc "sarif tree" 2
expect_contains "sarif tree" '"ruleId":"libc-check/unsafe"'
expect_contains "sarif tree" '"ruleId":"libc-check/warning"'
expect_not_contains "sarif tree" "summary:"
run_tool --format sarif "$TMP/warning" "$TMP/unsafe"
expect_rc "sarif multi" 2
expect_contains "sarif multi" '"ruleId":"libc-check/warning"'
expect_contains "sarif multi" '"ruleId":"libc-check/unsafe"'
if command -v jq >/dev/null 2>&1; then
  if jq -e '.version == "2.1.0" and (.runs[0].results | length) == 2' \
       "$TMP/cur.out" >/dev/null; then
    pass "sarif multi valid JSON (jq, 2 results)"
  else
    fail "sarif multi valid JSON (jq, 2 results)"
    cat "$TMP/cur.out"
  fi
else
  echo "jq unavailable: sarif JSON validity soft-skipped"
fi

# --- Step 11: invalid option values -----------------------
run_tool --depth 99 "$TMP/safe"
expect_rc "depth too large" 3
run_tool --depth abc "$TMP/safe"
expect_rc "depth not numeric" 3
run_tool --depth
expect_rc "depth missing value" 3
run_tool --format yaml "$TMP/safe"
expect_rc "format invalid" 3
run_tool --exclude
expect_rc "exclude missing value" 3
run_tool --help
expect_rc "help step11" 0
expect_contains "help step11" "--depth"
expect_contains "help step11" "--exclude"
expect_contains "help step11" "--format"

# --- aarch64 cross build (soft) ----------------------------
if command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
  if aarch64-linux-gnu-gcc \
       -O2 -fPIE -pie -fstack-protector-strong \
       -D_FORTIFY_SOURCE=2 -Wl,-z,relro,-z,now \
       -o "$TMP/safe-aarch64" "$FIX/safe.c" \
       2>"$TMP/build-aarch64.log"; then
    pass "build safe.c (aarch64)"
    run_tool "$TMP/safe-aarch64"
    expect_rc_in "aarch64 safe" "0 1"
    expect_contains "aarch64 safe" "machine=aarch64"
    expect_matches "aarch64 safe" '^verdict: (SAFE|WARNING)'
  else
    echo "aarch64 fixture: compiler present but build" \
         "failed (soft, not counted as pass)"
    sed 's/^/  /' "$TMP/build-aarch64.log"
  fi
else
  echo "aarch64 fixture: compiler unavailable, skipped" \
       "(cross job covers)"
fi

echo "check_fixtures: $checks checks, $failures failed"
if [ "$failures" = 0 ]; then
  echo "check_fixtures: PASS"
else
  echo "check_fixtures: FAIL"
  exit 1
fi
