//! Pipes, inside the process: a byte queue with a read end and a write
//! end, each its own descriptor. Reads block until there are bytes or no
//! writers are left, unless the end is non-blocking.

use crate::sched::Condvar;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::mem;

#[derive(Default)]
struct State {
    data: VecDeque<u8>,
    readers: usize,
    writers: usize,
}

#[derive(Default)]
struct Pipe {
    state: Mutex<State>,
    changed: Condvar,
}

struct End {
    pipe: Arc<Pipe>,
    write: bool,
    nonblocking: bool,
}

crate::process_local! {
    static ENDS: Mutex<HashMap<i32, End>> = Mutex::new(HashMap::new());
}

/// Bytes a pipe holds before writers block (as on Darwin).
const CAPACITY: usize = 64 * 1024;

fn end(fd: i32) -> Option<(Arc<Pipe>, bool, bool)> {
    ENDS.with(|e| {
        e.lock()
            .unwrap()
            .get(&fd)
            .map(|e| (e.pipe.clone(), e.write, e.nonblocking))
    })
}

pub(super) fn is_pipe(fd: i32) -> bool {
    end(fd).is_some()
}

/// Closes pipe end `fd`. False if it isn't one.
pub(super) fn close(fd: i32) -> bool {
    let Some(e) = ENDS.with(|e| e.lock().unwrap().remove(&fd)) else {
        return false;
    };
    let mut s = e.pipe.state.lock().unwrap();
    if e.write {
        s.writers -= 1;
    } else {
        s.readers -= 1;
    }
    e.pipe.changed.notify_all();
    true
}

/// `read` on a pipe end.
pub(super) fn read(fd: i32, buf: &mut [u8]) -> Option<std::io::Result<u64>> {
    let (pipe, write, nonblocking) = end(fd)?;
    if write {
        return Some(Err(std::io::ErrorKind::PermissionDenied.into()));
    }
    let mut s = pipe.state.lock().unwrap();
    while s.data.is_empty() && s.writers > 0 {
        if nonblocking {
            return Some(Err(std::io::ErrorKind::WouldBlock.into()));
        }
        s = pipe.changed.wait(&pipe.state, s);
    }
    let n = buf.len().min(s.data.len());
    for (b, d) in buf.iter_mut().zip(s.data.drain(..n)) {
        *b = d;
    }
    pipe.changed.notify_all();
    Some(Ok(n as u64))
}

/// `write` on a pipe end.
pub(super) fn write(fd: i32, bytes: &[u8]) -> Option<std::io::Result<u64>> {
    let (pipe, write, nonblocking) = end(fd)?;
    if !write {
        return Some(Err(std::io::ErrorKind::PermissionDenied.into()));
    }
    let mut s = pipe.state.lock().unwrap();
    if s.readers == 0 {
        return Some(Err(std::io::ErrorKind::BrokenPipe.into()));
    }
    while s.data.len() >= CAPACITY {
        if nonblocking {
            return Some(Err(std::io::ErrorKind::WouldBlock.into()));
        }
        s = pipe.changed.wait(&pipe.state, s);
    }
    let n = bytes.len().min(CAPACITY - s.data.len());
    s.data.extend(&bytes[..n]);
    pipe.changed.notify_all();
    Some(Ok(n as u64))
}

pub(super) fn nonblocking(fd: i32) -> Option<bool> {
    end(fd).map(|e| e.2)
}

pub(super) fn set_nonblocking(fd: i32, on: bool) -> bool {
    ENDS.with(|e| match e.lock().unwrap().get_mut(&fd) {
        Some(end) => {
            end.nonblocking = on;
            true
        }
        None => false,
    })
}

/// What a pipe end is ready for (`POLL*` bits) and how many bytes a read
/// would get.
pub(super) fn readiness(fd: i32) -> Option<(bool, bool, bool, usize)> {
    let (pipe, write, _) = end(fd)?;
    let s = pipe.state.lock().unwrap();
    Some(if write {
        (
            false,
            s.data.len() < CAPACITY,
            s.readers == 0,
            CAPACITY - s.data.len(),
        )
    } else {
        (
            !s.data.is_empty() || s.writers == 0,
            false,
            s.writers == 0,
            s.data.len(),
        )
    })
}

fn pipe(m: &mut dyn Machine) -> Result<()> {
    let fds = m.x(0);
    let p = Arc::new(Pipe::default());
    {
        let mut s = p.state.lock().unwrap();
        s.readers = 1;
        s.writers = 1;
    }
    let (r, w) = (super::stdio::allocate_fd(), super::stdio::allocate_fd());
    ENDS.with(|e| {
        let mut e = e.lock().unwrap();
        e.insert(
            r,
            End {
                pipe: p.clone(),
                write: false,
                nonblocking: false,
            },
        );
        e.insert(
            w,
            End {
                pipe: p,
                write: true,
                nonblocking: false,
            },
        );
    });
    // SAFETY: the app passes an int[2].
    unsafe {
        mem::write(fds, r);
        mem::write(fds + 4, w);
    }
    ret(m, 0)
}

/// `pipe2(fds, flags)`: a pipe whose ends start non-blocking when `flags`
/// has `O_NONBLOCK`. Nothing is executed, so `O_CLOEXEC` changes nothing.
fn pipe2(m: &mut dyn Machine) -> Result<()> {
    const O_NONBLOCK: u64 = 0x4;
    let (fds, flags) = (m.x(0), m.x(1));
    pipe(m)?;
    if flags & O_NONBLOCK != 0 {
        // SAFETY: `pipe` just filled the caller's int[2].
        let (r, w) = unsafe { (mem::read::<i32>(fds), mem::read::<i32>(fds + 4)) };
        set_nonblocking(r, true);
        set_nonblocking(w, true);
    }
    Ok(())
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![("_pipe", pipe), ("_pipe2", pipe2)]
}
