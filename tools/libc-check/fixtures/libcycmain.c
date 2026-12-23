/* libc-check Step 11 fixture: hardened main binary
 * linked only against libcyc_a.so ($ORIGIN RUNPATH);
 * the A <-> B needed-library cycle sits below it. */
#include <stdio.h>
#include <string.h>

int cyca(void);

int main(int argc, char **argv)
{
    const char *src = argc > 1 ? argv[1] : "world";
    char greeting[64];
    char name[32];

    snprintf(greeting, sizeof greeting, "hello %s", src);
    puts(greeting);
    strncpy(name, src, sizeof name - 1);
    name[sizeof name - 1] = '\0';
    puts(name);
    return cyca();
}
