/* libc-check fixture: SAFE (exit 0).
 *
 * Bounded copies only (snprintf / strncpy with bound /
 * memcpy with a capped length), malloc/free, puts; main
 * returns 0. scripts/check_fixtures.sh is the source of
 * truth for build flags: -O2 -fPIE -pie
 * -fstack-protector-strong -D_FORTIFY_SOURCE=2
 * -Wl,-z,relro,-z,now. The binary must therefore show
 * pie=1 nx=1 relro=2 canary=1 (__stack_chk_fail import)
 * and fortify>=1 (__*_chk imports from the fortified
 * snprintf / strncpy / memcpy on known-size destinations),
 * with no dangerous imports.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* noinline keeps the memcpy length opaque to the optimiser
 * so _FORTIFY_SOURCE keeps __memcpy_chk instead of proving
 * the copy fits and dropping the checked call. */
static size_t bounded_len(const char *s, size_t cap)
    __attribute__((noinline));

static size_t bounded_len(const char *s, size_t cap)
{
    size_t n = strlen(s);
    return n < cap ? n : cap - 1;
}

int main(int argc, char **argv)
{
    const char *src = argc > 1 ? argv[1] : "world";
    char greeting[64];
    char name[32];
    char copy[32];
    char *heap;
    size_t n;

    snprintf(greeting, sizeof greeting, "hello %s", src);
    puts(greeting);

    strncpy(name, src, sizeof name - 1);
    name[sizeof name - 1] = '\0';
    puts(name);

    n = bounded_len(src, sizeof copy);
    memcpy(copy, src, n);
    copy[n] = '\0';
    puts(copy);

    heap = malloc(64);
    if (heap == NULL)
        return 1;
    snprintf(heap, 64, "heap: %s", src);
    puts(heap);
    free(heap);

    return 0;
}
