/* libc-check Step 10 fixture: safe needed library.
 * Bounded copies only; built -shared -fPIC -O2 by
 * scripts/check_fixtures.sh. Its imports must show
 * crit=0 high=0 in the graph line of a binary that
 * needs it. */
#include <stdio.h>
#include <string.h>

int libfn(void)
{
    char buf[32];
    char copy[32];

    snprintf(buf, sizeof buf, "libsafe");
    strncpy(copy, buf, sizeof copy - 1);
    copy[sizeof copy - 1] = '\0';
    puts(copy);
    return 0;
}
