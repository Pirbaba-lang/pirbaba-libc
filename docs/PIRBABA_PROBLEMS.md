# Pirbaba problems faced building pirbaba-libc

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat; this repo never patches the compiler. All
on released Pirbaba **0.13.1**, Step 1 (LC1-LC11,
Linux x86_64 glibc core) and Step 2 (LC12-LC14 plus
sharpened evidence, breadth). Only limitations
actually faced while writing this copy are logged.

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
