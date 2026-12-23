# Changelog

## 0.2.0 — Step 2 (2026-12-23)

Linux x86_64 glibc breadth on released Pirbaba 0.13.1
(all LC1-LC11 workarounds stay; LC fixes are not in a
release yet):

- 500 constants (was 241; trimmed from 777 by the
  LC14 preprocessor consts cap 512 — see below), 432 real `bahir "C"` glibc
  bindings (was 107), 740 `libc_*` wrappers/helpers/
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
