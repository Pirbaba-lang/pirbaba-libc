#!/bin/sh
# pirbaba-libc Step 1+2+3+4+5+6 tests: build demo +
# consumer + in-binary cases + alias_check (references
# every Step 5 alias by address), then assert stdout /
# exit codes. Build seconds are echoed per package so
# alias-module compile cost is visible in the CI log.
# Usage: PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
#        sh scripts/run_tests.sh
set -eu
cd "$(dirname "$0")/.."
PIRBABA="${PIRBABA:-pirbaba}"
if [ -z "${PIRBABA_HOME:-}" ]; then
  PIRBABA_HOME=$(dirname "$(command -v "$PIRBABA" 2>/dev/null || echo "$PIRBABA")")
  export PIRBABA_HOME
fi
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
pass=0; fail=0

build_pkg() { # dir
  (cd "$1" && rm -rf vendor pirbaba.lock && "$PIRBABA" fetch >/dev/null && "$PIRBABA" build >/dev/null)
}
for pkg in examples/demo examples/consumer tests/cases tests/alias_check tools/libc-check; do
  t0=$(date +%s)
  if build_pkg "$pkg"; then pass=$((pass+1)); echo "ok build $pkg ($(( $(date +%s) - t0 ))s)"
  else fail=$((fail+1)); echo "FAIL build $pkg"; fi
done

check() {
  name=$1; want=$2; out_sub=$3; shift 3
  set +e; "$@" >"$TMP/out" 2>"$TMP/err"; rc=$?; set -e
  ok=1
  [ "$rc" = "$want" ] || ok=0
  if [ "$out_sub" != "-" ]; then grep -qF -- "$out_sub" "$TMP/out" || ok=0; fi
  if [ "$ok" = 1 ]; then pass=$((pass+1)); echo "ok $name"
  else
    fail=$((fail+1)); echo "FAIL $name exit=$rc want=$want"
    echo "-- stdout:"; cat "$TMP/out"; echo "-- stderr:"; cat "$TMP/err"
  fi
}

# timeout: a hung thread test must FAIL CI, not hang it.
check "in-binary cases" 0 "PASS " timeout 120 tests/cases/libc-cases
check "demo" 0 "demo: file=pirbaba-libc clock=ok pipe=ping malloc=42 stat=reg wait=42 thread=42 sqrt=5 sig=1 platform=x86_64-glibc aio=11 sort=1..9 einval=22" timeout 60 examples/demo/demo
check "consumer" 0 "consumer: strlen=7 errno=2 clock=ok gai=127.0.0.1:80 thread=42 sqrt=5 platform=0 cchar=1 rt=ok div=3r2 einval=22" timeout 60 examples/consumer/consumer
check "alias_check" 0 "alias_check: 3536" timeout 60 tests/alias_check/alias-check
check "libc-check help" 0 "usage: libc-check" timeout 60 tools/libc-check/libc-check --help

# Step 9: C fixture verdicts (safe/warning/unsafe/
# static/malformed/json/readelf/real-world samples).
if TOOL="$PWD/tools/libc-check/libc-check" DEMO="$PWD/examples/demo/demo" CONSUMER="$PWD/examples/consumer/consumer" sh scripts/check_fixtures.sh; then
  pass=$((pass+1)); echo "ok check_fixtures"
else
  fail=$((fail+1)); echo "FAIL check_fixtures"
fi

echo "run_tests: $pass passed, $fail failed"
[ "$fail" = 0 ]
