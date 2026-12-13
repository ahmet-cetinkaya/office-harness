// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;

use thiserror::Error;

pub const SHARE_LEVEL_MIN: u8 = 50;
pub const SHARE_LEVEL_MAX: u8 = 95;

#[derive(Debug, Error, PartialEq, Eq)]
#[error("the share level must be a whole number from {SHARE_LEVEL_MIN} to {SHARE_LEVEL_MAX}")]
pub struct ShareLevelError;

/// The percent of the context at which a compaction is due: a whole number
/// from 50 to 95.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShareLevel(u8);

impl ShareLevel {
    /// # Errors
    /// `ShareLevelError` when the value is outside 50 to 95.
    pub const fn new(percent: u8) -> Result<Self, ShareLevelError> {
        if percent < SHARE_LEVEL_MIN || percent > SHARE_LEVEL_MAX {
            return Err(ShareLevelError);
        }
        Ok(Self(percent))
    }

    /// Reads a number of the wire, which can carry a fraction.
    ///
    /// # Errors
    /// `ShareLevelError` when the value is not a whole number from 50 to 95.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the range check before the cast keeps the value inside u8"
    )]
    pub fn from_number(value: f64) -> Result<Self, ShareLevelError> {
        let in_range = (f64::from(SHARE_LEVEL_MIN)..=f64::from(SHARE_LEVEL_MAX)).contains(&value);
        if !in_range || value.fract() != 0.0 {
            return Err(ShareLevelError);
        }
        Self::new(value as u8)
    }

    #[must_use]
    pub const fn percent(self) -> u8 {
        self.0
    }

    /// A reading is compared unrounded, so a reading exactly at the level
    /// reaches it and 59.6 does not reach 60.
    #[must_use]
    pub fn is_reached_by(self, reading: f64) -> bool {
        reading >= f64::from(self.0)
    }
}

impl fmt::Display for ShareLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

#[cfg(test)]
#[path = "share_level.tests.rs"]
mod tests;
