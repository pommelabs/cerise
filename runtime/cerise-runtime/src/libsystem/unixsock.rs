//! Unix-domain sockets (`AF_UNIX`), inside the process: `socket`,
//! `socketpair`, `bind`/`listen`/`accept`/`connect` on a path, and
//! `sendmsg`/`recvmsg` with `SCM_RIGHTS`.
//!
//! The app is the only process, so a connection is two in-memory queues,
//! one each way. A bound path is a name in a table, not a file. Sockets
//! share descriptor numbers with files, so `read`, `write`, `close`,
//! `dup`, `fcntl(O_NONBLOCK)` and `poll` work on them too. Descriptors
//! sent with `SCM_RIGHTS` are duplicated when sent and handed over as
//! they are when received.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use cerise_abi::{HostFn, Machine, Result};

use super::process::set_errno;
use super::socket::{POLLHUP, POLLIN, POLLOUT};
use super::{ret, ret_i};
use crate::mem;
use crate::sched::Condvar;

pub(super) const AF_UNIX: u64 = 1;
const SOCK_STREAM: u64 = 1;
const SOCK_DGRAM: u64 = 2;
const SOCK_SEQPACKET: u64 = 5;
const SOL_SOCKET: u64 = 0xffff;
const SCM_RIGHTS: i32 = 1;
const MSG_PEEK: u64 = 0x2;
const MSG_DONTWAIT: u64 = 0x80;
const MSG_TRUNC: i32 = 0x10;
const MSG_CTRUNC: i32 = 0x20;

const ENOENT: u64 = 2;
const EBADF: u64 = 9;
const EINVAL: u64 = 22;
const EPIPE: u64 = 32;
const EAGAIN: u64 = 35;
const ENOTSOCK: u64 = 38;
const EDESTADDRREQ: u64 = 39;
const EMSGSIZE: u64 = 40;
const EPROTOTYPE: u64 = 41;
const EPROTONOSUPPORT: u64 = 43;
const EAFNOSUPPORT: u64 = 47;
const EADDRINUSE: u64 = 48;
const EISCONN: u64 = 56;
const ENOTCONN: u64 = 57;
const ECONNREFUSED: u64 = 61;
const EOPNOTSUPP: u64 = 102;

/// Bytes a socket holds before senders block.
const CAPACITY: usize = 512 * 1024;

/// What one send put in the receiver's queue.
struct Msg {
    data: Vec<u8>,
    read: usize,
    /// Descriptors sent with it (`SCM_RIGHTS`), already duplicated.
    fds: Vec<i32>,
}

#[derive(Default)]
struct Sock {
    kind: u64,
    /// Descriptors on this socket, or 1 for a connection waiting in a
    /// listener's backlog.
    refs: usize,
    nonblocking: bool,
    /// The path it's bound to, as the app gave it, and as a key.
    name: Option<(String, String)>,
    listening: bool,
    /// Server ends of connections not accepted yet.
    backlog: VecDeque<u64>,
    peer: Option<u64>,
    peer_name: Option<String>,
    inbox: VecDeque<Msg>,
    queued: usize,
    /// Nothing more arrives: the peer shut down writing or closed, or
    /// this end shut down reading.
    eof: bool,
    /// Writing fails with `EPIPE`.
    write_shut: bool,
    peer_gone: bool,
}

#[derive(Default)]
struct Table {
    next: u64,
    socks: HashMap<u64, Sock>,
    fds: HashMap<i32, u64>,
    names: HashMap<String, u64>,
}

impl Table {
    fn create(&mut self, kind: u64) -> u64 {
        self.next += 1;
        let s = Sock {
            kind,
            refs: 1,
            ..Sock::default()
        };
        self.socks.insert(self.next, s);
        self.next
    }

    /// A descriptor for `id`, taking over a reference it already has.
    fn open(&mut self, id: u64) -> i32 {
        let fd = super::stdio::allocate_fd();
        self.fds.insert(fd, id);
        fd
    }

    fn sock(&mut self, fd: i32) -> std::result::Result<(u64, &mut Sock), u64> {
        let id = *self.fds.get(&fd).ok_or(EBADF)?;
        Ok((id, self.socks.get_mut(&id).ok_or(EBADF)?))
    }

    /// Drops a reference to `id`; when it was the last, the socket goes,
    /// adding the descriptors still in its queue to `orphans`.
    fn release(&mut self, id: u64, orphans: &mut Vec<i32>) {
        let Some(s) = self.socks.get_mut(&id) else {
            return;
        };
        s.refs -= 1;
        if s.refs > 0 {
            return;
        }
        let s = self.socks.remove(&id).unwrap();
        if let Some((_, key)) = &s.name {
            if self.names.get(key) == Some(&id) {
                self.names.remove(key);
            }
        }
        orphans.extend(s.inbox.into_iter().flat_map(|m| m.fds));
        for c in s.backlog {
            self.release(c, orphans);
        }
        if let Some(p) = s.peer.and_then(|p| self.socks.get_mut(&p)) {
            p.peer_gone = true;
            p.eof = true;
        }
    }
}

#[derive(Default)]
struct World {
    table: Mutex<Table>,
    changed: Condvar,
}

crate::process_local! {
    static WORLD: Arc<World> = Arc::new(World::default());
}

fn world() -> Arc<World> {
    WORLD.with(|w| w.clone())
}

impl World {
    fn lock(&self) -> MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn wait<'a>(&'a self, g: MutexGuard<'a, Table>) -> MutexGuard<'a, Table> {
        self.changed.wait(&self.table, g)
    }
}

/// Whether `fd` is a Unix-domain socket.
pub(super) fn is_unix(fd: i32) -> bool {
    world().lock().fds.contains_key(&fd)
}

fn close_all(fds: Vec<i32>) {
    for fd in fds {
        super::posix::fdio::close(fd);
    }
}

/// Closes `fd`. False if it isn't a Unix-domain socket.
pub(super) fn close(fd: i32) -> bool {
    let w = world();
    let mut orphans = Vec::new();
    {
        let mut t = w.lock();
        let Some(id) = t.fds.remove(&fd) else {
            return false;
        };
        t.release(id, &mut orphans);
    }
    w.changed.notify_all();
    close_all(orphans);
    true
}

/// A new descriptor for the socket `fd` is: `to`, or the next free one.
/// None if `fd` isn't a Unix-domain socket. The caller closes `to` first.
pub(super) fn dup(fd: i32, to: Option<i32>) -> Option<i32> {
    let w = world();
    let mut t = w.lock();
    let id = *t.fds.get(&fd)?;
    if to == Some(fd) {
        return Some(fd);
    }
    let new = to.unwrap_or_else(super::stdio::allocate_fd);
    t.fds.insert(new, id);
    t.socks.get_mut(&id)?.refs += 1;
    Some(new)
}

pub(super) fn nonblocking(fd: i32) -> Option<bool> {
    let w = world();
    let mut t = w.lock();
    t.sock(fd).ok().map(|(_, s)| s.nonblocking)
}

pub(super) fn set_nonblocking(fd: i32, on: bool) -> bool {
    let w = world();
    let mut t = w.lock();
    match t.sock(fd) {
        Ok((_, s)) => {
            s.nonblocking = on;
            true
        }
        Err(_) => false,
    }
}

/// Bytes a read would get now.
pub(super) fn available(fd: i32) -> Option<usize> {
    let w = world();
    let mut t = w.lock();
    t.sock(fd).ok().map(|(_, s)| s.queued)
}

/// What `fd` is ready for (`POLL*` bits). None if it isn't a Unix-domain
/// socket.
pub(super) fn readiness(fd: i32, want: u16) -> Option<u16> {
    let w = world();
    let t = w.lock();
    let s = t.socks.get(t.fds.get(&fd)?)?;
    let mut r = 0;
    if s.listening {
        if !s.backlog.is_empty() {
            r |= POLLIN;
        }
    } else {
        if !s.inbox.is_empty() || s.eof {
            r |= POLLIN;
        }
        if s.peer_gone {
            r |= POLLHUP | POLLOUT;
        } else if let Some(p) = s.peer.and_then(|p| t.socks.get(&p)) {
            if s.write_shut || p.queued < CAPACITY {
                r |= POLLOUT;
            }
        }
    }
    Some(r & (want | POLLHUP))
}

// ---- Sending and receiving -----------------------------------------------------------------

/// Sends `bytes` (and `fds`, already duplicated) on `fd`: the count sent.
/// A blocking stream sends everything.
fn send(fd: i32, bytes: &[u8], fds: Vec<i32>, dontwait: bool) -> std::result::Result<u64, u64> {
    let w = world();
    let mut t = w.lock();
    let mut fds = Some(fds);
    let mut sent = 0;
    loop {
        let (_, s) = t.sock(fd)?;
        let (kind, block) = (s.kind, !(s.nonblocking || dontwait));
        if s.write_shut || s.peer_gone {
            return Err(EPIPE);
        }
        let Some(peer) = s.peer else {
            return Err(if kind == SOCK_DGRAM {
                EDESTADDRREQ
            } else {
                ENOTCONN
            });
        };
        let Some(p) = t.socks.get_mut(&peer) else {
            return Err(EPIPE);
        };
        let stream = kind == SOCK_STREAM;
        if !stream && bytes.len() > CAPACITY {
            return Err(EMSGSIZE);
        }
        let rest = &bytes[sent..];
        let room = CAPACITY.saturating_sub(p.queued);
        let fits = if stream { room > 0 } else { room >= rest.len() };
        if fits || (rest.is_empty() && sent == 0) {
            let n = if stream {
                rest.len().min(room)
            } else {
                rest.len()
            };
            let fds = fds.take().unwrap_or_default();
            if n > 0 || !fds.is_empty() || !stream {
                p.inbox.push_back(Msg {
                    data: rest[..n].to_vec(),
                    read: 0,
                    fds,
                });
                p.queued += n;
            }
            sent += n;
            w.changed.notify_all();
            if sent == bytes.len() || !block {
                return Ok(sent as u64);
            }
            continue;
        }
        if !block {
            return if sent > 0 {
                Ok(sent as u64)
            } else {
                Err(EAGAIN)
            };
        }
        t = w.wait(t);
    }
}

struct Received {
    n: usize,
    fds: Vec<i32>,
    truncated: bool,
}

/// Receives into `buf` from `fd`.
fn recv(fd: i32, buf: &mut [u8], peek: bool, dontwait: bool) -> std::result::Result<Received, u64> {
    let w = world();
    let mut t = w.lock();
    loop {
        let (_, s) = t.sock(fd)?;
        if s.listening {
            return Err(ENOTCONN);
        }
        if !s.inbox.is_empty() {
            let r = if s.kind == SOCK_STREAM {
                take_stream(s, buf, peek)
            } else {
                take_message(s, buf, peek)
            };
            if !peek {
                w.changed.notify_all();
            }
            return Ok(r);
        }
        if s.eof {
            return Ok(Received {
                n: 0,
                fds: Vec::new(),
                truncated: false,
            });
        }
        if s.peer.is_none() && s.kind != SOCK_DGRAM {
            return Err(ENOTCONN);
        }
        if s.nonblocking || dontwait {
            return Err(EAGAIN);
        }
        t = w.wait(t);
    }
}

/// A stream read: bytes from as many sends as fit, but descriptors only
/// with the first, so they arrive with the bytes they were sent with.
fn take_stream(s: &mut Sock, buf: &mut [u8], peek: bool) -> Received {
    let (mut n, mut fds, mut i) = (0, Vec::new(), 0);
    while n < buf.len() || (n == 0 && buf.is_empty()) {
        let Some(msg) = s.inbox.get_mut(i) else {
            break;
        };
        if msg.read == 0 && !msg.fds.is_empty() {
            if n > 0 {
                break;
            }
            if !peek {
                fds = std::mem::take(&mut msg.fds);
            }
        }
        let k = (buf.len() - n).min(msg.data.len() - msg.read);
        buf[n..n + k].copy_from_slice(&msg.data[msg.read..msg.read + k]);
        n += k;
        if peek {
            i += 1;
        } else {
            msg.read += k;
            if msg.read < msg.data.len() {
                break;
            }
            s.inbox.pop_front();
        }
        if buf.is_empty() {
            break;
        }
    }
    if !peek {
        s.queued -= n;
    }
    Received {
        n,
        fds,
        truncated: false,
    }
}

/// A datagram read: one message, cut to fit.
fn take_message(s: &mut Sock, buf: &mut [u8], peek: bool) -> Received {
    let msg = s.inbox.front().unwrap();
    let n = buf.len().min(msg.data.len());
    buf[..n].copy_from_slice(&msg.data[..n]);
    let truncated = msg.data.len() > n;
    if peek {
        return Received {
            n,
            fds: Vec::new(),
            truncated,
        };
    }
    let msg = s.inbox.pop_front().unwrap();
    s.queued -= msg.data.len();
    Received {
        n,
        fds: msg.fds,
        truncated,
    }
}

/// `read` on a Unix-domain socket: None if `fd` isn't one.
pub(super) fn read(fd: i32, buf: &mut [u8]) -> Option<std::result::Result<u64, u64>> {
    if !is_unix(fd) {
        return None;
    }
    Some(recv(fd, buf, false, false).map(|r| {
        close_all(r.fds);
        r.n as u64
    }))
}

/// `write` on a Unix-domain socket: None if `fd` isn't one.
pub(super) fn write(fd: i32, bytes: &[u8]) -> Option<std::result::Result<u64, u64>> {
    if !is_unix(fd) {
        return None;
    }
    Some(send(fd, bytes, Vec::new(), false))
}

// ---- Addresses ----------------------------------------------------------------------------

/// The path in a `sockaddr_un` { u8 len; u8 family; char path[104]; }.
fn read_path(p: u64, len: u64) -> std::result::Result<String, u64> {
    if p == 0 || len < 2 {
        return Err(EINVAL);
    }
    // SAFETY: the caller passes `len` readable bytes.
    let b = unsafe { mem::bytes(p, len.min(106) as usize) };
    if b[1] as u64 != AF_UNIX {
        return Err(EAFNOSUPPORT);
    }
    let path = &b[2..];
    let end = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    if end == 0 {
        return Err(EINVAL);
    }
    Ok(String::from_utf8_lossy(&path[..end]).into_owned())
}

/// Writes a `sockaddr_un` for `path` (unnamed when None) to `p`, with
/// its length at `lenp` (holding the room at `p`).
fn write_name(path: Option<&str>, p: u64, lenp: u64) {
    if p == 0 || lenp == 0 {
        return;
    }
    let mut b = vec![0u8, AF_UNIX as u8];
    if let Some(path) = path {
        b.extend(path.bytes().take(103));
        b.push(0);
    }
    b[0] = b.len() as u8;
    // SAFETY: the caller passes a socklen_t at `lenp` and that many
    // writable bytes at `p`.
    unsafe {
        let room = mem::read::<u32>(lenp) as usize;
        let n = room.min(b.len());
        std::ptr::copy_nonoverlapping(b.as_ptr(), p as *mut u8, n);
        mem::write(lenp, b.len() as u32);
    }
}

// ---- The calls ----------------------------------------------------------------------------

fn fail(m: &mut dyn Machine, errno: u64) -> Result<()> {
    set_errno(errno);
    ret_i(m, -1)
}

fn done(m: &mut dyn Machine, r: std::result::Result<u64, u64>) -> Result<()> {
    match r {
        Ok(v) => ret(m, v),
        Err(e) => fail(m, e),
    }
}

fn kind_of(ty: u64, proto: u64) -> std::result::Result<u64, u64> {
    match (ty, proto) {
        (SOCK_STREAM | SOCK_DGRAM | SOCK_SEQPACKET, 0) => Ok(ty),
        (SOCK_STREAM | SOCK_DGRAM | SOCK_SEQPACKET, _) => Err(EPROTONOSUPPORT),
        _ => Err(EPROTOTYPE),
    }
}

/// `socket(AF_UNIX, type, protocol)`.
pub(super) fn socket(m: &mut dyn Machine) -> Result<()> {
    let (ty, proto) = (m.x(1) as u32 as u64, m.x(2) as u32 as u64);
    let r = kind_of(ty, proto).map(|kind| {
        let w = world();
        let mut t = w.lock();
        let id = t.create(kind);
        t.open(id) as u64
    });
    done(m, r)
}

/// `socketpair(domain, type, protocol, int sv[2])`.
fn socketpair(m: &mut dyn Machine) -> Result<()> {
    let (domain, ty, proto, sv) = (
        m.x(0) as u32 as u64,
        m.x(1) as u32 as u64,
        m.x(2) as u32 as u64,
        m.x(3),
    );
    if domain != AF_UNIX {
        return fail(m, EOPNOTSUPP);
    }
    let kind = match kind_of(ty, proto) {
        Ok(k) => k,
        Err(e) => return fail(m, e),
    };
    let (a, b) = pair(kind);
    // SAFETY: the caller passes an int[2].
    unsafe {
        mem::write(sv, a);
        mem::write(sv + 4, b);
    }
    ret(m, 0)
}

/// Two connected sockets.
fn pair(kind: u64) -> (i32, i32) {
    let w = world();
    let mut t = w.lock();
    let (a, b) = (t.create(kind), t.create(kind));
    t.socks.get_mut(&a).unwrap().peer = Some(b);
    t.socks.get_mut(&b).unwrap().peer = Some(a);
    (t.open(a), t.open(b))
}

fn bind(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, len) = (m.x(0) as i32, m.x(1), m.x(2));
    let r = read_path(p, len).and_then(|path| {
        let key = super::cwd::absolute(&path);
        let w = world();
        let mut t = w.lock();
        if t.names.contains_key(&key) {
            return Err(EADDRINUSE);
        }
        let (id, s) = t.sock(fd)?;
        if s.name.is_some() {
            return Err(EINVAL);
        }
        s.name = Some((path, key.clone()));
        t.names.insert(key, id);
        Ok(0)
    });
    done(m, r)
}

fn listen(m: &mut dyn Machine) -> Result<()> {
    let fd = m.x(0) as i32;
    let w = world();
    let r = (|| {
        let mut t = w.lock();
        let (_, s) = t.sock(fd)?;
        if s.kind == SOCK_DGRAM {
            return Err(EOPNOTSUPP);
        }
        if s.name.is_none() || s.peer.is_some() {
            return Err(EINVAL);
        }
        s.listening = true;
        Ok(0)
    })();
    done(m, r)
}

fn connect(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, len) = (m.x(0) as i32, m.x(1), m.x(2));
    let r = read_path(p, len).and_then(|path| {
        let key = super::cwd::absolute(&path);
        let w = world();
        let mut t = w.lock();
        let (me, s) = t.sock(fd)?;
        if s.peer.is_some() || s.listening {
            return Err(EISCONN);
        }
        let (kind, my_name) = (s.kind, s.name.as_ref().map(|n| n.0.clone()));
        let Some(&target) = t.names.get(&key) else {
            return Err(ENOENT);
        };
        let l = &t.socks[&target];
        if !l.listening {
            return Err(ECONNREFUSED);
        }
        if l.kind != kind {
            return Err(EPROTOTYPE);
        }
        let their_name = l.name.clone();
        let server = t.create(kind);
        let srv = t.socks.get_mut(&server).unwrap();
        srv.peer = Some(me);
        srv.peer_name = my_name;
        srv.name = their_name.clone();
        let s = t.socks.get_mut(&me).unwrap();
        s.peer = Some(server);
        s.peer_name = their_name.map(|n| n.0);
        t.socks.get_mut(&target).unwrap().backlog.push_back(server);
        w.changed.notify_all();
        Ok(0)
    });
    done(m, r)
}

fn accept(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, lenp) = (m.x(0) as i32, m.x(1), m.x(2));
    let w = world();
    let mut t = w.lock();
    loop {
        let (_, s) = match t.sock(fd) {
            Ok(s) => s,
            Err(e) => {
                drop(t);
                return fail(m, e);
            }
        };
        if !s.listening {
            drop(t);
            return fail(m, EINVAL);
        }
        if let Some(c) = s.backlog.pop_front() {
            let new = t.open(c);
            let peer = t.socks[&c].peer_name.clone();
            drop(t);
            write_name(peer.as_deref(), p, lenp);
            return ret(m, new as u64);
        }
        if s.nonblocking {
            drop(t);
            return fail(m, EAGAIN);
        }
        t = w.wait(t);
    }
}

fn shutdown(m: &mut dyn Machine) -> Result<()> {
    let (fd, how) = (m.x(0) as i32, m.x(1) as u32);
    let w = world();
    let r = (|| {
        let mut t = w.lock();
        let (_, s) = t.sock(fd)?;
        let Some(peer) = s.peer else {
            return Err(ENOTCONN);
        };
        if how != 1 {
            s.eof = true;
        }
        if how != 0 {
            s.write_shut = true;
            if let Some(p) = t.socks.get_mut(&peer) {
                p.eof = true;
            }
        }
        w.changed.notify_all();
        Ok(0)
    })();
    done(m, r)
}

fn name(m: &mut dyn Machine, peer: bool) -> Result<()> {
    let (fd, p, lenp) = (m.x(0) as i32, m.x(1), m.x(2));
    let r = {
        let w = world();
        let mut t = w.lock();
        t.sock(fd).and_then(|(_, s)| {
            if peer {
                match (&s.peer, s.peer_gone) {
                    (Some(_), false) => Ok(s.peer_name.clone()),
                    _ => Err(ENOTCONN),
                }
            } else {
                Ok(s.name.as_ref().map(|n| n.0.clone()))
            }
        })
    };
    match r {
        Ok(path) => {
            write_name(path.as_deref(), p, lenp);
            ret(m, 0)
        }
        Err(e) => fail(m, e),
    }
}

fn getsockopt(m: &mut dyn Machine) -> Result<()> {
    let (fd, level, opt, p, lenp) = (
        m.x(0) as i32,
        m.x(1) as u32 as u64,
        m.x(2) as u32 as u64,
        m.x(3),
        m.x(4),
    );
    let w = world();
    let v = {
        let mut t = w.lock();
        match t.sock(fd) {
            Ok((_, s)) => match (level, opt) {
                (SOL_SOCKET, 0x1008) => Some(s.kind as i32), // SO_TYPE
                (SOL_SOCKET, 0x1001 | 0x1002) => Some(CAPACITY as i32), // SO_SNDBUF, SO_RCVBUF
                (SOL_SOCKET, 0x1020) => Some(s.queued as i32), // SO_NREAD
                (SOL_SOCKET, 0x2) => Some(s.listening as i32), // SO_ACCEPTCONN
                // SO_ERROR and the rest: nothing to report.
                (SOL_SOCKET, _) => Some(0),
                // SOL_LOCAL options (LOCAL_PEERCRED, LOCAL_PEERPID...):
                // zeros.
                _ => None,
            },
            Err(e) => {
                drop(t);
                return fail(m, e);
            }
        }
    };
    if p != 0 && lenp != 0 {
        // SAFETY: the caller passes a buffer of *lenp bytes at `p`.
        unsafe {
            let room = mem::read::<u32>(lenp) as usize;
            match v {
                Some(v) if room >= 4 => {
                    mem::write(p, v);
                    mem::write(lenp, 4u32);
                }
                _ => std::ptr::write_bytes(p as *mut u8, 0, room),
            }
        }
    }
    ret(m, 0)
}

/// `iovec`s as (address, length).
fn iovecs(p: u64, count: u64) -> Vec<(u64, usize)> {
    (0..count)
        .map(|i| {
            // SAFETY: the caller passes `count` iovecs.
            unsafe {
                (
                    mem::read::<u64>(p + i * 16),
                    mem::read::<u64>(p + i * 16 + 8) as usize,
                )
            }
        })
        .collect()
}

// Darwin's `struct msghdr`: name (0), namelen (8), iov (16), iovlen (24),
// control (32), controllen (40), flags (44). `struct cmsghdr`: len,
// level, type, then the data, 4-byte aligned.
const CMSG_HEADER: u64 = 12;

fn align4(n: u64) -> u64 {
    (n + 3) & !3
}

/// The descriptors in a `msghdr`'s `SCM_RIGHTS` messages.
fn rights_in(control: u64, len: u64) -> Vec<i32> {
    let mut out = Vec::new();
    let mut off = 0;
    while control != 0 && off + CMSG_HEADER <= len {
        // SAFETY: the caller passes `len` bytes of control messages.
        let (clen, level, ty): (u32, i32, i32) = unsafe {
            (
                mem::read(control + off),
                mem::read(control + off + 4),
                mem::read(control + off + 8),
            )
        };
        let clen = clen as u64;
        if clen < CMSG_HEADER || off + clen > len {
            break;
        }
        if level as u64 == SOL_SOCKET && ty == SCM_RIGHTS {
            for i in 0..(clen - CMSG_HEADER) / 4 {
                // SAFETY: inside this control message.
                out.push(unsafe { mem::read::<i32>(control + off + CMSG_HEADER + 4 * i) });
            }
        }
        off += align4(clen);
    }
    out
}

fn sendmsg(m: &mut dyn Machine) -> Result<()> {
    let (fd, msg, flags) = (m.x(0) as i32, m.x(1), m.x(2));
    if !is_unix(fd) {
        return super::socket::sendmsg_host(m);
    }
    // SAFETY: the caller passes a msghdr.
    let (iov, iovlen, control, controllen): (u64, i32, u64, u32) = unsafe {
        (
            mem::read(msg + 16),
            mem::read(msg + 24),
            mem::read(msg + 32),
            mem::read(msg + 40),
        )
    };
    let mut bytes = Vec::new();
    for (p, n) in iovecs(iov, iovlen.max(0) as u64) {
        // SAFETY: each iovec names readable bytes.
        bytes.extend(unsafe { mem::bytes(p, n) });
    }
    let mut fds = Vec::new();
    for f in rights_in(control, controllen as u64) {
        match super::posix::dup_any(f) {
            Some(d) => fds.push(d),
            None => {
                close_all(fds);
                return fail(m, EBADF);
            }
        }
    }
    let r = send(fd, &bytes, fds.clone(), flags & MSG_DONTWAIT != 0);
    if r.is_err() {
        close_all(fds);
    }
    done(m, r)
}

fn recvmsg(m: &mut dyn Machine) -> Result<()> {
    let (fd, msg, flags) = (m.x(0) as i32, m.x(1), m.x(2));
    if !is_unix(fd) {
        return super::socket::recvmsg_host(m);
    }
    // SAFETY: the caller passes a msghdr.
    let (name, iov, iovlen, control, controllen): (u64, u64, i32, u64, u32) = unsafe {
        (
            mem::read(msg),
            mem::read(msg + 16),
            mem::read(msg + 24),
            mem::read(msg + 32),
            mem::read(msg + 40),
        )
    };
    let vecs = iovecs(iov, iovlen.max(0) as u64);
    let mut buf = vec![0u8; vecs.iter().map(|v| v.1).sum()];
    let r = match recv(
        fd,
        &mut buf,
        flags & MSG_PEEK != 0,
        flags & MSG_DONTWAIT != 0,
    ) {
        Ok(r) => r,
        Err(e) => return fail(m, e),
    };
    let mut off = 0;
    for (p, n) in vecs {
        let k = n.min(r.n - off);
        // SAFETY: each iovec names writable bytes.
        unsafe { std::ptr::copy_nonoverlapping(buf[off..].as_ptr(), p as *mut u8, k) };
        off += k;
    }
    let mut out_flags = if r.truncated { MSG_TRUNC } else { 0 };
    let mut fds = r.fds;
    let mut used = 0u32;
    if !fds.is_empty() {
        let room = if control == 0 {
            0
        } else {
            (controllen as u64).saturating_sub(CMSG_HEADER) / 4
        };
        let fit = fds.len().min(room as usize);
        if fit < fds.len() {
            out_flags |= MSG_CTRUNC;
            close_all(fds.split_off(fit));
        }
        if fit > 0 {
            let clen = CMSG_HEADER + 4 * fit as u64;
            // SAFETY: `control` holds `controllen` writable bytes, and
            // `clen` fits.
            unsafe {
                mem::write(control, clen as u32);
                mem::write(control + 4, SOL_SOCKET as i32);
                mem::write(control + 8, SCM_RIGHTS);
                for (i, f) in fds.iter().enumerate() {
                    mem::write(control + CMSG_HEADER + 4 * i as u64, *f);
                }
            }
            used = clen as u32;
        }
    }
    // SAFETY: the caller passes a msghdr.
    unsafe {
        if name != 0 {
            mem::write(msg + 8, 0u32);
        }
        mem::write(msg + 40, used);
        mem::write(msg + 44, out_flags);
    }
    ret(m, r.n as u64)
}

/// `recv`, `recvfrom` (the sender is unnamed), `send` and `sendto` (the
/// address is ignored: only connected sockets send).
fn recv_call(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, n, flags, from, lenp) = (
        m.x(0) as i32,
        m.x(1),
        m.x(2) as usize,
        m.x(3),
        m.x(4),
        m.x(5),
    );
    let buf = super::posix::buffer(p, n);
    match recv(fd, buf, flags & MSG_PEEK != 0, flags & MSG_DONTWAIT != 0) {
        Ok(r) => {
            close_all(r.fds);
            if from != 0 && lenp != 0 {
                // SAFETY: the caller passes a socklen_t.
                unsafe { mem::write(lenp, 0u32) };
            }
            ret(m, r.n as u64)
        }
        Err(e) => fail(m, e),
    }
}

fn send_call(m: &mut dyn Machine) -> Result<()> {
    let (fd, p, n, flags) = (m.x(0) as i32, m.x(1), m.x(2) as usize, m.x(3));
    // SAFETY: the caller passes `n` readable bytes.
    let bytes = unsafe { mem::bytes(p, n) };
    let r = send(fd, &bytes, Vec::new(), flags & MSG_DONTWAIT != 0);
    done(m, r)
}

/// `ioctl(fd, FIONREAD/FIONBIO, int *)` on sockets and pipes. Others
/// fail with `ENOTTY`, as there are no devices.
fn ioctl(m: &mut dyn Machine) -> Result<()> {
    const FIONREAD: u64 = 0x4004_667f;
    const FIONBIO: u64 = 0x8004_667e;
    const ENOTTY: u64 = 25;
    let (fd, req) = (m.x(0) as i32, m.x(1) as u32 as u64);
    // The third argument is variadic: on the stack.
    // SAFETY: ioctl's third argument (on the stack) is a pointer here.
    let arg: u64 = unsafe { mem::read(m.sp()) };
    match req {
        FIONREAD => {
            let n = available(fd)
                .or_else(|| super::pipe::readiness(fd).map(|r| r.3))
                .or_else(|| super::socket::is_socket(fd).then_some(0));
            match n {
                // SAFETY: the caller passes an int.
                Some(n) => unsafe {
                    mem::write(arg, n as i32);
                    ret(m, 0)
                },
                None => fail(m, ENOTTY),
            }
        }
        FIONBIO => {
            // SAFETY: the caller passes an int.
            let on = unsafe { mem::read::<i32>(arg) } != 0;
            if set_nonblocking(fd, on)
                || super::pipe::set_nonblocking(fd, on)
                || super::socket::set_nonblocking(fd, on)
            {
                ret(m, 0)
            } else {
                fail(m, ENOTTY)
            }
        }
        _ => fail(m, ENOTTY),
    }
}

/// The calls `socket.rs` hands over for Unix-domain sockets, by name.
pub(super) fn call(function: &str) -> Option<HostFn> {
    Some(match function {
        "_connect" => connect as HostFn,
        "_bind" => bind,
        "_listen" => listen,
        "_accept" => accept,
        "_shutdown" => shutdown,
        "_recv" | "_recvfrom" => recv_call,
        "_send" | "_sendto" => send_call,
        "_getsockname" => |m| name(m, false),
        "_getpeername" => |m| name(m, true),
        "_setsockopt" => |m| {
            if is_unix(m.x(0) as i32) {
                ret(m, 0)
            } else {
                fail(m, ENOTSOCK)
            }
        },
        "_getsockopt" => getsockopt,
        _ => return None,
    })
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_socketpair", socketpair as HostFn),
        ("_sendmsg", sendmsg),
        ("_recvmsg", recvmsg),
        ("_ioctl", ioctl),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_carries_bytes_both_ways_then_ends() {
        let (a, b) = pair(SOCK_STREAM);
        assert_eq!(write(a, b"ping"), Some(Ok(4)));
        assert_eq!(write(b, b"pong!"), Some(Ok(5)));
        let mut buf = [0u8; 16];
        assert_eq!(read(b, &mut buf), Some(Ok(4)));
        assert_eq!(&buf[..4], b"ping");
        assert_eq!(readiness(a, POLLIN | POLLOUT), Some(POLLIN | POLLOUT));
        assert_eq!(read(a, &mut buf[..3]), Some(Ok(3)));
        assert_eq!(read(a, &mut buf), Some(Ok(2)));
        assert_eq!(&buf[..2], b"g!");
        set_nonblocking(a, true);
        assert_eq!(read(a, &mut buf), Some(Err(EAGAIN)));
        assert!(close(b));
        assert_eq!(read(a, &mut buf), Some(Ok(0)));
        assert_eq!(write(a, b"x"), Some(Err(EPIPE)));
        assert!(readiness(a, POLLIN).unwrap() & POLLHUP != 0);
        assert!(close(a));
        assert!(!is_unix(a));
    }

    #[test]
    fn descriptors_arrive_with_their_bytes() {
        let (a, b) = pair(SOCK_STREAM);
        let (c, d) = pair(SOCK_STREAM);
        send(a, b"one", Vec::new(), false).unwrap();
        let passed = dup(c, None).unwrap();
        send(a, b"two", vec![passed], false).unwrap();
        let mut buf = [0u8; 16];
        let r = recv(b, &mut buf, false, false).unwrap();
        assert_eq!((&buf[..r.n], r.fds.len()), (&b"one"[..], 0));
        let r = recv(b, &mut buf, false, false).unwrap();
        assert_eq!(
            (&buf[..r.n], r.fds.as_slice()),
            (&b"two"[..], &[passed][..])
        );
        // The received descriptor is the same socket as `c`.
        close(c);
        assert_eq!(write(passed, b"hi"), Some(Ok(2)));
        assert_eq!(read(d, &mut buf), Some(Ok(2)));
        for fd in [a, b, d, passed] {
            close(fd);
        }
    }

    #[test]
    fn datagrams_keep_their_boundaries() {
        let (a, b) = pair(SOCK_DGRAM);
        send(a, b"abc", Vec::new(), false).unwrap();
        send(a, b"de", Vec::new(), false).unwrap();
        let mut buf = [0u8; 2];
        let r = recv(b, &mut buf, false, false).unwrap();
        assert!(r.truncated && r.n == 2);
        let r = recv(b, &mut buf, false, false).unwrap();
        assert!(!r.truncated && &buf[..r.n] == b"de");
        close(a);
        close(b);
    }
}
