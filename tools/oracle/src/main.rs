// Differential oracle: real libc crate side of the
// pirbaba-libc harness. Prints exactly the lines
// tools/dump (Pirbaba) prints; CI diffs them exact.
use std::ffi::{CStr, CString};
use std::mem::{offset_of, size_of};
use std::ptr;

// glibc functions the libc crate =0.2.169 does not
// bind; declared directly so the oracle still checks
// against real glibc, not a reimplementation.
extern "C" {
    fn inet_addr(cp: *const libc::c_char) -> libc::in_addr_t;
    fn inet_network(cp: *const libc::c_char) -> libc::in_addr_t;
    fn inet_pton(af: libc::c_int, src: *const libc::c_char, dst: *mut libc::c_void) -> libc::c_int;
    fn inet_ntop(af: libc::c_int, src: *const libc::c_void, dst: *mut libc::c_char, size: libc::socklen_t) -> *const libc::c_char;
    fn sigabbrev_np(sig: libc::c_int) -> *const libc::c_char;
}

// Step 3 pthread behaviour helpers (deterministic).
static mut DZ_MUTEX: libc::pthread_mutex_t = libc::PTHREAD_MUTEX_INITIALIZER;
static mut DZ_COUNTER: i64 = 0;
static mut DZ_BARRIER: libc::pthread_barrier_t = unsafe { std::mem::zeroed() };
static mut DZ_SERIAL: i64 = 0;
static mut DZ_ONCE: libc::pthread_once_t = libc::PTHREAD_ONCE_INIT;
static mut DZ_ONCE_COUNT: i64 = 0;
static mut DZ_COND: libc::pthread_cond_t = libc::PTHREAD_COND_INITIALIZER;
static mut DZ_FLAG: i64 = 0;

extern "C" fn dz_ret(arg: *mut libc::c_void) -> *mut libc::c_void {
    (arg as i64 + 42) as *mut libc::c_void
}
extern "C" fn dz_counter(_arg: *mut libc::c_void) -> *mut libc::c_void {
    unsafe {
        for _ in 0..250 {
            libc::pthread_mutex_lock(ptr::addr_of_mut!(DZ_MUTEX));
            DZ_COUNTER += 1;
            libc::pthread_mutex_unlock(ptr::addr_of_mut!(DZ_MUTEX));
        }
    }
    ptr::null_mut()
}
extern "C" fn dz_barrier(_arg: *mut libc::c_void) -> *mut libc::c_void {
    unsafe {
        let rc = libc::pthread_barrier_wait(ptr::addr_of_mut!(DZ_BARRIER));
        if rc == libc::PTHREAD_BARRIER_SERIAL_THREAD {
            libc::pthread_mutex_lock(ptr::addr_of_mut!(DZ_MUTEX));
            DZ_SERIAL += 1;
            libc::pthread_mutex_unlock(ptr::addr_of_mut!(DZ_MUTEX));
            return 1 as *mut libc::c_void;
        }
    }
    ptr::null_mut()
}
extern "C" fn dz_once_bump() {
    unsafe {
        DZ_ONCE_COUNT += 1;
    }
}
extern "C" fn dz_tls(arg: *mut libc::c_void) -> *mut libc::c_void {
    unsafe {
        // arg packs key in high 32 bits, value in low 32.
        let packed = arg as i64;
        let key = (packed >> 32) as libc::pthread_key_t;
        let value = (packed & 0xffffffff) as *mut libc::c_void;
        libc::pthread_setspecific(key, value);
        libc::sched_yield();
        libc::pthread_getspecific(key)
    }
}
extern "C" fn dz_flag_set(_arg: *mut libc::c_void) -> *mut libc::c_void {
    unsafe {
        libc::pthread_mutex_lock(ptr::addr_of_mut!(DZ_MUTEX));
        DZ_FLAG = 1;
        libc::pthread_cond_signal(ptr::addr_of_mut!(DZ_COND));
        libc::pthread_mutex_unlock(ptr::addr_of_mut!(DZ_MUTEX));
    }
    ptr::null_mut()
}

// Step 4: libm/fenv symbols the libc crate does not
// bind on Linux; declared directly against glibc.
extern "C" {
    #[link_name = "sin"] fn libm_sin(x: f64) -> f64;
    #[link_name = "cos"] fn libm_cos(x: f64) -> f64;
    #[link_name = "tan"] fn libm_tan(x: f64) -> f64;
    #[link_name = "asin"] fn libm_asin(x: f64) -> f64;
    #[link_name = "acos"] fn libm_acos(x: f64) -> f64;
    #[link_name = "atan"] fn libm_atan(x: f64) -> f64;
    #[link_name = "sinh"] fn libm_sinh(x: f64) -> f64;
    #[link_name = "cosh"] fn libm_cosh(x: f64) -> f64;
    #[link_name = "tanh"] fn libm_tanh(x: f64) -> f64;
    #[link_name = "asinh"] fn libm_asinh(x: f64) -> f64;
    #[link_name = "acosh"] fn libm_acosh(x: f64) -> f64;
    #[link_name = "atanh"] fn libm_atanh(x: f64) -> f64;
    #[link_name = "exp"] fn libm_exp(x: f64) -> f64;
    #[link_name = "exp2"] fn libm_exp2(x: f64) -> f64;
    #[link_name = "expm1"] fn libm_expm1(x: f64) -> f64;
    #[link_name = "log"] fn libm_log(x: f64) -> f64;
    #[link_name = "log2"] fn libm_log2(x: f64) -> f64;
    #[link_name = "log10"] fn libm_log10(x: f64) -> f64;
    #[link_name = "log1p"] fn libm_log1p(x: f64) -> f64;
    #[link_name = "sqrt"] fn libm_sqrt(x: f64) -> f64;
    #[link_name = "cbrt"] fn libm_cbrt(x: f64) -> f64;
    #[link_name = "ceil"] fn libm_ceil(x: f64) -> f64;
    #[link_name = "floor"] fn libm_floor(x: f64) -> f64;
    #[link_name = "trunc"] fn libm_trunc(x: f64) -> f64;
    #[link_name = "round"] fn libm_round(x: f64) -> f64;
    #[link_name = "rint"] fn libm_rint(x: f64) -> f64;
    #[link_name = "nearbyint"] fn libm_nearbyint(x: f64) -> f64;
    #[link_name = "fabs"] fn libm_fabs(x: f64) -> f64;
    #[link_name = "erf"] fn libm_erf(x: f64) -> f64;
    #[link_name = "erfc"] fn libm_erfc(x: f64) -> f64;
    #[link_name = "tgamma"] fn libm_tgamma(x: f64) -> f64;
    #[link_name = "lgamma"] fn libm_lgamma(x: f64) -> f64;
    #[link_name = "j0"] fn libm_j0(x: f64) -> f64;
    #[link_name = "j1"] fn libm_j1(x: f64) -> f64;
    #[link_name = "y0"] fn libm_y0(x: f64) -> f64;
    #[link_name = "y1"] fn libm_y1(x: f64) -> f64;
    #[link_name = "sinf"] fn libm_sinf(x: f32) -> f32;
    #[link_name = "cosf"] fn libm_cosf(x: f32) -> f32;
    #[link_name = "tanf"] fn libm_tanf(x: f32) -> f32;
    #[link_name = "expf"] fn libm_expf(x: f32) -> f32;
    #[link_name = "logf"] fn libm_logf(x: f32) -> f32;
    #[link_name = "sqrtf"] fn libm_sqrtf(x: f32) -> f32;
    #[link_name = "ceilf"] fn libm_ceilf(x: f32) -> f32;
    #[link_name = "floorf"] fn libm_floorf(x: f32) -> f32;
    #[link_name = "fabsf"] fn libm_fabsf(x: f32) -> f32;
    #[link_name = "erff"] fn libm_erff(x: f32) -> f32;
    #[link_name = "tgammaf"] fn libm_tgammaf(x: f32) -> f32;
    #[link_name = "j0f"] fn libm_j0f(x: f32) -> f32;
    #[link_name = "pow"] fn libm_pow(x: f64, y: f64) -> f64;
    #[link_name = "hypot"] fn libm_hypot(x: f64, y: f64) -> f64;
    #[link_name = "atan2"] fn libm_atan2(y: f64, x: f64) -> f64;
    #[link_name = "fmod"] fn libm_fmod(x: f64, y: f64) -> f64;
    #[link_name = "remainder"] fn libm_remainder(x: f64, y: f64) -> f64;
    #[link_name = "copysign"] fn libm_copysign(x: f64, y: f64) -> f64;
    #[link_name = "nextafter"] fn libm_nextafter(x: f64, y: f64) -> f64;
    #[link_name = "ldexp"] fn libm_ldexp(x: f64, n: libc::c_int) -> f64;
    #[link_name = "jn"] fn libm_jn(n: libc::c_int, x: f64) -> f64;
    #[link_name = "yn"] fn libm_yn(n: libc::c_int, x: f64) -> f64;
    #[link_name = "powf"] fn libm_powf(x: f32, y: f32) -> f32;
    fn fegetround() -> libc::c_int;
    fn fetestexcept(excepts: libc::c_int) -> libc::c_int;
    fn feclearexcept(excepts: libc::c_int) -> libc::c_int;
    fn sigqueue(pid: libc::pid_t, sig: libc::c_int, value: libc::sigval) -> libc::c_int;
    // Step 7: not bound by libc =0.2.169; direct glibc.
    fn __libc_current_sigrtmin() -> libc::c_int;
}
static mut DZ_SIG_COUNT: i64 = 0;
extern "C" fn dz_sig_handler(_sig: libc::c_int) {
    unsafe { DZ_SIG_COUNT += 1; }
}
fn main() {
    unsafe {
        println!("EPERM={}", libc::EPERM);
        println!("ENOENT={}", libc::ENOENT);
        println!("EINTR={}", libc::EINTR);
        println!("EBADF={}", libc::EBADF);
        println!("EAGAIN={}", libc::EAGAIN);
        println!("ENOMEM={}", libc::ENOMEM);
        println!("EACCES={}", libc::EACCES);
        println!("EINVAL={}", libc::EINVAL);
        println!("EPIPE={}", libc::EPIPE);
        println!("ENOSYS={}", libc::ENOSYS);
        println!("EADDRINUSE={}", libc::EADDRINUSE);
        println!("ECONNREFUSED={}", libc::ECONNREFUSED);
        println!("EINPROGRESS={}", libc::EINPROGRESS);
        println!("O_RDONLY={}", libc::O_RDONLY);
        println!("O_WRONLY={}", libc::O_WRONLY);
        println!("O_RDWR={}", libc::O_RDWR);
        println!("O_CREAT={}", libc::O_CREAT);
        println!("O_TRUNC={}", libc::O_TRUNC);
        println!("O_APPEND={}", libc::O_APPEND);
        println!("O_NONBLOCK={}", libc::O_NONBLOCK);
        println!("O_CLOEXEC={}", libc::O_CLOEXEC);
        println!("SEEK_SET={}", libc::SEEK_SET);
        println!("SEEK_CUR={}", libc::SEEK_CUR);
        println!("SEEK_END={}", libc::SEEK_END);
        println!("STDIN_FILENO={}", libc::STDIN_FILENO);
        println!("STDOUT_FILENO={}", libc::STDOUT_FILENO);
        println!("STDERR_FILENO={}", libc::STDERR_FILENO);
        println!("SIGHUP={}", libc::SIGHUP);
        println!("SIGINT={}", libc::SIGINT);
        println!("SIGKILL={}", libc::SIGKILL);
        println!("SIGPIPE={}", libc::SIGPIPE);
        println!("SIGTERM={}", libc::SIGTERM);
        println!("SIGCHLD={}", libc::SIGCHLD);
        println!("SIGUSR1={}", libc::SIGUSR1);
        println!("PROT_READ={}", libc::PROT_READ);
        println!("PROT_WRITE={}", libc::PROT_WRITE);
        println!("PROT_EXEC={}", libc::PROT_EXEC);
        println!("MAP_SHARED={}", libc::MAP_SHARED);
        println!("MAP_PRIVATE={}", libc::MAP_PRIVATE);
        println!("MAP_ANONYMOUS={}", libc::MAP_ANONYMOUS);
        println!("AF_UNIX={}", libc::AF_UNIX);
        println!("AF_INET={}", libc::AF_INET);
        println!("AF_INET6={}", libc::AF_INET6);
        println!("SOCK_STREAM={}", libc::SOCK_STREAM);
        println!("SOCK_DGRAM={}", libc::SOCK_DGRAM);
        println!("IPPROTO_TCP={}", libc::IPPROTO_TCP);
        println!("IPPROTO_UDP={}", libc::IPPROTO_UDP);
        println!("SOL_SOCKET={}", libc::SOL_SOCKET);
        println!("SO_REUSEADDR={}", libc::SO_REUSEADDR);
        println!("POLLIN={}", libc::POLLIN);
        println!("POLLOUT={}", libc::POLLOUT);
        println!("POLLERR={}", libc::POLLERR);
        println!("POLLHUP={}", libc::POLLHUP);
        println!("F_GETFL={}", libc::F_GETFL);
        println!("F_SETFL={}", libc::F_SETFL);
        println!("CLOCK_REALTIME={}", libc::CLOCK_REALTIME);
        println!("CLOCK_MONOTONIC={}", libc::CLOCK_MONOTONIC);
        println!("EXIT_SUCCESS={}", libc::EXIT_SUCCESS);
        println!("EXIT_FAILURE={}", libc::EXIT_FAILURE);
        println!("EOF={}", libc::EOF);
        println!("PATH_MAX={}", libc::PATH_MAX);
        println!("BUFSIZ={}", libc::BUFSIZ);
        println!("RAND_MAX={}", libc::RAND_MAX);
        println!("RUSAGE_SELF={}", libc::RUSAGE_SELF);
        println!("AT_FDCWD={}", libc::AT_FDCWD);
        println!("S_IFREG={}", libc::S_IFREG);
        println!("S_IFDIR={}", libc::S_IFDIR);
        println!("S_IRUSR={}", libc::S_IRUSR);
        println!("SC_PAGESIZE={}", libc::_SC_PAGESIZE);
        println!("MSG_NOSIGNAL={}", libc::MSG_NOSIGNAL);
        println!("INADDR_LOOPBACK={}", libc::INADDR_LOOPBACK);
        println!("size_c_char={}", size_of::<libc::c_char>());
        println!("size_c_schar={}", size_of::<libc::c_schar>());
        println!("size_c_uchar={}", size_of::<libc::c_uchar>());
        println!("size_c_short={}", size_of::<libc::c_short>());
        println!("size_c_ushort={}", size_of::<libc::c_ushort>());
        println!("size_c_int={}", size_of::<libc::c_int>());
        println!("size_c_uint={}", size_of::<libc::c_uint>());
        println!("size_c_long={}", size_of::<libc::c_long>());
        println!("size_c_ulong={}", size_of::<libc::c_ulong>());
        println!("size_c_longlong={}", size_of::<libc::c_longlong>());
        println!("size_c_float={}", size_of::<libc::c_float>());
        println!("size_c_double={}", size_of::<libc::c_double>());
        println!("size_size_t={}", size_of::<libc::size_t>());
        println!("size_ssize_t={}", size_of::<libc::ssize_t>());
        println!("size_off_t={}", size_of::<libc::off_t>());
        println!("size_pid_t={}", size_of::<libc::pid_t>());
        println!("size_mode_t={}", size_of::<libc::mode_t>());
        println!("size_time_t={}", size_of::<libc::time_t>());
        println!("size_socklen_t={}", size_of::<libc::socklen_t>());
        println!("size_timespec={}", size_of::<libc::timespec>());
        println!("size_timeval={}", size_of::<libc::timeval>());
        println!("size_iovec={}", size_of::<libc::iovec>());
        println!("size_rusage={}", size_of::<libc::rusage>());
        println!("size_pollfd={}", size_of::<libc::pollfd>());
        println!("size_sockaddr_in={}", size_of::<libc::sockaddr_in>());
        println!("size_in_addr={}", size_of::<libc::in_addr>());
        println!("offset_timespec_tv_nsec={}", offset_of!(libc::timespec, tv_nsec));
        println!("offset_timeval_tv_usec={}", offset_of!(libc::timeval, tv_usec));
        println!("offset_iovec_iov_len={}", offset_of!(libc::iovec, iov_len));
        println!("offset_rusage_ru_maxrss={}", offset_of!(libc::rusage, ru_maxrss));
        println!("offset_pollfd_events={}", offset_of!(libc::pollfd, events));
        println!("offset_pollfd_revents={}", offset_of!(libc::pollfd, revents));
        println!("offset_sockaddr_in_sin_port={}", offset_of!(libc::sockaddr_in, sin_port));
        println!("offset_sockaddr_in_sin_addr={}", offset_of!(libc::sockaddr_in, sin_addr));
        // deterministic behaviour
        let pirbaba = CString::new("pirbaba").unwrap();
        println!("strlen={}", libc::strlen(pirbaba.as_ptr()));
        let abc = CString::new("abc").unwrap();
        let abd = CString::new("abd").unwrap();
        let cmp = libc::strcmp(abc.as_ptr(), abd.as_ptr());
        println!("strcmp_sign={}", cmp.signum());
        let buf = libc::malloc(64) as *mut libc::c_char;
        let hello = CString::new("hello libc").unwrap();
        libc::strcpy(buf, hello.as_ptr());
        println!("strcpy_len={}", libc::strlen(buf));
        println!("memcmp_eq={}", libc::memcmp(buf as *const _, hello.as_ptr() as *const _, 11));
        let neg = CString::new("-42").unwrap();
        println!("atoi={}", libc::atoi(neg.as_ptr()));
        println!("abs={}", libc::abs(-7));
        println!("htons={}", libc::htons(4660));
        println!("htonl={}", libc::htonl(16909060));
        let missing = CString::new("/nonexistent-pirbaba-libc-xyz").unwrap();
        let bad = libc::open(missing.as_ptr(), libc::O_RDONLY);
        assert_eq!(bad, -1);
        println!("errno_enoent={}", *libc::__errno_location());
        let em = CStr::from_ptr(libc::strerror(libc::EINVAL));
        println!("strerror_einval={}", em.to_string_lossy());
        let path = CString::new("/tmp/pirbaba-libc-dump.txt").unwrap();
        let fd = libc::open(path.as_ptr(), libc::O_RDWR | libc::O_CREAT | libc::O_TRUNC, 0o644);
        let data = CString::new("pirbaba-libc").unwrap();
        libc::write(fd, data.as_ptr() as *const _, 12);
        libc::lseek(fd, 0, libc::SEEK_SET);
        libc::memset(buf as *mut _, 0, 64);
        let r = libc::read(fd, buf as *mut _, 12);
        println!("file_read={}", r);
        println!("file_bytes={}", CStr::from_ptr(buf).to_string_lossy());
        println!("lseek_end={}", libc::lseek(fd, 0, libc::SEEK_END));
        libc::close(fd);
        libc::unlink(path.as_ptr());
        let mut fds = [0 as libc::c_int; 2];
        libc::pipe(fds.as_mut_ptr());
        let ping = CString::new("ping").unwrap();
        libc::write(fds[1], ping.as_ptr() as *const _, 4);
        let mut pfd = libc::pollfd { fd: fds[0], events: libc::POLLIN, revents: 0 };
        let pl = libc::poll(&mut pfd, 1, 1000);
        println!("poll_ready={}", pl);
        println!("poll_revents_pollin={}", if pfd.revents & libc::POLLIN == libc::POLLIN { 1 } else { 0 });
        libc::memset(buf as *mut _, 0, 64);
        libc::read(fds[0], buf as *mut _, 4);
        println!("pipe_bytes={}", CStr::from_ptr(buf).to_string_lossy());
        libc::close(fds[0]);
        libc::close(fds[1]);
        let mut ts: libc::timespec = std::mem::zeroed();
        let ck = libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts);
        let shape = if ck == 0 && ts.tv_sec > 0 && ts.tv_nsec >= 0 && ts.tv_nsec < 1_000_000_000 { 1 } else { 0 };
        println!("clock_shape={}", shape);
        let page = libc::mmap(ptr::null_mut(), 4096, libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0) as *mut u8;
        *page = 90;
        println!("mmap_byte={}", *page);
        libc::munmap(page as *mut _, 4096);
        let mut sv = [0 as libc::c_int; 2];
        libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM, 0, sv.as_mut_ptr());
        let sock = CString::new("sock").unwrap();
        libc::send(sv[0], sock.as_ptr() as *const _, 4, 0);
        libc::memset(buf as *mut _, 0, 64);
        libc::recv(sv[1], buf as *mut _, 4, 0);
        println!("socketpair_bytes={}", CStr::from_ptr(buf).to_string_lossy());
        libc::close(sv[0]);
        libc::close(sv[1]);
        let name = CString::new("PIRBABA_LIBC_TEST").unwrap();
        let val = CString::new("step1").unwrap();
        libc::setenv(name.as_ptr(), val.as_ptr(), 1);
        println!("getenv={}", CStr::from_ptr(libc::getenv(name.as_ptr())).to_string_lossy());
        libc::unsetenv(name.as_ptr());
        println!("sysconf_pagesize={}", libc::sysconf(libc::_SC_PAGESIZE));
        println!("getpid_shape={}", if libc::getpid() > 0 { 1 } else { 0 });
        println!("kill_self={}", libc::kill(libc::getpid(), 0));
        let mut sum: i64 = 0;
        for i in 0..8 {
            *buf.add(i) = (i + 1) as libc::c_char;
        }
        for i in 0..8 {
            sum += *buf.add(i) as i64;
        }
        println!("malloc_sum={}", sum);
        let cz = libc::calloc(4, 4) as *mut u8;
        println!("calloc_zero={}", *cz.add(15));
        let tty = libc::isatty(libc::STDIN_FILENO);
        println!("isatty_shape={}", if tty == 0 || tty == 1 { 1 } else { 0 });
        libc::free(buf as *mut _);
        libc::free(cz as *mut _);
        // ---- Step 2 differential lines ----
        println!("AT_SYMLINK_NOFOLLOW={}", libc::AT_SYMLINK_NOFOLLOW);
        println!("AT_REMOVEDIR={}", libc::AT_REMOVEDIR);
        println!("AT_EMPTY_PATH={}", libc::AT_EMPTY_PATH);
        println!("DT_UNKNOWN={}", libc::DT_UNKNOWN);
        println!("DT_FIFO={}", libc::DT_FIFO);
        println!("DT_CHR={}", libc::DT_CHR);
        println!("DT_DIR={}", libc::DT_DIR);
        println!("DT_BLK={}", libc::DT_BLK);
        println!("DT_REG={}", libc::DT_REG);
        println!("DT_LNK={}", libc::DT_LNK);
        println!("DT_SOCK={}", libc::DT_SOCK);
        println!("S_ISUID={}", libc::S_ISUID);
        println!("S_ISGID={}", libc::S_ISGID);
        println!("S_ISVTX={}", libc::S_ISVTX);
        println!("STATX_BASIC_STATS={}", libc::STATX_BASIC_STATS);
        println!("RENAME_NOREPLACE={}", libc::RENAME_NOREPLACE);
        println!("O_PATH={}", libc::O_PATH);
        println!("O_TMPFILE={}", libc::O_TMPFILE);
        println!("WEXITED={}", libc::WEXITED);
        println!("WCONTINUED={}", libc::WCONTINUED);
        println!("WNOWAIT={}", libc::WNOWAIT);
        println!("P_ALL={}", libc::P_ALL);
        println!("P_PID={}", libc::P_PID);
        println!("P_PGID={}", libc::P_PGID);
        println!("PRIO_PROCESS={}", libc::PRIO_PROCESS);
        println!("PRIO_PGRP={}", libc::PRIO_PGRP);
        println!("PRIO_USER={}", libc::PRIO_USER);
        println!("RLIMIT_CPU={}", libc::RLIMIT_CPU);
        println!("RLIMIT_STACK={}", libc::RLIMIT_STACK);
        println!("RLIMIT_NOFILE={}", libc::RLIMIT_NOFILE);
        println!("RLIMIT_AS={}", libc::RLIMIT_AS);
        println!("ITIMER_REAL={}", libc::ITIMER_REAL);
        println!("ITIMER_PROF={}", libc::ITIMER_PROF);
        println!("TIMER_ABSTIME={}", libc::TIMER_ABSTIME);
        println!("SIG_BLOCK={}", libc::SIG_BLOCK);
        println!("SIG_UNBLOCK={}", libc::SIG_UNBLOCK);
        println!("SIG_SETMASK={}", libc::SIG_SETMASK);
        println!("SA_NOCLDSTOP={}", libc::SA_NOCLDSTOP);
        println!("SA_SIGINFO={}", libc::SA_SIGINFO);
        println!("SA_RESTART={}", libc::SA_RESTART);
        println!("PR_SET_NAME={}", libc::PR_SET_NAME);
        println!("PR_GET_NAME={}", libc::PR_GET_NAME);
        println!("AI_PASSIVE={}", libc::AI_PASSIVE);
        println!("AI_CANONNAME={}", libc::AI_CANONNAME);
        println!("AI_NUMERICHOST={}", libc::AI_NUMERICHOST);
        println!("AI_V4MAPPED={}", libc::AI_V4MAPPED);
        println!("AI_ALL={}", libc::AI_ALL);
        println!("AI_ADDRCONFIG={}", libc::AI_ADDRCONFIG);
        println!("AI_NUMERICSERV={}", libc::AI_NUMERICSERV);
        println!("NI_NUMERICHOST={}", libc::NI_NUMERICHOST);
        println!("NI_NUMERICSERV={}", libc::NI_NUMERICSERV);
        println!("NI_NOFQDN={}", libc::NI_NOFQDN);
        println!("NI_NAMEREQD={}", libc::NI_NAMEREQD);
        println!("NI_DGRAM={}", libc::NI_DGRAM);
        println!("NI_MAXHOST={}", libc::NI_MAXHOST);
        println!("NI_MAXSERV={}", 32); // glibc value; crate =0.2.169 lacks NI_MAXSERV
        println!("EAI_BADFLAGS={}", libc::EAI_BADFLAGS);
        println!("EAI_NONAME={}", libc::EAI_NONAME);
        println!("EAI_AGAIN={}", libc::EAI_AGAIN);
        println!("EAI_FAIL={}", libc::EAI_FAIL);
        println!("EAI_FAMILY={}", libc::EAI_FAMILY);
        println!("EAI_SOCKTYPE={}", libc::EAI_SOCKTYPE);
        println!("EAI_SERVICE={}", libc::EAI_SERVICE);
        println!("EAI_MEMORY={}", libc::EAI_MEMORY);
        println!("EAI_SYSTEM={}", libc::EAI_SYSTEM);
        println!("EAI_OVERFLOW={}", libc::EAI_OVERFLOW);
        println!("EPOLLIN={}", libc::EPOLLIN);
        println!("EPOLLPRI={}", libc::EPOLLPRI);
        println!("EPOLLOUT={}", libc::EPOLLOUT);
        println!("EPOLLERR={}", libc::EPOLLERR);
        println!("EPOLLHUP={}", libc::EPOLLHUP);
        println!("EPOLLRDHUP={}", libc::EPOLLRDHUP);
        println!("EPOLLONESHOT={}", libc::EPOLLONESHOT);
        println!("EPOLLET={}", libc::EPOLLET);
        println!("EPOLL_CTL_ADD={}", libc::EPOLL_CTL_ADD);
        println!("EPOLL_CTL_DEL={}", libc::EPOLL_CTL_DEL);
        println!("EPOLL_CTL_MOD={}", libc::EPOLL_CTL_MOD);
        println!("EPOLL_CLOEXEC={}", libc::EPOLL_CLOEXEC);
        println!("EFD_SEMAPHORE={}", libc::EFD_SEMAPHORE);
        println!("EFD_CLOEXEC={}", libc::EFD_CLOEXEC);
        println!("EFD_NONBLOCK={}", libc::EFD_NONBLOCK);
        println!("TFD_CLOEXEC={}", libc::TFD_CLOEXEC);
        println!("TFD_NONBLOCK={}", libc::TFD_NONBLOCK);
        println!("TFD_TIMER_ABSTIME={}", libc::TFD_TIMER_ABSTIME);
        println!("SFD_CLOEXEC={}", libc::SFD_CLOEXEC);
        println!("SFD_NONBLOCK={}", libc::SFD_NONBLOCK);
        println!("IN_ACCESS={}", libc::IN_ACCESS);
        println!("IN_MODIFY={}", libc::IN_MODIFY);
        println!("IN_ATTRIB={}", libc::IN_ATTRIB);
        println!("IN_CLOSE_WRITE={}", libc::IN_CLOSE_WRITE);
        println!("IN_OPEN={}", libc::IN_OPEN);
        println!("IN_MOVED_FROM={}", libc::IN_MOVED_FROM);
        println!("IN_CREATE={}", libc::IN_CREATE);
        println!("IN_DELETE={}", libc::IN_DELETE);
        println!("IN_ISDIR={}", libc::IN_ISDIR);
        println!("IN_ONESHOT={}", libc::IN_ONESHOT);
        println!("IN_NONBLOCK={}", libc::IN_NONBLOCK);
        println!("IN_CLOEXEC={}", libc::IN_CLOEXEC);
        println!("TIOCGWINSZ={}", libc::TIOCGWINSZ);
        println!("TIOCSWINSZ={}", libc::TIOCSWINSZ);
        println!("FIONREAD={}", libc::FIONREAD);
        println!("FIONBIO={}", libc::FIONBIO);
        println!("LOCK_SH={}", libc::LOCK_SH);
        println!("LOCK_EX={}", libc::LOCK_EX);
        println!("LOCK_UN={}", libc::LOCK_UN);
        println!("LOCK_NB={}", libc::LOCK_NB);
        println!("F_RDLCK={}", libc::F_RDLCK);
        println!("F_WRLCK={}", libc::F_WRLCK);
        println!("F_UNLCK={}", libc::F_UNLCK);
        println!("F_DUPFD_CLOEXEC={}", libc::F_DUPFD_CLOEXEC);
        println!("TCSANOW={}", libc::TCSANOW);
        println!("TCSADRAIN={}", libc::TCSADRAIN);
        println!("TCSAFLUSH={}", libc::TCSAFLUSH);
        println!("VINTR={}", libc::VINTR);
        println!("VEOF={}", libc::VEOF);
        println!("VMIN={}", libc::VMIN);
        println!("ICANON={}", libc::ICANON);
        println!("ECHO={}", libc::ECHO);
        println!("ISIG={}", libc::ISIG);
        println!("IXON={}", libc::IXON);
        println!("ICRNL={}", libc::ICRNL);
        println!("OPOST={}", libc::OPOST);
        println!("ONLCR={}", libc::ONLCR);
        println!("CS8={}", libc::CS8);
        println!("CREAD={}", libc::CREAD);
        println!("PARENB={}", libc::PARENB);
        println!("HUPCL={}", libc::HUPCL);
        println!("CLOCAL={}", libc::CLOCAL);
        println!("B9600={}", libc::B9600);
        println!("B115200={}", libc::B115200);
        println!("MAP_HUGETLB={}", libc::MAP_HUGETLB);
        println!("MREMAP_MAYMOVE={}", libc::MREMAP_MAYMOVE);
        println!("MS_SYNC={}", libc::MS_SYNC);
        println!("MCL_CURRENT={}", libc::MCL_CURRENT);
        println!("MADV_NORMAL={}", libc::MADV_NORMAL);
        println!("MADV_DONTNEED={}", libc::MADV_DONTNEED);
        println!("POSIX_FADV_NORMAL={}", libc::POSIX_FADV_NORMAL);
        println!("POSIX_FADV_WILLNEED={}", libc::POSIX_FADV_WILLNEED);
        println!("FALLOC_FL_KEEP_SIZE={}", libc::FALLOC_FL_KEEP_SIZE);
        println!("FALLOC_FL_PUNCH_HOLE={}", libc::FALLOC_FL_PUNCH_HOLE);
        println!("SPLICE_F_NONBLOCK={}", libc::SPLICE_F_NONBLOCK);
        println!("GRND_NONBLOCK={}", libc::GRND_NONBLOCK);
        println!("GRND_RANDOM={}", libc::GRND_RANDOM);
        println!("MFD_CLOEXEC={}", libc::MFD_CLOEXEC);
        println!("AT_PAGESZ={}", libc::AT_PAGESZ);
        println!("FD_SETSIZE={}", libc::FD_SETSIZE);
        println!("REG_EXTENDED={}", libc::REG_EXTENDED);
        println!("REG_ICASE={}", libc::REG_ICASE);
        println!("REG_NOMATCH={}", libc::REG_NOMATCH);
        println!("FNM_PATHNAME={}", libc::FNM_PATHNAME);
        println!("FNM_NOMATCH={}", libc::FNM_NOMATCH);
        println!("LC_CTYPE={}", libc::LC_CTYPE);
        println!("LC_ALL={}", libc::LC_ALL);
        println!("CODESET={}", libc::CODESET);
        println!("SOL_TCP={}", libc::SOL_TCP);
        println!("TCP_NODELAY={}", libc::TCP_NODELAY);
        println!("TCP_KEEPIDLE={}", libc::TCP_KEEPIDLE);
        println!("IP_TTL={}", libc::IP_TTL);
        println!("IPV6_V6ONLY={}", libc::IPV6_V6ONLY);
        println!("SO_REUSEPORT={}", libc::SO_REUSEPORT);
        println!("SO_PASSCRED={}", libc::SO_PASSCRED);
        println!("SO_PEERCRED={}", libc::SO_PEERCRED);
        println!("SO_ACCEPTCONN={}", libc::SO_ACCEPTCONN);
        println!("ETXTBSY={}", libc::ETXTBSY);
        println!("EDOM={}", libc::EDOM);
        println!("EDEADLK={}", libc::EDEADLK);
        println!("ENOLCK={}", libc::ENOLCK);
        println!("EBADMSG={}", libc::EBADMSG);
        println!("EOVERFLOW={}", libc::EOVERFLOW);
        println!("EILSEQ={}", libc::EILSEQ);
        println!("ESHUTDOWN={}", libc::ESHUTDOWN);
        println!("EHOSTDOWN={}", libc::EHOSTDOWN);
        println!("ESTALE={}", libc::ESTALE);
        println!("EDQUOT={}", libc::EDQUOT);
        println!("ECANCELED={}", libc::ECANCELED);
        println!("EOWNERDEAD={}", libc::EOWNERDEAD);
        println!("size_stat={}", size_of::<libc::stat>());
        println!("size_statx={}", size_of::<libc::statx>());
        println!("size_dirent={}", size_of::<libc::dirent>());
        println!("size_addrinfo={}", size_of::<libc::addrinfo>());
        println!("size_epoll_event={}", size_of::<libc::epoll_event>());
        println!("size_fd_set={}", size_of::<libc::fd_set>());
        println!("size_rlimit={}", size_of::<libc::rlimit>());
        println!("size_utsname={}", size_of::<libc::utsname>());
        println!("size_winsize={}", size_of::<libc::winsize>());
        println!("size_termios={}", size_of::<libc::termios>());
        println!("size_passwd={}", size_of::<libc::passwd>());
        println!("size_group={}", size_of::<libc::group>());
        println!("size_sysinfo={}", size_of::<libc::sysinfo>());
        println!("size_hostent={}", size_of::<libc::hostent>());
        println!("size_flock={}", size_of::<libc::flock>());
        println!("size_sigset_t={}", size_of::<libc::sigset_t>());
        println!("size_siginfo_t={}", size_of::<libc::siginfo_t>());
        println!("size_sockaddr_un={}", size_of::<libc::sockaddr_un>());
        println!("size_sockaddr_storage={}", size_of::<libc::sockaddr_storage>());
        println!("size_sockaddr_in6={}", size_of::<libc::sockaddr_in6>());
        println!("size_in6_addr={}", size_of::<libc::in6_addr>());
        println!("size_linger={}", size_of::<libc::linger>());
        println!("size_msghdr={}", size_of::<libc::msghdr>());
        println!("size_statvfs={}", size_of::<libc::statvfs>());
        println!("size_tm={}", size_of::<libc::tm>());
        println!("size_regex_t={}", size_of::<libc::regex_t>());
        println!("size_ifaddrs={}", size_of::<libc::ifaddrs>());
        println!("size_inotify_event={}", size_of::<libc::inotify_event>());
        println!("size_itimerspec={}", size_of::<libc::itimerspec>());
        println!("size_itimerval={}", size_of::<libc::itimerval>());
        println!("size_tms={}", size_of::<libc::tms>());
        println!("offset_stat_st_dev={}", offset_of!(libc::stat, st_dev));
        println!("offset_stat_st_ino={}", offset_of!(libc::stat, st_ino));
        println!("offset_stat_st_nlink={}", offset_of!(libc::stat, st_nlink));
        println!("offset_stat_st_mode={}", offset_of!(libc::stat, st_mode));
        println!("offset_stat_st_uid={}", offset_of!(libc::stat, st_uid));
        println!("offset_stat_st_gid={}", offset_of!(libc::stat, st_gid));
        println!("offset_stat_st_rdev={}", offset_of!(libc::stat, st_rdev));
        println!("offset_stat_st_size={}", offset_of!(libc::stat, st_size));
        println!("offset_stat_st_blksize={}", offset_of!(libc::stat, st_blksize));
        println!("offset_stat_st_blocks={}", offset_of!(libc::stat, st_blocks));
        println!("offset_stat_st_atime={}", offset_of!(libc::stat, st_atime));
        println!("offset_stat_st_mtime={}", offset_of!(libc::stat, st_mtime));
        println!("offset_stat_st_ctime={}", offset_of!(libc::stat, st_ctime));
        println!("offset_statx_stx_mask={}", offset_of!(libc::statx, stx_mask));
        println!("offset_statx_stx_blksize={}", offset_of!(libc::statx, stx_blksize));
        println!("offset_statx_stx_attributes={}", offset_of!(libc::statx, stx_attributes));
        println!("offset_statx_stx_nlink={}", offset_of!(libc::statx, stx_nlink));
        println!("offset_statx_stx_uid={}", offset_of!(libc::statx, stx_uid));
        println!("offset_statx_stx_gid={}", offset_of!(libc::statx, stx_gid));
        println!("offset_statx_stx_mode={}", offset_of!(libc::statx, stx_mode));
        println!("offset_statx_stx_ino={}", offset_of!(libc::statx, stx_ino));
        println!("offset_statx_stx_size={}", offset_of!(libc::statx, stx_size));
        println!("offset_statx_stx_blocks={}", offset_of!(libc::statx, stx_blocks));
        println!("offset_statx_stx_atime={}", offset_of!(libc::statx, stx_atime));
        println!("offset_statx_stx_btime={}", offset_of!(libc::statx, stx_btime));
        println!("offset_statx_stx_ctime={}", offset_of!(libc::statx, stx_ctime));
        println!("offset_statx_stx_mtime={}", offset_of!(libc::statx, stx_mtime));
        println!("offset_dirent_d_ino={}", offset_of!(libc::dirent, d_ino));
        println!("offset_dirent_d_off={}", offset_of!(libc::dirent, d_off));
        println!("offset_dirent_d_reclen={}", offset_of!(libc::dirent, d_reclen));
        println!("offset_dirent_d_type={}", offset_of!(libc::dirent, d_type));
        println!("offset_dirent_d_name={}", offset_of!(libc::dirent, d_name));
        println!("offset_addrinfo_ai_flags={}", offset_of!(libc::addrinfo, ai_flags));
        println!("offset_addrinfo_ai_family={}", offset_of!(libc::addrinfo, ai_family));
        println!("offset_addrinfo_ai_socktype={}", offset_of!(libc::addrinfo, ai_socktype));
        println!("offset_addrinfo_ai_protocol={}", offset_of!(libc::addrinfo, ai_protocol));
        println!("offset_addrinfo_ai_addrlen={}", offset_of!(libc::addrinfo, ai_addrlen));
        println!("offset_addrinfo_ai_addr={}", offset_of!(libc::addrinfo, ai_addr));
        println!("offset_addrinfo_ai_canonname={}", offset_of!(libc::addrinfo, ai_canonname));
        println!("offset_addrinfo_ai_next={}", offset_of!(libc::addrinfo, ai_next));
        println!("offset_epoll_event_events={}", offset_of!(libc::epoll_event, events));
        println!("offset_rlimit_rlim_cur={}", offset_of!(libc::rlimit, rlim_cur));
        println!("offset_rlimit_rlim_max={}", offset_of!(libc::rlimit, rlim_max));
        println!("offset_utsname_sysname={}", offset_of!(libc::utsname, sysname));
        println!("offset_utsname_nodename={}", offset_of!(libc::utsname, nodename));
        println!("offset_utsname_release={}", offset_of!(libc::utsname, release));
        println!("offset_utsname_version={}", offset_of!(libc::utsname, version));
        println!("offset_utsname_machine={}", offset_of!(libc::utsname, machine));
        println!("offset_utsname_domainname={}", offset_of!(libc::utsname, domainname));
        println!("offset_winsize_ws_row={}", offset_of!(libc::winsize, ws_row));
        println!("offset_winsize_ws_col={}", offset_of!(libc::winsize, ws_col));
        println!("offset_winsize_ws_xpixel={}", offset_of!(libc::winsize, ws_xpixel));
        println!("offset_winsize_ws_ypixel={}", offset_of!(libc::winsize, ws_ypixel));
        println!("offset_termios_c_iflag={}", offset_of!(libc::termios, c_iflag));
        println!("offset_termios_c_oflag={}", offset_of!(libc::termios, c_oflag));
        println!("offset_termios_c_cflag={}", offset_of!(libc::termios, c_cflag));
        println!("offset_termios_c_lflag={}", offset_of!(libc::termios, c_lflag));
        println!("offset_termios_c_line={}", offset_of!(libc::termios, c_line));
        println!("offset_termios_c_cc={}", offset_of!(libc::termios, c_cc));
        println!("offset_termios_c_ispeed={}", offset_of!(libc::termios, c_ispeed));
        println!("offset_termios_c_ospeed={}", offset_of!(libc::termios, c_ospeed));
        println!("offset_passwd_pw_name={}", offset_of!(libc::passwd, pw_name));
        println!("offset_passwd_pw_passwd={}", offset_of!(libc::passwd, pw_passwd));
        println!("offset_passwd_pw_uid={}", offset_of!(libc::passwd, pw_uid));
        println!("offset_passwd_pw_gid={}", offset_of!(libc::passwd, pw_gid));
        println!("offset_passwd_pw_gecos={}", offset_of!(libc::passwd, pw_gecos));
        println!("offset_passwd_pw_dir={}", offset_of!(libc::passwd, pw_dir));
        println!("offset_passwd_pw_shell={}", offset_of!(libc::passwd, pw_shell));
        println!("offset_group_gr_name={}", offset_of!(libc::group, gr_name));
        println!("offset_group_gr_passwd={}", offset_of!(libc::group, gr_passwd));
        println!("offset_group_gr_gid={}", offset_of!(libc::group, gr_gid));
        println!("offset_group_gr_mem={}", offset_of!(libc::group, gr_mem));
        println!("offset_sysinfo_uptime={}", offset_of!(libc::sysinfo, uptime));
        println!("offset_sysinfo_totalram={}", offset_of!(libc::sysinfo, totalram));
        println!("offset_sysinfo_freeram={}", offset_of!(libc::sysinfo, freeram));
        println!("offset_sysinfo_procs={}", offset_of!(libc::sysinfo, procs));
        println!("offset_sysinfo_mem_unit={}", offset_of!(libc::sysinfo, mem_unit));
        println!("offset_hostent_h_name={}", offset_of!(libc::hostent, h_name));
        println!("offset_hostent_h_aliases={}", offset_of!(libc::hostent, h_aliases));
        println!("offset_hostent_h_addrtype={}", offset_of!(libc::hostent, h_addrtype));
        println!("offset_hostent_h_length={}", offset_of!(libc::hostent, h_length));
        println!("offset_hostent_h_addr_list={}", offset_of!(libc::hostent, h_addr_list));
        println!("offset_flock_l_type={}", offset_of!(libc::flock, l_type));
        println!("offset_flock_l_whence={}", offset_of!(libc::flock, l_whence));
        println!("offset_flock_l_start={}", offset_of!(libc::flock, l_start));
        println!("offset_flock_l_len={}", offset_of!(libc::flock, l_len));
        println!("offset_flock_l_pid={}", offset_of!(libc::flock, l_pid));
        println!("offset_sockaddr_un_sun_family={}", offset_of!(libc::sockaddr_un, sun_family));
        println!("offset_sockaddr_un_sun_path={}", offset_of!(libc::sockaddr_un, sun_path));
        println!("offset_sockaddr_in6_sin6_family={}", offset_of!(libc::sockaddr_in6, sin6_family));
        println!("offset_sockaddr_in6_sin6_port={}", offset_of!(libc::sockaddr_in6, sin6_port));
        println!("offset_sockaddr_in6_sin6_flowinfo={}", offset_of!(libc::sockaddr_in6, sin6_flowinfo));
        println!("offset_sockaddr_in6_sin6_addr={}", offset_of!(libc::sockaddr_in6, sin6_addr));
        println!("offset_sockaddr_in6_sin6_scope_id={}", offset_of!(libc::sockaddr_in6, sin6_scope_id));
        println!("offset_linger_l_onoff={}", offset_of!(libc::linger, l_onoff));
        println!("offset_linger_l_linger={}", offset_of!(libc::linger, l_linger));
        println!("offset_msghdr_msg_name={}", offset_of!(libc::msghdr, msg_name));
        println!("offset_msghdr_msg_namelen={}", offset_of!(libc::msghdr, msg_namelen));
        println!("offset_msghdr_msg_iov={}", offset_of!(libc::msghdr, msg_iov));
        println!("offset_msghdr_msg_iovlen={}", offset_of!(libc::msghdr, msg_iovlen));
        println!("offset_msghdr_msg_control={}", offset_of!(libc::msghdr, msg_control));
        println!("offset_msghdr_msg_controllen={}", offset_of!(libc::msghdr, msg_controllen));
        println!("offset_msghdr_msg_flags={}", offset_of!(libc::msghdr, msg_flags));
        println!("offset_statvfs_f_bsize={}", offset_of!(libc::statvfs, f_bsize));
        println!("offset_statvfs_f_frsize={}", offset_of!(libc::statvfs, f_frsize));
        println!("offset_statvfs_f_blocks={}", offset_of!(libc::statvfs, f_blocks));
        println!("offset_statvfs_f_bfree={}", offset_of!(libc::statvfs, f_bfree));
        println!("offset_statvfs_f_bavail={}", offset_of!(libc::statvfs, f_bavail));
        println!("offset_statvfs_f_files={}", offset_of!(libc::statvfs, f_files));
        println!("offset_statvfs_f_ffree={}", offset_of!(libc::statvfs, f_ffree));
        println!("offset_statvfs_f_favail={}", offset_of!(libc::statvfs, f_favail));
        println!("offset_statvfs_f_fsid={}", offset_of!(libc::statvfs, f_fsid));
        println!("offset_statvfs_f_flag={}", offset_of!(libc::statvfs, f_flag));
        println!("offset_statvfs_f_namemax={}", offset_of!(libc::statvfs, f_namemax));
        println!("offset_tm_tm_sec={}", offset_of!(libc::tm, tm_sec));
        println!("offset_tm_tm_min={}", offset_of!(libc::tm, tm_min));
        println!("offset_tm_tm_hour={}", offset_of!(libc::tm, tm_hour));
        println!("offset_tm_tm_mday={}", offset_of!(libc::tm, tm_mday));
        println!("offset_tm_tm_mon={}", offset_of!(libc::tm, tm_mon));
        println!("offset_tm_tm_year={}", offset_of!(libc::tm, tm_year));
        println!("offset_tm_tm_wday={}", offset_of!(libc::tm, tm_wday));
        println!("offset_tm_tm_yday={}", offset_of!(libc::tm, tm_yday));
        println!("offset_tm_tm_isdst={}", offset_of!(libc::tm, tm_isdst));
        println!("offset_tm_tm_gmtoff={}", offset_of!(libc::tm, tm_gmtoff));
        println!("offset_tm_tm_zone={}", offset_of!(libc::tm, tm_zone));
        println!("offset_tms_tms_utime={}", offset_of!(libc::tms, tms_utime));
        println!("offset_tms_tms_stime={}", offset_of!(libc::tms, tms_stime));
        println!("offset_tms_tms_cutime={}", offset_of!(libc::tms, tms_cutime));
        println!("offset_tms_tms_cstime={}", offset_of!(libc::tms, tms_cstime));
        println!("offset_itimerspec_it_interval={}", offset_of!(libc::itimerspec, it_interval));
        println!("offset_itimerspec_it_value={}", offset_of!(libc::itimerspec, it_value));
        println!("offset_siginfo_t_si_signo={}", offset_of!(libc::siginfo_t, si_signo));
        println!("offset_siginfo_t_si_errno={}", offset_of!(libc::siginfo_t, si_errno));
        println!("offset_siginfo_t_si_code={}", offset_of!(libc::siginfo_t, si_code));
        println!("offset_inotify_event_wd={}", offset_of!(libc::inotify_event, wd));
        println!("offset_inotify_event_mask={}", offset_of!(libc::inotify_event, mask));
        println!("offset_inotify_event_cookie={}", offset_of!(libc::inotify_event, cookie));
        println!("offset_inotify_event_len={}", offset_of!(libc::inotify_event, len));
        println!("offset_inotify_event_name={}", size_of::<libc::inotify_event>());
        println!("offset_epoll_event_data={}", offset_of!(libc::epoll_event, u64));
        println!("offset_ifaddrs_ifa_next={}", offset_of!(libc::ifaddrs, ifa_next));
        println!("offset_ifaddrs_ifa_name={}", offset_of!(libc::ifaddrs, ifa_name));
        println!("offset_ifaddrs_ifa_flags={}", offset_of!(libc::ifaddrs, ifa_flags));
        println!("offset_ifaddrs_ifa_addr={}", offset_of!(libc::ifaddrs, ifa_addr));
        println!("offset_ifaddrs_ifa_netmask={}", offset_of!(libc::ifaddrs, ifa_netmask));
        println!("offset_ifaddrs_ifa_ifu={}", offset_of!(libc::ifaddrs, ifa_ifu));
        println!("offset_ifaddrs_ifa_data={}", offset_of!(libc::ifaddrs, ifa_data));
        // Step 2 deterministic behaviour
        println!("s_isreg={}", if (0o100644 & libc::S_IFMT) == libc::S_IFREG { 1 } else { 0 });
        println!("s_isdir={}", if (0o40755 & libc::S_IFMT) == libc::S_IFDIR { 1 } else { 0 });
        println!("s_islnk={}", if (0o120777 & libc::S_IFMT) == libc::S_IFLNK { 1 } else { 0 });
        println!("s_isfifo={}", if (0o10644 & libc::S_IFMT) == libc::S_IFIFO { 1 } else { 0 });
        println!("wifexited_42={}", if libc::WIFEXITED(10752) { 1 } else { 0 });
        println!("wexitstatus_42={}", libc::WEXITSTATUS(10752));
        println!("wifsignaled_9={}", if libc::WIFSIGNALED(9) { 1 } else { 0 });
        println!("wtermsig_9={}", libc::WTERMSIG(9));
        println!("wifstopped={}", if libc::WIFSTOPPED(4991) { 1 } else { 0 });
        println!("wstopsig={}", libc::WSTOPSIG(4991));
        println!("wifcontinued={}", if libc::WIFCONTINUED(65535) { 1 } else { 0 });
        println!("major_8_1={}", libc::major(libc::makedev(8, 1)));
        println!("minor_8_1={}", libc::minor(libc::makedev(8, 1)));
        println!("makedev_8_1={}", libc::makedev(8, 1));
        let loopback_s = CString::new("127.0.0.1").unwrap();
        println!("inet_addr_loopback={}", inet_addr(loopback_s.as_ptr()));
        let net_s = CString::new("192.168.0.0").unwrap();
        println!("inet_network={}", inet_network(net_s.as_ptr()));
        let mut ip: libc::in_addr = std::mem::zeroed();
        let ip_s = CString::new("192.168.0.1").unwrap();
        inet_pton(libc::AF_INET, ip_s.as_ptr(), &mut ip as *mut _ as *mut _);
        let mut text = [0 as libc::c_char; 64];
        inet_ntop(libc::AF_INET, &ip as *const _ as *const _, text.as_mut_ptr(), 64);
        println!("inet_pton_ntop={}", CStr::from_ptr(text.as_ptr()).to_string_lossy());
        println!("gai_strerror_noname={}", CStr::from_ptr(libc::gai_strerror(libc::EAI_NONAME)).to_string_lossy());
        let pid = libc::fork();
        if pid == 0 {
            libc::_exit(42);
        }
        let mut status: libc::c_int = 0;
        libc::waitpid(pid, &mut status, 0);
        println!("fork_wait_exit={}", libc::WEXITSTATUS(status));
        let mut dir_tmpl = CString::new("/tmp/pirbaba-libc-dump-dir-XXXXXX").unwrap().into_bytes_with_nul();
        let dir_ptr = libc::mkdtemp(dir_tmpl.as_mut_ptr() as *mut libc::c_char);
        let dir = CStr::from_ptr(dir_ptr).to_string_lossy().into_owned();
        let a_path = CString::new(format!("{}/a.txt", dir)).unwrap();
        let fd = libc::open(a_path.as_ptr(), libc::O_RDWR | libc::O_CREAT | libc::O_TRUNC, 0o644);
        let data = CString::new("hello-stat").unwrap();
        libc::write(fd, data.as_ptr() as *const _, 10);
        let mut st: libc::stat = std::mem::zeroed();
        libc::stat(a_path.as_ptr(), &mut st);
        println!("stat_file_size={}", st.st_size);
        println!("stat_file_isreg={}", if (st.st_mode & libc::S_IFMT) == libc::S_IFREG { 1 } else { 0 });
        let dir_c = CString::new(dir.clone()).unwrap();
        let dp = libc::opendir(dir_c.as_ptr());
        let mut count = 0;
        let mut has_a = 0;
        loop {
            let ent = libc::readdir(dp);
            if ent.is_null() { break; }
            count += 1;
            let name = CStr::from_ptr((*ent).d_name.as_ptr()).to_string_lossy();
            if name == "a.txt" { has_a = 1; }
        }
        println!("readdir_count={}", count);
        println!("readdir_has_a={}", has_a);
        libc::closedir(dp);
        libc::close(fd);
        libc::unlink(a_path.as_ptr());
        libc::rmdir(dir_c.as_ptr());
        let mut hints: libc::addrinfo = std::mem::zeroed();
        hints.ai_family = libc::AF_INET;
        hints.ai_socktype = libc::SOCK_STREAM;
        hints.ai_flags = libc::AI_NUMERICHOST;
        let mut res: *mut libc::addrinfo = ptr::null_mut();
        let svc = CString::new("80").unwrap();
        libc::getaddrinfo(loopback_s.as_ptr(), svc.as_ptr(), &hints, &mut res);
        println!("getaddrinfo_family={}", (*res).ai_family);
        let sin = (*res).ai_addr as *const libc::sockaddr_in;
        println!("getaddrinfo_port={}", u16::from_be((*sin).sin_port));
        println!("getaddrinfo_addr={}", u32::from_be((*sin).sin_addr.s_addr));
        libc::freeaddrinfo(res);
        let mut fds = [0 as libc::c_int; 2];
        libc::pipe(fds.as_mut_ptr());
        let five = CString::new("12345").unwrap();
        libc::write(fds[1], five.as_ptr() as *const _, 5);
        let mut avail: libc::c_int = 0;
        libc::ioctl(fds[0], libc::FIONREAD, &mut avail);
        println!("ioctl_fionread={}", avail);
        let mut fdset: libc::fd_set = std::mem::zeroed();
        libc::FD_ZERO(&mut fdset);
        libc::FD_SET(fds[0], &mut fdset);
        let mut tv = libc::timeval { tv_sec: 1, tv_usec: 0 };
        println!("select_ready={}", libc::select(fds[0] + 1, &mut fdset, ptr::null_mut(), ptr::null_mut(), &mut tv));
        let ep = libc::epoll_create1(libc::EPOLL_CLOEXEC);
        let mut ev = libc::epoll_event { events: libc::EPOLLIN as u32, u64: 4242 };
        libc::epoll_ctl(ep, libc::EPOLL_CTL_ADD, fds[0], &mut ev);
        let mut evbuf = libc::epoll_event { events: 0, u64: 0 };
        println!("epoll_ready={}", libc::epoll_wait(ep, &mut evbuf, 1, 1000));
        println!("epoll_data={}", { let d = evbuf.u64; d });
        libc::close(ep);
        let mut ws: libc::winsize = std::mem::zeroed();
        libc::ioctl(fds[0], libc::TIOCGWINSZ, &mut ws);
        println!("ioctl_winsz_pipe_errno={}", *libc::__errno_location());
        libc::close(fds[0]);
        libc::close(fds[1]);
        let mut un: libc::utsname = std::mem::zeroed();
        libc::uname(&mut un);
        println!("uname_sysname={}", CStr::from_ptr(un.sysname.as_ptr()).to_string_lossy());
        let mut rl: libc::rlimit = std::mem::zeroed();
        libc::getrlimit(libc::RLIMIT_NOFILE, &mut rl);
        println!("getrlimit_nofile_shape={}", if rl.rlim_cur > 0 { 1 } else { 0 });
        let pw = libc::getpwuid(0);
        println!("getpwuid_root_name={}", CStr::from_ptr((*pw).pw_name).to_string_lossy());
        println!("getpwuid_root_uid={}", (*pw).pw_uid);
        let pat = CString::new("*.txt").unwrap();
        let fname = CString::new("a.txt").unwrap();
        println!("fnmatch={}", libc::fnmatch(pat.as_ptr(), fname.as_ptr(), 0));
        let mut re: libc::regex_t = std::mem::zeroed();
        let repat = CString::new("^pir(baba)+$").unwrap();
        libc::regcomp(&mut re, repat.as_ptr(), libc::REG_EXTENDED);
        let restr = CString::new("pirbaba").unwrap();
        println!("regexec={}", libc::regexec(&re, restr.as_ptr(), 0, ptr::null_mut(), 0));
        println!("regex_nsub={}", *(&re as *const _ as *const u8).add(48).cast::<usize>()); // glibc __re_nsub @48; crate field is private
        libc::regfree(&mut re);
        let mut tm: libc::tm = std::mem::zeroed();
        tm.tm_year = 126;
        tm.tm_mon = 11;
        tm.tm_mday = 23;
        let mut datebuf = [0 as libc::c_char; 64];
        let fmt = CString::new("%Y-%m-%d").unwrap();
        libc::strftime(datebuf.as_mut_ptr(), 64, fmt.as_ptr(), &tm);
        println!("strftime_text={}", CStr::from_ptr(datebuf.as_ptr()).to_string_lossy());
        let epoch: libc::time_t = 0;
        let mut tm2: libc::tm = std::mem::zeroed();
        libc::gmtime_r(&epoch, &mut tm2);
        println!("gmtime_year={}", tm2.tm_year);
        println!("difftime={}", libc::difftime(100, 40) as i64);
        libc::srand(42);
        let r1 = libc::rand();
        libc::srand(42);
        println!("rand_reseed_shape={}", if libc::rand() == r1 { 1 } else { 0 });
        println!("getauxval_pagesz={}", libc::getauxval(libc::AT_PAGESZ));
        let mut si: libc::sysinfo = std::mem::zeroed();
        libc::sysinfo(&mut si);
        println!("sysinfo_totalram_shape={}", if si.totalram > 0 { 1 } else { 0 });
        let efd = libc::eventfd(0, libc::EFD_NONBLOCK | libc::EFD_CLOEXEC);
        let seven: u64 = 7;
        libc::write(efd, &seven as *const _ as *const _, 8);
        let mut eval: u64 = 0;
        libc::read(efd, &mut eval as *mut _ as *mut _, 8);
        println!("eventfd_value={}", eval);
        libc::close(efd);
        let tmp_s = CString::new("/tmp/../tmp").unwrap();
        let mut realbuf = [0 as libc::c_char; 4096];
        libc::realpath(tmp_s.as_ptr(), realbuf.as_mut_ptr());
        println!("realpath_tmp={}", CStr::from_ptr(realbuf.as_ptr()).to_string_lossy());
        println!("sigabbrev_term={}", CStr::from_ptr(sigabbrev_np(libc::SIGTERM)).to_string_lossy());
        let mut errbuf = [0 as libc::c_char; 128];
        libc::strerror_r(libc::EINVAL, errbuf.as_mut_ptr(), 128);
        println!("strerror_r_einval={}", CStr::from_ptr(errbuf.as_ptr()).to_string_lossy());
        // ---- Step 3: pthread constants, sizes, behaviour ----
        println!("PTHREAD_CREATE_JOINABLE={}", libc::PTHREAD_CREATE_JOINABLE);
        println!("PTHREAD_CREATE_DETACHED={}", libc::PTHREAD_CREATE_DETACHED);
        println!("PTHREAD_MUTEX_NORMAL={}", libc::PTHREAD_MUTEX_NORMAL);
        println!("PTHREAD_MUTEX_RECURSIVE={}", libc::PTHREAD_MUTEX_RECURSIVE);
        println!("PTHREAD_MUTEX_ERRORCHECK={}", libc::PTHREAD_MUTEX_ERRORCHECK);
        println!("PTHREAD_MUTEX_DEFAULT={}", libc::PTHREAD_MUTEX_DEFAULT);
        println!("PTHREAD_MUTEX_STALLED={}", libc::PTHREAD_MUTEX_STALLED);
        println!("PTHREAD_MUTEX_ROBUST={}", libc::PTHREAD_MUTEX_ROBUST);
        println!("PTHREAD_PRIO_NONE={}", libc::PTHREAD_PRIO_NONE);
        println!("PTHREAD_PRIO_INHERIT={}", libc::PTHREAD_PRIO_INHERIT);
        println!("PTHREAD_PRIO_PROTECT={}", libc::PTHREAD_PRIO_PROTECT);
        println!("PTHREAD_PROCESS_PRIVATE={}", libc::PTHREAD_PROCESS_PRIVATE);
        println!("PTHREAD_PROCESS_SHARED={}", libc::PTHREAD_PROCESS_SHARED);
        // libc =0.2.169 does not bind PTHREAD_CANCEL_* /
        // PTHREAD_SCOPE_* / PTHREAD_CANCELED; glibc ABI
        // values stated directly (cases prove the
        // semantics live via setcancelstate/attr scope).
        println!("PTHREAD_CANCEL_ENABLE={}", 0);
        println!("PTHREAD_CANCEL_DISABLE={}", 1);
        println!("PTHREAD_CANCEL_DEFERRED={}", 0);
        println!("PTHREAD_CANCEL_ASYNCHRONOUS={}", 1);
        println!("PTHREAD_INHERIT_SCHED={}", libc::PTHREAD_INHERIT_SCHED);
        println!("PTHREAD_EXPLICIT_SCHED={}", libc::PTHREAD_EXPLICIT_SCHED);
        println!("PTHREAD_SCOPE_SYSTEM={}", 0);
        println!("PTHREAD_SCOPE_PROCESS={}", 1);
        println!("SCHED_OTHER={}", libc::SCHED_OTHER);
        println!("SCHED_FIFO={}", libc::SCHED_FIFO);
        println!("SCHED_RR={}", libc::SCHED_RR);
        println!("SCHED_BATCH={}", libc::SCHED_BATCH);
        println!("SCHED_IDLE={}", libc::SCHED_IDLE);
        println!("PTHREAD_BARRIER_SERIAL_THREAD={}", libc::PTHREAD_BARRIER_SERIAL_THREAD);
        println!("PTHREAD_CANCELED={}", -1);
        println!("SEM_FAILED={}", libc::SEM_FAILED as i64);
        println!("sizeof_pthread_attr_t={}", size_of::<libc::pthread_attr_t>());
        println!("sizeof_pthread_mutex_t={}", size_of::<libc::pthread_mutex_t>());
        println!("sizeof_pthread_mutexattr_t={}", size_of::<libc::pthread_mutexattr_t>());
        println!("sizeof_pthread_cond_t={}", size_of::<libc::pthread_cond_t>());
        println!("sizeof_pthread_condattr_t={}", size_of::<libc::pthread_condattr_t>());
        println!("sizeof_pthread_rwlock_t={}", size_of::<libc::pthread_rwlock_t>());
        println!("sizeof_pthread_rwlockattr_t={}", size_of::<libc::pthread_rwlockattr_t>());
        println!("sizeof_pthread_barrier_t={}", size_of::<libc::pthread_barrier_t>());
        println!("sizeof_pthread_barrierattr_t={}", size_of::<libc::pthread_barrierattr_t>());
        println!("sizeof_pthread_spinlock_t={}", size_of::<libc::pthread_spinlock_t>());
        println!("sizeof_pthread_once_t={}", size_of::<libc::pthread_once_t>());
        println!("sizeof_sem_t={}", size_of::<libc::sem_t>());
        println!("sizeof_sched_param={}", size_of::<libc::sched_param>());
        let mut tid: libc::pthread_t = 0;
        let mut retval: *mut libc::c_void = ptr::null_mut();
        libc::pthread_create(&mut tid, ptr::null(), dz_ret, 100 as *mut libc::c_void);
        libc::pthread_join(tid, &mut retval);
        println!("pthread_join_retval={}", retval as i64);
        let mut tids: [libc::pthread_t; 4] = [0; 4];
        for t in tids.iter_mut() {
            libc::pthread_create(t, ptr::null(), dz_counter, ptr::null_mut());
        }
        for t in tids.iter() {
            libc::pthread_join(*t, ptr::null_mut());
        }
        println!("pthread_mutex_counter={}", DZ_COUNTER);
        libc::pthread_mutex_lock(ptr::addr_of_mut!(DZ_MUTEX));
        println!("mutex_trylock_busy={}", libc::pthread_mutex_trylock(ptr::addr_of_mut!(DZ_MUTEX)));
        let past = libc::timespec { tv_sec: 1, tv_nsec: 0 };
        println!("mutex_timedlock_timeout={}", libc::pthread_mutex_timedlock(ptr::addr_of_mut!(DZ_MUTEX), &past));
        libc::pthread_mutex_unlock(ptr::addr_of_mut!(DZ_MUTEX));
        let mut mattr: libc::pthread_mutexattr_t = std::mem::zeroed();
        libc::pthread_mutexattr_init(&mut mattr);
        libc::pthread_mutexattr_settype(&mut mattr, libc::PTHREAD_MUTEX_ERRORCHECK);
        let mut emutex: libc::pthread_mutex_t = std::mem::zeroed();
        libc::pthread_mutex_init(&mut emutex, &mattr);
        libc::pthread_mutex_lock(&mut emutex);
        println!("mutex_errorcheck_relock={}", libc::pthread_mutex_lock(&mut emutex));
        libc::pthread_mutex_unlock(&mut emutex);
        libc::pthread_mutex_lock(ptr::addr_of_mut!(DZ_MUTEX));
        println!("cond_timedwait_timeout={}", libc::pthread_cond_timedwait(ptr::addr_of_mut!(DZ_COND), ptr::addr_of_mut!(DZ_MUTEX), &past));
        libc::pthread_mutex_unlock(ptr::addr_of_mut!(DZ_MUTEX));
        libc::pthread_barrier_init(ptr::addr_of_mut!(DZ_BARRIER), ptr::null(), 4);
        for t in tids.iter_mut() {
            libc::pthread_create(t, ptr::null(), dz_barrier, ptr::null_mut());
        }
        for t in tids.iter() {
            libc::pthread_join(*t, ptr::null_mut());
        }
        println!("pthread_barrier_serial={}", DZ_SERIAL);
        libc::pthread_once(ptr::addr_of_mut!(DZ_ONCE), dz_once_bump);
        libc::pthread_once(ptr::addr_of_mut!(DZ_ONCE), dz_once_bump);
        println!("pthread_once_count={}", DZ_ONCE_COUNT);
        let mut key: libc::pthread_key_t = 0;
        libc::pthread_key_create(&mut key, None);
        let pack1 = (((key as i64) << 32) | 111) as *mut libc::c_void;
        let pack2 = (((key as i64) << 32) | 222) as *mut libc::c_void;
        libc::pthread_create(&mut tids[0], ptr::null(), dz_tls, pack1);
        libc::pthread_create(&mut tids[1], ptr::null(), dz_tls, pack2);
        libc::pthread_join(tids[0], &mut retval);
        let tls_v1 = retval as i64;
        libc::pthread_join(tids[1], &mut retval);
        println!("pthread_tls_sum={}", tls_v1 + retval as i64);
        let mut sem: libc::sem_t = std::mem::zeroed();
        libc::sem_init(&mut sem, libc::PTHREAD_PROCESS_PRIVATE, 0);
        libc::sem_post(&mut sem);
        libc::sem_post(&mut sem);
        let mut sval: libc::c_int = 0;
        libc::sem_getvalue(&mut sem, &mut sval);
        println!("sem_value={}", sval);
        libc::sem_wait(&mut sem);
        libc::sem_wait(&mut sem);
        libc::sem_trywait(&mut sem);
        println!("sem_trywait_errno={}", *libc::__errno_location());
        let mut spin: libc::pthread_spinlock_t = 0;
        libc::pthread_spin_init(&mut spin, libc::PTHREAD_PROCESS_PRIVATE);
        libc::pthread_spin_lock(&mut spin);
        println!("spin_trylock_busy={}", libc::pthread_spin_trylock(&mut spin));
        libc::pthread_spin_unlock(&mut spin);
        let mut rwlock: libc::pthread_rwlock_t = libc::PTHREAD_RWLOCK_INITIALIZER;
        libc::pthread_rwlock_rdlock(&mut rwlock);
        println!("rwlock_trywrlock_busy={}", libc::pthread_rwlock_trywrlock(&mut rwlock));
        libc::pthread_rwlock_unlock(&mut rwlock);
        println!("sched_fifo_max={}", libc::sched_get_priority_max(libc::SCHED_FIFO));
        println!("pthread_equal_self={}", libc::pthread_equal(libc::pthread_self(), libc::pthread_self()));
        let mut dattr: libc::pthread_attr_t = std::mem::zeroed();
        libc::pthread_attr_init(&mut dattr);
        libc::pthread_attr_setdetachstate(&mut dattr, libc::PTHREAD_CREATE_DETACHED);
        libc::pthread_create(&mut tid, &dattr, dz_flag_set, ptr::null_mut());
        libc::pthread_mutex_lock(ptr::addr_of_mut!(DZ_MUTEX));
        while DZ_FLAG == 0 {
            libc::pthread_cond_wait(ptr::addr_of_mut!(DZ_COND), ptr::addr_of_mut!(DZ_MUTEX));
        }
        libc::pthread_mutex_unlock(ptr::addr_of_mut!(DZ_MUTEX));
        println!("detach_flag={}", DZ_FLAG);
        // ---- Step 4: libm + sigaction ----
        println!("M_E_bits={}", std::f64::consts::E.to_bits() as i64);
        println!("M_LOG2E_bits={}", std::f64::consts::LOG2_E.to_bits() as i64);
        println!("M_LOG10E_bits={}", std::f64::consts::LOG10_E.to_bits() as i64);
        println!("M_LN2_bits={}", std::f64::consts::LN_2.to_bits() as i64);
        println!("M_LN10_bits={}", std::f64::consts::LN_10.to_bits() as i64);
        println!("M_PI_bits={}", std::f64::consts::PI.to_bits() as i64);
        println!("M_PI_2_bits={}", std::f64::consts::FRAC_PI_2.to_bits() as i64);
        println!("M_PI_4_bits={}", std::f64::consts::FRAC_PI_4.to_bits() as i64);
        println!("M_1_PI_bits={}", std::f64::consts::FRAC_1_PI.to_bits() as i64);
        println!("M_2_PI_bits={}", std::f64::consts::FRAC_2_PI.to_bits() as i64);
        println!("M_2_SQRTPI_bits={}", std::f64::consts::FRAC_2_SQRT_PI.to_bits() as i64);
        println!("M_SQRT2_bits={}", std::f64::consts::SQRT_2.to_bits() as i64);
        println!("M_SQRT1_2_bits={}", std::f64::consts::FRAC_1_SQRT_2.to_bits() as i64);
        println!("HUGE_VAL_bits={}", f64::INFINITY.to_bits() as i64);
        println!("INFINITY_bits={}", f64::INFINITY.to_bits() as i64);
        println!("NAN_bits={}", f64::NAN.to_bits() as i64);
        // FP_*/FE_*/MATH_* are not bound by libc =0.2.169;
        // glibc x86_64 ABI values stated directly.
        println!("FP_NAN={}", 0);
        println!("FP_INFINITE={}", 1);
        println!("FP_ZERO={}", 2);
        println!("FP_SUBNORMAL={}", 3);
        println!("FP_NORMAL={}", 4);
        println!("MATH_ERRNO={}", 1);
        println!("MATH_ERREXCEPT={}", 2);
        println!("FE_INVALID={}", 1);
        println!("FE_DENORMAL={}", 2);
        println!("FE_DIVBYZERO={}", 4);
        println!("FE_OVERFLOW={}", 8);
        println!("FE_UNDERFLOW={}", 16);
        println!("FE_INEXACT={}", 32);
        println!("FE_ALL_EXCEPT={}", 63);
        println!("FE_TONEAREST={}", 0);
        println!("FE_DOWNWARD={}", 1024);
        println!("FE_UPWARD={}", 2048);
        println!("FE_TOWARDZERO={}", 3072);
        println!("FE_DFL_ENV={}", -1);
        println!("SA_NODEFER={}", libc::SA_NODEFER);
        println!("SA_RESETHAND={}", libc::SA_RESETHAND);
        println!("SA_RESTORER={}", 67108864);
        println!("SS_ONSTACK={}", libc::SS_ONSTACK);
        println!("SS_DISABLE={}", libc::SS_DISABLE);
        println!("SS_AUTODISARM={}", -2147483648i64);
        println!("SI_USER={}", 0);
        println!("SI_KERNEL={}", 128);
        println!("SI_QUEUE={}", -1);
        println!("SI_TIMER={}", -2);
        println!("SI_MESGQ={}", -3);
        println!("SI_ASYNCIO={}", -4);
        println!("SI_SIGIO={}", -5);
        println!("SI_TKILL={}", -6);
        println!("CLD_EXITED={}", libc::CLD_EXITED);
        println!("CLD_KILLED={}", libc::CLD_KILLED);
        println!("CLD_DUMPED={}", libc::CLD_DUMPED);
        println!("CLD_TRAPPED={}", libc::CLD_TRAPPED);
        println!("CLD_STOPPED={}", libc::CLD_STOPPED);
        println!("CLD_CONTINUED={}", libc::CLD_CONTINUED);
        println!("RTLD_DL_SYMENT={}", 1);
        println!("RTLD_DL_LINKMAP={}", 2);
        println!("AT_NULL={}", libc::AT_NULL);
        println!("AT_IGNORE={}", libc::AT_IGNORE);
        println!("AT_EXECFD={}", libc::AT_EXECFD);
        println!("AT_PHDR={}", libc::AT_PHDR);
        println!("AT_PHENT={}", libc::AT_PHENT);
        println!("AT_PHNUM={}", libc::AT_PHNUM);
        println!("AT_BASE={}", libc::AT_BASE);
        println!("AT_FLAGS={}", libc::AT_FLAGS);
        println!("AT_ENTRY={}", libc::AT_ENTRY);
        println!("AT_NOTELF={}", libc::AT_NOTELF);
        println!("AT_UID={}", libc::AT_UID);
        println!("AT_EUID={}", libc::AT_EUID);
        println!("AT_GID={}", libc::AT_GID);
        println!("AT_EGID={}", libc::AT_EGID);
        println!("AT_PLATFORM={}", libc::AT_PLATFORM);
        println!("AT_HWCAP={}", libc::AT_HWCAP);
        println!("AT_CLKTCK={}", libc::AT_CLKTCK);
        println!("AT_FPUCW={}", 18);
        println!("AT_SECURE={}", libc::AT_SECURE);
        println!("AT_BASE_PLATFORM={}", libc::AT_BASE_PLATFORM);
        println!("AT_HWCAP2={}", libc::AT_HWCAP2);
        println!("AT_SYSINFO={}", 32);
        println!("AT_SYSINFO_EHDR={}", libc::AT_SYSINFO_EHDR);
        // fenv_t is not bound by libc =0.2.169; glibc
        // x86_64 size stated directly (32 B).
        println!("sizeof_fenv_t={}", 32);
        println!("sizeof_sigaction={}", size_of::<libc::sigaction>());
        println!("sizeof_stack_t={}", size_of::<libc::stack_t>());
        println!("sizeof_Dl_info={}", size_of::<libc::Dl_info>());
        println!("offsetof_sigaction_sa_handler={}", offset_of!(libc::sigaction, sa_sigaction));
        println!("offsetof_sigaction_sa_mask={}", offset_of!(libc::sigaction, sa_mask));
        println!("offsetof_sigaction_sa_flags={}", offset_of!(libc::sigaction, sa_flags));
        println!("offsetof_sigaction_sa_restorer={}", offset_of!(libc::sigaction, sa_restorer));
        println!("offsetof_stack_t_ss_sp={}", offset_of!(libc::stack_t, ss_sp));
        println!("offsetof_stack_t_ss_flags={}", offset_of!(libc::stack_t, ss_flags));
        println!("offsetof_stack_t_ss_size={}", offset_of!(libc::stack_t, ss_size));
        println!("offsetof_Dl_info_dli_fname={}", offset_of!(libc::Dl_info, dli_fname));
        println!("offsetof_Dl_info_dli_fbase={}", offset_of!(libc::Dl_info, dli_fbase));
        println!("offsetof_Dl_info_dli_sname={}", offset_of!(libc::Dl_info, dli_sname));
        println!("offsetof_Dl_info_dli_saddr={}", offset_of!(libc::Dl_info, dli_saddr));
        println!("offsetof_siginfo_si_value={}", 24);
        println!("offsetof_siginfo_si_addr={}", 16);
        println!("sin_0p5_bits={}", libm_sin(0.5).to_bits() as i64);
        println!("cos_0p5_bits={}", libm_cos(0.5).to_bits() as i64);
        println!("tan_0p5_bits={}", libm_tan(0.5).to_bits() as i64);
        println!("asin_0p5_bits={}", libm_asin(0.5).to_bits() as i64);
        println!("acos_0p5_bits={}", libm_acos(0.5).to_bits() as i64);
        println!("atan_0p5_bits={}", libm_atan(0.5).to_bits() as i64);
        println!("sinh_0p5_bits={}", libm_sinh(0.5).to_bits() as i64);
        println!("cosh_0p5_bits={}", libm_cosh(0.5).to_bits() as i64);
        println!("tanh_0p5_bits={}", libm_tanh(0.5).to_bits() as i64);
        println!("asinh_0p5_bits={}", libm_asinh(0.5).to_bits() as i64);
        println!("acosh_0p5_bits={}", libm_acosh(0.5).to_bits() as i64);
        println!("atanh_0p5_bits={}", libm_atanh(0.5).to_bits() as i64);
        println!("exp_0p5_bits={}", libm_exp(0.5).to_bits() as i64);
        println!("exp2_0p5_bits={}", libm_exp2(0.5).to_bits() as i64);
        println!("expm1_0p5_bits={}", libm_expm1(0.5).to_bits() as i64);
        println!("log_0p5_bits={}", libm_log(0.5).to_bits() as i64);
        println!("log2_0p5_bits={}", libm_log2(0.5).to_bits() as i64);
        println!("log10_0p5_bits={}", libm_log10(0.5).to_bits() as i64);
        println!("log1p_0p5_bits={}", libm_log1p(0.5).to_bits() as i64);
        println!("sqrt_0p5_bits={}", libm_sqrt(0.5).to_bits() as i64);
        println!("cbrt_0p5_bits={}", libm_cbrt(0.5).to_bits() as i64);
        println!("ceil_0p5_bits={}", libm_ceil(0.5).to_bits() as i64);
        println!("floor_0p5_bits={}", libm_floor(0.5).to_bits() as i64);
        println!("trunc_0p5_bits={}", libm_trunc(0.5).to_bits() as i64);
        println!("round_0p5_bits={}", libm_round(0.5).to_bits() as i64);
        println!("rint_0p5_bits={}", libm_rint(0.5).to_bits() as i64);
        println!("nearbyint_0p5_bits={}", libm_nearbyint(0.5).to_bits() as i64);
        println!("fabs_0p5_bits={}", libm_fabs(0.5).to_bits() as i64);
        println!("erf_0p5_bits={}", libm_erf(0.5).to_bits() as i64);
        println!("erfc_0p5_bits={}", libm_erfc(0.5).to_bits() as i64);
        println!("tgamma_0p5_bits={}", libm_tgamma(0.5).to_bits() as i64);
        println!("lgamma_0p5_bits={}", libm_lgamma(0.5).to_bits() as i64);
        println!("j0_0p5_bits={}", libm_j0(0.5).to_bits() as i64);
        println!("j1_0p5_bits={}", libm_j1(0.5).to_bits() as i64);
        println!("y0_0p5_bits={}", libm_y0(0.5).to_bits() as i64);
        println!("y1_0p5_bits={}", libm_y1(0.5).to_bits() as i64);
        println!("sinf_0p5_bits={}", libm_sinf(0.5).to_bits() as i32);
        println!("cosf_0p5_bits={}", libm_cosf(0.5).to_bits() as i32);
        println!("tanf_0p5_bits={}", libm_tanf(0.5).to_bits() as i32);
        println!("expf_0p5_bits={}", libm_expf(0.5).to_bits() as i32);
        println!("logf_0p5_bits={}", libm_logf(0.5).to_bits() as i32);
        println!("sqrtf_0p5_bits={}", libm_sqrtf(0.5).to_bits() as i32);
        println!("ceilf_0p5_bits={}", libm_ceilf(0.5).to_bits() as i32);
        println!("floorf_0p5_bits={}", libm_floorf(0.5).to_bits() as i32);
        println!("fabsf_0p5_bits={}", libm_fabsf(0.5).to_bits() as i32);
        println!("erff_0p5_bits={}", libm_erff(0.5).to_bits() as i32);
        println!("tgammaf_0p5_bits={}", libm_tgammaf(0.5).to_bits() as i32);
        println!("j0f_0p5_bits={}", libm_j0f(0.5).to_bits() as i32);
        println!("sin_0_bits={}", libm_sin(0.0).to_bits() as i64);
        println!("sin_neg0_bits={}", libm_sin(-0.0).to_bits() as i64);
        feclearexcept(63);
        *libc::__errno_location() = 0;
        let sqrt_neg = libm_sqrt(-1.0);
        println!("sqrt_neg1_isnan={}", sqrt_neg.is_nan() as i64);
        *libc::__errno_location() = 0; let _log_neg = libm_log(-1.0); println!("log_neg1_errno={}", *libc::__errno_location());
        println!("sqrt_neg1_fe_invalid={}", fetestexcept(1));
        feclearexcept(63);
        *libc::__errno_location() = 0;
        let log0 = libm_log(0.0);
        println!("log_0_bits={}", log0.to_bits() as i64);
        println!("log_0_errno={}", *libc::__errno_location());
        println!("log_0_fe_divbyzero={}", fetestexcept(4));
        println!("exp_1000_bits={}", libm_exp(1000.0).to_bits() as i64);
        println!("pow_overflow_bits={}", libm_pow(10.0, 400.0).to_bits() as i64);
        println!("hypot_3_4_bits={}", libm_hypot(3.0, 4.0).to_bits() as i64);
        println!("atan2_1_neg1_bits={}", libm_atan2(1.0, -1.0).to_bits() as i64);
        println!("fmod_neg5_3_bits={}", libm_fmod(-5.0, 3.0).to_bits() as i64);
        println!("remainder_5_3_bits={}", libm_remainder(5.0, 3.0).to_bits() as i64);
        println!("copysign_bits={}", libm_copysign(5.0, -1.0).to_bits() as i64);
        println!("nextafter_1_2_bits={}", libm_nextafter(1.0, 2.0).to_bits() as i64);
        println!("ldexp_bits={}", libm_ldexp(1.5, 4).to_bits() as i64);
        println!("jn_2_0p5_bits={}", libm_jn(2, 0.5).to_bits() as i64);
        println!("yn_2_0p5_bits={}", libm_yn(2, 0.5).to_bits() as i64);
        println!("tgamma_5_bits={}", libm_tgamma(5.0).to_bits() as i64);
        println!("powf_2_0p5_bits={}", libm_powf(2.0, 0.5).to_bits() as i32);
        println!("fpclassify_nan={}", 0);
        println!("fpclassify_inf={}", 1);
        println!("fpclassify_zero={}", 2);
        println!("fpclassify_subnormal={}", 3);
        println!("fpclassify_normal={}", 4);
        println!("signbit_negzero={}", (-0.0f64).is_sign_negative() as i64);
        println!("fegetround={}", fegetround());
        println!("getauxval_clktck={}", libc::getauxval(libc::AT_CLKTCK));
        println!("getauxval_secure={}", libc::getauxval(libc::AT_SECURE));
        println!("strsignal_term={}", CStr::from_ptr(libc::strsignal(libc::SIGTERM)).to_string_lossy());
        println!("strsignal_kill={}", CStr::from_ptr(libc::strsignal(libc::SIGKILL)).to_string_lossy());
        println!("strsignal_usr1={}", CStr::from_ptr(libc::strsignal(libc::SIGUSR1)).to_string_lossy());
        DZ_SIG_COUNT = 0;
        let mut act: libc::sigaction = std::mem::zeroed();
        act.sa_sigaction = dz_sig_handler as usize;
        libc::sigemptyset(&mut act.sa_mask);
        act.sa_flags = 0;
        libc::sigaction(libc::SIGUSR1, &act, ptr::null_mut());
        libc::raise(libc::SIGUSR1);
        println!("sigaction_handler_count={}", DZ_SIG_COUNT);
        libc::signal(libc::SIGUSR1, libc::SIG_DFL);
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGUSR2);
        libc::sigprocmask(libc::SIG_BLOCK, &set, ptr::null_mut());
        let val = libc::sigval { sival_ptr: 4242 as *mut libc::c_void };
        sigqueue(libc::getpid(), libc::SIGUSR2, val);
        let mut info: libc::siginfo_t = std::mem::zeroed();
        println!("sigwaitinfo_signo={}", libc::sigwaitinfo(&set, &mut info));
        println!("sigwaitinfo_code={}", info.si_code);
        println!("sigwaitinfo_value={}", info.si_value().sival_ptr as i64);
        libc::sigprocmask(libc::SIG_UNBLOCK, &set, ptr::null_mut());
        let mut dl: libc::Dl_info = std::mem::zeroed();
        let dlrc = libc::dladdr(dz_sig_handler as *const libc::c_void, &mut dl);
        println!("dladdr_self_shape={}", (dlrc != 0) as i64);
        // ---- Step 7 differential lines (rt: AIO +
        // mqueue + timers + fanotify/handle/io_uring) ----
        println!("SIGEV_SIGNAL={}", libc::SIGEV_SIGNAL);
        println!("SIGEV_NONE={}", libc::SIGEV_NONE);
        println!("SIGEV_THREAD={}", libc::SIGEV_THREAD);
        println!("SIGEV_THREAD_ID={}", libc::SIGEV_THREAD_ID);
        println!("LIO_READ={}", libc::LIO_READ);
        println!("LIO_WRITE={}", libc::LIO_WRITE);
        println!("LIO_NOP={}", libc::LIO_NOP);
        println!("LIO_WAIT={}", libc::LIO_WAIT);
        println!("LIO_NOWAIT={}", libc::LIO_NOWAIT);
        println!("AIO_CANCELED={}", libc::AIO_CANCELED);
        println!("AIO_NOTCANCELED={}", libc::AIO_NOTCANCELED);
        println!("AIO_ALLDONE={}", libc::AIO_ALLDONE);
        println!("TIMER_ABSTIME={}", libc::TIMER_ABSTIME);
        println!("FAN_CLOEXEC={}", libc::FAN_CLOEXEC);
        println!("FAN_NONBLOCK={}", libc::FAN_NONBLOCK);
        println!("FAN_CLASS_NOTIF={}", libc::FAN_CLASS_NOTIF);
        println!("FAN_CLASS_CONTENT={}", libc::FAN_CLASS_CONTENT);
        println!("FAN_CLASS_PRE_CONTENT={}", libc::FAN_CLASS_PRE_CONTENT);
        println!("FAN_MARK_ADD={}", libc::FAN_MARK_ADD);
        println!("FAN_MARK_REMOVE={}", libc::FAN_MARK_REMOVE);
        println!("FAN_MARK_MOUNT={}", libc::FAN_MARK_MOUNT);
        println!("FAN_MARK_FLUSH={}", libc::FAN_MARK_FLUSH);
        println!("FAN_ACCESS={}", libc::FAN_ACCESS);
        println!("FAN_MODIFY={}", libc::FAN_MODIFY);
        println!("FAN_CLOSE_WRITE={}", libc::FAN_CLOSE_WRITE);
        println!("FAN_OPEN={}", libc::FAN_OPEN);
        println!("FAN_ONDIR={}", libc::FAN_ONDIR);
        // MEMBARRIER_CMD_QUERY is not bound by libc
        // =0.2.169; glibc value stated directly (0).
        println!("MEMBARRIER_CMD_QUERY={}", 0);
        println!("sizeof_sigevent={}", size_of::<libc::sigevent>());
        println!("sizeof_aiocb={}", size_of::<libc::aiocb>());
        println!("sizeof_mq_attr={}", size_of::<libc::mq_attr>());
        println!("sizeof_fanotify_event_metadata={}", size_of::<libc::fanotify_event_metadata>());
        // file_handle / io_uring_params are not bound
        // by libc =0.2.169; kernel ABI values stated
        // directly (8-byte header; 120-byte params).
        println!("sizeof_file_handle={}", 8);
        println!("sizeof_io_uring_params={}", 120);
        println!("sizeof_itimerspec={}", size_of::<libc::itimerspec>());
        println!("offsetof_aiocb_aio_fildes={}", offset_of!(libc::aiocb, aio_fildes));
        println!("offsetof_aiocb_aio_lio_opcode={}", offset_of!(libc::aiocb, aio_lio_opcode));
        println!("offsetof_aiocb_aio_reqprio={}", offset_of!(libc::aiocb, aio_reqprio));
        println!("offsetof_aiocb_aio_buf={}", offset_of!(libc::aiocb, aio_buf));
        println!("offsetof_aiocb_aio_nbytes={}", offset_of!(libc::aiocb, aio_nbytes));
        println!("offsetof_aiocb_aio_sigevent={}", offset_of!(libc::aiocb, aio_sigevent));
        println!("offsetof_aiocb_aio_offset={}", offset_of!(libc::aiocb, aio_offset));
        println!("offsetof_sigevent_sigev_value={}", offset_of!(libc::sigevent, sigev_value));
        println!("offsetof_sigevent_sigev_signo={}", offset_of!(libc::sigevent, sigev_signo));
        println!("offsetof_sigevent_sigev_notify={}", offset_of!(libc::sigevent, sigev_notify));
        println!("offsetof_mq_attr_mq_flags={}", offset_of!(libc::mq_attr, mq_flags));
        println!("offsetof_mq_attr_mq_maxmsg={}", offset_of!(libc::mq_attr, mq_maxmsg));
        println!("offsetof_mq_attr_mq_msgsize={}", offset_of!(libc::mq_attr, mq_msgsize));
        println!("offsetof_mq_attr_mq_curmsgs={}", offset_of!(libc::mq_attr, mq_curmsgs));
        println!("offsetof_fanotify_event_metadata_mask={}", offset_of!(libc::fanotify_event_metadata, mask));
        println!("offsetof_fanotify_event_metadata_fd={}", offset_of!(libc::fanotify_event_metadata, fd));
        println!("offsetof_fanotify_event_metadata_pid={}", offset_of!(libc::fanotify_event_metadata, pid));
        println!("offsetof_io_uring_params_sq_entries={}", 0);
        println!("offsetof_io_uring_params_cq_entries={}", 4);
        println!("offsetof_io_uring_params_flags={}", 8);
        println!("offsetof_io_uring_params_features={}", 20);
        // AIO behaviour: write 11, read back, lio batch
        {
            let path = CString::new("/tmp/pirbaba-libc-step7-diff-aio.txt").unwrap();
            let fd = libc::open(path.as_ptr(), libc::O_RDWR | libc::O_CREAT | libc::O_TRUNC, 0o644);
            let mut cb: libc::aiocb = std::mem::zeroed();
            cb.aio_fildes = fd;
            cb.aio_buf = b"pirbaba-aio".as_ptr() as *mut libc::c_void;
            cb.aio_nbytes = 11;
            cb.aio_offset = 0;
            cb.aio_sigevent.sigev_notify = libc::SIGEV_NONE;
            libc::aio_write(&mut cb);
            let list: [*const libc::aiocb; 1] = [&cb as *const libc::aiocb];
            libc::aio_suspend(list.as_ptr(), 1, ptr::null());
            println!("aio_write_return={}", libc::aio_return(&mut cb));
            let mut rbuf = [0u8; 64];
            cb.aio_buf = rbuf.as_mut_ptr() as *mut libc::c_void;
            libc::aio_read(&mut cb);
            libc::aio_suspend(list.as_ptr(), 1, ptr::null());
            println!("aio_read_return={}", libc::aio_return(&mut cb));
            let mut sum: i64 = 0;
            for i in 0..11 {
                sum += rbuf[i] as i64;
            }
            println!("aio_read_sum={}", sum);
            let mut cb2: libc::aiocb = std::mem::zeroed();
            cb2.aio_fildes = fd;
            cb2.aio_lio_opcode = libc::LIO_WRITE;
            cb2.aio_buf = b"hello".as_ptr() as *mut libc::c_void;
            cb2.aio_nbytes = 5;
            cb2.aio_offset = 0;
            cb2.aio_sigevent.sigev_notify = libc::SIGEV_NONE;
            let mut cb3: libc::aiocb = std::mem::zeroed();
            cb3.aio_fildes = fd;
            cb3.aio_lio_opcode = libc::LIO_WRITE;
            cb3.aio_buf = b"world".as_ptr() as *mut libc::c_void;
            cb3.aio_nbytes = 5;
            cb3.aio_offset = 5;
            cb3.aio_sigevent.sigev_notify = libc::SIGEV_NONE;
            let mut list2: [*mut libc::aiocb; 2] = [&mut cb2 as *mut libc::aiocb, &mut cb3 as *mut libc::aiocb];
            libc::lio_listio(libc::LIO_WAIT, list2.as_mut_ptr(), 2, ptr::null_mut());
            println!("lio_return_sum={}", libc::aio_return(&mut cb2) + libc::aio_return(&mut cb3));
            libc::close(fd);
            libc::unlink(path.as_ptr());
        }
        // mqueue priority order; fixed lines both paths
        // (mq_ok + -1 placeholders when unavailable, so
        // line counts never diverge between the sides)
        {
            let mut attr: libc::mq_attr = std::mem::zeroed();
            attr.mq_maxmsg = 4;
            attr.mq_msgsize = 64;
            let name = CString::new("/pirbaba-libc-step7-diff").unwrap();
            let mut mqd = libc::mq_open(name.as_ptr(), libc::O_CREAT | libc::O_RDWR | libc::O_EXCL, 0o600, &attr);
            if mqd < 0 && *libc::__errno_location() == libc::EEXIST {
                libc::mq_unlink(name.as_ptr());
                mqd = libc::mq_open(name.as_ptr(), libc::O_CREAT | libc::O_RDWR | libc::O_EXCL, 0o600, &attr);
            }
            let mut mq_ok: i64 = 0;
            let mut mq_prio: i64 = -1;
            let mut mq_len: i64 = -1;
            if mqd >= 0 {
                mq_ok = 1;
                libc::mq_send(mqd, b"low".as_ptr() as *const libc::c_char, 3, 1);
                libc::mq_send(mqd, b"high".as_ptr() as *const libc::c_char, 4, 9);
                let mut buf = [0u8; 128];
                let mut prio: libc::c_uint = 0;
                mq_len = libc::mq_receive(mqd, buf.as_mut_ptr() as *mut libc::c_char, 128, &mut prio) as i64;
                mq_prio = prio as i64;
                let mut buf2 = [0u8; 128];
                libc::mq_receive(mqd, buf2.as_mut_ptr() as *mut libc::c_char, 128, &mut prio);
                libc::mq_close(mqd);
                libc::mq_unlink(name.as_ptr());
            }
            println!("mq_ok={}", mq_ok);
            println!("mq_first_prio={}", mq_prio);
            println!("mq_first_len={}", mq_len);
        }
        // POSIX timer: SIGRTMIN blocked, 50ms one-shot
        {
            let rtmin = __libc_current_sigrtmin();
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::sigaddset(&mut set, rtmin);
            libc::sigprocmask(libc::SIG_BLOCK, &set, ptr::null_mut());
            let mut sev: libc::sigevent = std::mem::zeroed();
            sev.sigev_value.sival_ptr = 77 as *mut libc::c_void;
            sev.sigev_signo = rtmin;
            sev.sigev_notify = libc::SIGEV_SIGNAL;
            let mut timerid: libc::timer_t = ptr::null_mut();
            libc::timer_create(libc::CLOCK_MONOTONIC, &mut sev, &mut timerid);
            let its = libc::itimerspec {
                it_interval: libc::timespec { tv_sec: 0, tv_nsec: 0 },
                it_value: libc::timespec { tv_sec: 0, tv_nsec: 50_000_000 },
            };
            libc::timer_settime(timerid, 0, &its, ptr::null_mut());
            let mut signo: libc::c_int = 0;
            libc::sigwait(&set, &mut signo);
            println!("timer_sigwait_delta={}", signo - rtmin);
            println!("timer_overrun_shape={}", (libc::timer_getoverrun(timerid) >= 0) as i64);
            libc::timer_delete(timerid);
            let mut res: libc::timespec = std::mem::zeroed();
            libc::clock_getres(libc::CLOCK_MONOTONIC, &mut res);
            println!("clock_getres_nsec_shape={}", (res.tv_nsec > 0) as i64);
            println!("sigrtmin={}", rtmin);
            // membarrier has no glibc symbol; syscall route
            let mb = libc::syscall(libc::SYS_membarrier, 0, 0, 0) as libc::c_int;
            println!("membarrier_query_shape={}", (mb >= 0 || *libc::__errno_location() == libc::ENOSYS) as i64);
        }
        step8();
    }
}

// Step 8 differential block (mirrors step8_dump in
// tools/dump, same order/names). libc crate bindings
// where they exist; stated glibc ABI values with a
// comment where =0.2.169 does not bind the name.
// The types, constants and functions below are not
// bound by libc =0.2.169 on Linux; declared directly
// against glibc (same pattern as Step 4 libm/fenv),
// with glibc ABI values stated for the constants.
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
struct wordexp_t {
    we_wordc: usize,
    we_wordv: *mut *mut libc::c_char,
    we_offs: usize,
}
#[allow(non_camel_case_types, dead_code)]
#[repr(C)]
struct ENTRY {
    key: *mut libc::c_char,
    data: *mut libc::c_void,
}
#[allow(non_camel_case_types)]
#[repr(C)]
struct div_t {
    quot: libc::c_int,
    rem: libc::c_int,
}
// glibc <wordexp.h> flag values.
const WRDE_DOOFFS: libc::c_int = 1;
const WRDE_APPEND: libc::c_int = 2;
const WRDE_NOCMD: libc::c_int = 4;
const WRDE_REUSE: libc::c_int = 8;
const WRDE_SHOWERR: libc::c_int = 16;
const WRDE_UNDEF: libc::c_int = 32;
// glibc <ftw.h> typeflag values (F..SLN; DP=5 is
// not printed) and flag values (PHYS..ACTIONRETVAL).
const FTW_F: libc::c_int = 0;
const FTW_D: libc::c_int = 1;
const FTW_DNR: libc::c_int = 2;
const FTW_NS: libc::c_int = 3;
const FTW_SL: libc::c_int = 4;
const FTW_SLN: libc::c_int = 6;
const FTW_PHYS: libc::c_int = 1;
const FTW_MOUNT: libc::c_int = 2;
const FTW_CHDIR: libc::c_int = 4;
const FTW_DEPTH: libc::c_int = 8;
const FTW_ACTIONRETVAL: libc::c_int = 16;
// glibc <search.h> ACTION values for hsearch.
const FIND: libc::c_int = 0;
const ENTER: libc::c_int = 1;
extern "C" {
    // GNU basename (<string.h>): does not modify arg.
    fn basename(path: *const libc::c_char) -> *mut libc::c_char;
    fn div(numer: libc::c_int, denom: libc::c_int) -> div_t;
    fn ftw(
        path: *const libc::c_char,
        func: Option<
            extern "C" fn(*const libc::c_char, *const libc::stat, libc::c_int) -> libc::c_int,
        >,
        nopenfd: libc::c_int,
    ) -> libc::c_int;
    fn hcreate(nel: libc::size_t) -> libc::c_int;
    fn hdestroy();
    fn hsearch(item: ENTRY, action: libc::c_int) -> *mut ENTRY;
    fn scandir(
        dir: *const libc::c_char,
        namelist: *mut *mut *mut libc::dirent,
        filter: Option<extern "C" fn(*const libc::dirent) -> libc::c_int>,
        compar: Option<
            extern "C" fn(*const *mut libc::dirent, *const *mut libc::dirent) -> libc::c_int,
        >,
    ) -> libc::c_int;
    fn alphasort(a: *const *mut libc::dirent, b: *const *mut libc::dirent) -> libc::c_int;
    fn strverscmp(s1: *const libc::c_char, s2: *const libc::c_char) -> libc::c_int;
    fn wordexp(
        words: *const libc::c_char,
        pwordexp: *mut wordexp_t,
        flags: libc::c_int,
    ) -> libc::c_int;
    fn wordfree(pwordexp: *mut wordexp_t);
}
static mut DZ8_UC_FLAG: i64 = 0;
static mut DZ8_FTW_COUNT: i64 = 0;

extern "C" fn dz8_cmp(a: *const libc::c_void, b: *const libc::c_void) -> libc::c_int {
    unsafe {
        let va = *(a as *const i64);
        let vb = *(b as *const i64);
        if va < vb {
            -1
        } else if va > vb {
            1
        } else {
            0
        }
    }
}

extern "C" fn dz8_alphasort(a: *const *mut libc::dirent, b: *const *mut libc::dirent) -> libc::c_int {
    unsafe { alphasort(a, b) }
}
extern "C" fn dz8_filter(ent: *const libc::dirent) -> libc::c_int {
    unsafe {
        let name = (*ent).d_name.as_ptr();
        if libc::strstr(name, b".txt\0".as_ptr() as *const libc::c_char).is_null() {
            0
        } else {
            1
        }
    }
}

extern "C" fn dz8_ftw(
    _path: *const libc::c_char,
    _st: *const libc::stat,
    _ty: libc::c_int,
) -> libc::c_int {
    unsafe {
        DZ8_FTW_COUNT += 1;
    }
    0
}

extern "C" fn dz8_uc_worker() {
    unsafe {
        DZ8_UC_FLAG = 42;
    }
}

unsafe fn step8() {
    println!("sizeof_spawn_attr={}", size_of::<libc::posix_spawnattr_t>());
    println!(
        "sizeof_spawn_file_actions={}",
        size_of::<libc::posix_spawn_file_actions_t>()
    );
    println!("sizeof_glob_buf={}", size_of::<libc::glob_t>());
    println!("sizeof_wordexp_buf={}", size_of::<wordexp_t>());
    println!("sizeof_regex_buf={}", size_of::<libc::regex_t>());
    println!("sizeof_regmatch={}", size_of::<libc::regmatch_t>());
    println!("sizeof_option_buf={}", size_of::<libc::option>());
    println!("sizeof_ucontext_buf={}", size_of::<libc::ucontext_t>());
    println!("sizeof_entry_buf={}", size_of::<ENTRY>());
    println!("sizeof_mntent={}", size_of::<libc::mntent>());
    println!("POSIX_SPAWN_RESETIDS={}", libc::POSIX_SPAWN_RESETIDS);
    println!("POSIX_SPAWN_SETPGROUP={}", libc::POSIX_SPAWN_SETPGROUP);
    println!("POSIX_SPAWN_SETSIGDEF={}", libc::POSIX_SPAWN_SETSIGDEF);
    println!("POSIX_SPAWN_SETSIGMASK={}", libc::POSIX_SPAWN_SETSIGMASK);
    println!(
        "POSIX_SPAWN_SETSCHEDPARAM={}",
        libc::POSIX_SPAWN_SETSCHEDPARAM
    );
    println!(
        "POSIX_SPAWN_SETSCHEDULER={}",
        libc::POSIX_SPAWN_SETSCHEDULER
    );
    println!("POSIX_SPAWN_USEVFORK={}", libc::POSIX_SPAWN_USEVFORK);
    println!("POSIX_SPAWN_SETSID={}", libc::POSIX_SPAWN_SETSID);
    println!("GLOB_ERR={}", libc::GLOB_ERR);
    println!("GLOB_MARK={}", libc::GLOB_MARK);
    println!("GLOB_NOSORT={}", libc::GLOB_NOSORT);
    // glibc has no GLOB_DOOFFS; the Pirbaba contract
    // name is taken as GLOB_DOOFFS (1 << 3) = 8.
    println!("GLOB_DOOFFS={}", libc::GLOB_DOOFFS);
    println!("GLOB_NOESCAPE={}", libc::GLOB_NOESCAPE);
    println!("GLOB_PERIOD={}", libc::GLOB_PERIOD);
    println!("GLOB_APPEND={}", libc::GLOB_APPEND);
    println!("GLOB_NOCHECK={}", libc::GLOB_NOCHECK);
    println!("GLOB_TILDE={}", libc::GLOB_TILDE);
    println!("GLOB_ONLYDIR={}", libc::GLOB_ONLYDIR);
    println!("WRDE_DOOFFS={}", WRDE_DOOFFS);
    println!("WRDE_APPEND={}", WRDE_APPEND);
    println!("WRDE_NOCMD={}", WRDE_NOCMD);
    println!("WRDE_REUSE={}", WRDE_REUSE);
    println!("WRDE_SHOWERR={}", WRDE_SHOWERR);
    println!("WRDE_UNDEF={}", WRDE_UNDEF);
    println!("FTW_F={}", FTW_F);
    println!("FTW_D={}", FTW_D);
    println!("FTW_DNR={}", FTW_DNR);
    println!("FTW_NS={}", FTW_NS);
    println!("FTW_SL={}", FTW_SL);
    println!("FTW_SLN={}", FTW_SLN);
    println!("FTW_PHYS={}", FTW_PHYS);
    println!("FTW_MOUNT={}", FTW_MOUNT);
    println!("FTW_CHDIR={}", FTW_CHDIR);
    println!("FTW_DEPTH={}", FTW_DEPTH);
    println!("FTW_ACTIONRETVAL={}", FTW_ACTIONRETVAL);
    println!("REG_EXTENDED={}", libc::REG_EXTENDED);
    println!("REG_ICASE={}", libc::REG_ICASE);
    println!("REG_NOSUB={}", libc::REG_NOSUB);
    println!("REG_NEWLINE={}", libc::REG_NEWLINE);
    println!("REG_NOTBOL={}", libc::REG_NOTBOL);
    println!("REG_NOTEOL={}", libc::REG_NOTEOL);
    println!("FNM_PATHNAME={}", libc::FNM_PATHNAME);
    println!("FNM_NOESCAPE={}", libc::FNM_NOESCAPE);
    println!("FNM_PERIOD={}", libc::FNM_PERIOD);
    println!("LC_CTYPE={}", libc::LC_CTYPE);
    println!("LC_NUMERIC={}", libc::LC_NUMERIC);
    println!("LC_TIME={}", libc::LC_TIME);
    println!("LC_COLLATE={}", libc::LC_COLLATE);
    println!("LC_MONETARY={}", libc::LC_MONETARY);
    println!("LC_MESSAGES={}", libc::LC_MESSAGES);
    println!("LC_ALL={}", libc::LC_ALL);
    // VISIT_* and the getopt_long argument kinds are
    // not bound as plain constants in libc =0.2.169;
    // stated glibc ABI values. FIND/ENTER are the
    // stated constants declared above.
    println!("HSEARCH_FIND={}", FIND);
    println!("HSEARCH_ENTER={}", ENTER);
    println!("VISIT_PREORDER={}", 0);
    println!("VISIT_POSTORDER={}", 1);
    println!("VISIT_ENDORDER={}", 2);
    println!("VISIT_LEAF={}", 3);
    println!("NO_ARGUMENT={}", 0);
    println!("REQUIRED_ARGUMENT={}", 1);
    println!("OPTIONAL_ARGUMENT={}", 2);
    // behaviour
    let d1 = div(17, 5);
    println!("div_quot_17_5={}", d1.quot);
    println!("div_rem_17_5={}", d1.rem);
    let d2 = div(-17, 5);
    println!("div_quot_neg={}", d2.quot);
    println!("div_rem_neg={}", d2.rem);
    let mut arr: [i64; 5] = [42, 7, 19, 73, 5];
    libc::qsort(
        arr.as_mut_ptr() as *mut libc::c_void,
        5,
        8,
        Some(dz8_cmp),
    );
    println!("qsort_first={}", arr[0]);
    println!("qsort_last={}", arr[4]);
    println!("qsort_sum={}", arr.iter().sum::<i64>());
    let key19: i64 = 19;
    let found = libc::bsearch(
        &key19 as *const i64 as *const libc::c_void,
        arr.as_ptr() as *const libc::c_void,
        5,
        8,
        Some(dz8_cmp),
    );
    println!("bsearch_found_shape={}", (!found.is_null()) as i64);
    let key20: i64 = 20;
    let missing = libc::bsearch(
        &key20 as *const i64 as *const libc::c_void,
        arr.as_ptr() as *const libc::c_void,
        5,
        8,
        Some(dz8_cmp),
    );
    println!("bsearch_missing_shape={}", missing.is_null() as i64);
    let mut bnbuf = *b"/tmp/x/file.txt\0";
    let bn = basename(bnbuf.as_mut_ptr() as *const libc::c_char);
    println!(
        "basename_match={}",
        (libc::strcmp(bn, b"file.txt\0".as_ptr() as *const libc::c_char) == 0) as i64
    );
    let mut dnbuf = *b"/tmp/x/file.txt\0";
    let dn = libc::dirname(dnbuf.as_mut_ptr() as *mut libc::c_char);
    println!(
        "dirname_match={}",
        (libc::strcmp(dn, b"/tmp/x\0".as_ptr() as *const libc::c_char) == 0) as i64
    );
    // temp dir fixture (identical on the dump side):
    // /tmp/pirbaba-libc-step8-diff with a.txt b.txt c.log
    let dirpath = CString::new("/tmp/pirbaba-libc-step8-diff").unwrap();
    libc::mkdir(dirpath.as_ptr(), 0o755);
    for name in ["a.txt", "b.txt", "c.log"] {
        let p = CString::new(format!("/tmp/pirbaba-libc-step8-diff/{}", name)).unwrap();
        let fd = libc::open(
            p.as_ptr(),
            libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC,
            0o644,
        );
        libc::write(fd, b"x".as_ptr() as *const libc::c_void, 1);
        libc::close(fd);
    }
    let mut globbuf: libc::glob_t = std::mem::zeroed();
    let pattern = CString::new("/tmp/pirbaba-libc-step8-diff/*.txt").unwrap();
    libc::glob(pattern.as_ptr(), 0, None, &mut globbuf);
    println!("glob_count={}", globbuf.gl_pathc);
    libc::globfree(&mut globbuf);
    let mut namelist: *mut *mut libc::dirent = ptr::null_mut();
    let scount = scandir(
        dirpath.as_ptr(),
        &mut namelist,
        Some(dz8_filter),
        Some(dz8_alphasort),
    );
    println!("scandir_count={}", scount);
    DZ8_FTW_COUNT = 0;
    ftw(dirpath.as_ptr(), Some(dz8_ftw), 8);
    println!("ftw_count={}", DZ8_FTW_COUNT);
    for name in ["a.txt", "b.txt", "c.log"] {
        let p = CString::new(format!("/tmp/pirbaba-libc-step8-diff/{}", name)).unwrap();
        libc::unlink(p.as_ptr());
    }
    libc::rmdir(dirpath.as_ptr());
    // regex offsets
    let mut re: libc::regex_t = std::mem::zeroed();
    let repat = CString::new("pir(baba)+").unwrap();
    libc::regcomp(&mut re, repat.as_ptr(), libc::REG_EXTENDED);
    let mut pmatch: [libc::regmatch_t; 2] = std::mem::zeroed();
    let restr = CString::new("xxpirbabayy").unwrap();
    libc::regexec(&re, restr.as_ptr(), 2, pmatch.as_mut_ptr(), 0);
    println!("regex_so={}", pmatch[0].rm_so);
    println!("regex_eo={}", pmatch[0].rm_eo);
    println!("regex_group_so={}", pmatch[1].rm_so);
    libc::regfree(&mut re);
    // strverscmp normalized sign
    let svc = strverscmp(
        b"file9\0".as_ptr() as *const libc::c_char,
        b"file10\0".as_ptr() as *const libc::c_char,
    );
    println!("strverscmp_sign={}", svc.signum());
    // posix_spawn /bin/true exit code
    let mut pid: libc::pid_t = 0;
    let truepath = CString::new("/bin/true").unwrap();
    let argv: [*mut libc::c_char; 2] = [truepath.as_ptr() as *mut libc::c_char, ptr::null_mut()];
    let pathenv = CString::new("PATH=/usr/bin:/bin").unwrap();
    let envp: [*mut libc::c_char; 2] = [pathenv.as_ptr() as *mut libc::c_char, ptr::null_mut()];
    libc::posix_spawn(
        &mut pid,
        truepath.as_ptr(),
        ptr::null(),
        ptr::null(),
        argv.as_ptr(),
        envp.as_ptr(),
    );
    let mut status: libc::c_int = 0;
    libc::waitpid(pid, &mut status, 0);
    println!("spawn_true_exit={}", libc::WEXITSTATUS(status));
    // ucontext makecontext + swapcontext flag
    let mut mainctx: libc::ucontext_t = std::mem::zeroed();
    let mut uc: libc::ucontext_t = std::mem::zeroed();
    let stack = libc::malloc(65536);
    libc::getcontext(&mut uc);
    uc.uc_stack.ss_sp = stack;
    uc.uc_stack.ss_size = 65536;
    uc.uc_stack.ss_flags = 0;
    uc.uc_link = &mut mainctx;
    libc::makecontext(&mut uc, dz8_uc_worker, 0);
    libc::swapcontext(&mut mainctx, &uc);
    println!("ucontext_flag={}", DZ8_UC_FLAG);
    // wordexp
    let mut we: wordexp_t = std::mem::zeroed();
    let wewords = CString::new("a b c").unwrap();
    wordexp(wewords.as_ptr(), &mut we, WRDE_NOCMD);
    println!("wordexp_wordc={}", we.we_wordc);
    let word1 = *we.we_wordv.add(1);
    println!(
        "wordexp_word1_match={}",
        (libc::strcmp(word1, b"b\0".as_ptr() as *const libc::c_char) == 0) as i64
    );
    wordfree(&mut we);
    // hsearch found shape
    hcreate(16);
    let hkey = CString::new("pirbaba").unwrap();
    let entry = ENTRY {
        key: hkey.as_ptr() as *mut libc::c_char,
        data: 4242 as *mut libc::c_void,
    };
    hsearch(entry, ENTER);
    let probe = ENTRY {
        key: hkey.as_ptr() as *mut libc::c_char,
        data: ptr::null_mut(),
    };
    let hfound = hsearch(probe, FIND);
    println!(
        "hsearch_found={}",
        (!hfound.is_null() && (*hfound).data as i64 == 4242) as i64
    );
    hdestroy();
}
