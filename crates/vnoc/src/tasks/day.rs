//! A day, with no time: the form of `due = "2026-12-20"` (`docs/29-tasks/storage/02-the-files.md` §2). Pure: text in, text out, and day numbers.
//!
//! **Today is never read inside the computing** (`build/05` TK33a): every function that needs it is given a [`Day`]. The product passes [`today`], the
//! machine's local day, from the edge (the command and the server); a test passes a fixed one. `VNOC_TODAY=YYYY-MM-DD` sets what [`today`] says, for a test
//! that runs the real program.
//!
//! **The time now** is given the same way ([`now`], `VNOC_NOW`): what says how long ago ([`ago`]) is handed it and reads no clock.

use std::fmt;

use crate::tours::time::{self, civil_from_days, days_from_civil};

/// A day, counted from 1970-01-01 (day 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Day(pub i64);

/// What a date that is not a day says, to the one who wrote it.
pub const NOT_A_DAY: &str = "is not a day: write it as `YYYY-MM-DD`, a day that is on the calendar";

impl Day {
    /// `YYYY-MM-DD`, exactly, and a day that is on the calendar (`2026-02-30` is not). `None` for anything else.
    pub fn parse(text: &str) -> Option<Day> {
        let b = text.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let number = |from: usize, to: usize| -> Option<u32> {
            let digits = text.get(from..to)?;
            digits
                .bytes()
                .all(|c| c.is_ascii_digit())
                .then(|| digits.parse().ok())?
        };
        let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
        if !(1..=12).contains(&month) || day == 0 {
            return None;
        }
        let days = days_from_civil(i64::from(year), month, day);
        // the calendar has the day when it comes back as the same date (the 30th of February comes back as the 2nd of March)
        (civil_from_days(days) == (i64::from(year), month, day)).then_some(Day(days))
    }

    /// The day `n` days after this one (before, for a negative `n`).
    pub fn plus(self, n: i64) -> Day {
        Day(self.0 + n)
    }

    /// Days from `earlier` to this one: positive when this one is later.
    pub fn since(self, earlier: Day) -> i64 {
        self.0 - earlier.0
    }

    /// The day a time falls on: `2026-12-01T09:02:00Z` (UTC, as the store writes a time) is the day `2026-12-01`.
    pub fn of_time(seconds: i64) -> Day {
        Day(seconds.div_euclid(86_400))
    }

    /// `20 Dec`: the day, then the month's short name, as a row says a date (`screens/02` §4), and as *Changed* does.
    pub fn short(self) -> String {
        let (_, month, day) = civil_from_days(self.0);
        format!("{day} {}", MONTHS[month as usize - 1])
    }
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = civil_from_days(self.0);
        write!(f, "{year:04}-{month:02}-{day:02}")
    }
}

/// The machine's local day now, or the day `VNOC_TODAY` says. The edge calls this and passes the day on; nothing that computes calls it.
pub fn today() -> Day {
    if let Some(day) = std::env::var("VNOC_TODAY")
        .ok()
        .and_then(|t| Day::parse(t.trim()))
    {
        return day;
    }
    local_today()
}

/// The time now, in seconds since 1970: the machine's clock, or the time `VNOC_NOW` says (`2026-12-01T12:00:00Z`), for a test that runs the real program. The edge
/// calls this and passes it on; nothing that computes calls it. What is **written** in the store takes the machine's clock, never this.
pub fn now() -> i64 {
    std::env::var("VNOC_NOW")
        .ok()
        .and_then(|t| time::parse(t.trim()))
        .or_else(|| time::parse(&time::now()))
        .unwrap_or(0)
}

/// How long ago `at` (a time as the store writes it) was, as of `now`: `12 min ago`, `3 h ago`, `yesterday`, `1 Dec`, by the one function the tours have. A time
/// that cannot be read is said as it is written.
pub fn ago(at: &str, now: i64) -> String {
    let words = time::when_word(at, &time::format(now));
    if words.is_empty() { at.to_string() } else { words }
}

#[cfg(unix)]
fn local_today() -> Day {
    // SAFETY: `time` and `localtime_r` are given pointers to values that live through the call; `tm` is plain integers.
    let (year, month, day) = unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return Day::of_time(now);
        }
        (
            i64::from(tm.tm_year) + 1900,
            (tm.tm_mon + 1) as u32,
            tm.tm_mday as u32,
        )
    };
    Day(days_from_civil(year, month, day))
}

/// `SYSTEMTIME` of Windows: eight 16-bit fields.
#[cfg(windows)]
#[repr(C)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(time: *mut SystemTime);
}

#[cfg(windows)]
fn local_today() -> Day {
    let mut t = SystemTime {
        year: 1970,
        month: 1,
        day_of_week: 0,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    // SAFETY: `GetLocalTime` fills the structure it is given, which lives through the call.
    unsafe { GetLocalTime(&mut t) };
    Day(days_from_civil(
        i64::from(t.year),
        u32::from(t.month),
        u32::from(t.day),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_and_prints_back() {
        for text in ["2026-12-20", "2024-02-29", "1970-01-01", "2100-03-01"] {
            assert_eq!(Day::parse(text).unwrap().to_string(), text);
        }
        assert_eq!(Day::parse("1970-01-01"), Some(Day(0)));
    }

    #[test]
    fn what_is_not_a_day_is_none() {
        for text in [
            "2026-13-01",
            "2026-00-10",
            "2026-02-30",
            "2025-02-29",
            "2100-02-29",
            "2026-12-00",
            "2026-1-01",
            "26-12-20",
            "2026/12/20",
            "2026-12-20T09:00:00Z",
            "2026-12-2a",
            "",
            "tomorrow",
        ] {
            assert_eq!(Day::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_day_counts_and_says_itself_short() {
        let day = Day::parse("2026-12-20").unwrap();
        assert_eq!(day.plus(7).to_string(), "2026-12-27");
        assert_eq!(day.plus(12).to_string(), "2027-01-01");
        assert_eq!(day.plus(5).since(day), 5);
        assert_eq!(day.short(), "20 Dec");
        assert_eq!(Day::parse("2026-01-05").unwrap().short(), "5 Jan");
        assert_eq!(Day::of_time(1_795_459_202).to_string(), "2026-11-23");
    }

    #[test]
    fn the_machines_day_is_a_day_near_now() {
        // a clock before 2020 or after 2100 is not the one this ran on
        let day = local_today();
        assert!(day > Day::parse("2020-01-01").unwrap(), "{day}");
        assert!(day < Day::parse("2100-01-01").unwrap(), "{day}");
    }
}
