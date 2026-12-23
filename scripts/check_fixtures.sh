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

echo_verdict() { # label
  verdict_line=$(grep '^verdict:' "$TMP/cur.out" | head -n 1)
  echo "  $1 $verdict_line (exit=$RC)"
}

build_fixture() { # name output cc-flags...
  name=$1
  out=$2
  shift 2
  if cc "$@" -o "$out" "$FIX/$name.c" 2>"$TMP/build-$name.log"; then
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

if [ -n "$DEMO" ]; then
  run_tool "$DEMO"
  expect_rc_in "real demo ($DEMO)" "0 1 2"
  expect_contains "real demo" "verdict: "
  echo_verdict "demo"
fi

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
