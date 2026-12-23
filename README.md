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
(LC1-LC14) and forwarded to the Pirbaba creator chat.

**Status: Step 2 (package 0.2.0, requires Pirbaba
>= 0.13.1) — Linux x86_64 glibc core + breadth.** 500
constants, 432 real `bahir "C"` glibc bindings
(stat/dir/path, fork/exec/wait, getaddrinfo,
select/epoll/eventfd/timerfd/inotify/signalfd,
ioctl/flock, termios/pty, uname/passwd/group/sysinfo,
rlimit/prctl, sockets incl. TCP + unix loopback,
clock/time, mmap, signals, errno, env, stdio FILE*),
742 `libc_*` word wrappers/helpers/accessors, 40
Banglish + 40 Bangla descriptive aliases, 46 C type
aliases, 38 structs (word-field real structs +
byte-buffer handles at exact C offsets). Demo +
consumer + 513 in-binary cases + 533-line differential
oracle vs the real libc crate (=0.2.169) in CI. This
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
