//! The host's clock and threads, for the runtime's own needs.
//!
//! App threads (`pthread_create`, `NSThread`, dispatch workers) start
//! through the front end's spawner (see `process::set_spawner`), because
//! each needs a CPU of its own. The runtime's helper threads, such as the
//! dispatch timer thread and URL loading's network threads, run plain
//! Rust code and start here.
//!
//! Wall-clock time (`gettimeofday`, `NSDate`, `dispatch_walltime`) comes
//! from [`Platform::now`], so a host can pin or shift it: an end-to-end
//! test can run an app on a fixed date. Deadlines and elapsed time use
//! the standard library's monotonic clock.

use std::io;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The host's clock and threads.
pub trait Platform: Send + Sync {
    /// The time of day.
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }

    /// Runs `work` on a new thread named `name`.
    fn spawn(&self, name: &str, work: Box<dyn FnOnce() + Send>) -> io::Result<()> {
        std::thread::Builder::new()
            .name(name.into())
            .spawn(work)
            .map(|_| ())
    }
}

/// [`Platform`] on the standard library.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdPlatform;

impl Platform for StdPlatform {}

/// The installed host's time of day, since the Unix epoch.
pub fn since_epoch() -> Duration {
    if let Some(d) = crate::sched::virtual_since_epoch() {
        return d;
    }
    super::current()
        .platform()
        .now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

/// Runs `work` on a new runtime thread that has entered the current
/// process. Panics if the host can't start one, as `std::thread::spawn`
/// does.
pub fn spawn(name: &str, work: impl FnOnce() + Send + 'static) {
    spawn_entering(name, crate::sched::Ticket::none(), work);
}

/// [`spawn`], for a thread that takes turns with the app's threads in a
/// deterministic run: it joins with `ticket` before doing anything else.
pub(crate) fn spawn_entering(
    name: &str,
    ticket: crate::sched::Ticket,
    work: impl FnOnce() + Send + 'static,
) {
    let process = crate::process::current();
    super::current()
        .platform()
        .spawn(
            name,
            Box::new(move || {
                let _running = ticket.enter();
                crate::process::enter(process);
                work();
            }),
        )
        .unwrap_or_else(|e| panic!("starting the {name} thread: {e}"));
}
