# Parity — pirbaba-libc vs rust-lang/libc

Current state (Step 1, package 0.1.0, requires Pirbaba
>= 0.13.1): Linux x86_64 glibc core only. This is not
full libc parity — upstream is ~130k LOC across 468
files and dozens of platforms; Step 1 is one platform's
core surface, real bindings (every function below links
and calls glibc), counted honestly.

Upstream reference: rust-lang/libc **1.0.0-alpha.5**
@d858936f (2026-12-22). The CI differential oracle pins
the crates.io libc crate **=0.2.169** (latest stable
series; upstream main is the 1.0 alpha). Constants,
sizes, offsets and behaviour in the Step 1 surface are
identical between the two; where they ever diverge the
oracle diff will say so.

DONE = bound + covered by tests/cases or the oracle
diff. PARTIAL = bound with a documented deviation or
without a dedicated test. MISSING = not bound.

## Counted Step 1 surface (src/lib.prr, 1,232 lines)

| Item | Count |
|---|---|
| Constants (`sthir`, songkhya words) | 241 |
| Extern "C" function declarations (real glibc) | 107 |
| `libc_*` word wrappers + helpers/accessors | 136 |
| Banglish descriptive aliases | 20 |
| Bangla descriptive aliases | 20 |
| C type aliases (`prokashyo prokar`) | 37 |
| Structs (word-field real + narrow buffer handles) | 7 |
| In-binary test cases | 126 |
| Differential oracle lines (exact diff) | 131 |

Trilingual count, honestly: English/C names are primary
(241 constants + 107 externs + 136 wrappers — they are
the ABI, renaming them would break the copy's purpose);
Banglish 20, Bangla 20 descriptive aliases over the
core entry points. This is NOT 1:1:1 and is not claimed
as such; alias widening is a later-step option.

## By area (Linux x86_64 glibc)

| Area | Status | Step 1 scope / gap |
|---|---|---|
| C primitive types | DONE | 37 aliases, correct x86_64 widths, oracle size-proven; c_char=i8 collapse (LC7) |
| errno constants + access | DONE | 58 errno values; `__errno_location` read/write, `strerror` |
| open/fd IO | DONE | open(close/read/write/pread/pwrite/lseek/access/unlink/rename/fsync/fdatasync/ftruncate/getcwd, pipe/pipe2/dup/dup2/fcntl/poll, writev/readv |
| String/memory | PARTIAL | strlen/strcmp/strncmp/strcpy/strncpy/strcat/strchr/strrchr/strdup/strstr/memchr/memcmp/memmove/memset real glibc; memcpy is the Pirbaba builtin, not the glibc symbol (LC3) |
| Allocation | DONE | malloc/calloc/realloc/free |
| Conversion/math-lite | PARTIAL | atoi/atol/strtol/abs/labs; div/ldiv MISSING (struct return, LC6); libm MISSING |
| Process/ids | PARTIAL | getpid/getppid/getuid/geteuid/getgid/getegid/isatty/kill/raise/signal(SIG_DFL/IGN only, LC5)/exit/_exit/abort; fork/exec/wait MISSING |
| Time | DONE | clock_gettime/clock_getres/gettimeofday/time/nanosleep/sleep/usleep/getrusage; timespec/timeval/rusage layout-proven |
| mmap | DONE | mmap/munmap/mprotect |
| Sockets | DONE | socket/socketpair/bind/listen/accept/connect/send/recv/sendto/recvfrom/setsockopt/getsockopt/getsockname/getpeername/shutdown, htons/ntohs/htonl/ntohl; sockaddr_in/in_addr buffer handles (LC4); getaddrinfo MISSING |
| stdio | PARTIAL | fopen/fclose/fread/fwrite/fseek/ftell/fflush/fileno/puts/putchar/perror; printf/scanf MISSING (varargs, LC1); stdin/stdout/stderr globals MISSING (LC9) |
| Env/sysconf | PARTIAL | getenv/setenv/unsetenv/sysconf/getpagesize; environ MISSING (LC9) |
| qsort | PARTIAL | Declared, comparator is a raw C address word; no Pirbaba comparator possible (LC5), untested |
| stat/dir | MISSING | stat/fstat/lstat, opendir/readdir, mkdir/rmdir/chdir (LC4/LC8/LC10) |
| pthread | MISSING | Whole area (types only: pthread_t alias) |
| dlopen | MISSING here | Pirbaba std `dl` module covers it; not duplicated |
| Signals (full) | MISSING | sigaction/sigprocmask/sigset ops (LC4/LC6) |
| Everything else upstream | MISSING | ~130k LOC upstream; Step 1 is the core slice above |

## Platform matrix

| Platform | Status |
|---|---|
| Linux x86_64 glibc | DONE (Step 1, CI-proven) |
| Linux aarch64 / musl | MISSING (constants mostly shared, unproven) |
| macOS / BSD | MISSING |
| Windows | MISSING (upstream has a windows surface; Pirbaba subset FFI differs) |
| Android / WASI / Redox / others | MISSING |

## Known deviations

- Constants are `songkhya` (i64) words, not typed
  `c_int`/`c_short` as upstream; values exact,
  oracle-diffed. `_SC_*` sysconf names are spelled
  `SC_*` (leading-underscore names avoided).
- `open`/`fcntl` always take the mode/arg word (LC1).
- Void-returning functions are declared `-> songkhya`,
  value ignored (LC2).
- `libc_memcpy` is the Pirbaba builtin copy (LC3).
- Narrow-field structs are byte-buffer handles with
  offset accessors, not Pirbaba structs (LC4).
