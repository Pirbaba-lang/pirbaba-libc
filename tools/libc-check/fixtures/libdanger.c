/* libc-check Step 10 fixture: dangerous needed
 * library. gets (CRITICAL) + system (HIGH) imports;
 * built -shared -fPIC -w -O0 by
 * scripts/check_fixtures.sh. A hardened binary that
 * needs it via $ORIGIN RUNPATH must verdict WARNING
 * from the graph alone (dangerous imports inside a
 * non-system needed library). gets is declared by
 * hand: removed from the C headers, still exported
 * by libc.so.6. Never run this library. */
#include <stdio.h>
#include <stdlib.h>

char *gets(char *s);

int libfn(void)
{
    char buf[64];

    if (gets(buf) == NULL)
        return 1;
    system("echo libdanger-fixture");
    puts(buf);
    return 0;
}
