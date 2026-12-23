/* libc-check Step 11 fixture: hardened main binary
 * linked only against libchain.so ($ORIGIN RUNPATH).
 * The dangerous library is two hops away
 * (main -> libchain -> libdanger), so only the
 * transitive graph separates WARNING (default
 * depth) from SAFE (--depth 1 / --depth 0). */
#include <stdio.h>
#include <string.h>

int chainfn(void);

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
    return chainfn();
}
