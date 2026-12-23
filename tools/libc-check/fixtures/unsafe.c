/* libc-check fixture: UNSAFE (exit 2).
 *
 * gets + strcpy + strcat + sprintf + system, with every
 * mitigation switched off. scripts/check_fixtures.sh is the
 * source of truth for build flags: -w -O0 -no-pie
 * -fno-stack-protector -Wl,-z,execstack
 * -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0, so the binary must
 * show pie=0 nx=0 canary=0 fortify=0 plus CRITICAL findings
 * for the dangerous imports.
 *
 * gets was removed from the C headers, so it is declared by
 * hand below; the symbol is still exported by libc.so.6 for
 * compatibility and the linker only warns that it is
 * dangerous.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

char *gets(char *s);

int main(int argc, char **argv)
{
    char buf[64];
    char dst[64];
    char msg[128];

    if (gets(buf) == NULL)
        return 1;
    strcpy(dst, buf);
    /* argv-derived source: a constant "!" lets gcc turn
     * strcat into memcpy even at -O0, hiding the import. */
    strcat(dst, argc > 1 ? argv[1] : buf);
    sprintf(msg, "unsafe: %s", dst);
    puts(msg);
    system("echo unsafe-fixture");
    return 0;
}
