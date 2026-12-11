//! `kqueue` and `kevent`, for read and write readiness of sockets and
//! pipes, user events and timers.
//!
//! A queue keeps its registrations; `kevent` applies changes, then polls
//! the registrations' descriptors until one is ready or the timeout
//! passes. `EV_CLEAR` registrations report a descriptor again only once
//! its state changes, as edge-triggered kqueue does.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use super::socket::{readiness, wait_until, POLLERR, POLLHUP, POLLIN, POLLOUT};
use crate::mem;

const EVFILT_READ: i16 = -1;
const EVFILT_WRITE: i16 = -2;
const EVFILT_TIMER: i16 = -7;
const EVFILT_USER: i16 = -10;

const EV_ADD: u16 = 0x1;
const EV_DELETE: u16 = 0x2;
const EV_ENABLE: u16 = 0x4;
const EV_DISABLE: u16 = 0x8;
const EV_ONESHOT: u16 = 0x10;
const EV_CLEAR: u16 = 0x20;
const EV_RECEIPT: u16 = 0x40;
const EV_ERROR: u16 = 0x4000;
const EV_EOF: u16 = 0x8000;

/// `NOTE_TRIGGER` for `EVFILT_USER`.
const NOTE_TRIGGER: u32 = 0x0100_0000;

#[derive(Clone)]
struct Registration {
    flags: u16,
    fflags: u32,
    data: i64,
    udata: u64,
    enabled: bool,
    /// What was last reported, for `EV_CLEAR`.
    last: Option<(bool, i64)>,
    /// A triggered user event, or a timer's next firing.
    triggered: bool,
    next: Option<Instant>,
}

#[derive(Default)]
struct Queue {
    // Ordered, so events come in the same order every run.
    regs: BTreeMap<(u64, i16), Registration>,
    /// Descriptors open on the queue: `dup` adds one (mio and tokio clone
    /// their selector), and the queue goes with the last.
    fds: usize,
}

/// The queues, and the descriptors open on each.
#[derive(Default)]
struct Queues {
    queues: HashMap<u64, Queue>,
    fds: HashMap<i32, u64>,
    next: u64,
}

impl Queues {
    fn get_mut(&mut self, fd: &i32) -> Option<&mut Queue> {
        let id = self.fds.get(fd)?;
        self.queues.get_mut(id)
    }
}

crate::process_local! {
    static QUEUES: Mutex<Queues> = Mutex::new(Queues {
        queues: HashMap::new(),
        fds: HashMap::new(),
        next: 0,
    });
}

pub(super) fn close(fd: i32) -> bool {
    QUEUES.with(|q| {
        let mut q = q.lock().unwrap();
        let Some(id) = q.fds.remove(&fd) else {
            return false;
        };
        if let Some(queue) = q.queues.get_mut(&id) {
            queue.fds -= 1;
            if queue.fds == 0 {
                q.queues.remove(&id);
            }
        }
        true
    })
}

pub(super) fn is_kqueue(fd: i32) -> bool {
    QUEUES.with(|q| q.lock().unwrap().fds.contains_key(&fd))
}

/// A new descriptor on the same queue as `fd`, if `fd` is a kqueue.
pub(super) fn dup(fd: i32, to: Option<i32>) -> Option<i32> {
    let id = QUEUES.with(|q| q.lock().unwrap().fds.get(&fd).copied())?;
    let new = to.unwrap_or_else(super::stdio::allocate_fd);
    if Some(new) != Some(fd) {
        close(new);
        QUEUES.with(|q| {
            let mut q = q.lock().unwrap();
            q.fds.insert(new, id);
            if let Some(queue) = q.queues.get_mut(&id) {
                queue.fds += 1;
            }
        });
    }
    Some(new)
}

/// A `struct kevent`: ident, filter, flags, fflags, data, udata.
#[derive(Clone, Copy, Debug)]
struct Event {
    ident: u64,
    filter: i16,
    flags: u16,
    fflags: u32,
    data: i64,
    udata: u64,
}

const EVENT_SIZE: u64 = 32;

fn read_event(p: u64) -> Event {
    // SAFETY: the app passes `struct kevent`s.
    unsafe {
        Event {
            ident: mem::read(p),
            filter: mem::read(p + 8),
            flags: mem::read(p + 10),
            fflags: mem::read(p + 12),
            data: mem::read(p + 16),
            udata: mem::read(p + 24),
        }
    }
}

fn write_event(p: u64, e: Event) {
    // SAFETY: as above.
    unsafe {
        mem::write(p, e.ident);
        mem::write(p + 8, e.filter);
        mem::write(p + 10, e.flags);
        mem::write(p + 12, e.fflags);
        mem::write(p + 16, e.data);
        mem::write(p + 24, e.udata);
    }
}

/// The milliseconds of a timer's period (`data` in `fflags` units).
fn timer_period(fflags: u32, data: i64) -> Duration {
    let d = data.max(0) as u64;
    match fflags & 0xf {
        // NOTE_SECONDS, NOTE_USECONDS, NOTE_NSECONDS.
        1 => Duration::from_secs(d),
        2 => Duration::from_micros(d),
        4 => Duration::from_nanos(d),
        _ => Duration::from_millis(d),
    }
}

/// Applies one change; an error event to report, if any.
fn apply(q: &mut Queue, c: Event) -> Option<Event> {
    let key = (c.ident, c.filter);
    if c.flags & EV_DELETE != 0 {
        if q.regs.remove(&key).is_none() {
            return Some(Event {
                flags: EV_ERROR,
                data: 2,
                ..c
            });
        }
    } else if c.flags & EV_ADD != 0 || q.regs.contains_key(&key) {
        let r = q.regs.entry(key).or_insert(Registration {
            flags: c.flags,
            fflags: 0,
            data: 0,
            udata: c.udata,
            enabled: true,
            last: None,
            triggered: false,
            next: None,
        });
        if c.flags & EV_ADD != 0 {
            r.flags = c.flags;
            r.udata = c.udata;
            r.last = None;
        }
        if c.flags & EV_ENABLE != 0 {
            r.enabled = true;
        }
        if c.flags & EV_DISABLE != 0 {
            r.enabled = false;
        }
        match c.filter {
            EVFILT_USER => {
                // The low 24 bits of fflags are the user's, set by its
                // control mode.
                let user = c.fflags & 0x00ff_ffff;
                match c.fflags & 0xc000_0000 {
                    0x4000_0000 => r.fflags &= user, // NOTE_FFAND
                    0x8000_0000 => r.fflags |= user, // NOTE_FFOR
                    0xc000_0000 => r.fflags = user,  // NOTE_FFCOPY
                    _ => {}
                }
                if c.fflags & NOTE_TRIGGER != 0 {
                    r.triggered = true;
                }
            }
            EVFILT_TIMER => {
                r.fflags = c.fflags;
                r.data = c.data;
                r.next = Some(crate::sched::now() + timer_period(c.fflags, c.data));
            }
            _ => {}
        }
    } else {
        return Some(Event {
            flags: EV_ERROR,
            data: 2,
            ..c
        });
    }
    (c.flags & EV_RECEIPT != 0).then_some(Event {
        flags: EV_ERROR,
        data: 0,
        ..c
    })
}

/// The events ready now, up to `max`.
fn ready(q: &mut Queue, max: usize) -> Vec<Event> {
    let mut out = Vec::new();
    let mut done = Vec::new();
    let now = crate::sched::now();
    for (&(ident, filter), r) in q.regs.iter_mut() {
        if out.len() >= max {
            break;
        }
        if !r.enabled {
            continue;
        }
        let event = match filter {
            EVFILT_READ | EVFILT_WRITE => {
                let want = if filter == EVFILT_READ {
                    POLLIN
                } else {
                    POLLOUT
                };
                let got = readiness(ident as i32, want);
                let eof = got & (POLLHUP | POLLERR) != 0;
                let is_ready = got & (want | POLLHUP | POLLERR) != 0;
                let data = match super::pipe::readiness(ident as i32) {
                    Some((_, _, _, n)) => n as i64,
                    None => is_ready as i64,
                };
                let state = (is_ready, data);
                if !is_ready || (r.flags & EV_CLEAR != 0 && r.last == Some(state)) {
                    if !is_ready {
                        r.last = Some(state);
                    }
                    continue;
                }
                r.last = Some(state);
                Some((if eof { EV_EOF } else { 0 }, 0, data))
            }
            EVFILT_USER if r.triggered => {
                if r.flags & EV_CLEAR != 0 {
                    r.triggered = false;
                }
                Some((0, r.fflags, 0))
            }
            EVFILT_TIMER => match r.next {
                Some(t) if t <= now => {
                    let period = timer_period(r.fflags, r.data);
                    r.next = (r.flags & EV_ONESHOT == 0)
                        .then(|| now + period.max(Duration::from_micros(1)));
                    Some((0, 0, 1))
                }
                _ => None,
            },
            _ => None,
        };
        if let Some((flags, fflags, data)) = event {
            out.push(Event {
                ident,
                filter,
                flags: r.flags & (EV_ADD | EV_CLEAR | EV_ONESHOT) | flags,
                fflags,
                data,
                udata: r.udata,
            });
            if r.flags & EV_ONESHOT != 0 {
                done.push((ident, filter));
            }
        }
    }
    for k in done {
        q.regs.remove(&k);
    }
    out
}

fn kevent(m: &mut dyn Machine) -> Result<()> {
    // int kevent(int kq, const struct kevent *changes, int nchanges,
    //            struct kevent *events, int nevents, const struct timespec *timeout)
    let (kq, changes, nchanges, events, nevents, timeout) = (
        m.x(0) as i32,
        m.x(1),
        m.x(2) as i32,
        m.x(3),
        m.x(4) as i32,
        m.x(5),
    );
    let mut errors = Vec::new();
    let known = QUEUES.with(|qs| {
        let mut qs = qs.lock().unwrap();
        let q = qs.get_mut(&kq)?;
        for i in 0..nchanges.max(0) as u64 {
            if let Some(e) = apply(q, read_event(changes + i * EVENT_SIZE)) {
                errors.push(e);
            }
        }
        Some(())
    });
    if known.is_none() {
        return super::posix::fail(m, 9);
    }
    let max = nevents.max(0) as usize;
    if !errors.is_empty() || max == 0 {
        for (i, e) in errors.iter().take(max).enumerate() {
            write_event(events + i as u64 * EVENT_SIZE, *e);
        }
        return ret(m, errors.len().min(max) as u64);
    }
    let timeout = (timeout != 0).then(|| {
        // SAFETY: a struct timespec.
        let (s, ns): (i64, i64) = unsafe { (mem::read(timeout), mem::read(timeout + 8)) };
        Duration::new(s.max(0) as u64, ns.clamp(0, 999_999_999) as u32)
    });
    let mut got = Vec::new();
    wait_until(timeout, || {
        got = QUEUES.with(|qs| {
            qs.lock()
                .unwrap()
                .get_mut(&kq)
                .map(|q| ready(q, max))
                .unwrap_or_default()
        });
        got.len()
    });
    for (i, e) in got.iter().enumerate() {
        write_event(events + i as u64 * EVENT_SIZE, *e);
    }
    ret(m, got.len() as u64)
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_kqueue", |m| {
            let fd = super::stdio::allocate_fd();
            QUEUES.with(|q| {
                let mut q = q.lock().unwrap();
                let id = q.next;
                q.next += 1;
                q.fds.insert(fd, id);
                q.queues.insert(
                    id,
                    Queue {
                        fds: 1,
                        ..Queue::default()
                    },
                );
            });
            ret(m, fd as u64)
        }),
        ("_kevent", kevent),
    ]
}
