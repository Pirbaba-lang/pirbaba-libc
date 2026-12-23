/* libc-check fixture: WARNING (exit 1).
 *
 * Exactly one CRITICAL import (strcpy) plus puts, but built
 * PIE + NX, so the verdict rules cap it at WARNING: a
 * CRITICAL import alone is at least WARNING, while UNSAFE
 * needs a critical import plus missing mitigations or
 * several critical/high imports. No system, no gets.
 * scripts/check_fixtures.sh is the source of truth for
 * build flags: -O2 -fPIE -pie -fno-stack-protector
 * -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0 (partial RELRO by
 * linker default, no canary, no fortify), so the binary
 * must show pie=1 nx=1 canary=0 and a strcpy finding.
 */
#include <stdio.h>
#include <string.h>

int main(int argc, char **argv)
{
    char dst[64];

    strcpy(dst, argc > 1 ? argv[1] : "warning-fixture");
    puts(dst);
    return 0;
}
