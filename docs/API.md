# API — pirbaba-libc Step 1 (0.1.0)

Linux x86_64 glibc core. Import as a path dependency:

```toml
[dependencies]
libc = { path = "../pirbaba-libc" }
```

```pirbaba
byabohar io;
byabohar libc;
kaj mul() -> songkhya {
  onirapod {
    dhoro n: songkhya = libc_strlen(libc_cstr("pirbaba"));
  }
  ferot 0;
}
```

## Three layers

1. **Extern declarations** — the C names themselves
   (`strlen`, `open`, `socket`, ... 107 of them) are
   `bahir "C"` imports with C-typed signatures
   (`c_int`, `*sthir osongkhya8`, `&bodlano timespec`).
   Calling them is `onirapod`, exactly like upstream
   `unsafe`.
2. **Word wrappers** — `libc_*` (136) take/return plain
   `songkhya` words: pointers are addresses, `c_int`
   results sign-extended, flags are the constants below.
   This is the layer demo/tests/consumer use.
3. **Descriptive aliases** — 20 Banglish (`libc_kholo`,
   `libc_poro`, `libc_lekho`, `libc_boraddo`, ...) and
   20 Bangla (`লিবসি_খোলো`, `লিবসি_পড়ো`, `লিবসি_লেখো`,
   `লিবসি_বরাদ্দ`, ...) over the core entry points.

Helpers: `libc_cstr(&lekha) -> songkhya` (NUL-terminated
literal address), `libc_byte`/`libc_set_byte`,
`libc_word`/`libc_set_word` (byte offset),
`libc_load16/32`, `libc_store16/32`, `libc_load_i32`
(sign-extended), `libc_errno()` / `libc_set_errno(v)`.

## Types (37 aliases)

`c_char c_schar c_uchar c_short c_ushort c_int c_uint
c_long c_ulong c_longlong c_ulonglong c_float c_double
size_t ssize_t ptrdiff_t off_t pid_t uid_t gid_t mode_t
time_t clock_t clockid_t socklen_t sa_family_t in_port_t
in_addr_t dev_t ino_t nlink_t blksize_t blkcnt_t
suseconds_t useconds_t key_t pthread_t` — Linux x86_64
widths, oracle size-proven. `c_char` is signed i8 (LC7).

## Structs

Real word-field structs (C layout, oracle-proven):
`timespec { tv_sec, tv_nsec }`,
`timeval { tv_sec, tv_usec }`,
`iovec { iov_base, iov_len }`,
`rusage { ru_utime, ru_stime, ru_maxrss, ... }` (144 B).
Sizes via `libc_timespec_size()` etc.

Narrow-field buffer handles (LC4):
`pollfd` — `libc_pollfd_new(fd, events)`,
`libc_pollfd_ptr/fd/events/revents/free`;
`sockaddr_in` — `libc_sockaddr_in_new(family, port,
addr)` (host order in, network order stored),
`libc_sockaddr_in_ptr/family/port/addr/free`;
`in_addr` — `libc_in_addr_new(addr)`,
`libc_in_addr_ptr/value/free`.

## Constants (241)

errno (EPERM..EINPROGRESS), open flags (O_*), SEEK_*,
F_OK/X_OK/W_OK/R_OK, F_GETFL/F_SETFL..., AT_FDCWD,
STDIN/OUT/ERR_FILENO, signals (SIGHUP..SIGSYS,
SIG_DFL/IGN/ERR), PROT_*/MAP_*, AF_*/SOCK_*/IPPROTO_*/
SOL_SOCKET/SO_*/TCP_NODELAY/SHUT_*/MSG_*/INADDR_*,
POLLIN/POLLOUT/..., CLOCK_*, EXIT_SUCCESS/FAILURE, EOF,
PATH_MAX/NAME_MAX/BUFSIZ/FILENAME_MAX/RAND_MAX/CHAR_BIT,
RUSAGE_*, WNOHANG/WUNTRACED, S_IF*/S_IRWX* mode bits,
SC_PAGESIZE/SC_OPEN_MAX/SC_CLK_TCK/SC_NPROCESSORS_ONLN/
SC_PHYS_PAGES (upstream `_SC_*`).

## Functions by area (107 externs)

- String/memory: strlen strcmp strncmp strcpy strncpy
  strcat strchr strrchr strdup strstr memchr memcmp
  memmove memset (+ libc_memcpy builtin, LC3)
- Alloc: malloc calloc realloc free
- Convert: atoi atol strtol abs labs
- File/fd: open close read write pread pwrite lseek
  access unlink rename fsync fdatasync ftruncate getcwd
  pipe pipe2 dup dup2 fcntl poll writev readv
- Sockets: socket socketpair bind listen accept connect
  send recv sendto recvfrom setsockopt getsockopt
  getsockname getpeername shutdown htons ntohs htonl
  ntohl
- Process: getpid getppid getuid geteuid getgid
  getegid isatty kill raise signal exit _exit abort
- Time: clock_gettime clock_getres gettimeofday time
  nanosleep sleep usleep getrusage
- Memory map: mmap munmap mprotect
- Error/env: __errno_location strerror perror getenv
  setenv unsetenv sysconf getpagesize
- stdio: puts putchar fopen fclose fread fwrite fseek
  ftell fflush fileno
- Misc: qsort (raw comparator word, LC5)

Not bound in Step 1 (see docs/PARITY.md +
docs/PIRBABA_PROBLEMS.md): printf/scanf/ioctl (LC1),
div/ldiv (LC6), mkdir/rmdir/chdir (LC10), stat/dir,
pthread, sigaction, getaddrinfo, libm, fork/exec/wait.
