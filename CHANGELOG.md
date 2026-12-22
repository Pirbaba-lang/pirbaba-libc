# Changelog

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
- Pirbaba problems LC1-LC10 logged in
  docs/PIRBABA_PROBLEMS.md (varargs, void return, memcpy
  builtin collision, repr(C) layout, C callbacks,
  struct-by-value, c_char, unions, extern statics,
  std name collisions).
