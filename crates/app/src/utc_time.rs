// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Points in time in UTC.

use std::time::Duration;
use std::time::SystemTime;

#[cfg(feature = "desktop")]
use spwk_document::api::Date;

const SECONDS_PER_DAY: u64 = 24 * 60 * 60;
/// Days in 400 years, after which the Gregorian calendar repeats.
const DAYS_PER_ERA: u64 = 146_097;
/// Days from 0000-03-01 to 1970-01-01.
const DAYS_BEFORE_EPOCH: u64 = 719_468;

/// Writes `time` in UTC as RFC 3339 with milliseconds; times before 1970 become its first moment.
pub(crate) fn rfc_3339(time: SystemTime) -> String {
    let since_epoch = time
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    let seconds = since_epoch.as_secs();
    let (year, month, day) = civil_date(seconds / SECONDS_PER_DAY);
    let second_of_day = seconds % SECONDS_PER_DAY;
    let (hour, minute) = (second_of_day / 3600, second_of_day / 60 % 60);
    let (second, milliseconds) = (second_of_day % 60, since_epoch.subsec_millis());
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milliseconds:03}Z")
}

/// The day of `time` in UTC, or `None` before 1970 and after what a [`Date`] holds.
#[cfg(feature = "desktop")]
pub(crate) fn date(time: SystemTime) -> Option<Date> {
    let since_epoch = time.duration_since(SystemTime::UNIX_EPOCH).ok()?;
    let (year, month, day) = civil_date(since_epoch.as_secs() / SECONDS_PER_DAY);
    Some(Date {
        year: year.try_into().ok()?,
        month: month.try_into().ok()?,
        day: day.try_into().ok()?,
    })
}

/// Year, month and day of the Gregorian calendar.
///
/// Counts in years that begin on 1 March, so that the leap day is the last day of its year.
fn civil_date(days_since_epoch: u64) -> (u64, u64, u64) {
    let days = days_since_epoch.saturating_add(DAYS_BEFORE_EPOCH);
    let (era, day_of_era) = (days / DAYS_PER_ERA, days % DAYS_PER_ERA);
    let leap_days = day_of_era / 1460 + day_of_era / 146_096 - day_of_era / 36_524;
    let year_of_era = (day_of_era - leap_days) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Months from March on: 153 days in every five of them.
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let (month, next_year) = if march_month < 10 {
        (march_month + 3, 0)
    } else {
        (march_month - 9, 1)
    };
    (era * 400 + year_of_era + next_year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: u64, milliseconds: u32) -> String {
        rfc_3339(SystemTime::UNIX_EPOCH + Duration::new(seconds, milliseconds * 1_000_000))
    }

    #[test]
    fn writes_utc_with_milliseconds() {
        assert_eq!(at(0, 0), "1970-01-01T00:00:00.000Z");
        assert_eq!(at(951_782_399, 7), "2000-02-28T23:59:59.007Z");
        assert_eq!(at(951_782_400, 0), "2000-02-29T00:00:00.000Z");
        assert_eq!(at(1_234_567_890, 123), "2009-02-13T23:31:30.123Z");
        assert_eq!(at(4_107_542_400, 0), "2100-03-01T00:00:00.000Z");
    }

    #[test]
    fn a_clock_before_1970_is_no_failure() {
        let time = SystemTime::UNIX_EPOCH - Duration::from_secs(1);
        assert_eq!(rfc_3339(time), "1970-01-01T00:00:00.000Z");
    }

    #[cfg(feature = "desktop")]
    #[test]
    fn a_day_begins_at_midnight_in_utc() {
        let day = |seconds| date(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds));
        let february = |day| Date {
            year: 2000,
            month: 2,
            day,
        };
        assert_eq!(day(951_782_399), Some(february(28)));
        assert_eq!(day(951_782_400), Some(february(29)));
        let before = SystemTime::UNIX_EPOCH - Duration::from_secs(1);
        assert_eq!(date(before), None);
    }

    #[test]
    fn every_day_follows_the_one_before() {
        let mut previous = civil_date(0);
        for day in 1..=DAYS_PER_ERA {
            let next = civil_date(day);
            let (year, month, _) = previous;
            let follows = next == (year, month, previous.2 + 1)
                || next == (year, month + 1, 1) && previous.2 >= 28
                || next == (year + 1, 1, 1) && (month, previous.2) == (12, 31);
            assert!(follows, "{previous:?} is followed by {next:?}");
            previous = next;
        }
        assert_eq!(previous, (2370, 1, 1));
    }
}
