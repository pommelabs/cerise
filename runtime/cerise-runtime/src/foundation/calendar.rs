//! NSCalendar and NSDateComponents: the Gregorian calendar, in the
//! calendar's time zone (see NSTimeZone in misc.rs). The device's zone
//! follows the host, so its offset can change with daylight saving.

use cerise_abi::{HostFn, Machine, Result};

use super::date::{date, time_of, UNIX_TO_REFERENCE};
use super::{props, ret, ret_bool, string};
use crate::objc::{self, Class, Id};

/// `NSDateComponentUndefined`, `NSIntegerMax`.
const UNDEFINED: i64 = i64::MAX;

// NSCalendarUnit.
const ERA: u64 = 1 << 1;
const YEAR: u64 = 1 << 2;
const MONTH: u64 = 1 << 3;
const DAY: u64 = 1 << 4;
const HOUR: u64 = 1 << 5;
const MINUTE: u64 = 1 << 6;
const SECOND: u64 = 1 << 7;
const WEEKDAY: u64 = 1 << 9;
const WEEKDAY_ORDINAL: u64 = 1 << 10;
const QUARTER: u64 = 1 << 11;
const WEEK_OF_MONTH: u64 = 1 << 12;
const WEEK_OF_YEAR: u64 = 1 << 13;
const YEAR_FOR_WEEK_OF_YEAR: u64 = 1 << 14;
const NANOSECOND: u64 = 1 << 15;

/// Each unit with its NSDateComponents property.
const FIELDS: &[(u64, &str)] = &[
    (ERA, "era"),
    (YEAR, "year"),
    (MONTH, "month"),
    (DAY, "day"),
    (HOUR, "hour"),
    (MINUTE, "minute"),
    (SECOND, "second"),
    (WEEKDAY, "weekday"),
    (WEEKDAY_ORDINAL, "weekdayOrdinal"),
    (QUARTER, "quarter"),
    (WEEK_OF_MONTH, "weekOfMonth"),
    (WEEK_OF_YEAR, "weekOfYear"),
    (YEAR_FOR_WEEK_OF_YEAR, "yearForWeekOfYear"),
    (NANOSECOND, "nanosecond"),
];

/// Days since 1970-01-01 from a proleptic Gregorian date; `month` and
/// `day` may be out of range and carry over.
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year + (month - 1).div_euclid(12);
    let month = (month - 1).rem_euclid(12) + 1;
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468 + (day - 1)
}

/// (year, month 1-12, day 1-31) from days since 1970-01-01.
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

fn days_in_month(year: i64, month: i64) -> i64 {
    days_from_civil(year, month + 1, 1) - days_from_civil(year, month, 1)
}

/// A broken-down local time.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Civil {
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    nanosecond: i64,
}

impl Civil {
    /// `time` (seconds since the reference date) at `offset` seconds from GMT.
    fn at(time: f64, offset: i64) -> Self {
        let local = time + UNIX_TO_REFERENCE + offset as f64;
        let secs = local.floor();
        let nanosecond = ((local - secs) * 1e9) as i64;
        let secs = secs as i64;
        let (year, month, day) = civil_from_days(secs.div_euclid(86_400));
        let rem = secs.rem_euclid(86_400);
        Civil {
            year,
            month,
            day,
            hour: rem / 3600,
            minute: rem / 60 % 60,
            second: rem % 60,
            nanosecond,
        }
    }

    /// This wall-clock time in `zone`: at the offset in effect then (the
    /// later one when a change repeats or skips the time, as `mktime`
    /// settles).
    fn time_in(&self, zone: Zone) -> f64 {
        let wall = self.time(0);
        let guess = wall - zone.at(wall) as f64;
        wall - zone.at(guess) as f64
    }

    fn time(&self, offset: i64) -> f64 {
        let days = days_from_civil(self.year, self.month, self.day);
        let secs = days * 86_400 + self.hour * 3600 + self.minute * 60 + self.second;
        (secs - offset) as f64 - UNIX_TO_REFERENCE + self.nanosecond as f64 / 1e9
    }

    fn days(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// 1 is Sunday.
    fn weekday(&self) -> i64 {
        // 1970-01-01 was a Thursday.
        (self.days() + 4).rem_euclid(7) + 1
    }

    fn day_of_year(&self) -> i64 {
        self.days() - days_from_civil(self.year, 1, 1) + 1
    }

    fn field(&self, unit: u64) -> i64 {
        match unit {
            ERA => 1,
            YEAR | YEAR_FOR_WEEK_OF_YEAR => self.year,
            MONTH => self.month,
            DAY => self.day,
            HOUR => self.hour,
            MINUTE => self.minute,
            SECOND => self.second,
            NANOSECOND => self.nanosecond,
            WEEKDAY => self.weekday(),
            WEEKDAY_ORDINAL => (self.day - 1) / 7 + 1,
            QUARTER => (self.month - 1) / 3 + 1,
            // Weeks start on Sunday; the first week is the one holding 1 January.
            WEEK_OF_MONTH => {
                let first = Civil { day: 1, ..*self }.weekday();
                (self.day + first - 2) / 7 + 1
            }
            WEEK_OF_YEAR => {
                let first = Civil {
                    month: 1,
                    day: 1,
                    ..*self
                }
                .weekday();
                (self.day_of_year() + first - 2) / 7 + 1
            }
            _ => UNDEFINED,
        }
    }
}

/// A time zone, whose offset from GMT can depend on the moment.
#[derive(Clone, Copy)]
struct Zone(Id);

impl Zone {
    /// The offset at `time` (seconds since the reference date).
    fn at(self, time: f64) -> i64 {
        super::misc::seconds_from_gmt(self.0, time)
    }

    /// The wall-clock fields of `time` in this zone.
    fn civil(self, time: f64) -> Civil {
        Civil::at(time, self.at(time))
    }
}

/// The calendar's time zone.
fn zone(cal: Id) -> Zone {
    Zone(if cal == 0 {
        0
    } else {
        props::get(cal, "timeZone")
    })
}

fn components_class() -> Class {
    objc::class_named("NSDateComponents").unwrap_or(0)
}

fn new_components(m: &mut dyn Machine, cal: Id) -> Result<Id> {
    let comps = objc::create_instance(components_class());
    for &(_, name) in FIELDS {
        props::set_raw(comps, name, UNDEFINED as u64);
    }
    if cal != 0 {
        props::set_object(m, comps, "calendar", cal)?;
        let tz = props::get(cal, "timeZone");
        props::set_object(m, comps, "timeZone", tz)?;
    }
    Ok(objc::autorelease(comps))
}

fn component(comps: Id, name: &str) -> Option<i64> {
    let v = props::get(comps, name) as i64;
    (v != UNDEFINED).then_some(v)
}

/// The date for `comps`, with units it leaves out at their smallest value.
fn date_from(cal: Id, comps: Id) -> f64 {
    let get = |name, default| component(comps, name).unwrap_or(default);
    let mut c = Civil {
        year: get("year", 1),
        month: get("month", 1),
        day: get("day", 1),
        hour: get("hour", 0),
        minute: get("minute", 0),
        second: get("second", 0),
        nanosecond: get("nanosecond", 0),
    };
    // Normalise month overflow before counting days.
    c.year += (c.month - 1).div_euclid(12);
    c.month = (c.month - 1).rem_euclid(12) + 1;
    if let (Some(weekday), None) = (component(comps, "weekday"), component(comps, "day")) {
        let first = Civil { day: 1, ..c }.weekday();
        let ordinal = component(comps, "weekdayOrdinal").unwrap_or(1);
        c.day = 1 + (weekday - first).rem_euclid(7) + (ordinal - 1) * 7;
    }
    let tz = props::get(comps, "timeZone");
    c.time_in(if tz != 0 { Zone(tz) } else { zone(cal) })
}

/// `time` with `amount` of `unit` added, as NSCalendar adds: days and
/// longer keep the wall-clock time, and months and years keep the day
/// where the month allows it.
fn add(time: f64, zone: Zone, unit: u64, amount: i64) -> f64 {
    let secs = |n: i64| time + n as f64;
    match unit {
        NANOSECOND => time + amount as f64 / 1e9,
        SECOND => secs(amount),
        MINUTE => secs(amount * 60),
        HOUR => secs(amount * 3600),
        DAY | WEEKDAY | WEEK_OF_MONTH | WEEK_OF_YEAR | WEEKDAY_ORDINAL => {
            let days = if matches!(unit, DAY | WEEKDAY) {
                amount
            } else {
                amount * 7
            };
            let c = zone.civil(time);
            Civil {
                day: c.day + days,
                ..c
            }
            .time_in(zone)
        }
        MONTH | QUARTER | YEAR | YEAR_FOR_WEEK_OF_YEAR | ERA => {
            let months = match unit {
                MONTH => amount,
                QUARTER => amount * 3,
                ERA => 0,
                _ => amount * 12,
            };
            let mut c = zone.civil(time);
            let total = c.year * 12 + (c.month - 1) + months;
            c.year = total.div_euclid(12);
            c.month = total.rem_euclid(12) + 1;
            c.day = c.day.min(days_in_month(c.year, c.month));
            c.time_in(zone)
        }
        _ => time,
    }
}

fn start_of_day(time: f64, zone: Zone) -> f64 {
    let c = zone.civil(time);
    Civil {
        hour: 0,
        minute: 0,
        second: 0,
        nanosecond: 0,
        ..c
    }
    .time_in(zone)
}

fn time_arg(m: &dyn Machine, reg: usize) -> f64 {
    time_of(m.x(reg)).unwrap_or(0.0)
}

fn setup_components(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let cls = objc::class_named("NSDateComponents")
        .unwrap_or_else(|| define_class("NSDateComponents", Some(nsobject), true));
    let scalars: Vec<(&str, u64)> = FIELDS
        .iter()
        .map(|&(_, n)| (n, UNDEFINED as u64))
        .chain([("leapMonth", 0)])
        .collect();
    props::scalars(cls, &scalars);
    props::objects(cls, &["calendar", "timeZone"]);
    im(cls, "valueForComponent:", |m| {
        let (obj, unit) = (m.x(0), m.x(2));
        let v = FIELDS
            .iter()
            .find(|&&(u, _)| u == unit)
            .map_or(UNDEFINED as u64, |&(_, n)| props::get(obj, n));
        ret(m, v)
    });
    im(cls, "setValue:forComponent:", |m| {
        let (obj, value, unit) = (m.x(0), m.x(2), m.x(3));
        if let Some(&(_, n)) = FIELDS.iter().find(|&&(u, _)| u == unit) {
            props::set_raw(obj, n, value);
        }
        Ok(())
    });
    im(cls, "isLeapMonth", |m| ret(m, 0));
    im(cls, "date", |m| {
        let comps = m.x(0);
        let cal = props::get(comps, "calendar");
        let t = date_from(cal, comps);
        ret(m, date(t))
    });
    im(cls, "copyWithZone:", |m| {
        let src = m.x(0);
        let copy = objc::create_instance(objc::isa(src));
        props::copy_all(src, copy);
        ret(m, copy)
    });
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    setup_components(nsobject);
    let cls = objc::class_named("NSCalendar")
        .unwrap_or_else(|| define_class("NSCalendar", Some(nsobject), true));
    props::copies(cls, &["calendarIdentifier"]);
    props::objects(cls, &["timeZone", "locale"]);
    props::scalars(cls, &[("firstWeekday", 1), ("minimumDaysInFirstWeek", 1)]);

    fn make(m: &mut dyn Machine, cls: Class, obj: Id, id: Id) -> Result<Id> {
        let obj = if obj == 0 {
            objc::autorelease(objc::create_instance(cls))
        } else {
            obj
        };
        let id = if id == 0 { string("gregorian") } else { id };
        props::set_object(m, obj, "calendarIdentifier", id)?;
        if let Some(tz) = objc::class_named("NSTimeZone") {
            let zone = objc::send(m, tz, "localTimeZone", &[])?;
            props::set_object(m, obj, "timeZone", zone)?;
        }
        if let Some(locale) = objc::class_named("NSLocale") {
            let l = objc::send_if_responds(m, locale, "currentLocale", &[])?.unwrap_or(0);
            props::set_object(m, obj, "locale", l)?;
        }
        Ok(obj)
    }
    for sel in ["currentCalendar", "autoupdatingCurrentCalendar"] {
        cm(cls, sel, |m| {
            let cls = m.x(0);
            let c = make(m, cls, 0, 0)?;
            ret(m, c)
        });
    }
    cm(cls, "calendarWithIdentifier:", |m| {
        let (cls, id) = (m.x(0), m.x(2));
        let c = make(m, cls, 0, id)?;
        ret(m, c)
    });
    im(cls, "initWithCalendarIdentifier:", |m| {
        let (obj, id) = (m.x(0), m.x(2));
        let c = make(m, 0, obj, id)?;
        ret(m, c)
    });
    im(cls, "init", |m| {
        let obj = m.x(0);
        let c = make(m, 0, obj, 0)?;
        ret(m, c)
    });
    im(cls, "copyWithZone:", |m| {
        let v = objc::retain(m.x(0));
        ret(m, v)
    });

    im(cls, "components:fromDate:", |m| {
        let (cal, units, t) = (m.x(0), m.x(2), time_arg(m, 3));
        let c = zone(cal).civil(t);
        let comps = new_components(m, cal)?;
        for &(u, n) in FIELDS {
            if units & u != 0 {
                props::set_raw(comps, n, c.field(u) as u64);
            }
        }
        ret(m, comps)
    });
    // Every calendar unit of the date in `zone`, with the calendar and the
    // zone set.
    im(cls, "componentsInTimeZone:fromDate:", |m| {
        let (cal, zone, t) = (m.x(0), m.x(2), time_arg(m, 3));
        let c = if zone == 0 {
            self::zone(cal)
        } else {
            Zone(zone)
        }
        .civil(t);
        let comps = new_components(m, cal)?;
        props::set_object(m, comps, "timeZone", zone)?;
        for &(u, n) in FIELDS {
            props::set_raw(comps, n, c.field(u) as u64);
        }
        ret(m, comps)
    });
    // Which `smaller` the date falls in within its `larger`, counting from 1:
    // the day of the year or month, the month of the year, the week of
    // the month or year, the hour of the day and so on.
    im(cls, "ordinalityOfUnit:inUnit:forDate:", |m| {
        let (cal, smaller, larger, t) = (m.x(0), m.x(2), m.x(3), time_arg(m, 4));
        let c = zone(cal).civil(t);
        let v = match (smaller, larger) {
            (DAY, YEAR) => c.day_of_year(),
            (DAY, MONTH) => c.day,
            (DAY, WEEK_OF_MONTH | WEEK_OF_YEAR) => c.weekday(),
            (MONTH, YEAR) => c.month,
            (MONTH, QUARTER) => (c.month - 1) % 3 + 1,
            (QUARTER, YEAR) => (c.month - 1) / 3 + 1,
            (WEEK_OF_MONTH, MONTH) | (WEEKDAY_ORDINAL, MONTH) => c.field(WEEK_OF_MONTH),
            (WEEK_OF_YEAR, YEAR) => c.field(WEEK_OF_YEAR),
            (HOUR, DAY) => c.hour + 1,
            (MINUTE, HOUR) => c.minute + 1,
            (SECOND, MINUTE) => c.second + 1,
            (MINUTE, DAY) => c.hour * 60 + c.minute + 1,
            (SECOND, DAY) => (c.hour * 60 + c.minute) * 60 + c.second + 1,
            (YEAR, ERA) => c.year,
            _ => i64::MAX,
        };
        ret(m, v as u64)
    });
    im(cls, "component:fromDate:", |m| {
        let (cal, unit, t) = (m.x(0), m.x(2), time_arg(m, 3));
        let v = zone(cal).civil(t).field(unit);
        ret(m, v as u64)
    });
    im(cls, "components:fromDate:toDate:options:", |m| {
        let (cal, units, from, to) = (m.x(0), m.x(2), time_arg(m, 3), time_arg(m, 4));
        let comps = new_components(m, cal)?;
        let off = zone(cal);
        let mut cur = from;
        for &(u, n) in FIELDS {
            if units & u == 0 || matches!(u, ERA | WEEKDAY | WEEKDAY_ORDINAL) {
                continue;
            }
            // The largest count of this unit that doesn't pass `to`.
            let step = if to >= from { 1 } else { -1 };
            let mut k = 0i64;
            let est = match u {
                YEAR | YEAR_FOR_WEEK_OF_YEAR => (to - cur) / (365.2425 * 86_400.0),
                QUARTER => (to - cur) / (91.31 * 86_400.0),
                MONTH => (to - cur) / (30.437 * 86_400.0),
                WEEK_OF_MONTH | WEEK_OF_YEAR => (to - cur) / (7.0 * 86_400.0),
                DAY => (to - cur) / 86_400.0,
                HOUR => (to - cur) / 3600.0,
                MINUTE => (to - cur) / 60.0,
                SECOND => to - cur,
                NANOSECOND => (to - cur) * 1e9,
                _ => 0.0,
            };
            k = k.max(0).max((est.abs() as i64).saturating_sub(2)) * step;
            loop {
                let next = add(cur, off, u, k + step);
                if (step > 0 && next > to) || (step < 0 && next < to) {
                    break;
                }
                k += step;
            }
            props::set_raw(comps, n, k as u64);
            cur = add(cur, off, u, k);
        }
        ret(m, comps)
    });
    im(cls, "dateFromComponents:", |m| {
        let (cal, comps) = (m.x(0), m.x(2));
        if comps == 0 {
            return ret(m, 0);
        }
        let t = date_from(cal, comps);
        ret(m, date(t))
    });
    im(cls, "startOfDayForDate:", |m| {
        let (cal, t) = (m.x(0), time_arg(m, 2));
        ret(m, date(start_of_day(t, zone(cal))))
    });
    im(cls, "dateByAddingUnit:value:toDate:options:", |m| {
        let (cal, unit, value, t) = (m.x(0), m.x(2), m.x(3) as i64, time_arg(m, 4));
        if m.x(4) == 0 {
            return ret(m, 0);
        }
        ret(m, date(add(t, zone(cal), unit, value)))
    });
    im(cls, "dateByAddingComponents:toDate:options:", |m| {
        let (cal, comps, mut t) = (m.x(0), m.x(2), time_arg(m, 3));
        if m.x(3) == 0 {
            return ret(m, 0);
        }
        let off = zone(cal);
        for &(u, n) in FIELDS {
            if let Some(v) = component(comps, n).filter(|&v| v != 0) {
                t = add(t, off, u, v);
            }
        }
        ret(m, date(t))
    });
    im(
        cls,
        "dateBySettingHour:minute:second:ofDate:options:",
        |m| {
            let cal = m.x(0);
            let (h, mi, s, t) = (m.x(2) as i64, m.x(3) as i64, m.x(4) as i64, time_arg(m, 5));
            let off = zone(cal);
            let c = Civil {
                hour: h,
                minute: mi,
                second: s,
                nanosecond: 0,
                ..off.civil(t)
            };
            ret(m, date(c.time_in(off)))
        },
    );
    fn same_day(cal: Id, a: f64, b: f64) -> bool {
        let off = zone(cal);
        start_of_day(a, off) == start_of_day(b, off)
    }
    for (sel, f) in [
        (
            "isDate:inSameDayAsDate:",
            (|m| {
                let same = same_day(m.x(0), time_arg(m, 2), time_arg(m, 3));
                ret_bool(m, same)
            }) as HostFn,
        ),
        ("isDateInToday:", |m| {
            let same = same_day(m.x(0), time_arg(m, 2), super::date::now());
            ret_bool(m, same)
        }),
        ("isDateInYesterday:", |m| {
            let same = same_day(m.x(0), time_arg(m, 2), super::date::now() - 86_400.0);
            ret_bool(m, same)
        }),
        ("isDateInTomorrow:", |m| {
            let same = same_day(m.x(0), time_arg(m, 2), super::date::now() + 86_400.0);
            ret_bool(m, same)
        }),
        ("isDateInWeekend:", |m| {
            let w = zone(m.x(0)).civil(time_arg(m, 2)).weekday();
            ret_bool(m, w == 1 || w == 7)
        }),
    ] {
        im(cls, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_round_trips() {
        for days in [-1_000_000, -1, 0, 1, 11_016, 19_723, 20_000, 1_000_000] {
            let (y, mo, d) = civil_from_days(days);
            assert_eq!(days_from_civil(y, mo, d), days);
        }
        assert_eq!(days_from_civil(2024, 13, 1), days_from_civil(2025, 1, 1));
    }

    #[test]
    fn fields_of_the_reference_date() {
        // 1 January 2001 was a Monday.
        let c = Civil::at(0.0, 0);
        assert_eq!((c.year, c.month, c.day, c.hour), (2001, 1, 1, 0));
        assert_eq!(c.field(WEEKDAY), 2);
        assert_eq!(c.field(QUARTER), 1);
        assert_eq!(c.field(WEEK_OF_YEAR), 1);
        assert_eq!(c.time(0), 0.0);
        // An hour ahead of GMT, it is 1 am.
        assert_eq!(Civil::at(0.0, 3600).hour, 1);
    }

    #[test]
    fn adding_months_keeps_the_day_where_it_can() {
        // 31 January 2001 plus a month is 28 February.
        let jan31 = Civil {
            year: 2001,
            month: 1,
            day: 31,
            hour: 0,
            minute: 0,
            second: 0,
            nanosecond: 0,
        }
        .time(0);
        let c = Civil::at(add(jan31, Zone(0), MONTH, 1), 0);
        assert_eq!((c.year, c.month, c.day), (2001, 2, 28));
        let c = Civil::at(add(jan31, Zone(0), YEAR, -1), 0);
        assert_eq!((c.year, c.month, c.day), (2000, 1, 31));
        assert_eq!(add(0.0, Zone(0), DAY, 2), 172_800.0);
    }
}
