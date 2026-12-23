#!/bin/sh
# Compare one platform column of the Pirbaba platform
# dump against the Rust platform-oracle output for
# that target. Usage:
#   PLATFORM_ID=1 PLATFORM_DUMP=tools/platform_dump/libc-platform-dump \
#   sh scripts/platform_compare.sh <label> <oracle command...>
# The oracle command may be a qemu invocation.
set -eu
cd "$(dirname "$0")/.."
label=$1; shift
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
timeout 120 "$PLATFORM_DUMP" > "$TMP/all.txt"
awk -v p="P$PLATFORM_ID" '$1 == p { sub(/^[^ ]+ /, ""); print }' \
  "$TMP/all.txt" > "$TMP/expected.txt"
timeout 120 "$@" > "$TMP/oracle.txt"
lines=$(wc -l < "$TMP/oracle.txt")
echo "platform $label: oracle lines $lines"
if diff -u "$TMP/expected.txt" "$TMP/oracle.txt" > "$TMP/diff.txt"; then
  echo "platform $label: exact $lines/$lines"
else
  echo "platform $label: MISMATCH"
  cat "$TMP/diff.txt"
  exit 1
fi
