// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;

use thiserror::Error;

const MINUTES_PER_HOUR: u16 = 60;
const MINUTES_PER_DAY: u16 = 24 * MINUTES_PER_HOUR;
const TEXT_LENGTH: usize = 5;
const SEPARATOR_INDEX: usize = 2;

#[derive(Debug, Error, PartialEq, Eq)]
#[error("the daily time must be written HH:MM, from 00:00 to 23:59")]
pub struct DailyTimeError;

/// A time of day in the person's local time, kept as minutes after midnight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DailyTime(u16);

impl DailyTime {
    /// # Errors
    /// `DailyTimeError` when the minute is 1440 or more.
    pub const fn from_minutes(minutes: u16) -> Result<Self, DailyTimeError> {
        if minutes >= MINUTES_PER_DAY {
            return Err(DailyTimeError);
        }
        Ok(Self(minutes))
    }

    /// Reads `HH:MM` with exactly two digits each.
    ///
    /// # Errors
    /// `DailyTimeError` for any other text or an hour or minute out of range.
    pub fn parse(text: &str) -> Result<Self, DailyTimeError> {
        let bytes = text.as_bytes();
        let well_formed = bytes.len() == TEXT_LENGTH
            && bytes[SEPARATOR_INDEX] == b':'
            && bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| index == SEPARATOR_INDEX || byte.is_ascii_digit());
        if !well_formed {
            return Err(DailyTimeError);
        }
        let number = |range: std::ops::Range<usize>| -> Result<u16, DailyTimeError> {
            text[range].parse().map_err(|_| DailyTimeError)
        };
        let (hours, minutes) = (number(0..2)?, number(3..5)?);
        if minutes >= MINUTES_PER_HOUR {
            return Err(DailyTimeError);
        }
        Self::from_minutes(hours * MINUTES_PER_HOUR + minutes)
    }

    #[must_use]
    pub const fn minutes(self) -> u16 {
        self.0
    }
}

impl fmt::Display for DailyTime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:02}:{:02}",
            self.0 / MINUTES_PER_HOUR,
            self.0 % MINUTES_PER_HOUR
        )
    }
}

#[cfg(test)]
#[path = "daily_time.tests.rs"]
mod tests;
