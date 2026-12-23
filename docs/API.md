# API — pirbaba-libc Step 2 (0.2.0)

Linux x86_64 glibc core + breadth. Import as a path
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
   (`stat`, `fork`, `getaddrinfo`, ... 432 of them) are
   `bahir "C"` imports with C-typed signatures.
   Calling them is `onirapod`, exactly like upstream
   `unsafe`.
2. **Word wrappers** — `libc_*` (742 wrappers, helpers
   and accessors) take/return plain `songkhya` words:
   pointers are addresses, `c_int` results
   sign-extended, flags are the constants. This is the
   layer demo/tests/consumer use. Float-returning
   wrappers (`libc_strtod`, `libc_atof`,
   `libc_difftime`, `libc_drand48`) return `doshomik64`,
   `libc_strtof` returns `doshomik32`.
3. **Descriptive aliases** — 40 Banglish (`libc_kholo`,
   `libc_prokriya_bhago`, `libc_thikana_khojo`, ...) and
   40 Bangla (`লিবসি_খোলো`, `লিবসি_প্রক্রিয়া_ভাগো`,
   `লিবসি_ঠিকানা_খোঁজো`, ...) over core entry points.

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

## Types (46 aliases)

`c_char c_schar c_uchar c_short c_ushort c_int c_uint
c_long c_ulong c_longlong c_ulonglong c_float c_double
size_t ssize_t ptrdiff_t off_t pid_t uid_t gid_t mode_t
time_t clock_t clockid_t socklen_t sa_family_t in_port_t
in_addr_t dev_t ino_t nlink_t blksize_t blkcnt_t
suseconds_t useconds_t key_t pthread_t rlim_t id_t
fsblkcnt_t fsfilcnt_t tcflag_t speed_t cc_t nfds_t
timer_t` — Linux x86_64 widths, oracle size-proven.
`c_char` is signed i8 (LC7).

## Structs (38)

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
`regex_t`. Accessor-only (borrowed): `dirent`,
`passwd`, `group`, `hostent`, `ifaddrs`,
`inotify_event`.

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

## Functions by area (432 externs)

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

Not bound (see docs/PARITY.md +
docs/PIRBABA_PROBLEMS.md): printf/scanf/execl*
(varargs, LC1), div/ldiv/inet_ntoa (struct by value,
LC6), posix_spawn (opaque layout, LC4), basename/
dirname, pthread, sigaction, libm, dlopen (std `dl`).
