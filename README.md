# pirbaba-libc

A clone of [rust-lang/libc](https://github.com/rust-lang/libc)
(raw bindings to platform APIs, upstream
1.0.0-alpha.5 @d858936f) written in
[Pirbaba](https://github.com/Pirbaba-lang/pirbaba-lang).
Independent reimplementation for Pirbaba dogfooding;
API-surface copy with attribution, no Rust source
copied, not affiliated with rust-lang. Every
compiler/std problem hit is logged in
[docs/PIRBABA_PROBLEMS.md](docs/PIRBABA_PROBLEMS.md)
(LC1-LC20) and forwarded to the Pirbaba creator chat.

**Status: Step 4 (package 0.4.0, requires Pirbaba
>= 0.13.1) — Linux x86_64 glibc core + breadth +
pthread/semaphore + libm/fenv + sigaction.**
500 `sthir` constants + 109
const-fns (LC14 cap: Steps 3-4 add zero new `sthir`,
`PTHREAD_CREATE_DETACHED()`/`M_PI()` with
parentheses), 684
real `bahir "C"` glibc bindings (Step 2 surface +
pthread create/join/detach/attr/mutex/cond/rwlock/
barrier/spin/once/key, POSIX semaphores incl. named,
libm f64/f32 + fenv, sigaction family, sched
priorities), 1125 `libc_*` word
wrappers/helpers/accessors, 67 Banglish + 67 Bangla
descriptive aliases, 50 C type aliases, 55 structs
(word-field real structs + byte-buffer handles at
exact C offsets). Thread entry runs a Pirbaba fn
(plain or capturing closure) through a library
trampoline + dispatch block (`libc_pthread_create_fn`);
signal handlers likewise (`libc_sigaction_set_handler_fn`,
plain + SA_SIGINFO forms);
see docs/API.md for the mechanism and its limits.
Demo + consumer + 764 in-binary cases + 774-line
differential oracle vs the real libc crate (=0.2.169)
in CI. This
is not full libc parity (upstream ~130k LOC, dozens of
platforms) — see [docs/PARITY.md](docs/PARITY.md) for
the honest DONE / PARTIAL / MISSING matrix and
[docs/API.md](docs/API.md) for the API reference.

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
    dhoro pid: songkhya = libc_fork();
    jodi pid == 0 {
      dhoro e: songkhya = libc__exit(42);
    }
    dhoro status: songkhya = libc_zeroed(8);
    dhoro wp: songkhya = libc_waitpid(pid, status, 0);
  }
  ferot 0;
}
```

License: MIT OR Apache-2.0 (see LICENSE-MIT,
LICENSE-APACHE, NOTICE).
