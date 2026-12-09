//! Wake-ups at a precise time, for waits that must not be stretched.
//!
//! macOS coalesces timers: when the machine is idle (a headless Mac with
//! no one at it), a 13ms `pthread_cond_timedwait`, `nanosleep` or
//! `std::thread::sleep` can return 50 to 100ms late. The main run loop
//! waits for the next screen refresh that way, so frames came at about
//! 20 a second instead of 60. A kqueue timer marked `NOTE_CRITICAL`
//! ("the system does minimal timer coalescing", kqueue(2)) still fires on
//! time, so on macOS one helper thread waits on such timers and runs the
//! wake-ups that are due; the waiter itself keeps waiting on its
//! condition variable, which the wake-up notifies.
//!
//! Elsewhere (Linux and Windows don't stretch short waits like this) a
//! wake-up is never scheduled: [`wake_at`] does nothing.

use std::time::Instant;

/// Runs `wake` at `at` (or soon after, never early), on a helper thread.
/// A wake-up that turns out not to be needed must be harmless.
pub fn wake_at(at: Instant, wake: Box<dyn FnOnce() + Send>) {
    #[cfg(target_os = "macos")]
    mac::wake_at(at, wake);
    #[cfg(not(target_os = "macos"))]
    let _ = (at, wake);
}

#[cfg(target_os = "macos")]
mod mac {
    use std::sync::{Mutex, OnceLock};
    use std::time::Instant;

    /// `struct kevent` (kqueue(2)), on 64-bit hosts.
    #[repr(C)]
    struct KEvent {
        ident: usize,
        filter: i16,
        flags: u16,
        fflags: u32,
        data: isize,
        udata: *mut std::ffi::c_void,
    }

    // kqueue(2).
    const EVFILT_TIMER: i16 = -7;
    const EVFILT_USER: i16 = -10;
    const EV_ADD: u16 = 0x0001;
    const EV_ONESHOT: u16 = 0x0010;
    const EV_CLEAR: u16 = 0x0020;
    const NOTE_TRIGGER: u32 = 0x0100_0000;
    const NOTE_USECONDS: u32 = 0x0000_0002;
    const NOTE_CRITICAL: u32 = 0x0000_0020;

    unsafe extern "C" {
        fn kqueue() -> i32;
        fn kevent(
            kq: i32,
            changes: *const KEvent,
            nchanges: i32,
            events: *mut KEvent,
            nevents: i32,
            timeout: *const std::ffi::c_void,
        ) -> i32;
    }

    fn change(ident: usize, filter: i16, flags: u16, fflags: u32, data: isize) -> KEvent {
        KEvent {
            ident,
            filter,
            flags,
            fflags,
            data,
            udata: std::ptr::null_mut(),
        }
    }

    type Wake = Box<dyn FnOnce() + Send>;

    struct Waker {
        kq: i32,
        due: Mutex<Vec<(Instant, Wake)>>,
    }

    /// The helper thread's queue, started on first use. None if the host
    /// has no kqueue to give.
    fn waker() -> Option<&'static Waker> {
        static WAKER: OnceLock<Option<Waker>> = OnceLock::new();
        WAKER
            .get_or_init(|| {
                // SAFETY: plain system calls; the kevent array is local.
                let kq = unsafe { kqueue() };
                if kq < 0 {
                    return None;
                }
                let user = change(1, EVFILT_USER, EV_ADD | EV_CLEAR, 0, 0);
                // SAFETY: as above.
                if unsafe { kevent(kq, &user, 1, std::ptr::null_mut(), 0, std::ptr::null()) } < 0 {
                    return None;
                }
                let started = std::thread::Builder::new()
                    .name("precise wake-ups".into())
                    .spawn(run);
                started.ok().map(|_| Waker {
                    kq,
                    due: Mutex::new(Vec::new()),
                })
            })
            .as_ref()
    }

    pub(super) fn wake_at(at: Instant, wake: Wake) {
        let Some(w) = waker() else {
            return;
        };
        w.due.lock().unwrap().push((at, wake));
        // Have the helper thread look at its timers again.
        let poke = change(1, EVFILT_USER, 0, NOTE_TRIGGER, 0);
        // SAFETY: as in `waker`.
        unsafe { kevent(w.kq, &poke, 1, std::ptr::null_mut(), 0, std::ptr::null()) };
    }

    /// The helper thread: runs what is due, then sleeps until the next
    /// wake-up on a critical timer, or until poked about a new one.
    fn run() {
        let w = loop {
            if let Some(w) = waker() {
                break w;
            }
            std::thread::yield_now();
        };
        loop {
            let now = Instant::now();
            let (ready, next) = {
                let mut due = w.due.lock().unwrap();
                let mut ready = Vec::new();
                let mut i = 0;
                while i < due.len() {
                    if due[i].0 <= now {
                        ready.push(due.swap_remove(i).1);
                    } else {
                        i += 1;
                    }
                }
                (ready, due.iter().map(|d| d.0).min())
            };
            for wake in ready {
                wake();
            }
            let mut changes = Vec::new();
            if let Some(next) = next {
                let micros = next.saturating_duration_since(Instant::now()).as_micros();
                let micros = isize::try_from(micros.max(1)).unwrap_or(isize::MAX);
                changes.push(change(
                    2,
                    EVFILT_TIMER,
                    EV_ADD | EV_ONESHOT,
                    NOTE_USECONDS | NOTE_CRITICAL,
                    micros,
                ));
            }
            let mut out = change(0, 0, 0, 0, 0);
            // SAFETY: `changes` and `out` live across the call.
            unsafe {
                kevent(
                    w.kq,
                    changes.as_ptr(),
                    changes.len() as i32,
                    &mut out,
                    1,
                    std::ptr::null(),
                )
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn wakes_no_earlier_than_asked() {
        let (tx, rx) = mpsc::channel();
        let at = Instant::now() + Duration::from_millis(5);
        wake_at(at, Box::new(move || tx.send(Instant::now()).unwrap()));
        if cfg!(target_os = "macos") {
            let woke = rx.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(woke >= at);
        }
    }
}
