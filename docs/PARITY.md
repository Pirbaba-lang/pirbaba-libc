# Parity — pirbaba-libc vs rust-lang/libc

Current state (Step 11, package 0.11.0, requires Pirbaba
>= 0.13.1): Linux x86_64 glibc core + breadth +
pthread/semaphore + libm/fenv + sigaction + full
Banglish/Bangla descriptive aliases over every
wrapper + aarch64/musl platform DATA layer +
POSIX AIO/mqueue/timers/rt + callback breadth + const-fn alias layer + libc-check hardening (recursive scan, strict/quiet, transitive needed-library graph, exclude patterns, SARIF; docs/CHECK.md).
This is
not full libc parity —
upstream is ~130k LOC across 468 files and dozens of
platforms; Steps 2-3 widen the one platform's surface
(stat/dir/path, fork/exec/wait, getaddrinfo, select/
epoll/eventfd/timerfd/inotify/signalfd, ioctl/flock,
termios, uname/passwd/group/sysinfo, rlimit/prctl,
stdio/string/time/alloc breadth, pthread + POSIX
semaphores, libm f64/f32 + fenv, sigaction family),
real bindings throughout, counted
honestly.

Upstream reference: rust-lang/libc **1.0.0-alpha.5**
@d858936f (2026-12-22). The CI differential oracle pins
the crates.io libc crate **=0.2.169** (latest stable
series; upstream main is the 1.0 alpha). Constants,
sizes, offsets and behaviour in the Step 1+2 surface
are identical between the two; where they ever diverge
the oracle diff will say so. Step 1's 131 differential
lines are unchanged and exact; Step 2 adds 418 lines
(192 constants, 31 sizes, 147 offsets, 48 behaviour);
Step 3 adds 58 lines (29 const-fns, 13 sizes, 16
behaviour); Step 4 adds 183 lines (80 const-fns,
4 sizes, 13 offsets, 69 libm bit patterns, 17
behaviour/text); Step 7 adds 68 lines (28 const-fns,
7 sizes, 21 offsets, 12 behaviour); Step 8 adds 93 lines (10 sizes, 60 const values, 23 behaviour); earlier lines
unchanged exact.

DONE = bound + covered by tests/cases or the oracle
diff. PARTIAL = bound with a documented deviation or
without a dedicated test. MISSING = not bound.

## Counted Step 1-11 surface (src/lib.prr + src/libc/*.prr)

| Item | Step 1 | Step 2 | Step 3 | Step 4 | Step 5 | Step 6 | Step 7 | Step 8 | Step 9 | Step 10 | Step 11 |
|---|---|---|---|---|---|---|---|---|---|---|
| Constants (`sthir`, songkhya words) | 241 | 500 | 500 | 500 | 500 | 500 | 500 | 500 | 500 | 500 | 500 |
| Const-fns (LC14 workaround) | 0 | 0 | 29 | 109 | 109 | 109 | 136 | 192 | 192 | 192 | 192 |
| Extern "C" declarations (real glibc) | 107 | 432 | 546 | 684 | 684 | 684 | 714 | 783 | 783 | 783 | 783 |
| `libc_*` wrappers + helpers/accessors | 136 | 742 | 923 | 1125 | 1164* | 1196 | 1308 | 1500 | 1513 | 1522 | 1528 |
| Banglish descriptive aliases | 20 | 40 | 52 | 67 | 1164 | 1196 | 1308 | 1500+307 const | 1513+307 const | 1522+307 const | 1528+307 const |
| Bangla descriptive aliases | 20 | 40 | 52 | 67 | 1164 | 1196 | 1308 | 1500+307 const | 1513+307 const | 1522+307 const | 1528+307 const |
| C type aliases (`prokashyo prokar`) | 37 | 46 | 47 | 50 | 50 | 50 | 51 | 51 | 51 | 51 | 51 |
| Structs (word-field + buffer handles) | 7 | 38 | 51 | 55 | 55 | 55 | 61 | 70 | 71 | 72 | 72 |
| Platform table values (x 4 platforms) | 0 | 0 | 0 | 0 | 0 | 545 | 562 | 562 | 562 | 562 | 562 |
| In-binary test cases | 126 | 513 | 655 | 764 | 804 | 836 | 836+~60 | 980 | 998 | 1014 | 1029 |
| Differential oracle lines (exact) | 131 | 533 | 591 | 774 | 774 | 774 | 842 | 935 | 935 | 935 | 935 |

\* Step 5 grep recount: 1164 public `libc_*` wrapper
functions (the Step 4 hand count 1125 undercounted by
39; the alias generator's map + existing-alias list
accounts for every one: 1097 new + 67 existing).

Trilingual verdict, plainly: the **wrapper layer is
1:1:1** — every one of the 1528 `libc_*` wrappers has
a Banglish alias (`libc_kholo`, `libc_suta_tala_shuru_koro`,
`libc_sain`, ...) and a Bangla alias (`লিবসি_খোলো`,
`লিবসি_সুতা_তালা_শুরু_করো`, `লিবসি_সাইন`, ...), generated
from `tools/alias_map.tsv` by `tools/gen_aliases.sh`
(shell+awk, no Python; CI regenerates and diffs, and
`tests/alias_check` references all 3536 generated
aliases by address). Coverage by area (aliased/total
wrappers, both languages): core 143/143, breadth
638/638, pthread 181/181, libm 144/144, sigaction
58/58, platform 32/32, rt 112/112, callbacks 192/192. Step 8 adds const aliases: all 192 const-fns + 115 core sthir = 307 targets x2 languages (generated const_aliases.prr), so wrapper + const-fn layers are 1:1:1.
The **whole surface is not 1:1:1**: 500 `sthir`
constants (385 of 500 unaliased) + 783 extern declarations
keep their C names only (they are the ABI; constant
aliases would also consume the LC14 const budget).
Sampled live equivalence is in the cases (40 new
checks: string/memory, file, pipe/epoll/socketpair,
mmap, mutex/sem, sigset/handler, libm bit-exact,
getaddrinfo/inet_pton, dir/env); every alias body is
compiled in every consumer build via the splice.

- Constants trimmed 777 -> 500 by LC14 (preprocessor
  consts cap 512, program-wide); dropped long tail
  is MISSING, core families kept, 12 consts headroom
  left for consumers. Step 3 adds ZERO new `sthir`:
  all 29 PTHREAD_*/SCHED_*/SEM_* values are const-fns
  (`PTHREAD_CREATE_DETACHED()`), preserving the
  12-const consumer headroom. Step 4 likewise adds
  ZERO new `sthir`: 80 more const-fns (M_*/FP_*/FE_*/
  SA_*/SS_*/SI_*/CLD_*/AT_*), 109 total.

## By area (Linux x86_64 glibc)

| Area | Status | Scope / gap |
|---|---|---|
| C primitive types | DONE | 46 aliases, x86_64 widths, oracle size-proven; c_char=i8 collapse (LC7) |
| errno | DONE | ~110 errno values; `__errno_location`, `strerror`, `strerror_r`, `strsignal`, `sigabbrev_np`/`sigdescr_np` |
| stat/dir/path | DONE | stat/fstat/lstat/fstatat/statx (buffer handles, oracle size/offset-proven, live), S_IS* + major/minor/makedev, opendir/readdir/closedir/rewinddir/dirfd/fdopendir/seekdir/telldir/getdents64, mkdir/mkdirat/rmdir/chdir/fchdir (LC10 std collision for `byabohar std;` consumers), getcwd/realpath/canonicalize_file_name, access/faccessat, unlink/at, rename/at/at2, link/at, symlink/at, readlink/at, truncate, chmod/fchmod/at, chown family, utimensat/futimens/utime(s)/lutimes, mkstemp/mkostemp/mkdtemp, openat/creat/remove/tmpfile/mknod/at/mkfifo/at, umask, statvfs/fstatvfs; basename (GNU non-mutating) + dirname (may mutate arg) Step 8, glob/wordexp + scandir/ftw/nftw closure forms Step 8 |
| File/fd IO | DONE | Step 1 surface + syncfs/sync/sync_file_range, posix_fadvise/fallocate, fallocate, copy_file_range, sendfile, splice/tee, readahead, flock/lockf + flock_buf for F_SETLK, ioctl fixed-arity + TIOCGWINSZ/FIONREAD (LC1), memfd_create, shm_open/shm_unlink |
| Process | DONE | fork/vfork, execve/execv/execvp/execvpe/fexecve (execl* MISSING, varargs LC1), wait/waitpid/waitid/wait3/wait4 + W* decode, getpgid/setpgid/getpgrp/setpgrp/getsid/setsid, nice/getpriority/setpriority, alarm/ualarm/pause, system/popen/pclose, gettid, sched_yield, killpg, uid/gid setters + getresuid/gid, getgroups/setgroups/initgroups, chroot, daemon, unshare/setns, pidfd_*, close_range, getcpu, personality, ptrace (declared, untested); posix_spawn/posix_spawnp + attr (336 B) / file-actions (80 B) handles Step 8, live echo-to-pipe |
| getaddrinfo/net | DONE | getaddrinfo/freeaddrinfo/gai_strerror (numeric + localhost live), addrinfo handle, getnameinfo, inet_pton/ntop/aton/addr/network (inet_ntoa/inet_makeaddr MISSING, struct by value LC6), gethostbyname/addr, getservbyname/port, getprotobyname/number, accept4, sendmsg/recvmsg + msghdr, sockaddr_un/storage/in6 + in6_addr + linger handles, if_nametoindex/indextoname, getifaddrs/freeifaddrs, gethostname/sethostname, getdomainname/setdomainname, gethostid/sethostid |
| Event IO | DONE | select/pselect + fd_set FD_ZERO/SET/CLR/ISSET, epoll_create/1/ctl/wait/pwait + packed epoll_event (LC13), eventfd, timerfd_create/settime/gettime, inotify_init/1/add_watch/rm_watch, signalfd + sigemptyset/fillset/addset/delset/ismember/procmask/pending/suspend/wait |
| termios/pty | DONE | tcgetattr/tcsetattr/cfmakeraw/cfsetispeed/ospeed/cfgetispeed/ospeed/tcdrain/tcflush/tcflow/tcsendbreak/tcgetpgrp/tcsetpgrp, ttyname_r, posix_openpt/grantpt/unlockpt/ptsname_r, winsize handle; live pty raw-mode round-trip |
| System info | DONE | uname/utsname, getpwuid/getpwnam/getgrgid/getgrnam + _r forms, sysinfo, getrlimit/setrlimit/prlimit + rlimit, prctl, getauxval + AT_* const-fns, dladdr/dladdr1 + Dl_info, backtrace/backtrace_symbols(_fd) |
| String/memory | PARTIAL | Step 1 + strndup/strnlen/strcasestr/strtok_r/strsep/memccpy/rawmemchr/stpcpy/stpncpy/explicit_bzero; memcpy is the Pirbaba builtin, not the glibc symbol (LC3) |
| Allocation/memory | DONE | malloc family + posix_memalign/aligned_alloc/reallocarray/malloc_usable_size/mallopt/malloc_trim/valloc/pvalloc/memalign, sbrk/brk, mlock/munlock/mlockall/munlockall, madvise/msync/mincore/mremap, mmap family |
| Conversion/rand | PARTIAL | atoi/atol/strtol/strtoll/strtoul/strtoull/strtod/strtof/atof/abs/labs, rand/srand/random/srandom/drand48/lrand48/srand48; div quot/rem via packed-rax unpack Step 8; ldiv/lldiv MISSING (16 B rax:rdx return, LC6) |
| Time | DONE | Step 1 + clock/times/tms, gmtime_r/localtime_r/mktime/strftime/strptime/asctime_r/ctime_r/difftime/tzset, clock_nanosleep/settime/getcpuclockid, settimeofday, getitimer/setitimer + itimerspec/itimerval, tm handle |
| stdio | PARTIAL | Step 1 + fdopen/freopen/fgets/fputs/fputc/fgetc/getc/getchar/ungetc/feof/ferror/clearerr/rewind/fseeko/ftello/getline/getdelim/setvbuf/setbuf; printf/scanf MISSING (varargs, LC1); stdin/stdout/stderr globals MISSING (LC9) |
| Env/locale/misc | PARTIAL | getenv/setenv/unsetenv/secure_getenv/clearenv/putenv, sysconf/getpagesize, setlocale/nl_langinfo, iconv_open/iconv/iconv_close, fnmatch, regcomp/regexec/regfree/regerror + regex_t, getrandom/getentropy, getopt + getopt_long/long_only (optind/optarg MISSING, LC9), qsort/bsearch closure comparators + hsearch/tsearch/lsearch + locale objects + mntent + getsubopt Step 8 |
| Signals (full) | DONE | sigaction + sigaction_buf (152 B, oracle size/offset-proven, glibc restorer live), handler trampolines plain + SA_SIGINFO (closure proven, single global slot each, LC15), sigwaitinfo/sigtimedwait/sigqueue/pthread_sigqueue, sigaltstack + stack_t + SA_ONSTACK live, psiginfo, siginterrupt, sighold/sigrelse/sigignore/sigpause, blocked/pending/unblock, sigsuspend EINTR, SIGCHLD SA_NOCLDWAIT auto-reap, ualarm + sigtimedwait, strsignal texts; ucontext get/set/swap/makecontext + closure form Step 8 (936 B handle, live swap); mcontext field access MISSING |
| pthread | DONE | create/join/detach/self/equal/exit/kill/sigmask/getcpuclockid, attr (detach/stack/guardsize/policy/inherit/scope/schedparam/stack), mutex+mutexattr (type/pshared/robust/protocol/prioceiling, timed/clocklock, consistent), cond+condattr (clock/pshared, timed/clockwait), rwlock+attr, barrier+attr, spin, once, key/setspecific/getspecific — all live-proven deterministic (counter/cond-sequence/barrier-serial/once/TLS/detach-flag); thread entry = trampoline+dispatch block, closures work, env lifetime unchecked (LC15); static-initializer zeroed handles proven; cancel bound but live cancellation NOT proven (forced-unwind through Pirbaba frames), pthread_atfork closure form Step 8; affinity MISSING |
| semaphore | DONE | sem_init/destroy/wait/trywait/timedwait/clockwait/post/getvalue + named sem_open/close/unlink (fixed-arity, LC1), live producer/consumer + named round-trip |
| libm | DONE | f64 surface (trig/hyperbolic/exp/log/pow/sqrt/rounding/erf/tgamma/lgamma/Bessel j0/j1/jn/y0/y1/yn/frexp/modf/remquo/nan/finite) + f32 twins + fenv (rounding modes, exception flags, env save/restore, feenableexcept) — differential bit-exact vs glibc libm for a fixed table incl. 0/-0/inf/nan/overflow, errno + FE flags on domain/pole errors (sqrt(-1) sets FE_INVALID but not errno on 0.13.1 — intrinsic path, differential uses log(-1) EDOM); classification macros from bit patterns; M_* const-fns exact bits; *l long-double family MISSING (LC17) |
| POSIX AIO | DONE | aio_read/write/error/return/cancel/suspend/fsync + lio_listio, aiocb handle (168 B, oracle size/offset-proven), sigevent handle; live write/suspend/read-back/lio batch/fsync/bad-fd shape. glibc AIO is thread-pool emulation, stated |
| POSIX mqueue | DONE* | mq_open (fixed-arity, LC1)/close/unlink/send/receive/timedsend/timedreceive/getattr/setattr/notify + mq_attr handle; live priority ordering + notify sigwait + timed ETIMEDOUT where /dev/mqueue exists; where absent the cases prove the ENOSYS/ENOENT shape instead (never a fake pass) |
| POSIX timers | DONE | timer_create/settime/gettime/delete/getoverrun + itimerspec accessors, clock_getres, sigrtmin/sigrtmax; live SIGRTMIN one-shot via sigwait exact |
| fanotify/handle/rt misc | PARTIAL | fanotify_init/mark + event metadata accessors, name_to_handle_at/open_by_handle_at + file_handle, membarrier — bound, shape-proven (privilege-dependent); io_uring_setup/enter/register + params layout-proven, ring protocol MISSING (whole subsystem, honest defer); perf_event_open declared + shape only; rseq MISSING (no glibc wrapper) |
| dlopen | MISSING here | Pirbaba std `dl` module covers it; not duplicated |
| Everything else upstream | MISSING | ~130k LOC upstream; Steps 1-5 are the slices above |

## Platform matrix (Step 6)

**Hard reality, plainly:** Pirbaba 0.13.1 full language
+ FFI is x86-64 Linux only. The ARM64 target is a
subset (asm text, i64/bool, no struct/string/std/
unsafe/borrow; externs emit `bl symbol`), and the
released compiler binary is x86_64 glibc, so it does
not run under musl/Alpine either. A pirbaba-libc
program therefore **cannot compile or run on aarch64
or musl today** (LC22/LC23). Step 6 does not fake
that: it ships the platform **data + selection
layer**, proven as far as CI can prove it.

| Platform | Status |
|---|---|
| Linux x86_64 glibc | DONE (Steps 1-6, CI-proven execution) |
| Linux aarch64 glibc | DATA ONLY: table proven by cross-oracle const-asserts + qemu-aarch64 execution of the Rust oracle; Pirbaba execution MISSING (LC22) |
| Linux aarch64 musl | DATA ONLY: same proof shape; Pirbaba execution MISSING (LC22/LC23) |
| Linux x86_64 musl | DATA ONLY: const-asserts + native execution of the static musl oracle; Pirbaba execution MISSING (LC23) |
| macOS / BSD | MISSING |
| Windows | MISSING (upstream has a windows surface; Pirbaba subset FFI differs) |
| Android / WASI / Redox / others | MISSING |

### Step 6 platform table

`tools/platform_table.tsv` is the single source:
**562 values x 4 platforms** (545 Step 6 + 17 Step 7 rt rows: sigevent/aiocb/mq_attr/itimerspec/fanotify sizes, SIGEV_*/LIO_*/TIMER_ABSTIME/FAN_* — all identical across the four platforms, oracle-proven; x86_64-glibc,
aarch64-glibc, aarch64-musl, x86_64-musl) covering
type sizes/signedness, signal numbers + SA_/SS_
flags, errno, O_*/MAP_*/PROT_*/MADV_* flags, ioctl
request numbers, termios indices/flags/baud, struct
sizes, field offsets, and misc constants.
`tools/gen_platform.sh` generates the Pirbaba module
(`src/libc/platform.prr`, 32 wrappers + aliases,
zero new `sthir` — LC14 budget untouched) and the
Rust oracle table + const asserts
(`tools/oracle/src/platform_gen.rs`); CI regenerates
and diffs both.

Proof per target, labelled exactly:

- **Compile-time:** the platform-oracle carries
  **549 const asserts per target** comparing every
  oracle-verifiable table value against the real
  libc crate (=0.2.169) compiled for that target.
  Cross-compiling it in CI is the proof.
- **Execution of the oracle (not of Pirbaba):**
  x86_64-musl oracle runs natively on the glibc
  runner; both aarch64 oracles run under
  qemu-aarch64; output diffed exact
  (562/562 lines per platform) against the
  Pirbaba-side table dump.
- **Not oracle-verified (10 rows, expr `-` in the
  TSV):** `size_wint_t`, `size_long_double`,
  `align_long_double`, `size_fenv_t`,
  `SEM_VALUE_MAX`, `NI_MAXSERV`, `LOGIN_NAME_MAX`,
  `IUCLC`, `NAME_MAX`, `HOST_NAME_MAX` — the libc
  crate (=0.2.169) does not bind these on Linux
  (CI-proven absent on gnu and musl alike); values
  are stated ABI/header values, marked as such.
  `SIG_DFL`/`SIG_IGN`/`SIG_ERR` are runtime-checked
  only (pointer values).
- Pirbaba code itself still only executes on
  x86_64-glibc. Nothing in this step changes that.

### Divergence report (27 of 562 rows differ)

Everything else — all signal numbers 1-31 (aarch64
asm-generic numbering coincides with x86_64), all
errno, all ioctl request numbers (TIOCGWINSZ is
21523 on both archs), all termios flags, most
struct layouts — is **identical** across the four
platforms, now proven rather than assumed.

Arch-driven (x86_64 vs aarch64, either libc):

- **`c_char` signedness: x86_64 signed, aarch64
  unsigned** (headline; `wchar_t` likewise). LC7
  sharpened: the i8 collapse is not just missing a
  type, it is wrong-signed on aarch64.
- `nlink_t`/`blksize_t`: 8 vs 4 bytes.
- `stat`/`stat64`: 144 vs 128 bytes, head field
  order differs (`st_mode`@24 vs @16, `st_nlink`@16
  vs @20, `st_uid`@28 vs @24; reconverges at
  `st_size`@48).
- `epoll_event`: packed 12 bytes (`data`@4) on
  x86_64 vs 16 (`data`@8) on aarch64.
- `fenv_t`: 32 vs 8 (unverified row, see above).
- `MINSIGSTKSZ`/`SIGSTKSZ`: 2048/8192 x86_64-glibc,
  5120/16384 aarch64-glibc, 6144/12288
  aarch64-musl, 2048/8192 x86_64-musl.
- `O_DIRECT`/`O_DIRECTORY`/`O_NOFOLLOW`/`O_TMPFILE`
  bit values swap between archs (e.g. O_DIRECTORY
  65536 x86_64 vs 16384 aarch64).
- Long double: 16/16 size/align everywhere, but
  x87 80-bit on x86_64 vs IEEE quad on aarch64.
- `pthread_attr_t` 56 vs 64 and `pthread_mutex_t`
  40 vs 48 are **aarch64-glibc only** (musl 56/40
  on both archs).
- `PTHREAD_STACK_MIN` glibc: 16384 x86_64 vs
  131072 aarch64.

Libc-driven (glibc vs musl, either arch):

- `rusage` 144 vs 272, `sysinfo` 112 vs 368
  (musl reserved tails).
- `SOMAXCONN` 4096 vs 128, `NI_MAXHOST` 1025 vs
  255, `HOST_NAME_MAX` 64 vs 255,
  `PTHREAD_STACK_MIN` musl 2048.
- `O_LARGEFILE` is 0 on x86_64-glibc,
  aarch64-glibc and x86_64-musl in the oracle
  crate (largefile is default on 64-bit), but
  131072 on aarch64-musl; upstream alpha's musl
  x86_64 tree states the kernel bit 32768 instead
  — an alpha-vs-stable divergence the cross-oracle
  caught. Step 6 fixed the library's own
  `O_LARGEFILE` sthir 32768 -> 0 to match
  glibc/oracle (CHANGELOG 0.6.0).
- Same-size layout differences the table cannot
  show: `pthread_t` type (ulong vs pointer),
  `msghdr` length field widths, termios speed
  field names, `stat64` real struct vs alias.

Not in the table, by design: `SIGRTMIN`/`SIGRTMAX`
are functions upstream, not constants;
`SA_RESTORER` and `IUTF8` exist in this library
(kernel/glibc-header values) but are **not defined
upstream** for these targets — carried as
extensions, unverified-from-upstream. Page size is
runtime (`sysconf`), not a table constant; aarch64
kernels may use 16K/64K pages.

## Known deviations

- Constants are `songkhya` (i64) words, not typed
  `c_int`/`c_short` as upstream; values exact,
  oracle-diffed. `_SC_*` sysconf names are spelled
  `SC_*` (leading-underscore names avoided). Flag
  constants with bit 31 set keep the C type's sign
  (EPOLLET is c_int -2147483648, IN_ONESHOT is u32
  2147483648); the wrapper cast
  to `songkhya32` restores the C bit pattern.
- `open`/`fcntl`/`ioctl`/`prctl`/`mremap`/`openat`
  always take the full fixed arity (LC1).
- Void-returning functions are declared `-> songkhya`,
  value ignored (LC2).
- `libc_memcpy` is the Pirbaba builtin copy (LC3).
- Narrow-field structs are byte-buffer handles with
  offset accessors, not Pirbaba structs (LC4).
  `stat`/`flock` handles are `stat_buf`/`flock_buf`
  because the C struct and function share one name
  (LC12). Field accessors take the raw buffer word,
  so borrowed pointers (dirent, addrinfo result,
  passwd, hostent, ifaddrs) share them.
- `S_IS*`/`W*`/`FD_*`/`major`/`minor`/`makedev` are
  functions, not macros (upstream macros too).
- Step 3 PTHREAD_*/SCHED_*/SEM_* values are const-fns
  with parentheses (LC14), not `sthir` constants; not
  usable in const contexts. `PTHREAD_MUTEX_INITIALIZER`
  etc. are `libc_pthread_mutex_initializer_new()`
  constructors returning zeroed handles, not constant
  values (LC16).
- Thread entry is a library trampoline + dispatch
  block, not a C fn-pointer type (LC5): closures work,
  env lifetime is the caller's responsibility (LC15).
  `pthread_once`/key-destructor `_fn` forms share one
  global dispatch slot each.
- Step 4 M_*/FP_*/FE_*/SA_*/SS_*/SI_*/CLD_*/AT_*
  values are const-fns with parentheses (LC14);
  M_PI() etc. return doshomik64 from exact bit
  patterns. `sigaction` handle is `sigaction_buf`
  (LC12). Signal handlers run through trampolines
  with one global dispatch slot per form (plain /
  SA_SIGINFO); handler bodies must be
  async-signal-safe. libm linking: library manifest
  `link = "-lm"`; dependency link flags do not
  propagate (LC18, CI-proven), so every binary
  manifest carries the flag itself.
  The oracle declares libm/fenv symbols directly
  (libc crate does not bind them on Linux) and
  states FP_*/FE_*/fenv_t-size glibc values where
  the crate has no binding — still real glibc,
  never a reimplementation.
