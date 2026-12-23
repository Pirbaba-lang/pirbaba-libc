#!/bin/sh
# pirbaba-libc Step 1+2+3+4 tests: build demo + consumer +
# in-binary cases, then assert stdout / exit codes.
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
for pkg in examples/demo examples/consumer tests/cases; do
  if build_pkg "$pkg"; then pass=$((pass+1)); echo "ok build $pkg"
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
check "demo" 0 "demo: file=pirbaba-libc clock=ok pipe=ping malloc=42 stat=reg wait=42 thread=42 sqrt=5 sig=1" timeout 60 examples/demo/demo
check "consumer" 0 "consumer: strlen=7 errno=2 clock=ok gai=127.0.0.1:80 thread=42 sqrt=5" timeout 60 examples/consumer/consumer

echo "run_tests: $pass passed, $fail failed"
[ "$fail" = 0 ]
