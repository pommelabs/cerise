//! NSDate and the clock behind it.
//!
//! A date is a number of seconds since the reference date, 1 January 2001
//! UTC, as `CFAbsoluteTime` counts. Waits on a date turn it into a host
//! deadline on the monotonic clock.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cerise_abi::{HostFn, Machine, Result};

use super::{ret, ret_bool, string};
use crate::objc::{self, Class, Id, Payload};

/// Seconds from 1970 to the reference date.
pub const UNIX_TO_REFERENCE: f64 = 978_307_200.0;
/// `+[NSDate distantFuture]`: the year 4001.
pub const DISTANT_FUTURE: f64 = 63_113_904_000.0;
/// `+[NSDate distantPast]`: the year 1 BC.
pub const DISTANT_PAST: f64 = -63_114_076_800.0;

/// The current time, in seconds since the reference date.
pub fn now() -> f64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    since.as_secs_f64() - UNIX_TO_REFERENCE
}

/// The host deadline for a time `seconds` from now, or `None` if it is too
/// far away to matter (such as `distantFuture`).
pub fn deadline_in(seconds: f64) -> Option<Instant> {
    if !seconds.is_finite() || seconds > 1e9 {
        return None;
    }
    Some(Instant::now() + Duration::from_secs_f64(seconds.max(0.0)))
}

/// The host deadline for a reference-date time.
pub fn deadline_at(time: f64) -> Option<Instant> {
    deadline_in(time - now())
}

#[derive(Default)]
pub struct DateData {
    pub time: f64,
}

impl Payload for DateData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CLASS: crate::process::Cell<Class> = const { crate::process::Cell::new(0) };
}

/// A new autoreleased date.
pub fn date(time: f64) -> Id {
    let obj = objc::create_instance(CLASS.with(|c| c.get()));
    objc::payload(obj, |d: &mut DateData| d.time = time);
    objc::autorelease(obj)
}

/// The time of an NSDate, if `obj` is one.
pub fn time_of(obj: Id) -> Option<f64> {
    if obj == 0 {
        return None;
    }
    objc::try_payload(obj, |d: &mut DateData| d.time)
}

fn ret_f(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

fn set(m: &mut dyn Machine, time: f64) -> Result<()> {
    let obj = m.x(0);
    objc::payload(obj, |d: &mut DateData| d.time = time);
    ret(m, obj)
}

fn this(m: &dyn Machine) -> f64 {
    time_of(m.x(0)).unwrap_or(0.0)
}

fn other(m: &dyn Machine) -> f64 {
    time_of(m.x(2)).unwrap_or(0.0)
}

fn compare(a: f64, b: f64) -> u64 {
    match a.partial_cmp(&b) {
        Some(std::cmp::Ordering::Less) => -1i64 as u64,
        Some(std::cmp::Ordering::Greater) => 1,
        _ => 0,
    }
}

/// `2001-01-01 00:00:00 +0000`, as `-[NSDate description]` writes dates.
pub fn describe(time: f64) -> String {
    let secs = (time + UNIX_TO_REFERENCE).floor() as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil date from days since 1970 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} +0000",
        rem / 3600,
        rem / 60 % 60,
        rem % 60
    )
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSDate", Some(nsobject), true);
    CLASS.with(|c| c.set(cls));
    for (sel, f) in [
        ("date", (|m| ret(m, date(now()))) as HostFn),
        ("now", |m| ret(m, date(now()))),
        ("distantFuture", |m| ret(m, date(DISTANT_FUTURE))),
        ("distantPast", |m| ret(m, date(DISTANT_PAST))),
        ("dateWithTimeIntervalSinceNow:", |m| {
            let t = now() + m.d(0);
            ret(m, date(t))
        }),
        ("dateWithTimeIntervalSince1970:", |m| {
            let t = m.d(0) - UNIX_TO_REFERENCE;
            ret(m, date(t))
        }),
        ("dateWithTimeIntervalSinceReferenceDate:", |m| {
            let t = m.d(0);
            ret(m, date(t))
        }),
        ("dateWithTimeInterval:sinceDate:", |m| {
            let t = other(m) + m.d(0);
            ret(m, date(t))
        }),
        ("timeIntervalSinceReferenceDate", |m| ret_f(m, now())),
    ] {
        cm(cls, sel, f);
    }
    for (sel, f) in [
        ("init", (|m| set(m, now())) as HostFn),
        ("initWithTimeIntervalSinceNow:", |m| {
            let t = now() + m.d(0);
            set(m, t)
        }),
        ("initWithTimeIntervalSince1970:", |m| {
            let t = m.d(0) - UNIX_TO_REFERENCE;
            set(m, t)
        }),
        ("initWithTimeIntervalSinceReferenceDate:", |m| {
            let t = m.d(0);
            set(m, t)
        }),
        ("initWithTimeInterval:sinceDate:", |m| {
            let t = other(m) + m.d(0);
            set(m, t)
        }),
        ("timeIntervalSinceReferenceDate", |m| {
            let t = this(m);
            ret_f(m, t)
        }),
        ("timeIntervalSince1970", |m| {
            let t = this(m) + UNIX_TO_REFERENCE;
            ret_f(m, t)
        }),
        ("timeIntervalSinceNow", |m| {
            let t = this(m) - now();
            ret_f(m, t)
        }),
        ("timeIntervalSinceDate:", |m| {
            let t = this(m) - other(m);
            ret_f(m, t)
        }),
        ("dateByAddingTimeInterval:", |m| {
            let t = this(m) + m.d(0);
            ret(m, date(t))
        }),
        ("compare:", |m| {
            let c = compare(this(m), other(m));
            ret(m, c)
        }),
        ("isEqual:", |m| {
            let same = time_of(m.x(2)) == Some(this(m));
            ret_bool(m, same)
        }),
        ("isEqualToDate:", |m| {
            let same = time_of(m.x(2)) == Some(this(m));
            ret_bool(m, same)
        }),
        ("hash", |m| {
            let h = this(m) as i64 as u64;
            ret(m, h)
        }),
        ("earlierDate:", |m| {
            let pick = if other(m) < this(m) { m.x(2) } else { m.x(0) };
            ret(m, pick)
        }),
        ("laterDate:", |m| {
            let pick = if other(m) > this(m) { m.x(2) } else { m.x(0) };
            ret(m, pick)
        }),
        ("copyWithZone:", |m| {
            let obj = objc::retain(m.x(0));
            ret(m, obj)
        }),
        ("description", |m| {
            let s = describe(this(m));
            ret(m, string(&s))
        }),
    ] {
        im(cls, sel, f);
    }
}

pub(crate) fn absolute_time_get_current(m: &mut dyn Machine) -> Result<()> {
    ret_f(m, now())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_dates_in_utc() {
        assert_eq!(describe(0.0), "2001-01-01 00:00:00 +0000");
        assert_eq!(
            describe(1_700_000_000.0 - UNIX_TO_REFERENCE),
            "2023-11-14 22:13:20 +0000"
        );
    }
}
