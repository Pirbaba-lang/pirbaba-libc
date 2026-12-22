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
(LC1-LC10) and forwarded to the Pirbaba creator chat.

**Status: Step 1 (package 0.1.0, requires Pirbaba
>= 0.13.1) — Linux x86_64 glibc core only.** 241
constants, 107 real `bahir "C"` glibc bindings (string/
memory, malloc, file/fd IO, pipe/poll, sockets incl.
TCP loopback, clock/time, mmap, signals, errno, env,
stdio FILE*), 136 `libc_*` word wrappers, 20 Banglish +
20 Bangla descriptive aliases, 37 C type aliases,
layout-proven timespec/timeval/iovec/rusage structs,
pollfd/sockaddr_in/in_addr byte-buffer handles.
Demo + consumer + 126 in-binary cases + 131-line
differential oracle vs the real libc crate (=0.2.169)
in CI. This is not full libc parity (upstream ~130k
LOC, dozens of platforms) — see
[docs/PARITY.md](docs/PARITY.md) for the honest
DONE / PARTIAL / MISSING matrix and
[docs/API.md](docs/API.md) for the API reference.

```pirbaba
byabohar io;
byabohar libc;
kaj mul() -> songkhya {
  onirapod {
    dhoro fd: songkhya = libc_open(
      libc_cstr("/tmp/x.txt"), O_RDWR | O_CREAT | O_TRUNC, 420);
    dhoro w: songkhya = libc_write(fd, libc_cstr("pirbaba"), 7);
    dhoro c: songkhya = libc_close(fd);
  }
  ferot 0;
}
```

License: MIT OR Apache-2.0 (see LICENSE-MIT,
LICENSE-APACHE, NOTICE).
