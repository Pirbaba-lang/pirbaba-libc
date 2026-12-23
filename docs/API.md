# API — pirbaba-libc Step 10 (0.10.0)

Linux x86_64 glibc core + breadth + pthread/sem +
libm/fenv + sigaction + full Banglish/Bangla aliases +
aarch64/musl platform data layer + POSIX
AIO/mqueue/timers/rt + callback breadth + const-fn aliases.
Import as a path
dependency:

```toml
[dependencies]
libc = { path = "../pirbaba-libc" }
```

```pirbaba
byabohar io;
byabohar libc;
kaj mul() -> songkhya {
  onirapod {
    dhoro bodlano st: stat_buf = libc_stat_buf_new();
    dhoro rc: songkhya = libc_stat(
      libc_cstr("/tmp"), libc_stat_buf_ptr(&st));
    dhoro isdir: songkhya =
      libc_s_isdir(libc_stat_mode(libc_stat_buf_ptr(&st)));
  }
  ferot 0;
}
```

## Three layers

1. **Extern declarations** — the C names themselves
   (`stat`, `fork`, `getaddrinfo`, `pthread_create`,
   `sin`, `sigaction`, `aio_write`, `mq_open`, ... 783 of them) are
   `bahir "C"` imports with C-typed signatures.
   Calling them is `onirapod`, exactly like upstream
   `unsafe`.
2. **Word wrappers** — `libc_*` (1500 wrappers, helpers
   and accessors; Step 5 grep recount, Step 4's hand
   count said 1125) take/return plain `songkhya` words:
   pointers are addresses, `c_int` results
   sign-extended, flags are the constants. This is the
   layer demo/tests/consumer use. Float-returning
   wrappers (`libc_strtod`, `libc_atof`,
   `libc_difftime`, `libc_drand48`) return `doshomik64`,
   `libc_strtof` returns `doshomik32`.
3. **Descriptive aliases** — 1500 Banglish (`libc_kholo`,
   `libc_prokriya_bhago`, `libc_thikana_khojo`,
   `libc_suta_tala_shuru_koro`, `libc_sain`, ...) and
   1500 Bangla (`লিবসি_খোলো`, `লিবসি_প্রক্রিয়া_ভাগো`,
   `লিবসি_ঠিকানা_খোঁজো`, `লিবসি_সুতা_তালা_শুরু_করো`,
   `লিবসি_সাইন`, ...) — one of each for **every** wrapper
   (wrapper + const-fn layer 1:1:1; sthir constants/externs keep C
   names, see docs/PARITY.md). Identical signature and
   semantics; float returns bind a local first
   (RT5/LC21 shape). The Step 5 aliases are generated
   from `tools/alias_map.tsv` by `tools/gen_aliases.sh`
   into `src/libc/aliases_1.prr`..`aliases_8.prr`
   (shell+awk, no Python); CI regenerates and diffs,
   and `tests/alias_check` references all 3536 generated
   aliases by address. Naming glossary below; the full
   per-function map is `tools/alias_map.tsv`.

## Alias naming glossary (Step 5)

Descriptive roots, reused consistently (technical
loanwords stay where no natural word exists: soket,
sem, poll, stack, epoll→ghotona_poll):

| Concept | Banglish | Bangla |
|---|---|---|
| open / close / read / write | kholo / bondho / poro / lekho | খোলো / বন্ধ / পড়ো / লেখো |
| file / folder / path | nothi / folder / poth | নথি / ফোল্ডার / পথ |
| memory / string / char / byte / word | smriti / lekha / okkhor / bait / shobdo | স্মৃতি / লেখা / অক্ষর / বাইট / শব্দ |
| alloc / free / copy / compare / search | boraddo / mukto / onukoron / tulona / khojo | বরাদ্দ / মুক্ত / অনুকরণ / তুলনা / খোঁজো |
| process / fork / exec / wait / exit | prokriya / bhago / chalao / opekkha / ber_hao | প্রক্রিয়া / ভাগো / চালাও / অপেক্ষা / বের_হও |
| thread / mutex / cond / rwlock / barrier | suta / tala / opekkha_ghor / pora_lekha_tala / badha | সুতা / তালা / অপেক্ষা_ঘর / পড়া_লেখা_তালা / বাধা |
| signal / handler / mask / queue | sanket / dhorar / mukhosh / sari | সংকেত / ধরার / মুখোশ / সারি |
| socket / address / send / recv | soket / thikana / pathao / nao | সকেট / ঠিকানা / পাঠাও / নাও |
| time / clock / sleep | somoy / ghori / ghumao | সময় / ঘড়ি / ঘুমাও |
| error / message / info / name | bhul / barta / tothyo / nam | ভুল / বার্তা / তথ্য / নাম |
| get / set / size / new / value / type | nao / bosao / akar / notun / man / dhoron | নাও / বসাও / আকার / নতুন / মান / ধরন |
| init / destroy / create / change | shuru_koro / bhenge_dao / banao / bodlao | শুরু_করো / ভেঙে_দাও / বানাও / বদলাও |
| sqrt / pow / sin / cos / tan / log | borgomul / ghat / sain / kos / tan_hisab / log | বর্গমূল / ঘাত / সাইন / কস / ট্যান_হিসাব / লগ |
| f32 twin suffix | _chhoto_doshomik | _ছোট_দশমিক |
| reentrant `_r` suffix | _abar_babohar_joggo | _আবার_ব্যবহার_যোগ্য |
| `*at` variant suffix | _folder_theke | _ফোল্ডার_থেকে |
| try / timed / is- prefix-suffix | chesta / somoy_bedhe / _ki | চেষ্টা / সময়_বেঁধে / _কি |

Helpers: `libc_cstr(&lekha)`, `libc_byte`/`libc_set_byte`,
`libc_word`/`libc_set_word` (byte offset),
`libc_load16/32`, `libc_store16/32`, `libc_load_i32`,
`libc_load64_bytes`/`libc_store64_bytes` (unaligned,
LC13), `libc_zeroed(n)` (malloc + memset 0),
`libc_errno()` / `libc_set_errno(v)`.

Macro-functions: `libc_s_isreg/isdir/islnk/isfifo/
ischr/isblk/issock(mode)`, `libc_wifexited/
wexitstatus/wifsignaled/wtermsig/wcoredump/wifstopped/
wstopsig/wifcontinued(status)`, `libc_major/minor/
makedev`, `libc_fd_zero/set/clr/isset(set, fd)`.

## Types (51 aliases)

`c_char c_schar c_uchar c_short c_ushort c_int c_uint
c_long c_ulong c_longlong c_ulonglong c_float c_double
size_t ssize_t ptrdiff_t off_t pid_t uid_t gid_t mode_t
time_t clock_t clockid_t socklen_t sa_family_t in_port_t
in_addr_t dev_t ino_t nlink_t blksize_t blkcnt_t
suseconds_t useconds_t key_t pthread_t rlim_t id_t
fsblkcnt_t fsfilcnt_t tcflag_t speed_t cc_t nfds_t
timer_t pthread_key_t fexcept_t sighandler_t
sig_atomic_t` — Linux x86_64 widths, oracle
size-proven.
`c_char` is signed i8 (LC7).

## Structs (61)

Real word-field structs (C layout, oracle-proven):
`timespec`, `timeval`, `iovec`, `rusage` (144 B),
`itimerspec`, `itimerval`, `tms`. Sizes via
`libc_timespec_size()` etc.

Narrow-field buffer handles (LC4): each has
`libc_<name>_new(...)`, `libc_<name>_ptr(&h)`,
`libc_<name>_free(&h)`, `libc_<name>_size()`, and
field accessors `libc_<name>_<field>(ptr_word)` taking
the raw buffer word — so borrowed pointers from
`readdir` (dirent), `getaddrinfo` (addrinfo result),
`getpwuid` (passwd), `gethostbyname` (hostent),
`getifaddrs` (ifaddrs) use the same accessors.
Handles: `pollfd`, `sockaddr_in`, `in_addr`,
`stat_buf` (LC12), `statx_buf`, `addrinfo`,
`epoll_event` (packed, data @4), `fd_set`, `rlimit`,
`utsname`, `winsize`, `termios`, `sysinfo_buf`,
`flock_buf` (LC12), `sigset_t`, `siginfo_t`,
`sockaddr_un`, `sockaddr_storage`, `sockaddr_in6`,
`in6_addr`, `linger`, `msghdr`, `statvfs_buf`, `tm`,
`regex_t`, `pthread_attr_t`, `pthread_mutex_t`,
`pthread_mutexattr_t`, `pthread_cond_t`,
`pthread_condattr_t`, `pthread_rwlock_t`,
`pthread_rwlockattr_t`, `pthread_barrier_t`,
`pthread_barrierattr_t`, `pthread_spinlock_t`,
`pthread_once_t`, `sem_t`, `sched_param`, `fenv_t`,
`sigaction_buf` (LC12), `stack_t`, `Dl_info`.
Accessor-only (borrowed): `dirent`,
`passwd`, `group`, `hostent`, `ifaddrs`,
`inotify_event`.

Static initializers: zeroed mutex/cond/rwlock/spin/
once handles ARE the glibc `PTHREAD_*_INITIALIZER`
byte patterns — `libc_pthread_mutex_initializer_new()`
(and cond/rwlock/spinlock) lock/wait with no init
call; `libc_pthread_once_new()` is `PTHREAD_ONCE_INIT`.
Attr handles are not valid zeroed: call `*_init` first.

## Constants (500)

errno (~80 core; obscure tail dropped, LC14), open/fcntl/seek/access, AT_*, DT_*,
S_IF*/S_IRWX*/S_ISUID..., STATX_*, RENAME_*, signals +
SIG_BLOCK/UNBLOCK/SETMASK + SA_*, wait W*/P_*,
PRIO_*, RLIMIT_* + RLIM_INFINITY, ITIMER_*,
TIMER_ABSTIME, PR_* (prctl), PROT_*/MAP_*/MREMAP_*/
MS_*/MCL_*/MADV_*, AF_*/SOCK_*/IPPROTO_*/SOL_*/SO_*/
TCP_*/IP_*/IPV6_*/SHUT_*/MSG_*/INADDR_*, AI_*/NI_*/
EAI_* (glibc negative), POLL*, EPOLL*/EPOLL_CTL_*,
EFD_*/TFD_*/SFD_*/IN_* (inotify), TIOC*/FIONREAD/
FIONBIO, LOCK_*/F_RDLCK..., termios TC*/V*/I*/O*/
CS*/B* speeds, POSIX_FADV_*, FALLOC_FL_*, SPLICE_F_*,
SYNC_FILE_RANGE_*, GRND_*, MFD_*, AT_PAGESZ and auxv
AT_*, CLOCK_*, EXIT_*, EOF, PATH_MAX and limits,
RUSAGE_*, SC_* (upstream `_SC_*`), REG_*/FNM_*,
LC_*/CODESET, FD_SETSIZE.

Trimmed by LC14 (preprocessor consts cap 512,
program-wide): 777 written -> 500 kept. Dropped
long tail (obscure errno, SO_*/TCP_*/IP_* tail,
termios speeds/flag tail, MADV/MAP tail, SC_*
tail) is MISSING until the cap moves.

Step 3 const-fns (29, LC14 — zero new `sthir`, the
12-const consumer headroom is preserved):
`PTHREAD_CREATE_JOINABLE()`/`DETACHED()`,
`PTHREAD_MUTEX_NORMAL()`/`RECURSIVE()`/`ERRORCHECK()`/
`DEFAULT()`/`STALLED()`/`ROBUST()`,
`PTHREAD_PRIO_NONE()`/`INHERIT()`/`PROTECT()`,
`PTHREAD_PROCESS_PRIVATE()`/`SHARED()`,
`PTHREAD_CANCEL_ENABLE()`/`DISABLE()`/`DEFERRED()`/
`ASYNCHRONOUS()`, `PTHREAD_INHERIT_SCHED()`/
`EXPLICIT_SCHED()`, `PTHREAD_SCOPE_SYSTEM()`/
`PROCESS()`, `SCHED_OTHER()`/`FIFO()`/`RR()`/
`BATCH()`/`IDLE()`, `PTHREAD_BARRIER_SERIAL_THREAD()`,
`PTHREAD_CANCELED()`, `SEM_FAILED()`. Parentheses
required; not usable in const contexts.

Step 4 const-fns (80 more, 109 total, still zero new
`sthir`): `M_E()`..`M_SQRT1_2()`, `HUGE_VAL()`,
`INFINITY()`, `NAN()` (doshomik64, exact bits),
`FP_*()`, `MATH_ERRNO()`/`MATH_ERREXCEPT()`,
`FE_*()` rounding/exception, `SA_NODEFER()`/
`SA_RESETHAND()`/`SA_RESTORER()`, `SS_*()`, `SI_*()`,
`CLD_*()`, `RTLD_DL_*()`, auxv `AT_*()`.

## Thread entry (Step 3)

```pirbaba
kaj worker(arg: songkhya) -> songkhya { ferot arg + 42; }
// in mul, onirapod:
dhoro tid: songkhya = libc_zeroed(8);
dhoro retval: songkhya = libc_zeroed(8);
dhoro rc: songkhya = libc_pthread_create_fn(tid, 0, worker, 100);
dhoro jr: songkhya = libc_pthread_join(libc_word(tid, 0), retval);
// libc_word(retval, 0) == 142
```

`libc_pthread_create_fn(thread_out, attr, f, arg)`
runs Pirbaba fn `f: kaj(songkhya) -> songkhya` (plain
fn or capturing closure) on a real glibc thread via
one library trampoline + heap dispatch block
[code, env, arg] (`kaj_code`/`kaj_poribesh`, LC5
bridge). Limits, honestly: the closure env must
outlive the thread (join before the capturing scope
exits; no scoped-thread/Send checking, LC15);
`libc_pthread_exit(v)` skips Pirbaba defer/drop in
that fn; live `pthread_cancel` is bound but unproven
(forced-unwind through Pirbaba frames).
`libc_pthread_once_fn(once, f)` and
`libc_pthread_key_create_fn(key_out, f)` use one
global dispatch slot each (concurrent registration
with different fns races); raw forms
`libc_pthread_once(once, addr)` /
`libc_pthread_key_create(key_out, addr)` /
`libc_pthread_create(thread, attr, addr, arg)` take
any C address word, e.g. `fn_addr(my_plain_fn)`.

## Functions by area (783 externs)

- String/memory: Step 1 + strndup strnlen strcasestr
  strtok_r strsep memccpy rawmemchr stpcpy stpncpy
  explicit_bzero (+ libc_memcpy builtin, LC3)
- Alloc/memory: malloc family, posix_memalign
  aligned_alloc reallocarray malloc_usable_size
  mallopt malloc_trim valloc pvalloc memalign, sbrk
  brk, mmap/munmap/mprotect/mlock/munlock/mlockall/
  munlockall/madvise/msync/mincore/mremap
- Convert/rand: atoi atol strtol strtoll strtoul
  strtoull strtod strtof atof abs labs, rand srand
  random srandom drand48 lrand48 srand48
- stat/dir/path: stat fstat lstat fstatat statx
  statvfs fstatvfs, opendir fdopendir readdir closedir
  rewinddir dirfd seekdir telldir getdents64, mkdir
  mkdirat rmdir chdir fchdir getcwd realpath
  canonicalize_file_name get_current_dir_name, access
  faccessat unlink unlinkat rename renameat renameat2
  link linkat symlink symlinkat readlink readlinkat
  truncate ftruncate chmod fchmod fchmodat chown
  fchown lchown fchownat utimensat futimens utime
  utimes lutimes mkstemp mkostemp mkdtemp openat creat
  remove tmpfile mknod mknodat mkfifo mkfifoat umask
- File/fd: Step 1 + syncfs sync sync_file_range
  posix_fadvise posix_fallocate fallocate
  copy_file_range sendfile splice tee readahead flock
  lockf ioctl memfd_create shm_open shm_unlink
- Process: fork vfork execve execv execvp execvpe
  fexecve exit _exit quick_exit atexit at_quick_exit
  abort wait waitpid waitid wait3 wait4, getpid/ppid/
  pgid/pgrp/sid + setters, nice getpriority
  setpriority, alarm ualarm pause sleep usleep,
  system popen pclose, gettid sched_yield killpg
  kill raise signal, setuid/setgid/seteuid/setegid/
  setreuid/setregid/getresuid/getresgid/setresuid/
  setresgid getgroups setgroups initgroups chroot
  daemon getlogin_r ctermid unshare setns pidfd_open
  pidfd_send_signal pidfd_getfd close_range getcpu
  personality ptrace
- Sockets/net: Step 1 + accept4 sendmsg recvmsg,
  getaddrinfo freeaddrinfo gai_strerror getnameinfo,
  inet_pton inet_ntop inet_aton inet_addr
  inet_network, gethostbyname gethostbyaddr
  getservbyname getservbyport getprotobyname
  getprotobynumber, if_nametoindex if_indextoname
  getifaddrs freeifaddrs, gethostname sethostname
  getdomainname setdomainname gethostid sethostid,
  htons ntohs htonl ntohl
- Event IO: poll, select pselect, epoll_create
  epoll_create1 epoll_ctl epoll_wait epoll_pwait,
  eventfd, timerfd_create timerfd_settime
  timerfd_gettime, inotify_init inotify_init1
  inotify_add_watch inotify_rm_watch, signalfd,
  sigemptyset sigfillset sigaddset sigdelset
  sigismember sigprocmask sigpending sigsuspend
  sigwait
- termios/pty: tcgetattr tcsetattr cfmakeraw
  cfsetispeed cfsetospeed cfgetispeed cfgetospeed
  tcdrain tcflush tcflow tcsendbreak tcgetpgrp
  tcsetpgrp ttyname_r posix_openpt grantpt unlockpt
  ptsname_r isatty
- System: uname, getpwuid getpwnam getgrgid getgrnam
  getpwuid_r getpwnam_r getgrgid_r getgrnam_r, sysinfo,
  getrlimit setrlimit prlimit, prctl, getauxval,
  backtrace backtrace_symbols backtrace_symbols_fd,
  getuid/geteuid/getgid/getegid
- Time: clock_gettime clock_getres clock_nanosleep
  clock_settime clock_getcpuclockid gettimeofday
  settimeofday time clock times gmtime_r localtime_r
  mktime strftime strptime asctime_r ctime_r difftime
  tzset nanosleep getitimer setitimer getrusage
- Error/env/locale: __errno_location strerror
  strerror_r strsignal psignal sigabbrev_np
  sigdescr_np perror, getenv setenv unsetenv
  secure_getenv clearenv putenv, sysconf getpagesize,
  setlocale nl_langinfo, iconv_open iconv iconv_close,
  fnmatch, regcomp regexec regfree regerror, getopt,
  getrandom getentropy
- stdio: puts putchar fopen fclose fread fwrite fseek
  ftell fflush fileno fdopen freopen fgets fputs
  fputc fgetc getc getchar ungetc feof ferror clearerr
  rewind fseeko ftello getline getdelim setvbuf setbuf
- Misc: qsort qsort_r bsearch (raw comparator words,
  LC5)
- pthread: pthread_create join detach self equal exit
  cancel setcancelstate/type testcancel kill sigmask
  getcpuclockid, attr init/destroy/set+get detachstate
  stacksize guardsize schedpolicy inheritsched scope
  schedparam stack, mutex init/destroy/lock/trylock/
  unlock/timedlock/clocklock/consistent, mutexattr
  type/pshared/robust/protocol/prioceiling, cond
  init/destroy/wait/timedwait/clockwait/signal/
  broadcast, condattr clock/pshared, rwlock rd/wr
  try/timed/clock variants + attr pshared, barrier
  init/wait/destroy + attr, spin init/lock/trylock/
  unlock/destroy, once, key_create/delete,
  setspecific/getspecific
- libm: sin cos tan asin acos atan sinh cosh tanh
  asinh acosh atanh exp exp2 expm1 log log2 log10
  log1p pow sqrt cbrt hypot ceil floor trunc round
  rint nearbyint fabs fmod remainder fmax fmin fdim
  copysign ldexp scalbn nextafter erf erfc tgamma
  lgamma j0 j1 jn y0 y1 yn frexp modf remquo nan
  finite + f32 twins + fenv fegetround fesetround
  fetestexcept feclearexcept feraiseexcept
  fegetexceptflag fesetexceptflag fegetenv fesetenv
  feholdexcept feupdateenv feenableexcept
  fedisableexcept fegetexcept
- Signals: sigaction sigwaitinfo sigtimedwait
  sigqueue pthread_sigqueue sigaltstack psiginfo
  siginterrupt sighold sigrelse sigignore sigpause
  dladdr dladdr1 (+ Step 2 sigset ops, signalfd)
- Semaphore/sched: sem_init destroy wait trywait
  timedwait clockwait post getvalue open close unlink,
  sched_get_priority_max/min getscheduler setscheduler
  getparam setparam rr_get_interval (+ sched_yield)

Not bound (see docs/PARITY.md +
docs/PIRBABA_PROBLEMS.md): printf/scanf/execl*
(varargs, LC1), div/ldiv/inet_ntoa (struct by value,
LC6), posix_spawn (opaque layout, LC4), basename/
dirname, pthread_atfork, attr
affinity (cpu_set_t), libm *l long-double family
(LC17), ucontext_t/mcontext_t, dlopen (std `dl`).

## libm + fenv (Step 4)

f64 surface (`libc_sin` ... `libc_jn`/`libc_yn`,
`libc_frexp`/`libc_modf`/`libc_remquo` out-params,
`libc_nan(tag)`, `libc_finite`) and f32 twins
(`libc_sinf` ... `libc_nanf`/`libc_finitef`) are real
glibc libm calls; wrappers bind the result to a
local before returning (RT5 shape). Classification
macros are bit-pattern functions: `libc_isnan`,
`libc_isinf`, `libc_isfinite`, `libc_isnormal`,
`libc_signbit`, `libc_fpclassify` (+ `f` twins),
`libc_f64_bits`/`libc_bits_f64`,
`libc_f32_bits`/`libc_bits_f32`. Constants are
const-fns: `M_PI()` ... `HUGE_VAL()`/`INFINITY()`/
`NAN()` return `doshomik64` from exact bit patterns;
`FP_*()`/`MATH_*()`/`FE_*()` return words. fenv:
`libc_fegetround`/`libc_fesetround`,
`libc_fetestexcept`/`libc_feclearexcept`/
`libc_feraiseexcept`, exceptflag get/set,
`libc_fegetenv`/`libc_fesetenv`/`libc_feholdexcept`/
`libc_feupdateenv` over an `fenv_t` handle (32 B),
`libc_feenableexcept`/`libc_fedisableexcept`/
`libc_fegetexcept`. Linking: the library manifest
declares `link = "-lm"`, but dependency link flags
do NOT propagate (LC18, CI-proven: consumer without
its own flag failed to link on libm symbols). Every
consumer must add `link = "-lm"` to its own manifest.
The `*l` long-double family is MISSING
(no 80-bit type, LC17).

## Signal handlers (Step 4)

```pirbaba
kaj handler(sig: songkhya) -> songkhya { ... }
// in mul, onirapod:
dhoro bodlano act: sigaction_buf = libc_sigaction_new();
dhoro actp: songkhya = libc_sigaction_ptr(&act);
dhoro s: songkhya = libc_sigaction_set_handler_fn(actp, handler);
dhoro rc: songkhya = libc_sigaction(SIGUSR1, actp, 0);
```

`libc_sigaction_set_handler_fn(act, f)` installs
Pirbaba fn `f` (plain or capturing closure, receives
signo) via the library trampoline;
`libc_sigaction_set_siginfo_fn(act, f)` sets
SA_SIGINFO and `f` receives the `siginfo_t` pointer
(read with `libc_siginfo_signo/code/value/pid/...`).
`libc_signal_fn(sig, f)` is the `signal()` form.
Limits, honestly: one global dispatch slot per form
(two signals cannot hold two different closure
handlers at once, LC15 shape); the closure env must
outlive the installation; handler bodies run in
async-signal context — only async-signal-safe work
is sound (counter stores, `write()` to a self-pipe);
allocation, locks, std IO and panic in a handler
are undefined. Raw forms take any C address word
(`SIG_DFL`/`SIG_IGN`/`fn_addr(plain_fn)`).
Also bound: `libc_sigwaitinfo`, `libc_sigtimedwait`,
`libc_sigqueue`, `libc_pthread_sigqueue`,
`libc_sigaltstack` + `stack_t`, `libc_psiginfo`,
`libc_siginterrupt`, `libc_sighold`/`sigrelse`/
`sigignore`/`sigpause`, `libc_dladdr`/`libc_dladdr1`
+ `Dl_info`, AT_* auxv const-fns for `libc_getauxval`.
`ucontext_t`/`mcontext_t` MISSING.

## Platform data layer (Step 6)

Per-platform values for x86_64-glibc (0),
aarch64-glibc (1), aarch64-musl (2), x86_64-musl
(3): 562 items (type sizes/signedness, signals,
errno, flags, ioctl numbers, termios, struct
sizes/offsets, misc constants) from
`tools/platform_table.tsv`, generated into
`src/libc/platform.prr`. **This is data, not
execution support**: Pirbaba programs still only
compile/run on x86_64-glibc (LC22/LC23 in
docs/PIRBABA_PROBLEMS.md; divergence report and
proof shape in docs/PARITY.md).

```pirbaba
// in mul, onirapod:
dhoro plat: songkhya = libc_platform_detect(); // 0 here
dhoro name: songkhya = libc_platform_name(plat); // cstr
dhoro arm_stat: songkhya = libc_platform_stat_size(1); // 128
dhoro idx: songkhya =
  libc_platform_index_of(libc_cstr("O_DIRECTORY"));
dhoro arm_dir: songkhya = libc_platform_value(1, idx); // 16384
dhoro here: songkhya = libc_platform_current_value(idx);
dhoro signed: songkhya = libc_platform_c_char_signed(2); // 0
```

API: `libc_platform_count()` (4),
`libc_platform_value_count()` (562), platform id
fns (`libc_platform_x86_64_glibc()` etc.),
`libc_platform_name(p)` (cstr word),
`libc_platform_value(p, index)`,
`libc_platform_value_name(index)` (cstr word),
`libc_platform_index_of(name_cstr)` (-1 if absent),
`libc_platform_detect()` (uname machine + musl
loader-path heuristic, runtime only — cfg has no
target_env, LC23), `libc_platform_current_value(i)`,
`libc_platform_is_aarch64(p)`,
`libc_platform_is_musl(p)`, and headline accessors
`libc_platform_c_char_signed/sigusr1/o_directory/
o_direct/o_nofollow/tiocgwinsz/stat_size/
sigaction_size/pthread_mutex_size/pthread_attr_size/
epoll_event_size/rusage_size/sysinfo_size/
long_double_size/minsigstksz/somaxconn/ni_maxhost/
pthread_stack_min(p)`. Every one has a Banglish
(`libc_moncho_*`) and Bangla (`লিবসি_মঞ্চ_*`) alias.
Values are functions, not `sthir` constants (LC14
budget untouched); do not hardcode indices — use
`libc_platform_index_of`.

## POSIX AIO / mqueue / timers / rt (Step 7)

`src/libc/rt.prr`: 30 new externs, 112 new wrappers
(each with Banglish + Bangla alias), 28 const-fns
(SIGEV_*/LIO_*/AIO_*/TIMER_ABSTIME/FAN_*), zero new
`sthir`. Manifests link `-lm -lrt` (glibc >= 2.34
folds librt into libc; explicit anyway, LC18).

- **sigevent** handle (64 B): `libc_sigevent_new/ptr/
  free`, value/signo/notify/notify_function/
  notify_attributes/tid accessors. Shared by AIO,
  mqueue notify and POSIX timers.
- **POSIX AIO**: `aiocb` handle (168 B, glibc layout:
  fildes@0 opcode@4 reqprio@8 buf@16 nbytes@24
  sigevent@32 offset@128) + field accessors;
  `libc_aio_read/write/error/return/cancel/suspend/
  fsync`, `libc_lio_listio`. glibc AIO is a
  thread-pool emulation, not kernel async IO.
- **POSIX mqueue**: `libc_mq_open` (fixed arity, LC1:
  always pass mode + attr), close/unlink/send/
  receive/timedsend/timedreceive/getattr/setattr/
  notify; `mq_attr` handle (64 B). Needs
  /dev/mqueue; absent that, mq_open fails
  ENOSYS/ENOENT — check errno, do not assume.
- **POSIX timers**: `libc_timer_create/settime/
  gettime/delete/getoverrun`, itimerspec raw
  accessors (`libc_itimerspec_set_value(p, sec,
  nsec)` etc.), `libc_sigrtmin()`/`libc_sigrtmax()`
  (glibc `__libc_current_sigrtmin/max`).
- **fanotify / handles / misc**: `libc_fanotify_init/
  mark` + event-metadata accessors (24 B),
  `libc_name_to_handle_at/open_by_handle_at` +
  `file_handle`, `libc_membarrier`,
  `libc_io_uring_setup/enter/register` +
  `io_uring_params` accessors (120 B, layout-proven;
  ring protocol not bound), `libc_perf_event_open`
  (declared + shape only).

## Const aliases + callback breadth (Step 8)

`src/libc/const_aliases.prr` (generated from
`tools/const_alias_map.tsv` +
`tools/const_alias_map_step8.tsv` by
`tools/gen_aliases.sh`, CI regeneration-diffed):
zero-arg Banglish + Bangla alias functions for
**307 constant targets** — all 192 const-fns
(PTHREAD_*/SCHED_*/SEM_*/M_*/FE_*/SA_*/AT_*/
SIGEV_*/LIO_*/FAN_*/POSIX_SPAWN_*/GLOB_*/WRDE_*/
FTW_*/REG_*/FNM_*/LC_*...) plus a 115-name core
`sthir` subset (errno/O_*/SEEK_*/signals/PROT_*/
MAP_*/AF_*/SOCK_*/POLL*/CLOCK_*...), e.g.
`libc_bhul_jukti()` / `লিবসি_ভুল_যুক্তি()` = EINVAL,
`libc_gonit_pai()` / `লিবসি_গণিত_পাই()` = M_PI().
They are functions, not compile-time constants
(LC14); the remaining 385 `sthir` constants and
783 externs keep C names only (ABI + const
budget), so the whole surface is still not 1:1:1 —
wrapper + const-fn layers are.

`src/libc/callbacks.prr`: 69 new externs, 192 new
wrappers (each aliased), 56 const-fns, 9 handles
(spawn_attr 336 B, spawn_file_actions 80 B,
glob_buf 72 B, wordexp_buf 24 B, regex_buf 64 B,
regmatch 8 B, option_buf 32 B, ucontext_buf
936 B, entry_buf 16 B; mntent raw accessors).
Closure callback forms (single global dispatch
slot each, LC15): `libc_qsort_fn`, `libc_bsearch_fn`,
`libc_scandir_fn`, `libc_ftw_fn`, `libc_nftw_fn`,
`libc_pthread_atfork_fn`, `libc_atexit_fn`,
`libc_at_quick_exit_fn`, `libc_on_exit_fn`,
`libc_twalk_fn`, `libc_makecontext_fn` — capturing
closures proven live in cases (qsort direction
cell, atfork/atexit pipe bytes, ucontext flag).
Also: posix_spawn/posix_spawnp + attr/file-actions
(live /bin/true + echo-to-pipe), glob/wordexp,
getopt_long (optarg/optind unreachable, LC9),
regex/regmatch accessors, hsearch/tsearch/lsearch,
locale objects (`newlocale`/`tolower_l`/...),
mntent, getsubopt, strverscmp, memfrob, basename
(GNU non-mutating)/dirname (may mutate),
`libc_div_quot`/`libc_div_rem` (div_t packs into
rax; ldiv/lldiv still missing, LC6).

## libc-check binary safety auditor (Step 9-11)

Audit any C binary (ELF32/64, any endian/machine)
for safety: `libc_check_audit(path, report)` returns
verdict 0 SAFE / 1 WARNING / 2 UNSAFE / 3 MALFORMED
and fills an `elf_report` handle
(`libc_check_report_new/ptr/free`, fields via
`libc_check_field(report, idx)` — layout documented
in src/libc/check.prr; graph fields 32-39:
missing/resolved needed libs, non-system graph
critical/high/medium, graph nodes/depth reached).
Step 11: `libc_check_audit_depth(path, report,
depth)` transitive needed-library graph (depth
0..16, default audit depth 4, cycle guard, node
cap 256), `libc_check_scan_exclude(scan, pattern)`
fnmatch exclude patterns for recursive scan,
`libc_check_scan_depth(scan, depth)`, SARIF
streaming `libc_check_sarif_header/footer/result`.
`libc_check_verdict_name`,
`libc_check_machine_name`, `libc_check_type_name`,
`libc_check_symbol_severity` (129-symbol dangerous
table), `libc_check_print(path, report, format)`
(format 0 human / 1 JSON / 2 SARIF result).
Step 10 scan API: `elf_scan` handle
(`libc_check_scan_new/ptr/free/field/add/print`),
`libc_check_walk(path, scan, format, quiet)`
recursive directory scan, `libc_check_is_elf(path)`,
`libc_check_strict_exit(verdict, strict)`.
Banglish/Bangla aliases for all 28 (e.g.
`libc_binary_jachai_koro`,
`লিবসি_বাইনারি_যাচাই_করো`,
`libc_folder_jachai_koro`,
`লিবসি_ফোল্ডার_যাচাই_করো`). CLI in
tools/libc-check; rules + honest limits in
docs/CHECK.md. SAFE is not proof of no bugs/malware.
