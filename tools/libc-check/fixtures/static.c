/* libc-check fixture: WARNING (exit 1) when it builds.
 *
 * Trivial puts program built -static -O2 (flags live in
 * scripts/check_fixtures.sh, the source of truth). A static
 * binary has no dynamic imports to audit, so the verdict is
 * capped at WARNING (imports unknown) instead of SAFE. If
 * the runner has no static glibc, the script echoes
 * static-build-unavailable and does not count this fixture
 * as a pass.
 */
#include <stdio.h>

int main(void)
{
    puts("static-fixture");
    return 0;
}
