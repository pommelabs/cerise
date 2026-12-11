//! BSD sockets and name resolution: `socket`, `connect`, `send`, `recv`,
//! `poll`, `select`, `getaddrinfo` and friends, on the sockets and
//! resolver of the host's [`Network`](crate::host::Network).
//!
//! Sockets share descriptor numbers with files (see `posix`), so `read`,
//! `write`, `close` and `fcntl(O_NONBLOCK)` work on them too. Addresses
//! are Darwin's: `sockaddr_in` and `sockaddr_in6` start with a length
//! byte, and `AF_INET6` is 30. Blocking calls block the calling app thread
//! only, as on iOS. `AF_UNIX` sockets live in the process (see
//! [`unixsock`](super::unixsock)); raw sockets aren't supported.

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::host::net::{Family, Kind, Opt, Socket};
use cerise_abi::{HostFn, Machine, Result};

use super::process::set_errno;
use super::{ret, ret_i};
use crate::mem;

// Darwin's constants.
const AF_UNSPEC: u64 = 0;
const AF_INET: u64 = 2;
const AF_INET6: u64 = 30;
const SOCK_STREAM: u64 = 1;
const SOCK_DGRAM: u64 = 2;
const SOL_SOCKET: u64 = 0xffff;
const IPPROTO_TCP: u64 = 6;
const IPPROTO_UDP: u64 = 17;
const IPPROTO_IPV6: u64 = 41;
const MSG_PEEK: u64 = 0x2;
const MSG_DONTWAIT: u64 = 0x80;

const EBADF: u64 = 9;
const EINVAL: u64 = 22;
const EAGAIN: u64 = 35;
const EINPROGRESS: u64 = 36;
const ENOTSOCK: u64 = 38;
const EAFNOSUPPORT: u64 = 47;
const EPROTONOSUPPORT: u64 = 43;
const EIO: u64 = 5;

pub(super) const POLLIN: u16 = 0x1;
pub(super) const POLLOUT: u16 = 0x4;
pub(super) const POLLERR: u16 = 0x8;
pub(super) const POLLHUP: u16 = 0x10;
pub(super) const POLLNVAL: u16 = 0x20;

/// An open socket.
struct Sock {
    socket: Box<dyn Socket>,
    /// What the app asked for (the host socket is switched to non-blocking
    /// briefly to test readiness).
    nonblocking: bool,
    listening: bool,
    /// A non-blocking `connect` that hasn't finished.
    connecting: bool,
    /// Connections `poll` accepted to see that one was waiting.
    accepted: VecDeque<(Box<dyn Socket>, Option<SocketAddr>)>,
    /// An error `poll` took from the socket, for `SO_ERROR`.
    error: Option<i32>,
}

type Shared = Arc<Mutex<Sock>>;

crate::process_local! {
    static SOCKETS: Mutex<HashMap<i32, Shared>> = Mutex::new(HashMap::new());
}

fn get(fd: i32) -> Option<Shared> {
    SOCKETS.with(|t| t.lock().unwrap().get(&fd).cloned())
}

/// Whether `fd` is a socket.
pub(super) fn is_socket(fd: i32) -> bool {
    get(fd).is_some()
}

/// Closes socket `fd`. False if it isn't one.
pub(super) fn close(fd: i32) -> bool {
    SOCKETS.with(|t| t.lock().unwrap().remove(&fd)).is_some()
}

/// `read` on a socket.
pub(super) fn read(fd: i32, buf: &mut [u8]) -> Option<std::io::Result<u64>> {
    let s = get(fd)?;
    let sock = s.lock().unwrap().socket.try_clone();
    Some(sock.and_then(|sock| sock.recv_from(buf, false).map(|(n, _)| n as u64)))
}

/// `write` on a socket.
pub(super) fn write(fd: i32, bytes: &[u8]) -> Option<std::io::Result<u64>> {
    let s = get(fd)?;
    let sock = s.lock().unwrap().socket.try_clone();
    Some(sock.and_then(|sock| sock.send_to(bytes, None).map(|n| n as u64)))
}

/// `fcntl(F_GETFL)`'s `O_NONBLOCK` for a socket.
pub(super) fn nonblocking(fd: i32) -> Option<bool> {
    get(fd).map(|s| s.lock().unwrap().nonblocking)
}

/// `fcntl(F_SETFL)` on a socket.
pub(super) fn set_nonblocking(fd: i32, on: bool) -> bool {
    let Some(s) = get(fd) else {
        return false;
    };
    let mut s = s.lock().unwrap();
    s.nonblocking = on;
    let _ = s.socket.set_nonblocking(on);
    true
}

/// A Darwin `errno` for a host socket error, from either Linux or Windows
/// codes.
pub(super) fn errno_of(e: &std::io::Error) -> u64 {
    use std::io::ErrorKind as K;
    let by_kind = match e.kind() {
        K::WouldBlock => Some(EAGAIN),
        K::ConnectionRefused => Some(61),
        K::ConnectionReset => Some(54),
        K::ConnectionAborted => Some(53),
        K::NotConnected => Some(57),
        K::AddrInUse => Some(48),
        K::AddrNotAvailable => Some(49),
        K::BrokenPipe => Some(32),
        K::TimedOut => Some(60),
        K::HostUnreachable => Some(65),
        K::NetworkUnreachable => Some(51),
        K::NetworkDown => Some(50),
        K::Interrupted => Some(4),
        K::InvalidInput => Some(EINVAL),
        K::PermissionDenied => Some(13),
        _ => None,
    };
    if let Some(n) = by_kind {
        return n;
    }
    match e.raw_os_error() {
        // Linux.
        Some(115) | Some(10036) => EINPROGRESS,
        Some(114) | Some(10037) => 37, // EALREADY
        Some(106) | Some(10056) => 56, // EISCONN
        Some(97) | Some(10047) => EAFNOSUPPORT,
        Some(88) | Some(10038) => ENOTSOCK,
        Some(90) | Some(10040) => 40, // EMSGSIZE
        Some(n) if (1..=34).contains(&n) => n as u64,
        _ => EIO,
    }
}

fn fail(m: &mut dyn Machine, errno: u64) -> Result<()> {
    set_errno(errno);
    ret_i(m, -1)
}

fn fail_io(m: &mut dyn Machine, e: &std::io::Error) -> Result<()> {
    fail(m, errno_of(e))
}

// ---- Darwin socket addresses ----------------------------------------------------------

/// Reads a Darwin `sockaddr`.
fn read_addr(p: u64, len: u64) -> Option<SocketAddr> {
    if p == 0 || len < 2 {
        return None;
    }
    // SAFETY: the caller passes `len` readable bytes.
    let b = unsafe { mem::bytes(p, len as usize) };
    let port = u16::from_be_bytes([*b.get(2)?, *b.get(3)?]);
    match b[1] as u64 {
        AF_INET if b.len() >= 8 => Some(SocketAddr::new(
            IpAddr::V4(Ipv4Addr::new(b[4], b[5], b[6], b[7])),
            port,
        )),
        AF_INET6 if b.len() >= 28 => {
            let flow = u32::from_be_bytes(b[4..8].try_into().ok()?);
            let ip: [u8; 16] = b[8..24].try_into().ok()?;
            let scope = u32::from_ne_bytes(b[24..28].try_into().ok()?);
            Some(SocketAddr::V6(SocketAddrV6::new(
                Ipv6Addr::from(ip),
                port,
                flow,
                scope,
            )))
        }
        _ => None,
    }
}

/// A Darwin `sockaddr` for `a`.
fn addr_bytes(a: &SocketAddr) -> Vec<u8> {
    match a {
        SocketAddr::V4(v4) => {
            let mut b = vec![16, AF_INET as u8];
            b.extend_from_slice(&v4.port().to_be_bytes());
            b.extend_from_slice(&v4.ip().octets());
            b.extend_from_slice(&[0; 8]);
            b
        }
        SocketAddr::V6(v6) => {
            let mut b = vec![28, AF_INET6 as u8];
            b.extend_from_slice(&v6.port().to_be_bytes());
            b.extend_from_slice(&v6.flowinfo().to_be_bytes());
            b.extend_from_slice(&v6.ip().octets());
            b.extend_from_slice(&v6.scope_id().to_ne_bytes());
            b
        }
    }
}

/// Writes `a` to `(p, *lenp)` as `accept`, `getsockname` and `recvfrom` do:
/// truncated to the room given, with the full length written back.
fn write_addr(a: Option<&SocketAddr>, p: u64, lenp: u64) {
    let Some(a) = a else {
        return;
    };
    if p == 0 || lenp == 0 {
        return;
    }
    let b = addr_bytes(a);
    // SAFETY: `lenp` points at a socklen_t, and `p` at that many bytes.
    unsafe {
        let room: u32 = mem::read(lenp);
        let n = b.len().min(room as usize);
        std::ptr::copy_nonoverlapping(b.as_ptr(), p as *mut u8, n);
        mem::write(lenp, b.len() as u32);
    }
}

// ---- Sockets ------------------------------------------------------------------------------

fn socket(m: &mut dyn Machine) -> Result<()> {
    let (domain, ty, proto) = (
        m.x(0) as u32 as u64,
        m.x(1) as u32 as u64,
        m.x(2) as u32 as u64,
    );
    let family = match domain {
        super::unixsock::AF_UNIX => return super::unixsock::socket(m),
        AF_INET => Family::V4,
        AF_INET6 => Family::V6,
        _ => return fail(m, EAFNOSUPPORT),
    };
    let kind = match ty {
        SOCK_STREAM => Kind::Stream,
        SOCK_DGRAM => Kind::Datagram,
        _ => return fail(m, EPROTONOSUPPORT),
    };
    match (proto, kind) {
        (0, _) | (IPPROTO_TCP, Kind::Stream) | (IPPROTO_UDP, Kind::Datagram) => {}
        _ => return fail(m, EPROTONOSUPPORT),
    }
    match crate::host::current().network().socket(family, kind) {
        Ok(s) => {
            let fd = add(s);
            ret(m, fd as u64)
        }
        Err(e) => fail_io(m, &e),
    }
}

fn add(socket: Box<dyn Socket>) -> i32 {
    let fd = super::stdio::allocate_fd();
    let s = Sock {
        socket,
        nonblocking: false,
        listening: false,
        connecting: false,
        accepted: VecDeque::new(),
        error: None,
    };
    SOCKETS.with(|t| t.lock().unwrap().insert(fd, Arc::new(Mutex::new(s))));
    fd
}

/// Runs `f` on socket `fd`'s host socket, or fails with `EBADF` or
/// `ENOTSOCK`.
fn with_socket(
    m: &mut dyn Machine,
    fd: i32,
    f: impl FnOnce(&mut dyn Machine, &Shared) -> Result<()>,
) -> Result<()> {
    match get(fd) {
        Some(s) => f(m, &s),
        None if super::posix::is_open(fd) => fail(m, ENOTSOCK),
        None => fail(m, EBADF),
    }
}

/// A clone of the host socket, so a blocking call doesn't hold the lock.
fn handle(s: &Shared) -> std::io::Result<Box<dyn Socket>> {
    s.lock().unwrap().socket.try_clone()
}

fn connect(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, len) = (m.x(0) as i32, m.x(1), m.x(2));
    let Some(addr) = read_addr(p, len) else {
        return fail(m, EINVAL);
    };
    with_socket(m, fd, |m, s| {
        let (sock, nonblocking) = {
            let st = s.lock().unwrap();
            (st.socket.try_clone(), st.nonblocking)
        };
        let sock = match sock {
            Ok(x) => x,
            Err(e) => return fail_io(m, &e),
        };
        match sock.connect(&addr) {
            Ok(()) => ret(m, 0),
            Err(e) => {
                let errno = errno_of(&e);
                // A non-blocking connect reports EINPROGRESS on every host.
                let errno = if nonblocking && (errno == EAGAIN || errno == EINPROGRESS) {
                    s.lock().unwrap().connecting = true;
                    EINPROGRESS
                } else {
                    errno
                };
                fail(m, errno)
            }
        }
    })
}

fn bind(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, len) = (m.x(0) as i32, m.x(1), m.x(2));
    let Some(addr) = read_addr(p, len) else {
        return fail(m, EINVAL);
    };
    with_socket(m, fd, |m, s| {
        let r = s.lock().unwrap().socket.bind(&addr);
        match r {
            Ok(()) => ret(m, 0),
            Err(e) => fail_io(m, &e),
        }
    })
}

fn listen(m: &mut dyn Machine) -> Result<()> {
    let (fd, backlog) = (m.x(0) as i32, m.x(1) as i32);
    with_socket(m, fd, |m, s| {
        let mut st = s.lock().unwrap();
        match st.socket.listen(backlog.max(1)) {
            Ok(()) => {
                st.listening = true;
                drop(st);
                ret(m, 0)
            }
            Err(e) => {
                drop(st);
                fail_io(m, &e)
            }
        }
    })
}

fn accept(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, lenp) = (m.x(0) as i32, m.x(1), m.x(2));
    with_socket(m, fd, |m, s| {
        let stashed = s.lock().unwrap().accepted.pop_front();
        let r = match stashed {
            Some(c) => Ok(c),
            None => handle(s).and_then(|h| h.accept()),
        };
        match r {
            Ok((conn, from)) => {
                // Accepted sockets start out blocking, as on Darwin.
                let _ = conn.set_nonblocking(false);
                write_addr(from.as_ref(), p, lenp);
                let fd = add(conn);
                ret(m, fd as u64)
            }
            Err(e) => fail_io(m, &e),
        }
    })
}

fn shutdown(m: &mut dyn Machine) -> Result<()> {
    let (fd, how) = (m.x(0) as i32, m.x(1));
    let how = match how {
        0 => std::net::Shutdown::Read,
        1 => std::net::Shutdown::Write,
        _ => std::net::Shutdown::Both,
    };
    with_socket(m, fd, |m, s| {
        let r = s.lock().unwrap().socket.shutdown(how);
        match r {
            Ok(()) => ret(m, 0),
            Err(e) => fail_io(m, &e),
        }
    })
}

/// `recv`, `recvfrom`: `MSG_PEEK` and `MSG_DONTWAIT` are honoured.
fn receive(
    m: &mut dyn Machine,
    fd: i32,
    p: u64,
    n: usize,
    flags: u64,
    from: Option<(u64, u64)>,
) -> Result<()> {
    with_socket(m, fd, |m, s| {
        let h = match handle(s) {
            Ok(h) => h,
            Err(e) => return fail_io(m, &e),
        };
        let was_nonblocking = s.lock().unwrap().nonblocking;
        let dontwait = flags & MSG_DONTWAIT != 0 && !was_nonblocking;
        if dontwait {
            let _ = h.set_nonblocking(true);
        }
        let r = h.recv_from(super::posix::buffer(p, n), flags & MSG_PEEK != 0);
        if dontwait {
            let _ = h.set_nonblocking(false);
        }
        match r {
            Ok((k, addr)) => {
                if let Some((ap, lenp)) = from {
                    write_addr(addr.as_ref(), ap, lenp);
                }
                ret(m, k as u64)
            }
            Err(e) => fail_io(m, &e),
        }
    })
}

fn send_to(
    m: &mut dyn Machine,
    fd: i32,
    p: u64,
    n: usize,
    flags: u64,
    to: Option<SocketAddr>,
) -> Result<()> {
    // SAFETY: the caller passes `n` readable bytes.
    let bytes = unsafe { mem::bytes(p, n) };
    with_socket(m, fd, |m, s| {
        let h = match handle(s) {
            Ok(h) => h,
            Err(e) => return fail_io(m, &e),
        };
        let was_nonblocking = s.lock().unwrap().nonblocking;
        let dontwait = flags & MSG_DONTWAIT != 0 && !was_nonblocking;
        if dontwait {
            let _ = h.set_nonblocking(true);
        }
        let r = match to {
            Some(a) => h.send_to(&bytes, Some(&a)),
            None => h.send_to(&bytes, None),
        };
        if dontwait {
            let _ = h.set_nonblocking(false);
        }
        match r {
            Ok(k) => ret(m, k as u64),
            Err(e) => fail_io(m, &e),
        }
    })
}

fn name(m: &mut dyn Machine, peer: bool) -> Result<()> {
    let (fd, p, lenp) = (m.x(0) as i32, m.x(1), m.x(2));
    with_socket(m, fd, |m, s| {
        let r = {
            let st = s.lock().unwrap();
            if peer {
                st.socket.peer_addr()
            } else {
                st.socket.local_addr()
            }
        };
        match r {
            Ok(a) => {
                write_addr(a.as_ref(), p, lenp);
                ret(m, 0)
            }
            Err(e) => fail_io(m, &e),
        }
    })
}

fn read_i32(p: u64, len: u64) -> i32 {
    if p == 0 || len < 4 {
        return 0;
    }
    // SAFETY: the caller passes `len` readable bytes.
    unsafe { mem::read(p) }
}

/// `struct timeval` (Darwin: 8-byte seconds, 4-byte microseconds).
fn read_timeval(p: u64) -> Option<Duration> {
    if p == 0 {
        return None;
    }
    // SAFETY: the caller passes a timeval.
    let (s, us): (i64, i32) = unsafe { (mem::read(p), mem::read(p + 8)) };
    let d = Duration::from_secs(s.max(0) as u64) + Duration::from_micros(us.max(0) as u64);
    (!d.is_zero()).then_some(d)
}

fn setsockopt(m: &mut dyn Machine) -> Result<()> {
    let (fd, level, name, p, len) = (
        m.x(0) as i32,
        m.x(1) as u32 as u64,
        m.x(2) as u32 as u64,
        m.x(3),
        m.x(4),
    );
    with_socket(m, fd, |m, s| {
        let st = s.lock().unwrap();
        let v = read_i32(p, len);
        let r = match (level, name) {
            (SOL_SOCKET, 0x4) => st.socket.set_option(Opt::ReuseAddress, v),
            (SOL_SOCKET, 0x200) => Ok(()), // SO_REUSEPORT
            (SOL_SOCKET, 0x8) => st.socket.set_option(Opt::KeepAlive, v),
            (SOL_SOCKET, 0x20) => st.socket.set_option(Opt::Broadcast, v),
            (SOL_SOCKET, 0x1001) => st.socket.set_option(Opt::SendBuffer, v),
            (SOL_SOCKET, 0x1002) => st.socket.set_option(Opt::ReceiveBuffer, v),
            (SOL_SOCKET, 0x1005) => st.socket.set_timeout(false, read_timeval(p)),
            (SOL_SOCKET, 0x1006) => st.socket.set_timeout(true, read_timeval(p)),
            // SO_NOSIGPIPE: the host never raises SIGPIPE for the app.
            (SOL_SOCKET, 0x1022) => Ok(()),
            (SOL_SOCKET, 0x80) => Ok(()), // SO_LINGER
            (IPPROTO_TCP, 0x1) => st.socket.set_option(Opt::NoDelay, v),
            (IPPROTO_IPV6, 27) => st.socket.set_option(Opt::V6Only, v),
            // Others (TCP keepalive timings, traffic classes...) are
            // accepted and ignored.
            _ => Ok(()),
        };
        drop(st);
        match r {
            Ok(()) => ret(m, 0),
            Err(e) => fail_io(m, &e),
        }
    })
}

fn getsockopt(m: &mut dyn Machine) -> Result<()> {
    let (fd, level, name, p, lenp) = (
        m.x(0) as i32,
        m.x(1) as u32 as u64,
        m.x(2) as u32 as u64,
        m.x(3),
        m.x(4),
    );
    with_socket(m, fd, |m, s| {
        let mut st = s.lock().unwrap();
        let v: i32 = match (level, name) {
            // SO_ERROR: and clear it.
            (SOL_SOCKET, 0x1007) => match st.error.take() {
                Some(e) => e,
                None => match st.socket.take_error() {
                    Ok(Some(e)) => errno_of(&e) as i32,
                    _ => 0,
                },
            },
            (SOL_SOCKET, 0x1008) => match st.socket.kind() {
                Ok(Kind::Datagram) => SOCK_DGRAM as i32,
                _ => SOCK_STREAM as i32,
            },
            (SOL_SOCKET, 0x4) => st.socket.option(Opt::ReuseAddress).unwrap_or(0),
            (SOL_SOCKET, 0x8) => st.socket.option(Opt::KeepAlive).unwrap_or(0),
            (SOL_SOCKET, 0x1001) => st.socket.option(Opt::SendBuffer).unwrap_or(0),
            (SOL_SOCKET, 0x1002) => st.socket.option(Opt::ReceiveBuffer).unwrap_or(0),
            (IPPROTO_TCP, 0x1) => st.socket.option(Opt::NoDelay).unwrap_or(0),
            _ => 0,
        };
        drop(st);
        if p != 0 && lenp != 0 {
            // SAFETY: the caller passes an int-sized option and its length.
            unsafe {
                mem::write(p, v);
                mem::write(lenp, 4u32);
            }
        }
        ret(m, 0)
    })
}

// ---- Readiness: poll and select -----------------------------------------------------------

/// What `fd` is ready for now (`POLL*` bits), without blocking.
pub(super) fn readiness(fd: i32, want: u16) -> u16 {
    if let Some(r) = super::unixsock::readiness(fd, want) {
        return r;
    }
    if let Some((r, w, hup, _)) = super::pipe::readiness(fd) {
        let bits = if r { POLLIN } else { 0 }
            | if w { POLLOUT } else { 0 }
            | if hup { POLLHUP } else { 0 };
        return bits & (want | POLLHUP);
    }
    let Some(s) = get(fd) else {
        return if super::posix::is_open(fd) || (0..=2).contains(&fd) {
            // Files are always ready.
            want & (POLLIN | POLLOUT)
        } else {
            POLLNVAL
        };
    };
    SAW_SOCKET.with(|s| s.set(true));
    let mut st = s.lock().unwrap();
    let mut r = 0;
    let restore = !st.nonblocking;
    let _ = st.socket.set_nonblocking(true);
    if st.listening {
        if want & POLLIN != 0 {
            if st.accepted.is_empty() {
                if let Ok(c) = st.socket.accept() {
                    st.accepted.push_back(c);
                }
            }
            if !st.accepted.is_empty() {
                r |= POLLIN;
            }
        }
    } else if st.connecting {
        match st.socket.take_error() {
            Ok(Some(e)) => {
                st.error = Some(errno_of(&e) as i32);
                st.connecting = false;
                r |= POLLOUT | POLLERR | POLLHUP;
            }
            _ => {
                if st.socket.peer_addr().is_ok_and(|a| a.is_some()) {
                    st.connecting = false;
                    r |= POLLOUT;
                }
            }
        }
    } else {
        let mut b = [0u8; 1];
        match st.socket.recv_from(&mut b, true).map(|(n, _)| n) {
            Ok(0) => {
                // A stream at end of file (UDP datagrams of size 0 too).
                r |= POLLIN | POLLHUP;
            }
            Ok(_) => r |= POLLIN,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotConnected => {}
            Err(_) => r |= POLLIN | POLLERR,
        }
        r |= POLLOUT;
    }
    if restore {
        let _ = st.socket.set_nonblocking(false);
    }
    r & (want | POLLERR | POLLHUP | POLLNVAL)
}

thread_local! {
    /// Set when [`readiness`] looks at a host socket, whose readiness
    /// comes from outside the app.
    static SAW_SOCKET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Waits until `check` finds something ready or `timeout` passes.
pub(super) fn wait_until(timeout: Option<Duration>, mut check: impl FnMut() -> usize) -> usize {
    let deadline = timeout.map(|t| crate::sched::now() + t);
    let mut nap = Duration::from_micros(200);
    loop {
        SAW_SOCKET.with(|s| s.set(false));
        let n = check();
        if n > 0 || deadline.is_some_and(|d| crate::sched::now() >= d) || crate::process::ending() {
            return n;
        }
        // Pipes, user events and timers change only as the app's threads
        // run, so in a deterministic run the wait takes turns with them.
        // Sockets wait on the network.
        if SAW_SOCKET.with(|s| s.get()) {
            crate::sched::external(|| std::thread::sleep(nap));
        } else {
            crate::sched::sleep(nap);
        }
        nap = (nap * 2).min(Duration::from_millis(10));
    }
}

fn poll(m: &mut dyn Machine) -> Result<()> {
    // int poll(struct pollfd fds[], nfds_t nfds, int timeout)
    let (fds, n, timeout) = (m.x(0), m.x(1) as u32 as usize, m.x(2) as i32);
    let timeout = (timeout >= 0).then(|| Duration::from_millis(timeout as u64));
    let ready = wait_until(timeout, || {
        let mut count = 0;
        for i in 0..n {
            let p = fds + 8 * i as u64;
            // SAFETY: `fds` holds `n` pollfd structures { int fd; short
            // events; short revents; }.
            unsafe {
                let fd: i32 = mem::read(p);
                let events: u16 = mem::read(p + 4);
                let revents = if fd < 0 { 0 } else { readiness(fd, events) };
                mem::write(p + 6, revents);
                if revents != 0 {
                    count += 1;
                }
            }
        }
        count
    });
    ret(m, ready as u64)
}

/// Darwin's `fd_set`: 1024 bits in 32-bit words.
fn fd_isset(set: u64, fd: i32) -> bool {
    // SAFETY: the caller passes an fd_set.
    set != 0 && unsafe { mem::read::<u32>(set + 4 * (fd as u64 / 32)) } & (1 << (fd % 32)) != 0
}

fn fd_set_bits(set: u64, fds: &[i32]) {
    if set == 0 {
        return;
    }
    // SAFETY: an fd_set is 128 bytes.
    unsafe { std::ptr::write_bytes(set as *mut u8, 0, 128) };
    for &fd in fds {
        // SAFETY: as above; `fd` is below 1024.
        unsafe {
            let w = set + 4 * (fd as u64 / 32);
            let v: u32 = mem::read(w);
            mem::write(w, v | 1 << (fd % 32));
        }
    }
}

fn select(m: &mut dyn Machine) -> Result<()> {
    // int select(int nfds, fd_set *r, fd_set *w, fd_set *e, struct timeval *timeout)
    let (nfds, rs, ws, es, tv) = (m.x(0) as i32, m.x(1), m.x(2), m.x(3), m.x(4));
    if !(0..=1024).contains(&nfds) {
        return fail(m, EINVAL);
    }
    let wanted: Vec<(i32, bool, bool)> = (0..nfds)
        .map(|fd| (fd, fd_isset(rs, fd), fd_isset(ws, fd)))
        .filter(|&(_, r, w)| r || w)
        .collect();
    let timeout = if tv == 0 {
        None
    } else {
        Some(read_timeval(tv).unwrap_or(Duration::ZERO))
    };
    let mut out = (Vec::new(), Vec::new());
    let n = wait_until(timeout, || {
        out = (Vec::new(), Vec::new());
        for &(fd, r, w) in &wanted {
            let want = if r { POLLIN } else { 0 } | if w { POLLOUT } else { 0 };
            let got = readiness(fd, want);
            if r && got & (POLLIN | POLLHUP | POLLERR) != 0 {
                out.0.push(fd);
            }
            if w && got & (POLLOUT | POLLERR) != 0 {
                out.1.push(fd);
            }
        }
        out.0.len() + out.1.len()
    });
    fd_set_bits(rs, &out.0);
    fd_set_bits(ws, &out.1);
    fd_set_bits(es, &[]);
    ret(m, n as u64)
}

// ---- Names ---------------------------------------------------------------------------------

// Darwin's EAI_* codes.
const EAI_FAMILY: u64 = 5;
const EAI_NONAME: u64 = 8;
const EAI_SERVICE: u64 = 9;
const AI_PASSIVE: i32 = 0x1;
const AI_CANONNAME: i32 = 0x2;
const AI_NUMERICHOST: i32 = 0x4;
const AI_NUMERICSERV: i32 = 0x1000;

/// Size of Darwin's `struct addrinfo`: { int flags, family, socktype,
/// protocol; socklen_t addrlen; char *canonname; sockaddr *addr; addrinfo
/// *next; }.
const ADDRINFO_SIZE: usize = 48;

/// Well-known service names, for `getaddrinfo`'s service argument.
fn service_port(s: &str) -> Option<u16> {
    s.parse().ok().or(match s {
        "http" => Some(80),
        "https" => Some(443),
        "ftp" => Some(21),
        "ssh" => Some(22),
        "smtp" => Some(25),
        "domain" => Some(53),
        "ntp" => Some(123),
        "imap" => Some(143),
        "imaps" => Some(993),
        _ => None,
    })
}

/// Resolves `node` as `getaddrinfo` does, on this (blocking) thread.
pub fn resolve(
    node: Option<&str>,
    port: u16,
    family: u64,
    flags: i32,
) -> std::result::Result<Vec<SocketAddr>, u64> {
    let addrs: Vec<SocketAddr> = match node {
        None => {
            let any = flags & AI_PASSIVE != 0;
            let v4 = if any {
                Ipv4Addr::UNSPECIFIED
            } else {
                Ipv4Addr::LOCALHOST
            };
            let v6 = if any {
                Ipv6Addr::UNSPECIFIED
            } else {
                Ipv6Addr::LOCALHOST
            };
            vec![
                SocketAddr::new(v6.into(), port),
                SocketAddr::new(v4.into(), port),
            ]
        }
        Some(n) => match n.parse::<IpAddr>() {
            Ok(ip) => vec![SocketAddr::new(ip, port)],
            Err(_) if flags & AI_NUMERICHOST != 0 => return Err(EAI_NONAME),
            Err(_) => match crate::host::current().network().resolve(n, port) {
                Ok(addrs) => addrs,
                Err(_) => return Err(EAI_NONAME),
            },
        },
    };
    let addrs: Vec<SocketAddr> = addrs
        .into_iter()
        .filter(|a| match family {
            AF_INET => a.is_ipv4(),
            AF_INET6 => a.is_ipv6(),
            _ => true,
        })
        .collect();
    if addrs.is_empty() {
        return Err(EAI_NONAME);
    }
    Ok(addrs)
}

fn getaddrinfo(m: &mut dyn Machine) -> Result<()> {
    // int getaddrinfo(const char *node, const char *service,
    //                 const struct addrinfo *hints, struct addrinfo **res)
    let (node, service, hints, res) = (m.x(0), m.x(1), m.x(2), m.x(3));
    // SAFETY: C strings and an addrinfo from the caller.
    let node = (node != 0).then(|| unsafe { mem::cstr(node) });
    let service = (service != 0).then(|| unsafe { mem::cstr(service) });
    let (flags, family, socktype, protocol): (i32, i32, i32, i32) = if hints == 0 {
        (0, 0, 0, 0)
    } else {
        // SAFETY: as above.
        unsafe {
            (
                mem::read(hints),
                mem::read(hints + 4),
                mem::read(hints + 8),
                mem::read(hints + 12),
            )
        }
    };
    let family = family as u64;
    if ![AF_UNSPEC, AF_INET, AF_INET6].contains(&family) {
        return ret(m, EAI_FAMILY);
    }
    if node.is_none() && service.is_none() {
        return ret(m, EAI_NONAME);
    }
    let port = match service.as_deref() {
        None => 0,
        Some(s) if flags & AI_NUMERICSERV != 0 => match s.parse() {
            Ok(p) => p,
            Err(_) => return ret(m, EAI_SERVICE),
        },
        Some(s) => match service_port(s) {
            Some(p) => p,
            None => return ret(m, EAI_SERVICE),
        },
    };
    let addrs = match resolve(node.as_deref(), port, family, flags) {
        Ok(a) => a,
        Err(code) => return ret(m, code),
    };
    // One entry per address and socket type, as Darwin returns.
    let kinds: Vec<(i32, i32)> = match (socktype as u64, protocol as u64) {
        (0, 0) => vec![
            (SOCK_DGRAM as i32, IPPROTO_UDP as i32),
            (SOCK_STREAM as i32, IPPROTO_TCP as i32),
        ],
        (SOCK_STREAM, _) => vec![(socktype, IPPROTO_TCP as i32)],
        (SOCK_DGRAM, _) => vec![(socktype, IPPROTO_UDP as i32)],
        _ => vec![(socktype, protocol)],
    };
    let mut head = 0u64;
    let mut prev = 0u64;
    let mut first = true;
    for a in &addrs {
        for &(ty, proto) in &kinds {
            let sa = addr_bytes(a);
            let ai = mem::alloc(ADDRINFO_SIZE);
            let sp = mem::alloc(sa.len());
            // SAFETY: fresh allocations of the right sizes.
            unsafe {
                std::ptr::copy_nonoverlapping(sa.as_ptr(), sp as *mut u8, sa.len());
                std::ptr::write_bytes(ai as *mut u8, 0, ADDRINFO_SIZE);
                mem::write(ai, flags);
                mem::write(ai + 4, if a.is_ipv4() { AF_INET } else { AF_INET6 } as i32);
                mem::write(ai + 8, ty);
                mem::write(ai + 12, proto);
                mem::write(ai + 16, sa.len() as u32);
                if first && flags & AI_CANONNAME != 0 {
                    let name = node.clone().unwrap_or_default();
                    mem::write(ai + 24, alloc_cstr(&name));
                }
                mem::write(ai + 32, sp);
                if prev != 0 {
                    mem::write(prev + 40, ai);
                }
            }
            if head == 0 {
                head = ai;
            }
            prev = ai;
            first = false;
        }
    }
    // SAFETY: `res` points at an addrinfo pointer.
    unsafe { mem::write(res, head) };
    ret(m, 0)
}

fn alloc_cstr(s: &str) -> u64 {
    let p = mem::alloc(s.len() + 1);
    // SAFETY: a fresh allocation of `len + 1` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(s.as_ptr(), p as *mut u8, s.len());
        mem::write(p + s.len() as u64, 0u8);
    }
    p
}

fn freeaddrinfo(m: &mut dyn Machine) -> Result<()> {
    let mut ai = m.x(0);
    while ai != 0 {
        // SAFETY: a list getaddrinfo made.
        let (canon, addr, next): (u64, u64, u64) =
            unsafe { (mem::read(ai + 24), mem::read(ai + 32), mem::read(ai + 40)) };
        if canon != 0 {
            mem::free(canon);
        }
        if addr != 0 {
            mem::free(addr);
        }
        mem::free(ai);
        ai = next;
    }
    Ok(())
}

fn gai_strerror(m: &mut dyn Machine) -> Result<()> {
    let text = match m.x(0) as i32 {
        1 => "Address family for hostname not supported",
        2 => "Temporary failure in name resolution",
        3 => "Invalid value for ai_flags",
        4 => "Non-recoverable failure in name resolution",
        5 => "ai_family not supported",
        6 => "Memory allocation failure",
        7 => "No address associated with hostname",
        8 => "nodename nor servname provided, or not known",
        9 => "servname not supported for ai_socktype",
        10 => "ai_socktype not supported",
        11 => "System error",
        _ => "Unknown error",
    };
    ret(m, mem::leak_cstr(text))
}

fn inet_pton(m: &mut dyn Machine) -> Result<()> {
    let (af, src, dst) = (m.x(0) as u32 as u64, m.x(1), m.x(2));
    // SAFETY: a C string from the caller.
    let s = unsafe { mem::cstr(src) };
    match af {
        AF_INET => match s.parse::<Ipv4Addr>() {
            Ok(ip) => {
                // SAFETY: `dst` holds an in_addr.
                unsafe { std::ptr::copy_nonoverlapping(ip.octets().as_ptr(), dst as *mut u8, 4) };
                ret(m, 1)
            }
            Err(_) => ret(m, 0),
        },
        AF_INET6 => match s.parse::<Ipv6Addr>() {
            Ok(ip) => {
                // SAFETY: `dst` holds an in6_addr.
                unsafe { std::ptr::copy_nonoverlapping(ip.octets().as_ptr(), dst as *mut u8, 16) };
                ret(m, 1)
            }
            Err(_) => ret(m, 0),
        },
        _ => fail(m, EAFNOSUPPORT),
    }
}

fn inet_ntop(m: &mut dyn Machine) -> Result<()> {
    let (af, src, dst, size) = (m.x(0) as u32 as u64, m.x(1), m.x(2), m.x(3) as u32 as usize);
    let text = match af {
        // SAFETY: `src` holds an in_addr or in6_addr.
        AF_INET => {
            let b: [u8; 4] = unsafe { mem::read(src) };
            Ipv4Addr::from(b).to_string()
        }
        AF_INET6 => {
            let b: [u8; 16] = unsafe { mem::read(src) };
            Ipv6Addr::from(b).to_string()
        }
        _ => return fail(m, EAFNOSUPPORT),
    };
    if text.len() + 1 > size {
        set_errno(28); // ENOSPC
        return ret(m, 0);
    }
    // SAFETY: `dst` holds `size` bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(text.as_ptr(), dst as *mut u8, text.len());
        mem::write(dst + text.len() as u64, 0u8);
    }
    ret(m, dst)
}

/// `getnameinfo(sa, salen, host, hostlen, serv, servlen, flags)`: the
/// address and port as text. There is no reverse DNS here, so hosts are
/// always numeric, as with `NI_NUMERICHOST`, and services numeric, as
/// with `NI_NUMERICSERV`.
fn getnameinfo(m: &mut dyn Machine) -> Result<()> {
    let (sa, salen) = (m.x(0), m.x(1) as u32 as u64);
    let (host, hostlen, serv, servlen) = (m.x(2), m.x(3) as usize, m.x(4), m.x(5) as usize);
    const EAI_FAMILY: u64 = 5;
    const EAI_OVERFLOW: u64 = 14;
    let Some(addr) = read_addr(sa, salen) else {
        return ret(m, EAI_FAMILY);
    };
    let put = |dst: u64, cap: usize, text: &str| -> bool {
        if dst == 0 || cap == 0 {
            return true;
        }
        if text.len() + 1 > cap {
            return false;
        }
        // SAFETY: `dst` holds `cap` bytes.
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), dst as *mut u8, text.len());
            mem::write(dst + text.len() as u64, 0u8);
        }
        true
    };
    let ok =
        put(host, hostlen, &addr.ip().to_string()) && put(serv, servlen, &addr.port().to_string());
    ret(m, if ok { 0 } else { EAI_OVERFLOW })
}

fn inet_addr(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string from the caller.
    let s = unsafe { mem::cstr(m.x(0)) };
    match s.parse::<Ipv4Addr>() {
        Ok(ip) => ret(m, u32::from_ne_bytes(ip.octets()) as u64),
        Err(_) => ret(m, u32::MAX as u64), // INADDR_NONE
    }
}

/// An entry for `functions()` that hands Unix-domain sockets (`x0`) to
/// [`unixsock`](super::unixsock).
macro_rules! routed {
    ($name:literal, $f:expr) => {
        ($name, |m: &mut dyn Machine| {
            if super::unixsock::is_unix(m.x(0) as i32) {
                (super::unixsock::call($name).expect("a Unix-domain call"))(m)
            } else {
                ($f)(m)
            }
        })
    };
}

/// `sendmsg` on a host socket: the bytes of its iovecs, to its address.
/// Control messages aren't sent.
pub(super) fn sendmsg_host(m: &mut dyn Machine) -> Result<()> {
    let (fd, msg, flags) = (m.x(0) as i32, m.x(1), m.x(2));
    // SAFETY: the caller passes a msghdr: name, namelen, iov, iovlen.
    let (name, namelen, iov, iovlen): (u64, u32, u64, i32) = unsafe {
        (
            mem::read(msg),
            mem::read(msg + 8),
            mem::read(msg + 16),
            mem::read(msg + 24),
        )
    };
    let mut bytes = Vec::new();
    for i in 0..iovlen.max(0) as u64 {
        // SAFETY: `iov` holds `iovlen` iovecs of readable bytes.
        unsafe {
            let (p, n): (u64, u64) = (mem::read(iov + 16 * i), mem::read(iov + 16 * i + 8));
            bytes.extend(mem::bytes(p, n as usize));
        }
    }
    let to = if name == 0 {
        None
    } else {
        read_addr(name, namelen as u64)
    };
    send_to(m, fd, bytes.as_ptr() as u64, bytes.len(), flags, to)
}

/// `recvmsg` on a host socket: into its iovecs, with no control messages.
pub(super) fn recvmsg_host(m: &mut dyn Machine) -> Result<()> {
    let (fd, msg, flags) = (m.x(0) as i32, m.x(1), m.x(2));
    // SAFETY: the caller passes a msghdr.
    let (name, iov, iovlen): (u64, u64, i32) =
        unsafe { (mem::read(msg), mem::read(msg + 16), mem::read(msg + 24)) };
    let vecs: Vec<(u64, usize)> = (0..iovlen.max(0) as u64)
        // SAFETY: `iov` holds `iovlen` iovecs.
        .map(|i| unsafe {
            (
                mem::read(iov + 16 * i),
                mem::read::<u64>(iov + 16 * i + 8) as usize,
            )
        })
        .collect();
    let mut buf = vec![0u8; vecs.iter().map(|v| v.1).sum()];
    let from = (name != 0).then_some((name, msg + 8));
    receive(m, fd, buf.as_mut_ptr() as u64, buf.len(), flags, from)?;
    let got = m.x(0) as i64;
    if got > 0 {
        let mut off = 0;
        for (p, n) in vecs {
            let k = n.min(got as usize - off);
            // SAFETY: each iovec names writable bytes.
            unsafe { std::ptr::copy_nonoverlapping(buf[off..].as_ptr(), p as *mut u8, k) };
            off += k;
        }
    }
    if got >= 0 {
        // SAFETY: as above: controllen and flags.
        unsafe {
            mem::write(msg + 40, 0u32);
            mem::write(msg + 44, 0i32);
        }
    }
    Ok(())
}

/// A new descriptor (`to`, or the next free one) on host socket `fd`.
/// The caller closes `to` first.
pub(super) fn dup(fd: i32, to: Option<i32>) -> Option<i32> {
    let s = get(fd)?;
    let new = to.unwrap_or_else(super::stdio::allocate_fd);
    SOCKETS.with(|t| t.lock().unwrap().insert(new, s));
    Some(new)
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_socket", socket as HostFn),
        routed!("_connect", connect),
        routed!("_bind", bind),
        routed!("_listen", listen),
        routed!("_accept", accept),
        routed!("_shutdown", shutdown),
        routed!("_recv", |m: &mut dyn Machine| {
            let (fd, p, n, flags) = (m.x(0) as i32, m.x(1), m.x(2) as usize, m.x(3));
            receive(m, fd, p, n, flags, None)
        }),
        routed!("_recvfrom", |m: &mut dyn Machine| {
            let (fd, p, n, flags, ap, lenp) = (
                m.x(0) as i32,
                m.x(1),
                m.x(2) as usize,
                m.x(3),
                m.x(4),
                m.x(5),
            );
            receive(m, fd, p, n, flags, Some((ap, lenp)))
        }),
        routed!("_send", |m: &mut dyn Machine| {
            let (fd, p, n, flags) = (m.x(0) as i32, m.x(1), m.x(2) as usize, m.x(3));
            send_to(m, fd, p, n, flags, None)
        }),
        routed!("_sendto", |m: &mut dyn Machine| {
            let (fd, p, n, flags, ap, len) = (
                m.x(0) as i32,
                m.x(1),
                m.x(2) as usize,
                m.x(3),
                m.x(4),
                m.x(5),
            );
            let to = if ap == 0 { None } else { read_addr(ap, len) };
            send_to(m, fd, p, n, flags, to)
        }),
        routed!("_getsockname", |m: &mut dyn Machine| name(m, false)),
        routed!("_getpeername", |m: &mut dyn Machine| name(m, true)),
        routed!("_setsockopt", setsockopt),
        routed!("_getsockopt", getsockopt),
        ("_poll", poll),
        ("_select", select),
        ("_getaddrinfo", getaddrinfo),
        ("_freeaddrinfo", freeaddrinfo),
        ("_gai_strerror", gai_strerror),
        ("_inet_pton", inet_pton),
        ("_inet_ntop", inet_ntop),
        ("_getnameinfo", getnameinfo),
        // The device has no network interfaces to list (pomme keeps apps
        // offline unless the host lends its network): an empty list.
        ("_getifaddrs", |m| {
            let out = m.x(0);
            if out != 0 {
                // SAFETY: the caller passes a `struct ifaddrs **` to fill.
                unsafe { crate::mem::write(out, 0u64) };
            }
            m.set_x(0, 0);
            Ok(())
        }),
        ("_freeifaddrs", |_| Ok(())),
        ("_inet_addr", inet_addr),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn darwin_sockaddrs_round_trip() {
        for a in ["1.2.3.4:80", "[::1]:443", "[fe80::1%3]:8080"] {
            let a: SocketAddr = a.parse().unwrap();
            let b = addr_bytes(&a);
            assert_eq!(b[0] as usize, b.len());
            assert_eq!(b[1] as u64, if a.is_ipv4() { AF_INET } else { AF_INET6 });
            assert_eq!(read_addr(b.as_ptr() as u64, b.len() as u64), Some(a));
        }
    }

    #[test]
    fn resolves_numeric_and_passive() {
        assert_eq!(
            resolve(Some("127.0.0.1"), 80, AF_UNSPEC, 0),
            Ok(vec!["127.0.0.1:80".parse().unwrap()])
        );
        assert_eq!(
            resolve(Some("not an address"), 80, AF_UNSPEC, AI_NUMERICHOST),
            Err(EAI_NONAME)
        );
        let any = resolve(None, 8080, AF_INET, AI_PASSIVE).unwrap();
        assert_eq!(any, vec!["0.0.0.0:8080".parse().unwrap()]);
        assert!(resolve(Some("localhost"), 1, AF_UNSPEC, 0)
            .unwrap()
            .iter()
            .all(|a| a.ip().is_loopback()));
    }

    #[test]
    fn errnos_are_darwin_numbers() {
        let refused = std::io::Error::from(std::io::ErrorKind::ConnectionRefused);
        assert_eq!(errno_of(&refused), 61);
        assert_eq!(
            errno_of(&std::io::Error::from(std::io::ErrorKind::WouldBlock)),
            EAGAIN
        );
    }
}
