/* libc-check Step 11 fixture: cycle library A.
 * NEEDs libcyc_b.so; libcyc_b NEEDs libcyc_a.so
 * back. The transitive graph must terminate via
 * the visited-set cycle guard and still surface
 * B's dangerous import. Built by
 * scripts/check_fixtures.sh. Never run the cycle. */
#include <stdio.h>
#include <string.h>

int cycb(void);

int cyca(void)
{
    char buf[32];

    snprintf(buf, sizeof buf, "cyca");
    puts(buf);
    return cycb();
}
