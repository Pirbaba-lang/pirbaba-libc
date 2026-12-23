/* libc-check Step 11 fixture: cycle library B.
 * Imports system (HIGH) and NEEDs libcyc_a.so,
 * closing the A <-> B cycle. A hardened binary
 * needing only A must verdict WARNING (danger at
 * depth 2) and the audit must terminate. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int cyca(void);

int cycb(void)
{
    char buf[32];

    snprintf(buf, sizeof buf, "cycb");
    puts(buf);
    system("echo libcyc-fixture");
    return 0;
}

int cycb_again(void)
{
    return cyca();
}
