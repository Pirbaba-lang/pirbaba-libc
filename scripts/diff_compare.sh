#!/bin/sh
# Differential compare: Pirbaba dump vs real-libc oracle.
# Usage: ORACLE=tools/oracle/target/release/libc-oracle \
#        PIRBABA_DUMP=tools/dump/libc-dump sh scripts/diff_compare.sh
set -eu
cd "$(dirname "$0")/.."
ORACLE="${ORACLE:-tools/oracle/target/release/libc-oracle}"
PIRBABA_DUMP="${PIRBABA_DUMP:-tools/dump/libc-dump}"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
timeout 120 "$PIRBABA_DUMP" > "$TMP/pirbaba.txt"
timeout 120 "$ORACLE" > "$TMP/oracle.txt"
lines=$(wc -l < "$TMP/oracle.txt")
echo "differential lines: $lines"
if diff -u "$TMP/oracle.txt" "$TMP/pirbaba.txt" > "$TMP/diff.txt"; then
  echo "differential: exact $lines/$lines"
else
  echo "differential: MISMATCH"
  cat "$TMP/diff.txt"
  exit 1
fi
