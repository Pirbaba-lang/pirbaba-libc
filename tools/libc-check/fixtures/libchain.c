/* libc-check Step 11 fixture: intermediate library.
 * Itself safe-shaped (bounded copies only), but it
 * NEEDs libdanger.so (gets/system) via $ORIGIN
 * RUNPATH. A hardened binary needing only libchain
 * must verdict WARNING from the transitive graph at
 * depth 2, and SAFE with --depth 1 (direct libs
 * only). Built -shared -fPIC -O2 by
 * scripts/check_fixtures.sh. Never run the chain. */
#include <stdio.h>
#include <string.h>

int libfn(void);

int chainfn(void)
{
    char buf[32];

    snprintf(buf, sizeof buf, "libchain");
    puts(buf);
    return libfn();
}
