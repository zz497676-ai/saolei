//! A calendar date, hand-rolled.
//!
//! Deliberately *not* `chrono` or `time`. A blog post has a date, not an
//! instant: there is no timezone to get wrong, no clock to read, and no leap
//! second to care about. What there *is* is a reproducibility requirement —
//! the same `content/` must produce the same bytes on every machine and every
//! toolchain — and the cheapest way to guarantee that is to own the seventy
//! lines of arithmetic involved. Same reasoning as `nexus_core::Rng64` not
//! using `rand`.
//!
//! Field order is load-bearing: `year`, `month`, `day` in that order makes the
//! derived [`Ord`] chronological, which is what the index page sorts on.

use std::fmt;

/// A proleptic Gregorian calendar date. Always a real date — [`Date::new`] and
/// [`Date::parse`] are the only constructors and both reject the 31st of
/// February.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    /// Builds a date, returning `None` for any combination that does not exist.
    ///
    /// Rejects `month == 0 || month > 12`, `day == 0`, and any day past the end
    /// of that particular month in that particular year.
    ///
    /// TODO(Phase 2): implement using [`Date::days_in_month`].
    ///
    /// (Bare `todo!()` rather than `todo!("…")`: a formatting macro is not
    /// const-evaluable, and keeping these three functions `const` is worth more
    /// than the panic message. The same applies to the two below.)
    #[must_use]
    pub const fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let _ = (year, month, day);
        todo!()
    }

    /// Parses exactly `YYYY-MM-DD` — four digits, hyphen, two, hyphen, two.
    ///
    /// Strict on purpose. `2026-8-1`, `2026/08/01`, `20260801` and
    /// `2026-08-01T00:00:00Z` are all rejected, so a typo in front matter fails
    /// the build instead of silently sorting a post into the wrong year.
    ///
    /// TODO(Phase 2): implement — reject on length, on shape, on non-digits,
    /// then delegate to [`Date::new`] for the calendar check.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let _ = raw;
        todo!("Phase 2: strict YYYY-MM-DD parsing")
    }

    /// The year.
    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    /// The month, `1..=12`.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, `1..=31`.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Gregorian leap year rule: divisible by 4, except centuries, except
    /// those divisible by 400.
    ///
    /// TODO(Phase 2): implement. 1900 is not a leap year; 2000 is.
    #[must_use]
    pub const fn is_leap_year(year: u16) -> bool {
        let _ = year;
        todo!()
    }

    /// Length of the given month, or 0 if `month` is out of range.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub const fn days_in_month(year: u16, month: u8) -> u8 {
        let _ = (year, month);
        todo!()
    }

    /// `2026-08-12`. The machine-readable form, used in `<time datetime="…">`.
    ///
    /// TODO(Phase 2): implement with zero padding.
    #[must_use]
    pub fn to_iso(self) -> String {
        todo!("Phase 2: zero-padded ISO 8601 date")
    }

    /// `2026 年 8 月 12 日`. The form a reader sees.
    ///
    /// Not zero-padded — this is prose, not a timestamp.
    ///
    /// TODO(Phase 2): implement.
    #[must_use]
    pub fn to_chinese(self) -> String {
        todo!("Phase 2: human-facing Chinese date")
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    #[test]
    #[ignore = "Phase 2: implement Date::parse"]
    fn parses_a_well_formed_date() {
        let date = Date::parse("2026-08-12").expect("valid date");
        assert_eq!((date.year(), date.month(), date.day()), (2026, 8, 12));
    }

    #[test]
    #[ignore = "Phase 2: implement Date::parse"]
    fn rejects_every_shape_that_is_not_yyyy_mm_dd() {
        for raw in [
            "2026-8-12",            // unpadded
            "2026/08/12",           // wrong separator
            "20260812",             // no separators
            "26-08-12",             // two-digit year
            "2026-08-12T00:00:00Z", // trailing time
            "2026-08-12 ",          // trailing space
            " 2026-08-12",          // leading space
            "two-thousand-and-six", // not digits
            "2026-08",              // truncated
            "",
        ] {
            assert!(Date::parse(raw).is_none(), "should have rejected {raw:?}");
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Date::new"]
    fn rejects_dates_that_do_not_exist() {
        assert!(Date::new(2026, 0, 1).is_none(), "month 0");
        assert!(Date::new(2026, 13, 1).is_none(), "month 13");
        assert!(Date::new(2026, 1, 0).is_none(), "day 0");
        assert!(Date::new(2026, 1, 32).is_none(), "31 January has no 32nd");
        assert!(Date::new(2026, 4, 31).is_none(), "April has 30 days");
        assert!(Date::new(2026, 2, 29).is_none(), "2026 is not a leap year");
    }

    #[test]
    #[ignore = "Phase 2: implement Date::is_leap_year"]
    fn follows_the_gregorian_leap_year_rule() {
        assert!(Date::is_leap_year(2024), "divisible by 4");
        assert!(!Date::is_leap_year(2023), "not divisible by 4");
        assert!(!Date::is_leap_year(1900), "century, not divisible by 400");
        assert!(Date::is_leap_year(2000), "divisible by 400");
    }

    #[test]
    #[ignore = "Phase 2: implement Date::new + is_leap_year"]
    fn accepts_the_twenty_ninth_of_february_only_in_leap_years() {
        assert!(Date::new(2024, 2, 29).is_some());
        assert!(Date::new(2000, 2, 29).is_some());
        assert!(Date::new(1900, 2, 29).is_none());
        assert!(Date::new(2023, 2, 29).is_none());
    }

    #[test]
    #[ignore = "Phase 2: implement Date::days_in_month"]
    fn knows_how_long_every_month_is() {
        let lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (index, expected) in lengths.into_iter().enumerate() {
            let month = u8::try_from(index + 1).expect("1..=12 fits in u8");
            assert_eq!(Date::days_in_month(2026, month), expected, "month {month}");
        }
        assert_eq!(Date::days_in_month(2024, 2), 29, "February in a leap year");
        assert_eq!(Date::days_in_month(2026, 0), 0, "out of range");
        assert_eq!(Date::days_in_month(2026, 13), 0, "out of range");
    }

    #[test]
    #[ignore = "Phase 2: implement Date::new"]
    fn orders_chronologically() {
        let mut dates = [
            Date::new(2026, 1, 2).expect("valid"),
            Date::new(2025, 12, 31).expect("valid"),
            Date::new(2026, 1, 10).expect("valid"),
            Date::new(2026, 2, 1).expect("valid"),
        ];
        dates.sort_unstable();
        let rendered: Vec<String> = dates.iter().map(ToString::to_string).collect();
        assert_eq!(rendered, ["2025-12-31", "2026-01-02", "2026-01-10", "2026-02-01"]);
    }

    #[test]
    #[ignore = "Phase 2: implement Date::parse + to_iso"]
    fn iso_output_round_trips_through_the_parser() {
        for raw in ["2026-08-12", "1999-01-01", "2000-02-29", "2026-12-31"] {
            let date = Date::parse(raw).expect("valid date");
            assert_eq!(date.to_iso(), raw);
            assert_eq!(Date::parse(&date.to_iso()), Some(date));
        }
    }

    #[test]
    #[ignore = "Phase 2: implement Date::to_chinese"]
    fn chinese_output_is_prose_not_a_timestamp() {
        let date = Date::parse("2026-08-01").expect("valid date");
        assert_eq!(date.to_chinese(), "2026 年 8 月 1 日", "no zero padding in prose");
    }
}
