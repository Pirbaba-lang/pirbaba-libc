# Pirbaba problems faced building pirbaba-libc

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat; this repo never patches the compiler. All
on released Pirbaba **0.13.1**, Step 1 (LC1-LC11,
Linux x86_64 glibc core), Step 2 (LC12-LC14 plus
sharpened evidence, breadth), Step 3 (LC15-LC16
plus sharpened LC5/LC14 evidence, pthread/sem),
Step 4 (LC17-LC21 plus sharpened LC5/LC14/LC15
evidence, libm + sigaction), Step 5 (no new LC,
alias widening) and Step 6 (LC22-LC23 plus sharpened
LC7 evidence, aarch64/musl platform data), Step 7 (LC24-LC25, rt) and Step 8 (LC26-LC27 plus sharpened LC6/LC14/LC15, const aliases + callbacks) and Step 9 (LC28, libc-check auditor).
Only limitations actually faced while writing this
copy are logged.

## LC1 — Varargs extern declarations rejected (printf/open/fcntl/ioctl)

Severity: high. Repro:

```pirbaba
bahir "C" { kaj printf(fmt: *sthir osongkhya8, ...) -> songkhya32; }
```

Expected: a varargs import (SysV AL/xmm rules are already
implemented for fixed signatures). Actual: FFI diagnostic,
varargs rejected (LANGUAGE §8d). Faced for `printf`,
`scanf`, `ioctl`, and the mode argument of `open` /
argument of `fcntl`.
Workaround: `open`/`fcntl` declared at full fixed arity
(mode/arg always passed; glibc reads it only when flags
require it). `printf`/`scanf`/`ioctl` not bound in Step 1
(`puts`/`putchar` bound instead).
Fix that unblocks: `...` in extern imports with SysV
varargs lowering (AL = xmm count already tracked).

## LC2 — No void/unit return in extern signatures

Severity: medium. Repro:

```pirbaba
bahir "C" { kaj free(p: songkhya) -> (); }
```

Expected: `-> ()` for C `void` (`free`, `exit`, `abort`,
`perror`, `qsort`). Actual: unit is not in the FFI type
list (§8d: i64/bool/f64/narrow/pointers/&str).
Workaround: declared `-> songkhya`, return value ignored
(rax garbage, never read by wrappers' callers).
Fix: accept unit return in extern imports/exports.

## LC3 — Builtin name collision, no link-name rename (memcpy)

Severity: high. Repro:

```pirbaba
bahir "C" { kaj memcpy(dst: songkhya, src: songkhya, n: songkhya) -> songkhya; }
```

Expected: bind the glibc `memcpy` symbol. Actual:
`memcpy` is a Pirbaba builtin name; there is no
`#[link_name]`-style rename for extern imports, so the
real symbol cannot be named. Faced for `memcpy` (the
single most basic libc function).
Workaround: `libc_memcpy` uses the Pirbaba builtin copy
(same semantics, NOT the glibc symbol — documented);
`memmove`/`memset`/`memchr`/`memcmp` are real glibc.
Fix: extern rename attribute, e.g.
`bahir "C" { #[link_name = "memcpy"] kaj c_memcpy(...); }`,
or allow shadowing a builtin with an extern import.

## LC4 — No repr(C) narrow-field struct layout, no size_of/offset_of

Severity: high. Repro:

```pirbaba
kathamo pollfd { fd: songkhya32, events: songkhya16, revents: songkhya16 }
```

Expected: C layout 8 bytes (fd@0, events@4, revents@6),
provable with size/offset queries. Actual: no repr(C)/
packed layout guarantee for narrow fields and no
`size_of`/`offset_of` builtin — only `type_words::<T>()`
(8-byte words), which cannot express or prove a packed
layout. Faced for `pollfd`, `sockaddr_in`, `in_addr`,
and (deferred) `stat`/`dirent`/`sigaction`.
Workaround: word-field structs only (`timespec`,
`timeval`, `iovec`, `rusage` — layout == C layout,
oracle-proven size+offsets+live calls); narrow structs
are malloc'd byte-buffer handles with accessors at exact
C offsets, proven by live `poll`/`bind`/`connect` and
oracle `offset_of` lines.
Fix: `repr(C)` struct layout + `size_of::<T>()` /
`offset_of::<T>(field)` builtins (trilingual).

## LC5 — No C function-pointer type / Pirbaba fn is not a C callback

Severity: high. Repro:

```pirbaba
bahir "C" { kaj signal(sig: songkhya32, handler: kaj(songkhya32) -> songkhya) -> songkhya; }
```

Expected: fn-pointer parameter type in extern imports,
and a way to pass a Pirbaba function as a C callback
(`signal` handler, `qsort` comparator, `atexit`).
Actual: fn types are rejected in FFI signatures (§8d);
a Pirbaba fn value is a fat code+env pair, not a bare C
code pointer, so it cannot be handed to glibc.
Workaround: handler/comparator parameters are raw
`songkhya` words; only `SIG_DFL`/`SIG_IGN`/foreign C
addresses work. `qsort` is declared but untestable with
a Pirbaba comparator in Step 1.
Fix: extern fn-pointer types + address-of for
`prokashyo bahir "C" kaj` exports usable as callbacks.

## LC6 — Struct by value in extern signatures rejected

Severity: medium. Repro:

```pirbaba
kathamo div_t { quot: songkhya32, rem: songkhya32 }
bahir "C" { kaj div(n: songkhya32, d: songkhya32) -> div_t; }
```

Expected: SysV struct return (rax:rdx for ≤16-byte
structs). Actual: struct/enum by value rejected in FFI
(§8d). Faced for `div`/`ldiv` return, `sigset_t`-style
by-value APIs.
Workaround: pointer-only APIs bound; `div`/`ldiv` not
bound in Step 1.
Fix: SysV eightbyte classification for small struct
params/returns in extern imports.

## LC7 — c_char has no Pirbaba counterpart (akkhor is a Unicode scalar)

Severity: medium. Repro:

```pirbaba
prokar c_char = akkhor;  // wrong: 4-byte Unicode scalar
```

Expected: a signed 1-byte character type distinct from
i8 (C `char` signedness is platform-defined). Actual:
`akkhor`/`char` is a Unicode scalar value; the only
1-byte signed type is `songkhya8`/`i8`, so `c_char`,
`c_schar` and `i8` collapse to one alias and char
literal/arithmetic semantics differ from C.
Workaround: `c_char = songkhya8` (signed on x86_64
Linux, oracle size-proven); documented in src/lib.prr.
Fix: a true C-char scalar kind, or at least a distinct
alias identity so c_char ≠ i8 in diagnostics.

## LC8 — No union type, no flexible array members (sockaddr/dir­ent)

Severity: medium. Repro:

```pirbaba
kathamo sockaddr { sa_family: osongkhya16, sa_data: [osongkhya8; 14] }
```

Expected: `union` for `sockaddr` storage / `sigval`,
flexible array member for `dirent.d_name`. Actual: no
union type and no flexible-array struct member in the
language. Faced designing `sockaddr`/`sockaddr_storage`
and deferring `dirent`/`readdir`.
Workaround: `sockaddr_in` byte-buffer handle passed as
raw address word (what glibc actually reads); `dirent`
not bound in Step 1.
Fix: union types with C layout; flexible array member
as final struct field.

## LC9 — No extern static variables (stdout/environ/errno TLS)

Severity: high. Repro:

```pirbaba
bahir "C" { sthir stdout: songkhya; }
```

Expected: import C globals (`stdout`/`stderr`/`stdin`
FILE*, `environ`) and thread-local `errno`. Actual:
extern imports are functions only; there is no extern
static/TLS variable form.
Workaround: `errno` via `__errno_location()` (the
glibc TLS accessor — works, and is what upstream libc
does internally); `fopen` returns FILE* words, but the
standard streams themselves are unreachable, so
`fprintf(stdout, ...)`-style code cannot be written;
`getenv`/`setenv` bound, `environ` array not.
Fix: `bahir "C" { sthir name: T; }` extern statics
(+ TLS variant) with copy-relocation/GOT addressing
through the cc link route.

## LC10 — libc names collide with Pirbaba std names

Severity: medium. Repro: a consumer with
`byabohar std; byabohar libc;` — std fs defines
`mkdir`/`rmdir`/`chdir` as Pirbaba functions, so the
extern imports of the same C names collide in the
spliced global namespace (modules splice, names are
global). Faced deciding the Step 1 surface:
`mkdir`/`rmdir`/`chdir` are core libc but were left
unbound to avoid breaking `use std;` consumers.
Workaround: not bound in Step 1; consumers import lean
std modules (`io`) beside `libc`, as demo/tests do.
Fix: namespaced module imports (no global splice), or
extern imports winning/shadowing with a diagnostic-free
rename (see LC3).

## LC11 — ref_addr (dhar_thikana) borrow is never released

Severity: medium. Repro (hit in tools/dump, CI runs
51139364110 / 51139518204 / 51139731408):

```pirbaba
dhoro bodlano ts: timespec = timespec { tv_sec: 0, tv_nsec: 0 };
dhoro a1: songkhya = dhar_thikana(&ts.tv_nsec);
dhoro ck: songkhya = libc_clock_gettime(CLOCK_MONOTONIC, &bodlano ts);
// error: borrow conflict: shared XOR mutable
```

Expected: the shared borrow taken for `dhar_thikana`
ends at the statement (NLL), so a later `&bodlano ts`
is legal. Actual: the borrow flag persists for the
rest of the scope — even two `&bodlano` address-ofs in
separate statements conflict, and a shared address-of
blocks every later mutable borrow of the same variable.
This is the offset-probe pattern any FFI layout check
needs (LC4 has no offset_of, so address subtraction is
the only route).
Workaround: probe offsets on a throwaway instance and
use a fresh struct for the real call (tools/dump ts/ts2).
Fix: release the borrow after `dhar_thikana`/`ref_addr`
(the address escapes as a word; the borrow itself does
not), or provide offset_of (LC4) so the probe is unneeded.

## LC12 — C struct and function share one name (stat/flock)

Severity: medium. Repro (Step 2):

```pirbaba
kathamo stat { gopon st: songkhya }
bahir "C" { kaj stat(path: *sthir osongkhya8, buf: songkhya) -> songkhya32; }
// duplicate name: type and function in one namespace
```

Expected: upstream libc has both `libc::stat` the
struct and `libc::stat` the function (Rust keeps type
and value namespaces apart); same for `flock`. Actual:
Pirbaba modules splice into one global namespace
(LC10), so a handle type and an extern function cannot
share the C name. Faced for `stat` and `flock` in
Step 2 — two of the most basic names in the copy.
Workaround: the function keeps the C name (it is the
ABI symbol); the handle types are `stat_buf` /
`flock_buf` (documented deviation in PARITY/API).
Sharpened Step 2 fix round 3: `sysinfo` and
`statvfs` handles hit the same wall in CI
(51220628150) — `p.st` inside `libc_sysinfo_ptr`
failed with "unsafe operation outside unsafe
context", a diagnostic that names neither the
collision nor the names; renamed `sysinfo_buf` /
`statvfs_buf`.
Fix: separate type/value namespaces, or namespaced
module imports (LC10) so `libc.stat` the type and the
extern can coexist.

## LC13 — No unaligned word load/store (packed epoll_event)

Severity: low. Repro (Step 2): `struct epoll_event`
is packed on x86_64 — `events` u32 @0, `data` u64 @4.
Reading `data` needs an 8-byte load at byte offset 4.

```pirbaba
dhoro v: songkhya = poro64_byte(evbuf, 4);
// alignment contract of poro64_byte/lekho64_byte is
// undocumented; a packed C field is unaligned by design
```

Expected: a documented unaligned load/store builtin
(or repr(C) packed layout, LC4). Actual: only
`poro8`/`lekho8` byte access and word access with no
stated alignment guarantee, so packed-struct fields
cannot be read in one operation with confidence.
Workaround: `libc_load64_bytes`/`libc_store64_bytes`
byte-wise helpers (8 byte ops per access) for
epoll_event.data; oracle offset line proves data @4
and live epoll_wait round-trips the value.
Fix: document poro64_byte/lekho64_byte as unaligned-
safe, or add explicit unaligned load/store builtins
(trilingual).

## Step 2 sharpened evidence (existing LC entries)

- LC1 (varargs): also faced for `execl`/`execlp`/
  `execle` (not bound; execv family bound instead),
  `ioctl`/`prctl`/`mremap`/`openat`/`shm_open` mode
  (fixed-arity workaround, live-proven), `mq_open`/
  `sem_open` (not bound).
- LC2 (void return): also `freeaddrinfo`,
  `rewinddir`, `seekdir`, `cfmakeraw`, `tzset`,
  `sync`, `clearerr`, `rewind`, `srand`/`srandom`/
  `srand48`, `explicit_bzero`, `freeifaddrs`,
  `backtrace_symbols_fd`, `setbuf`, `regfree`,
  `psignal` — all declared `-> songkhya`, ignored.
- LC4 (repr(C)/size_of): also faced for `stat`
  (144 B), `dirent` (d_name @19), `addrinfo`,
  `epoll_event` (packed), `fd_set` (bit array — FD_*
  helpers hand-rolled), `termios` (cc @17), `tm`,
  `regex_t` (re_nsub @48), and deferred `posix_spawn`
  (posix_spawnattr_t / posix_spawn_file_actions_t are
  opaque; without layout proof the copy will not fake
  buffer sizes for live spawn calls).
- LC5 (C callbacks): also `atexit`/`at_quick_exit`
  handler, `bsearch`/`qsort_r` comparator, and
  deferred `scandir`/`alphasort`, `ftw`/`nftw`,
  `glob` errfunc — all raw-word or unbound; a Pirbaba
  fn still cannot be handed to glibc.
- LC6 (struct by value): also `inet_ntoa`,
  `inet_makeaddr`, `inet_lnaof`, `inet_netof`
  (in_addr by value) — not bound; inet_pton/ntop/
  aton/addr/network bound instead.
- LC8 (union/flexible array): also `epoll_data`
  union (ptr/fd/u32/u64 — exposed as one word),
  `sockaddr_storage`, `dirent.d_name` flexible array
  (bound in Step 2 as buffer + name accessor @19),
  `sigval` (sigqueue deferred with sigaction).
- LC9 (extern statics): also `optind`/`optarg`/
  `opterr` (getopt bound and live-tested, but its
  state variables are unreachable), `environ`,
  `tzname`/`daylight`/`timezone`,
  `program_invocation_name`.
- LC10 (std collisions): `mkdir`/`rmdir`/`chdir` are
  now bound (this module imports no std, so the
  extern decls compile and are live-tested); a
  consumer writing `byabohar std; byabohar libc;`
  still collides with std fs names of the same
  spelling. The copy cannot fix that from its side.

## LC14 — Preprocessor consts cap 512, misleading error

Severity: high. Repro (Step 2, CI run 51219619350):
a library module with 777 `sthir` constants fails
every consumer build on Pirbaba 0.13.1:

```
error at vendor/libc/src/lib.prr:1585:1
EN: preprocessor output too large
```

Line 1585 is const #513 in the file. LANGUAGE.md
lists "consts <= 512" among preprocessor caps, but
the diagnostic says "preprocessor output too large"
and names no limit, count, or remedy — the same
misleading-error class as CL52 (1 MiB module cap).
A libc copy naturally has thousands of constants
(upstream has tens of thousands); 512 per segment
forces artificial module splits purely by constant
count. Faced the moment Step 2 breadth landed
(241 -> 777 constants).
The cap is program-wide, not per segment: splitting
into src/libc/*.prr splice modules moved the error
to const #513 in breadth_consts (CI run
51220004107). Workaround: trim constants 777 -> 500
total (Step 1's 241 kept whole; Step 2 keeps core
families — errno/at/DT/W/RLIMIT/AI/NI/EAI/EPOLL/IN/
TIOC/termios-core — and drops the long tail:
obscure errno, SO_*/TCP_*/IP_* tail, termios speeds
and flag tail, MADV/MAP tail, SC_* tail; those are
MISSING until the cap moves). 500 leaves 12 consts
of headroom for consumers. Handle `st` fields lost
`gopon` in the module split (field privacy is
per-file, CL53).
Fix: raise/stream the consts cap, or at minimum
name the limit and count in the diagnostic
("consts 513 > 512 in <file>").

## Step 3 sharpened evidence (existing LC entries)

- LC5 (C callbacks): the pthread slice found the
  bridge that works on 0.13.1 — one library
  trampoline (plain Pirbaba fn, address via the
  `fn_addr` builtin, the same mechanism std
  `thread_entry`/`clone_thread` uses) + heap dispatch
  block [code, env, arg] from
  `kaj_code`/`kaj_poribesh`, called back through
  `thikana_dako2`. Plain fns AND capturing closures
  run on real glibc threads (join retval, closure
  retval, mutex counter, cond sequence, barrier,
  TLS destructor all live-proven in cases). What is
  still missing is any *documented* contract:
  LANGUAGE §5 lists `fn_addr`/`call_ptr` as unsafe
  builtins with no statement that a plain fn's
  address is C-callable (arg register, return
  register, stack alignment, callee-saved regs, env
  convention for non-capturing fns). The copy relies
  on it for every thread; a codegen change could
  break it silently. Fix: document the fn_addr C-ABI
  contract, or provide the extern fn-pointer type +
  address-of-export the LC5 fix already asks for.
  Also faced: `pthread_cancel` is bound, but live
  cancellation was NOT proven — glibc deferred
  cancel force-unwinds (`__forced_unwind`) through
  the thread's frames, and Pirbaba frames carry no
  unwind/cleanup contract (defer/drop across a
  cancelled frame, trap/panic in a thread). Cancel
  state/type/testcancel are live-tested; cancel
  itself is declared-only until the unwind story is
  defined. Same for `pthread_exit`: bound and
  live-proven for retval, but Pirbaba defer/drop in
  the exiting fn does not run.
- LC14 (consts cap): Step 3 needed ~29 PTHREAD_*/
  SCHED_*/SEM_* constants with only 12 `sthir`
  headroom left. Workaround chosen over trimming
  Step 2 constants: all 29 are zero-arg const-fns
  (`PTHREAD_CREATE_DETACHED()`), preserving
  500/512 and the consumer headroom, values
  oracle-diffed. Ergonomic cost is real: parentheses
  at every use site, unusable in const contexts
  (array sizes, other consts), and the API surface
  now has two kinds of "constant" for one upstream
  concept. The cap is now shaping API design, not
  just breadth. Fix unchanged: raise/stream the cap
  or name limit+count in the diagnostic.
- LC1 (varargs): also faced for `sem_open`
  (mode/value only with O_CREAT) — fixed-arity
  declaration, always passed, live-proven named
  semaphore round-trip.
- LC2 (void return): also `pthread_exit`,
  `pthread_testcancel` — declared `-> songkhya`.

## LC15 — No scoped-thread/env-lifetime checking; once/destructor dispatch is a global slot

Severity: medium. Repro (Step 3 design): a capturing
closure handed to `libc_pthread_create_fn` carries
its env as a raw word (`kaj_poribesh`); nothing in
the type of `f: kaj(songkhya) -> songkhya` says the
env must outlive the thread, and there is no
scoped-thread form that joins before scope exit.
Detach a thread running a closure over a stack local
and the env dangles — silently, in safe-looking
code. Separately, `pthread_once` and the
`pthread_key_create` destructor receive no user
block (once: no arg at all), so the fat-fn dispatch
for `libc_pthread_once_fn` /
`libc_pthread_key_create_fn` travels through ONE
global slot each: concurrent registration with
different fns races, and two once objects cannot
hold two different closure inits at once. Raw-word
forms with `fn_addr` of a plain fn avoid the slot
but lose closures.
Expected: a scoped spawn form (join guaranteed
before env death) or Send/Sync-style bounds on fn
values crossing to C; a callback registration form
that carries its env (trampoline allocation owned
by the registration).
Actual: env lifetime is a comment in docs/API.md;
dispatch slots are library globals.
Workaround: join before scope exit (all cases/demo
do); once/key `_fn` forms documented single-slot,
raw forms for distinct plain fns.
Fix: scoped-thread compiler form for extern
callbacks, or first-class callback handles
(code+env pair with owned lifetime) usable wherever
C wants `void (*)(void)` / `void (*)(void *)`.

## LC16 — No constant struct values (PTHREAD_MUTEX_INITIALIZER)

Severity: low. Repro (Step 3):

```pirbaba
sthir PTHREAD_MUTEX_INITIALIZER: pthread_mutex_t = ...;
// no const struct value form; handle is a buffer word
```

Expected: upstream's `PTHREAD_MUTEX_INITIALIZER` /
`PTHREAD_COND_INITIALIZER` / `PTHREAD_ONCE_INIT` as
constant values a consumer can place in static
storage. Actual: handles are malloc'd buffer words;
there is no const struct/byte-array value form and
no extern/static storage form to put one in (LC9
adjacent), so the initializer cannot be a value at
all.
Workaround: `libc_pthread_mutex_initializer_new()`
(and cond/rwlock/spinlock) constructors returning
zeroed handles — byte-identical to the glibc
initializer (upstream `size: [0; N]`), live-proven
locking with no init call; but heap-allocated and
not usable as a static.
Fix: const byte-array/struct values + static storage
for them, or an extern-static form (LC9) that can
name the initializer pattern.

## LC17 — No long double type / FFI spelling (libm *l family)

Severity: medium. Repro (Step 4):

```pirbaba
bahir "C" { kaj sqrtl(x: ???) -> ???; }
// x86_64 long double is x87 80-bit in a 16-byte
// slot, passed/returned on the x87 stack — Pirbaba
// has doshomik32/doshomik64 only, no 80-bit type,
// no FFI spelling, no literal form.
```

Expected: a `doshomik80`-class type (or an opaque
16-byte FFI slot type) so the libm `*l` family
(`sinl`, `sqrtl`, `powl`, `fabsl`, `strtold`, ...)
and `printf %Lf`-adjacent surface can be bound like
the f32/f64 families. Actual: no type exists; the
whole `*l` family is unbindable. Faced writing
Step 4 libm: f64 (124 externs incl. f32 twins and
fenv) bound and bit-proven, `*l` left MISSING in
docs/PARITY.md rather than faked through f64
(which would silently change precision/semantics).
Workaround: none; consumers needing long double
cannot use this copy for it.
Fix: an 80-bit float type with SysV x87 FFI
(arg/return via x87 stack per psABI), literals,
bitcast to/from a 16-byte slot, and classification
helpers — or at minimum an opaque slot type so
values can round-trip through C untouched.

## LC18 — Dependency manifest `link` does not propagate

Severity: medium. Repro (Step 4, CI run 51231149664):

```toml
# pirbaba-libc/pirbaba.toml (library)
link = "-lm"
# examples/consumer/pirbaba.toml: no link flag.
# Consumer build: undefined reference to `sin',
# `feupdateenv', ... (every libm symbol), ld fails.
# Demo/cases/dump with their own link = "-lm" build
# and run fine in the same CI run.
```

Expected: dependency link flags propagate to the
final binary (like Cargo `links`/rustc-link-lib), so
a library that needs `-lm` carries that requirement
with it. Actual: they do not propagate, and
LANGUAGE.md section 9 documents manifest `link`
only for the package being built. Every consumer of
pirbaba-libc must repeat `link = "-lm"` in its own
manifest or the link fails with raw ld undefined-
reference errors naming no Pirbaba-level cause.
Workaround: explicit link flag in every binary
manifest (demo/consumer/cases/dump all carry it);
docs/API.md tells consumers to add it themselves.
Fix: propagate dependency link flags (deduplicated,
ordered after objects) and document it, with a test
that fails when the flag is dropped.

## LC19 — No hexadecimal integer literals

Severity: low. Repro (Step 4, CI run 51230726716):

```pirbaba
kaj M_PI() -> doshomik64 {
  ferot bit_doshomik64(0x400921FB54442D18);
}
// error: syntax error at the 0x literal
```

Expected: `0x...` integer literals (bit patterns,
masks and flag values are naturally hex; LANGUAGE.md
mentions 0x in passing for another context). Actual:
syntax error on 0.13.1 in Banglish source; no hex
literal anywhere in this repo's first three steps
either — every mask/flag was written decimal.
Workaround: decimal bit patterns (M_* const-fns),
with the hex form lost to readers.
Fix: hex (and ideally binary/octal) integer literals
in all three languages, with range checking against
the literal's target type.

Step 4 sharpened evidence: LC5 — the trampoline
bridge now also carries signal handlers (plain and
SA_SIGINFO forms, capturing closure proven live);
the fn_addr C-ABI contract ask from Step 3 now
covers async-signal context too (handler runs with
the signal masked, on an alternate stack under
SA_ONSTACK — both live-proven — but nothing in the
language states what a Pirbaba fn may safely do
there: allocation/locks/panic in a handler are
undefined by silence). LC14 — const-fns grew
29 -> 109 (M_*/FP_*/FE_*/SA_*/SS_*/SI_*/CLD_*/AT_*);
the API now has three kinds of "constant" (sthir,
songkhya const-fn, doshomik64 const-fn) and M_PI()
cannot be used where a compile-time float constant
is required. LC15 — signal handler dispatch is the
same single-global-slot shape as once/destructor:
two signals cannot hold two different closure
handlers at once, and env lifetime vs installation
is unchecked.

## LC20 — songkhya_chhapao traps on i64::MIN

Severity: medium. Repro (Step 4, CI run 51231907272):

```pirbaba
dhoro v: songkhya = libc_f64_bits(libc_sin(0.0 - 0.0));
// v == -9223372036854775808 (sign bit only)
dhoro c: songkhya = songkhya_chhapao(v);
// trap: arithmetic overflow (exit 101)
```

Expected: printing the most negative songkhya works
(it is a valid value; bit patterns reach it routinely
— every negative-zero float). Actual: runtime trap,
presumably negation overflow in the decimal
conversion. Faced in the differential dump printing
sin(-0.0) bits; the whole dump died mid-stream.
Workaround: special-case i64::MIN in the dump's line
printer, emit the literal text.
Fix: unsigned-magnitude conversion in the std
integer printer (and audit the Bangla/Banglish/English
twins plus any songkhya->lekha conversion).

## LC21 — doshomik32_bit on extern f32 result returns f64 bits

Severity: high (silent wrong value). Repro (Step 4,
CI runs 51232376833 / 51232973664):

```pirbaba
dhoro half: doshomik32 = libc_bits_f32(1056964608);
dhoro r: doshomik32 = libc_sinf(half);  // extern sinf
// r == 0.47942555f32 exactly (comparison passes),
// but libc_f32_bits(r) == 4602308177436178244,
// the f64 bit pattern of sin(0.5), not 1056274244.
// Same for cosf/tanf/expf/logf/erff/tgammaf/powf;
// sqrtf/ceilf/floorf/fabsf/j0f read correctly.
// doshomik32_bit(bits_f32(1056274244)) is correct,
// and cast roundtrip f32->f64->f32 then bitcast is
// correct. Literal and runtime inputs both affected.
```

Expected: doshomik32_bit always yields the binary32
pattern of its argument. Actual: when the f32 value
originates in an extern call (some libm names), the
bitcast silently yields the f64 pattern instead —
the value itself is right, only the bit read is
wrong, so equality tests pass while bit tests fail.
Workaround: libc_f32_bits normalizes through a
doshomik64 cast roundtrip before bitcasting.
Fix: bitcast must materialize binary32 regardless of
value provenance; add extern-f32 bitcast tests.

Step 6 sharpened evidence: LC7 — the platform table
now proves `c_char` signedness per target against
the real libc crate (const-assert + qemu execution):
x86_64 signed, **aarch64 unsigned** (both libcs;
`wchar_t` likewise). The `c_char = songkhya8`
collapse is therefore not merely a missing distinct
type: on aarch64 it would be the wrong signedness
for every char crossing the FFI boundary. A true
C-char kind must be target-signed, or the alias must
resolve per target.

## LC22 — No aarch64 full-language backend or FFI (subset only)

Severity: high (blocks the whole platform).
Repro: a pirbaba-libc consumer program (any of
examples/demo, tests/cases) built for ARM64:

```text
pirbaba build --target arm64   # LANGUAGE.md §9
# subset only: fn/let/mut/return/if/else/while,
# i64/bool, calls <= 8 args; asm text output.
# No struct/enum/string/std/unsafe/borrow checking;
# target-subset backends have no FFI (§8d).
```

Expected: the full language + `bahir "C"` FFI on
aarch64 Linux (AAPCS64 thunks, struct/string/std),
producing a runnable aarch64 ELF linked against
glibc/musl, so this library's bindings can execute
there. Actual on 0.13.1: ARM64 is a subset emitting
asm text; a consumer using structs, strings, std,
unsafe or extern declarations cannot be built for
aarch64 at all. Step 6 therefore ships platform
data only, proven by a Rust cross-oracle, and
Pirbaba execution on aarch64 remains impossible.
Workaround: none in-language; data layer +
`libc_platform_detect()`/value accessors so the
divergences are at least known and tested.
Fix: full ARM64 backend (AAPCS64 FFI thunks incl.
float/struct rules, std, unsafe, borrow) emitting
linked ELFs, with the suite run under qemu-aarch64
or on hardware.

## LC23 — No musl/aarch64 compiler binary; cfg has no target_env

Severity: high (blocks musl execution and
compile-time platform selection). Repro:

```pirbaba
#[cfg(target_env = "musl")]
kaj mul() -> songkhya { ferot 0; }
// compile error: unknown cfg key/value.
// LANGUAGE.md §8b keys: target_os
// (linux/windows/macos), target_arch
// (x86_64/arm64/wasm32), target_family,
// debug_assertions, test, feature.
// No target_env (gnu/musl), no aarch64 spelling
// (arm64 only), cfg cannot gate use/mod, and the
// target-subset backend does not preprocess cfg.
```

Expected: (a) released compiler binaries for
x86_64-musl and aarch64 (glibc + musl), so the
toolchain itself runs on Alpine/aarch64 hosts;
(b) `cfg(target_env = "gnu"/"musl")` and an
`aarch64` arch spelling, so a library can select
per-platform constants/layouts at compile time
instead of runtime table lookups. Actual on
0.13.1: the only released binary is x86_64 glibc
(it will not start under musl: no glibc loader),
and cfg cannot distinguish gnu from musl, so
platform selection in pirbaba-libc Step 6 is
runtime-only (`libc_platform_detect()` uname +
loader-path heuristic) even where the values are
compile-time facts. Workaround: runtime platform
table (545 values x 4 platforms, functions not
consts — LC14 budget untouched).
Fix: publish musl + aarch64 compiler builds
(fresh-install gated like the x86_64 one), add
`target_env` + `aarch64` to cfg, preprocess cfg in
subset backends, and allow cfg-gated `use`/`mod`.

## LC24 — No public raw-syscall intrinsic

Severity: medium. Repro: membarrier, io_uring_setup/
enter/register and perf_event_open have no glibc
wrapper symbol (syscall-only in upstream too);
declaring them `bahir "C"` compiles but fails at
link with undefined reference (CI 51273705144).
Pirbaba std uses raw syscalls internally, but no
public syscall builtin is exposed to libraries, so
the only route is declaring glibc's varargs
`syscall()` at fixed 7-arg arity (LC1 shape) and
hardcoding x86_64 syscall numbers (324/425/426/
427/298) in the wrappers — arch-specific numbers
with no cfg to select them (LC23 compounds this).
Expected: a public `syscall(n, ...)` intrinsic
(trilingual) or per-arch SYS_* constants in std.
Workaround shipped in rt.prr as above.

## LC25 — Huge function: bare "syntax error", no cap named

Severity: medium. Repro: tests/cases mul() at
~2,200 lines / 836 checks compiled; adding the
Step 7 block (~255 lines, ~90 locals) inline made
the build fail with `error at main.prr:2381:82 /
EN: syntax error` (CI 51273705144) at an ordinary
statement, naming no limit, count, or remedy.
Extracting the block into its own function
(step7_cases) is the workaround. Expected: if a
per-function locals/statements cap exists, the
diagnostic names the cap, the count, and the
function (same ask as CL52/LC14 cap diagnostics).

## LC26 — No address-of for extern "C" functions

Severity: low. Repro: Step 8 scandir needs the
address of glibc `alphasort`/`versionsort` to pass
as comparators. `fn_addr(alphasort)` on a raw
extern declaration is unproven/undocumented on
0.13.1 (fn_addr is documented for Pirbaba fns;
the trampoline mechanism LC5 relies on it), so
callbacks.prr ships Pirbaba shim fns
(`libc_alphasort_cmp`) that call the extern, and
`libc_alphasort_addr()` returns the shim address.
Same shape would hit any C API taking a libc
function pointer directly (signal(SIG_DFL) aside).
Expected: documented `fn_addr` semantics for
extern imports (address of the PLT/import slot
that C can call), or a link_name/address-of
spelling. Workaround shipped as above; semantics
identical, one extra call layer.
Sharpened LC6: div_t (8 B) return packs into rax
and is now bound via packed-word unpack;
ldiv_t/lldiv_t (16 B, rax:rdx) and ENTRY
by-value argument (rdi:rsi unpack trick in
hsearch) show the boundary precisely — a
two-word struct return type would close it.
Sharpened LC14: const alias layer proves 614
more zero-arg fns compile fine, but they are
functions with parentheses, not constants —
385 sthir names remain C-only partly for this
ergonomic reason, not a cap.

## LC27 — Fn values cap at 3 params

Severity: medium. Repro: Step 8 first push
(CI 51276790135) failed every build with
"closure/async error: bad capture, await outside
async fn, or unsupported closure/async form" at
callbacks.prr — the cause was
`f: kaj(songkhya, songkhya, songkhya, songkhya)`
for nftw's 4-arg callback. LANGUAGE.md states fn
values take 0-3 params; the diagnostic does not
name the param cap (same cap-diagnostic family
as LC14/LC25). C callbacks with 4+ args are
common (nftw, scandir compar is 2, sigaction
3, pthread entry 1). Workaround: nftw closure
form receives (path, sb, typeflag) and drops
ftwbuf; raw form keeps full access. Fix: raise
fn-value arity to at least 6 (matching extern
exports) or name the cap in the diagnostic.

## LC28 — `pirbaba fetch` scan dies on unrelated deep tree

Severity: low. Repro: Step 9 cross-platform CI
(51281923858): after cargo built tools/oracle for
four targets, `pirbaba fetch` in tools/libc-check
failed with "cannot read dependency files: libc
(tree deeper than 8 levels: recursive or stale vendor
copy? remove vendor/ and pirbaba.lock, then fetch
again at tools/oracle/target/aarch64-unknown-linux-musl/release/build/libc/.../fingerprint)".
The deep tree is an unrelated Rust build directory,
not a vendor copy; the diagnostic points at the
wrong cause and the wrong fix. Expected: fetch scans
only the package + declared dependencies, or skips
known build-output dirs (target/). Workaround:
CI deletes tools/oracle/target before fetching
libc-check. Fix: scope the scan to dependency paths
or ignore target/ trees.

## LC29 — No dead-import pruning / no module-subset splice

Severity: medium. Repro: Step 10 own-binary audit.
Any consumer of pirbaba-libc (`byabohar libc;`,
splice of all src/libc/*.prr modules) links imports
for wrappers it never calls: demo, consumer and
libc-check itself all verdict UNSAFE under
libc-check because CRITICAL/HIGH extern imports
(gets/strcpy/system-class symbols bound by unused
wrappers) survive into the binary. CI measures this
every run (own-binary lines in
scripts/check_fixtures.sh: verdict + critical/high
counts + names). Minimal shape: a program that
only calls libc_strlen still imports every extern
referenced by any spliced wrapper/alias body.
There is also no manifest/splice mechanism to
depend on a subset of a package's modules, so
libc-check cannot build against only core+check.
Expected: dead-code/dead-import elimination for
unreferenced functions (or at least unreferenced
extern imports), and/or selective module splice in
the package manifest. Workaround: none legitimate
within our control; documented in docs/CHECK.md,
no allowlist hiding our own imports.
