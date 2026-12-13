// SPDX-License-Identifier: AGPL-3.0-or-later

//! Local clock hours and days. A call's hour is the start of the local clock
//! hour of its own time, kept as a UTC instant, so a half-hour zone and the
//! two passes through a repeated hour stay exact. Every function returns
//! `None` only for a time outside the range that `jiff` can represent.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{RoundMode, Span, Unit, ZonedRound};
use kernel::Timestamp;

const MILLIS_PER_HOUR: i64 = 3_600_000;
const HOURS_BACK_FOR_HOURS6: i64 = 5;
const DAYS_BACK_FOR_DAYS7: i64 = 6;
const DAYS_BACK_FOR_DAYS30: i64 = 29;

/// The period choices of the usage list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    /// The current local hour and the 5 before it.
    Hours6,
    /// From local midnight.
    Today,
    /// The current local day and the 6 before it.
    Days7,
    /// The current local day and the 29 before it.
    Days30,
}

impl Period {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Hours6 => "hours6",
            Self::Today => "today",
            Self::Days7 => "days7",
            Self::Days30 => "days30",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        [Self::Hours6, Self::Today, Self::Days7, Self::Days30]
            .into_iter()
            .find(|period| period.code() == code)
    }

    /// The first instant of the period that ends at `now`.
    #[must_use]
    pub fn start(self, now: Timestamp, zone: &TimeZone) -> Option<Timestamp> {
        match self {
            Self::Hours6 => {
                let current = hour_start(now, zone)?.as_unix_millis();
                let back = HOURS_BACK_FOR_HOURS6.checked_mul(MILLIS_PER_HOUR)?;
                Some(Timestamp::from_unix_millis(current.checked_sub(back)?))
            }
            Self::Today => days_back_start(now, zone, 0),
            Self::Days7 => days_back_start(now, zone, DAYS_BACK_FOR_DAYS7),
            Self::Days30 => days_back_start(now, zone, DAYS_BACK_FOR_DAYS30),
        }
    }
}

/// The start of the local clock hour that holds `at`. The second pass through
/// a repeated hour keeps its own start.
#[must_use]
pub fn hour_start(at: Timestamp, zone: &TimeZone) -> Option<Timestamp> {
    let rounding = ZonedRound::new()
        .smallest(Unit::Hour)
        .mode(RoundMode::Trunc);
    let hour = to_jiff(at)?.to_zoned(zone.clone()).round(rounding).ok()?;
    Some(Timestamp::from_unix_millis(
        hour.timestamp().as_millisecond(),
    ))
}

/// The local date of an instant, which for an hour start is the day it counts to.
#[must_use]
pub fn local_day(at: Timestamp, zone: &TimeZone) -> Option<Date> {
    Some(zone.to_datetime(to_jiff(at)?).date())
}

/// The instant of local midnight, or of the first moment of the day when a
/// time zone change skips midnight.
#[must_use]
pub fn day_start(day: Date, zone: &TimeZone) -> Option<Timestamp> {
    let start = day.to_zoned(zone.clone()).ok()?;
    Some(Timestamp::from_unix_millis(
        start.timestamp().as_millisecond(),
    ))
}

fn days_back_start(now: Timestamp, zone: &TimeZone, days_back: i64) -> Option<Timestamp> {
    let first_day = local_day(now, zone)?
        .checked_sub(Span::new().days(days_back))
        .ok()?;
    day_start(first_day, zone)
}

fn to_jiff(at: Timestamp) -> Option<jiff::Timestamp> {
    jiff::Timestamp::from_millisecond(at.as_unix_millis()).ok()
}

#[cfg(test)]
#[path = "local_time.tests.rs"]
mod tests;
