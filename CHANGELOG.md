# Changelog
## 0.11.0 — Step 11 (2026-12-23)

libc-check transitive graph + exclude + SARIF on
released Pirbaba 0.13.1 (LC1-LC29 workarounds stay).
Freeze/publish remains a main-chat gate.

- Transitive needed-library graph: each resolved
  library's own DT_NEEDED followed to a depth cap
  (default 4, `--depth N` 0..16; 0 = no graph,
  1 = Step 10 behaviour), visited-set cycle guard
  (libA <-> libB terminates, already-visited lines),
  node cap 256 with stated truncation + WARNING
  floor. Per-node `[dN]` depth in graph lines;
  missing/dangerous verdict impact at any depth;
  JSON gains graph_nodes/graph_depth. Resolution
  per node via its own RPATH/RUNPATH ($ORIGIN =
  node dir) + system dirs; LD_LIBRARY_PATH still
  not consulted, RUNPATH not inherited.
- `--exclude PATTERN` (repeatable, fnmatch via
  pirbaba-libc, full path or basename) for
  recursive scan: files not audited, directories
  not descended, counted as `excluded` in summary
  human + JSON (summary lines gained excluded=N).
- `--format human|json|sarif`: minimal SARIF 2.1.0
  for code-scanning (rules libc-check/unsafe,
  warning, malformed; one result per non-SAFE
  file; no summary line). `--json` stays as alias.
  Invalid --depth/--format/--exclude values exit 3.
- New API (6 wrappers, Banglish+Bangla aliased;
  wrappers 1522 -> 1528, aliases 1528/1528 + 307
  const, 1:1:1 held; alias_check 3536 refs):
  audit_depth, scan_exclude, scan_depth,
  sarif_header/footer/result. Cases 1014 -> 1029.
  Differential 935/935 and platform 562x4 unchanged;
  Step 9-10 fixture verdicts unchanged.
- Honest limits: static analysis only, SAFE is not
  proof of no bugs/malware, graph name-based
  depth/node-capped, SARIF verdict-level rules
  only (docs/CHECK.md).

## 0.10.0 — Step 10 (2026-12-23)

libc-check hardening on released Pirbaba 0.13.1
(LC1-LC28 workarounds stay). Freeze/publish remains
a main-chat gate.

- Recursive scan: `libc-check -r/--recursive <dir>`
  walks with pirbaba-libc opendir/readdir, audits
  ELF only (non-ELF skipped+counted), summary +
  worst offenders, JSON summary object, exit =
  worst verdict. Directory symlinks counted, not
  followed. Caps depth 16 / 10000 audited /
  50000 visited, reason line when hit.
- `--strict` (WARNING exits 2 for CI gating,
  verdict text unchanged) and `--quiet` (non-SAFE
  reports + summary). Unknown options exit 3,
  `--` ends options.
- Needed-library graph (one level) in every audit:
  DT_NEEDED resolved via RPATH/RUNPATH ($ORIGIN
  expanded, LD_LIBRARY_PATH not consulted) + system
  dirs; missing lib floors WARNING; dangerous
  imports in a non-system needed lib floor WARNING;
  system-lib imports reported informationally.
  $ORIGIN/absolute RPATH no longer floors WARNING
  (relative/empty still does).
- Own-binary UNSAFE root cause measured in CI
  (libc-check/demo/consumer dangerous-import counts
  + names printed every run; no allowlist). Splice
  pulls the whole wrapper surface; no dead-import
  pruning or module-subset splice on 0.13.1 (LC29).
- New scan API (9 wrappers, Banglish+Bangla
  aliased; wrappers 1513 -> 1522, aliases
  1522/1522 + 307 const, 1:1:1 held; elf_scan
  handle, structs 71 -> 72). Cases 998 -> 1014.
  Differential 935/935 and platform 562x4 unchanged;
  Step 9 fixture verdicts unchanged.
- Honest limits: static analysis only, SAFE is not
  proof of no bugs/malware, one-level graph,
  packed/obfuscated out of scope (docs/CHECK.md).

## 0.9.0 — Step 9 (2026-12-23)

libc-check binary safety auditor, user direction:
"any type of binary of c it check if it safe or
unsafe". On released Pirbaba 0.13.1 (LC1-LC27
workarounds stay). Freeze/publish remains a
main-chat gate.

- New `tools/libc-check/` Pirbaba program +
  `src/libc/check.prr` audit API (13 wrappers, each
  Banglish + Bangla aliased; wrappers 1500 -> 1513,
  aliases 1513/1513 + 307 const, 1:1:1 held):
  ELF32/64, little/big endian, any e_machine,
  program/dynamic/section headers, dynamic imports
  scored against a curated 129-symbol dangerous
  table (CRITICAL/HIGH/MEDIUM/INFO, fortified
  __*_chk as mitigation), PIE/NX/RELRO/canary/
  FORTIFY/TEXTREL/RWX, RPATH/setuid/world-writable/
  stripped/static hygiene, unknown imports vs the
  783-name known surface. Verdict SAFE/WARNING/
  UNSAFE/MALFORMED, exit 0/1/2/3, human + --json
  reports, trilingual help. Rules in docs/CHECK.md.
  Hostile/truncated input verdicts MALFORMED, never
  crashes (bounds-checked parser).
- CI: C fixtures compiled in CI (safe/warning/
  unsafe/static/malformed/json/readelf agreement/
  /bin/true + libc.so.6 + demo samples; aarch64
  fixture in cross-platform job) via
  scripts/check_fixtures.sh. Cases 980 -> 998.
- Honest limit: static analysis only; SAFE is not
  proof of no bugs/malware (docs/CHECK.md).

## 0.8.0 — Step 8 (2026-12-23)

Const-fn alias layer + callback breadth audit on
released Pirbaba 0.13.1 (LC1-LC25 workarounds stay).
Self-launched under main-brain order; freeze/publish
remains a main-chat gate.

- Const aliases: Banglish + Bangla zero-arg alias
  functions for 307 constant targets — all 192
  const-fns (136 existing + 56 new) plus a 115-name
  core `sthir` subset (errno/O_*/signals/...).
  Generated `src/libc/const_aliases.prr` from
  `tools/const_alias_map.tsv` +
  `tools/const_alias_map_step8.tsv`, CI
  regeneration-diffed, alias_check references all
  3480 generated aliases. Wrapper + const-fn layers
  are now 1:1:1; remaining 385 `sthir` constants
  and 783 externs keep C names (ABI + LC14 budget,
  still 500/512). Alias fns are not compile-time
  constants (LC14 sharpened).
- New module `src/libc/callbacks.prr`: 69 externs
  (783 total), 192 wrappers (1500 total, each
  aliased), 56 const-fns (192 total), 9 handles
  (spawn_attr 336 B, spawn_file_actions 80 B,
  glob_buf 72 B, wordexp_buf 24 B, regex_buf 64 B,
  regmatch 8 B, option_buf 32 B, ucontext_buf
  936 B, entry_buf 16 B).
- Closure callbacks live-proven: qsort/bsearch
  capturing comparator, scandir filter+compar,
  ftw/nftw, pthread_atfork, atexit/on_exit,
  twalk, makecontext+swapcontext (single global
  dispatch slot per form, LC15).
- posix_spawn/posix_spawnp + attr/file-actions
  (live /bin/true, echo via adddup2 pipe, addopen
  file), glob/wordexp, getopt_long (fork-isolated
  cases; optarg/optind unreachable LC9), regex
  handles, hsearch/tsearch/lsearch, locale
  objects, mntent, getsubopt, strverscmp, memfrob,
  basename/dirname, div quot/rem (packed rax;
  ldiv/lldiv still missing LC6).
- Differential 842 -> 935 lines exact (10 sizes,
  60 const values, 23 behaviour); cases +80.
- New problem LC26 (no address-of extern fn;
  alphasort/versionsort need Pirbaba shim fns).
  Remaining missing, honestly: printf-family
  (LC1), long double (LC17), io_uring ring
  protocol, mcontext fields, argp, execl*,
  environ/optind/stdin globals (LC9), 385 sthir
  constants unaliased, non-x86_64-glibc execution
  (LC22/LC23).
## 0.7.0 — Step 7 (2026-12-23)

POSIX AIO / mqueue / timers / rt breadth on released
Pirbaba 0.13.1 (LC1-LC25 workarounds stay; no LC fix
is in a release yet). Self-launched under the user's
main-brain order; freeze/publish remains a main-chat
gate.

- New module `src/libc/rt.prr`: 30 externs (714
  total), 112 wrappers (1308 total, each with
  Banglish + Bangla alias — wrapper layer stays
  1:1:1 at 1308/1308/1308), 27 const-fns (136
  total; zero new `sthir`, 500/512 LC14 budget
  untouched), 6 handles (sigevent 64 B, aiocb
  168 B, mq_attr 64 B, fanotify_event_metadata
  24 B, file_handle, io_uring_params 120 B).
  Manifests link `-lm -lrt`.
- POSIX AIO: aio_read/write/error/return/cancel/
  suspend/fsync + lio_listio, live-proven
  (write/suspend/read-back/lio batch/fsync).
  glibc AIO is thread-pool emulation, stated.
- POSIX mqueue: mq_open (fixed-arity, LC1) through
  mq_notify; live priority ordering, notify
  sigwait, timed ETIMEDOUT where /dev/mqueue
  exists; absent that, cases/differential prove
  the unavailable shape, never a fake pass.
- POSIX timers: timer_create/settime/gettime/
  delete/getoverrun, itimerspec accessors,
  sigrtmin/sigrtmax; live SIGRTMIN one-shot via
  sigwait.
- fanotify_init/mark, name_to_handle_at/
  open_by_handle_at, membarrier: bound,
  shape-proven (privilege-dependent).
  io_uring_setup/enter/register + params
  layout-proven; ring protocol NOT bound (whole
  subsystem). perf_event_open declared + shape.
- Platform table 545 -> 562 rows (rt sizes +
  SIGEV_*/LIO_*/TIMER_ABSTIME/FAN_*, identical on
  all four platforms, cross-oracle proven).
- Differential 774 -> 842 lines exact; cases
  836 + ~60 (mqueue/privilege paths vary by
  runner, PASS n/n exact either way).
## 0.6.0 — Step 6 (2026-12-23)

aarch64/musl platform slice on released Pirbaba
0.13.1 (all LC1-LC21 workarounds stay; no LC fix is
in a release yet). **Honest scope:** Pirbaba full
language + FFI is x86-64 Linux only and the released
compiler binary is x86_64 glibc, so pirbaba-libc
programs still cannot compile or run on aarch64 or
musl (new LC22/LC23). This step ships the platform
data + selection layer, proven per target in CI —
it does not claim platform execution.

- Platform table: 545 values x 4 platforms
  (x86_64-glibc, aarch64-glibc, aarch64-musl,
  x86_64-musl) in `tools/platform_table.tsv` —
  type sizes/signedness, signals, errno, O_*/MAP_*/
  PROT_*/termios/ioctl constants, struct sizes and
  field offsets. Only 27 rows differ; headline
  divergences: `c_char` signed x86_64 / unsigned
  aarch64, `stat` 144 vs 128 with different head
  layout, `epoll_event` packed 12 vs 16,
  `pthread_mutex_t` 48 on aarch64-glibc only,
  `rusage`/`sysinfo` musl reserved tails,
  `O_DIRECTORY`/`O_DIRECT` bit swaps,
  `SOMAXCONN`/`NI_MAXHOST` musl values.
  Full divergence report in docs/PARITY.md.
- Generated Pirbaba module `src/libc/platform.prr`
  (32 new wrappers: detect/name/value/index_of/
  current_value/is_aarch64/is_musl + headline
  accessors, each with Banglish + Bangla aliases —
  wrapper layer stays 1:1:1 at 1196/1196/1196) and
  generated Rust oracle table + const asserts.
  Zero new `sthir` constants (500/512, LC14 budget
  untouched); platform values are functions.
- CI proof (new `cross-platform` job): Rust
  platform-oracle cross-compiled for
  aarch64-glibc, aarch64-musl, x86_64-musl with
  532 const asserts per target against the real
  libc crate =0.2.169; oracle executed natively
  (x86_64-musl static) and under qemu-aarch64
  (both aarch64 flavours), output diffed exact
  545/545 per platform against the Pirbaba table
  dump. 10 rows are not oracle-verifiable (libc
  crate does not bind them on Linux) and are
  marked in the TSV/docs. Pirbaba execution is
  still x86_64-glibc only.
- Cases 804 -> 836 (32 platform checks);
  differential unchanged 774/774 exact. Demo ends
  `platform=x86_64-glibc`, consumer
  `platform=0 cchar=1`.
- Breaking-ish fix: `O_LARGEFILE` sthir corrected
  32768 -> 0, the glibc b64 / upstream value
  (32768 is the kernel/musl-x86_64 bit; the
  platform table caught the inconsistency).
  `SA_RESTORER`/`IUTF8` kept but now documented
  as extensions not defined upstream for these
  targets. New problems LC22 (no aarch64
  full backend/FFI), LC23 (no musl/aarch64
  compiler binary, cfg has no target_env);
  LC7 sharpened with aarch64 c_char evidence.

## 0.5.0 — Step 5 (2026-12-23)

Banglish/Bangla alias widening on released Pirbaba
0.13.1 (all LC1-LC21 workarounds stay; no LC fix is
in a release yet). No breaking changes; no constant
trimmed; const budget untouched (500/512 `sthir`,
109 const-fns — aliases are functions, not consts).

- Every wrapper now has a Banglish and a Bangla
  descriptive alias: 67 + 67 -> 1164 + 1164 (1097 new
  targets per language, 2194 new alias functions in
  `src/libc/aliases_1.prr`..`aliases_8.prr`). Wrapper
  layer is 1:1:1 (core 143/143, breadth 638/638,
  pthread 181/181, libm 144/144, sigaction 58/58);
  constants/const-fns/externs keep C names only, so
  the whole surface is not 1:1:1 — stated plainly in
  docs/PARITY.md. Wrapper recount: 1164 public
  `libc_*` functions by grep (Step 4 hand count 1125
  undercounted by 39).
- Aliases are generated from `tools/alias_map.tsv`
  by `tools/gen_aliases.sh` (POSIX shell + awk, no
  Python; descriptive glossary in docs/API.md).
  CI regenerates and diffs the modules, and
  `tests/alias_check` references all 2194 new
  aliases by address (`fn_addr`) so a missing/renamed
  alias fails the build; alias bodies compile in
  every consumer build via the splice. Identical
  signatures/semantics; float returns bind a local
  first (RT5/LC21 shape).
- 40 new sampled live equivalence checks in cases
  (804 total): string/memory, file/pread/access/stat,
  pipe/epoll/socketpair, mmap/munmap, mutex/sem,
  sigset + signal handler, libm sin/cos/sinf bit-exact
  vs wrappers, getaddrinfo/inet_pton, dir/env/misc —
  both languages. Demo/consumer use new aliases,
  output unchanged. Differential unchanged 774/774
  exact (Step 1+2+3+4 lines untouched).

## 0.4.0 — Step 4 (2026-12-23)

Linux x86_64 glibc libm/fenv + sigaction slice on
released Pirbaba 0.13.1 (all LC1-LC16 workarounds
stay; no LC fix is in a release yet). No breaking
changes; no constant trimmed.

- Const budget (LC14): `sthir` constants stay
  500/512 (12 headroom kept). 80 new values are
  const-fns (109 total): M_*/HUGE_VAL/INFINITY/NAN
  return doshomik64 from exact bit patterns,
  FP_*/MATH_*/FE_*/SA_*/SS_*/SI_*/CLD_*/AT_* return
  words. Parentheses required.
- 684 real `bahir "C"` glibc bindings (was 546;
  +124 libm/fenv, +14 sigaction/dladdr), 1125
  `libc_*` wrappers/helpers/accessors (was 923),
  67 Banglish + 67 Bangla aliases (was 52 + 52),
  50 C type aliases (was 47), 55 structs/handles
  (was 51).
- libm: f64 surface + f32 twins + fenv (rounding
  modes, exception flags, env save/restore).
  Wrappers bind float results to locals (RT5
  shape). Classification macros (isnan/isinf/
  signbit/fpclassify) from bit patterns. Library
  manifest declares `link = "-lm"`; dependency link
  flags do not propagate (CI-proven), so every binary
  manifest carries it itself (LC18). Long-double
  `*l` family MISSING — no 80-bit type (LC17).
- sigaction: sigaction_buf (152 B) + stack_t +
  Dl_info handles, oracle size/offset-proven.
  Handler trampolines plain + SA_SIGINFO (capturing
  closure proven live; one global dispatch slot per
  form, async-signal-safety documented).
  sigwaitinfo/sigtimedwait/sigqueue/
  pthread_sigqueue/sigaltstack/psiginfo/
  siginterrupt/sighold/sigrelse/sigignore/sigpause,
  dladdr/dladdr1, AT_* auxv const-fns.
- Live-proven: libm exact identities, errno + FE
  flags on sqrt(-1)/log(0)/pow overflow, rounding
  mode rint, handler delivery count exact, closure
  handler capture, blocked/pending/unblock,
  sigwait + sigqueue value round-trip, SA_SIGINFO
  si_code/si_value/si_pid, sigsuspend EINTR,
  SA_ONSTACK altstack delivery, SIGCHLD
  SA_NOCLDWAIT auto-reap, ualarm + sigtimedwait,
  dladdr self, getauxval AT_CLKTCK/AT_PHDR/AT_SECURE.
- Cases 655 -> 764, differential 591 -> 774 lines
  exact (69 libm bit patterns vs glibc libm; oracle
  declares libm/fenv symbols directly since the
  libc crate does not bind them on Linux).
- New problems LC17 (long double) + LC18 (link flags) + LC19 (hex literals) + LC20 (i64::MIN print trap) + LC21 (f32 bitcast);
  LC5/LC14/LC15
  sharpened. See docs/PIRBABA_PROBLEMS.md.


## 0.3.0 — Step 3 (2026-12-23)

Linux x86_64 glibc pthread + POSIX semaphore slice on
released Pirbaba 0.13.1 (all LC1-LC14 workarounds
stay; no LC fix is in a release yet). No breaking
changes; no Step 2 constant trimmed.

- Const budget (LC14): `sthir` constants stay 500/512
  (12 headroom kept for consumers). All 29 new
  PTHREAD_*/SCHED_*/SEM_* values are zero-arg
  const-fns (`PTHREAD_CREATE_DETACHED()` — parentheses
  required, not usable in const contexts), oracle-
  diffed like the `sthir` constants.
- 546 real `bahir "C"` glibc bindings (was 432; +114
  pthread/sem/sched), 923 `libc_*` wrappers/helpers/
  accessors (was 742), 52 Banglish + 52 Bangla aliases
  (was 40 + 40), 47 C type aliases (was 46), 51
  structs/handles (was 38).
- Thread entry mechanism (LC5 bridge): one library
  trampoline (plain Pirbaba fn, address via `fn_addr`)
  + heap dispatch block [code, env, arg] built by
  `libc_pthread_create_fn(thread, attr, f, arg)` from
  `kaj_code`/`kaj_poribesh`. Plain fns and capturing
  closures run on real glibc threads; the closure env
  must outlive the thread (join before scope exit) —
  no scoped-thread/Send checking exists (LC15).
  `pthread_once`/key-destructor use one global
  dispatch slot each (`libc_pthread_once_fn`,
  `libc_pthread_key_create_fn`); raw-word forms take
  any C address, e.g. `fn_addr` of a plain Pirbaba fn.
- Live-proven: join retval exact, pthread_exit retval,
  closure retval, 4-thread mutex counter = 1000 exact,
  cond producer/consumer sequence sum, rwlock readers
  + trylock EBUSY shapes, barrier exactly one
  SERIAL_THREAD, once exactly once across 4 threads,
  TLS isolation + destructor at thread exit, sem
  producer/consumer + named sem_open, spin counter,
  detach completion via cond flag, recursive/
  errorcheck (EDEADLK) mutex, timedlock/timedwait
  ETIMEDOUT, static-initializer (zeroed) mutex/cond/
  rwlock without init call, attr round-trips,
  sigmask/pending, per-thread cpu clock.
- Declared-only honestly: `pthread_cancel` live
  cancellation (glibc forced-unwind through Pirbaba
  frames is unproven — cancel state/type/testcancel
  are live-tested, cancel itself is bound only),
  robust-mutex owner-death recovery, process-shared
  synchronization across processes, attr affinity
  (cpu_set_t), pthread_atfork/setschedparam on live
  threads beyond attr round-trip.
- Demo + consumer gain a pthread create/join slice
  (`thread=42`), 655 in-binary cases (was 513),
  591-line differential oracle (was 533; Step 1+2
  lines unchanged exact). Test scripts and CI jobs
  gained timeouts: a hung thread test fails CI
  instead of hanging it.
- Pirbaba problems LC15-LC16 logged, LC5/LC14
  sharpened with Step 3 evidence.

## 0.2.0 — Step 2 (2026-12-23)

Linux x86_64 glibc breadth on released Pirbaba 0.13.1
(all LC1-LC11 workarounds stay; LC fixes are not in a
release yet):

- 500 constants (was 241; trimmed from 777 by the
  LC14 preprocessor consts cap 512 — see below), 432 real `bahir "C"` glibc
  bindings (was 107), 742 `libc_*` wrappers/helpers/
  accessors (was 136), 40 Banglish + 40 Bangla aliases
  (was 20 + 20), 46 C type aliases, 38 structs.
- New areas: stat/fstat/lstat/fstatat/statx + dirent
  readdir + full path family (mkdir/rmdir/chdir bound,
  LC10), fork/execve/execv/execvp/wait/waitpid/waitid
  + W* decode, getaddrinfo/freeaddrinfo/gai_strerror/
  getnameinfo/inet_pton/ntop, select/fd_set, epoll,
  eventfd, timerfd, inotify, signalfd + sigset ops,
  ioctl/flock, termios/pty, uname/passwd/group/
  sysinfo, rlimit/prctl, sendmsg/recvmsg, unix
  sockets, stdio/string/time/alloc breadth, fnmatch,
  regex, iconv, getrandom, memfd, shm, pidfd.
- Structs: itimerspec/itimerval/tms word-field;
  stat_buf/statx_buf/addrinfo/epoll_event/fd_set/
  rlimit/utsname/winsize/termios/sysinfo/flock_buf/
  sigset_t/siginfo_t/sockaddr_un/storage/in6/in6_addr/
  linger/msghdr/statvfs/tm/regex_t buffer handles;
  dirent/passwd/group/hostent/ifaddrs/inotify_event
  borrowed-pointer accessors. All sizes/offsets
  oracle-proven.
- Demo (stat + fork/wait added), consumer
  (getaddrinfo numeric added), 513 in-binary cases
  (was 126), 533-line differential oracle (was 131;
  Step 1 lines unchanged exact).
- Pirbaba problems LC12-LC14 logged, LC1/LC2/LC5/LC6/
  LC8/LC9/LC10 sharpened with Step 2 evidence.
- Deferred honestly: posix_spawn (opaque layout),
  execl* (varargs), inet_ntoa (struct by value),
  basename/dirname, pthread, sigaction, libm.

## 0.1.0 — Step 1 (2026-12-23)

Linux x86_64 glibc core copy of rust-lang/libc
(1.0.0-alpha.5 @d858936f), on released Pirbaba 0.13.1:

- 241 constants, 107 real `bahir "C"` glibc bindings,
  136 `libc_*` word wrappers, 20 Banglish + 20 Bangla
  descriptive aliases, 37 C type aliases.
- Structs: timespec/timeval/iovec/rusage as real
  word-field structs (C layout); pollfd/sockaddr_in/
  in_addr as byte-buffer handles with C-offset accessors.
- Demo (file IO + clock + pipe + malloc), consumer
  example, 126 in-binary cases, 131-line differential
  oracle vs real libc crate =0.2.169 in CI.
- Pirbaba problems LC1-LC11 logged in
  docs/PIRBABA_PROBLEMS.md (varargs, void return, memcpy
  builtin collision, repr(C) layout, C callbacks,
  struct-by-value, c_char, unions, extern statics,
  std name collisions).
