/* libc-check Step 10 fixture: hardened main binary
 * linked against libsafe.so / libdanger.so (same
 * libfn symbol) with $ORIGIN RUNPATH, built with the
 * safe.c hardening flags by scripts/check_fixtures.sh.
 * The binary itself is SAFE-shaped (PIE + NX + full
 * RELRO + canary + fortify); only the needed-library
 * graph separates the safe-lib (SAFE) and danger-lib
 * (WARNING) verdicts. Also linked against libsafe
 * with a $ORIGIN/nowhere RUNPATH for the missing-lib
 * fixture (WARNING, graph MISSING). */
#include <stdio.h>
#include <string.h>

int libfn(void);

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
    return libfn();
}
