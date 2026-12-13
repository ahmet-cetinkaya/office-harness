// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;

use crate::{DailyTime, ShareLevel};

/// Why a run was asked for, as stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    ShareLevel,
    DailyTime,
    CompactNow,
}

impl Trigger {
    #[must_use]
    pub const fn as_stored(self) -> &'static str {
        match self {
            Self::ShareLevel => "share_level",
            Self::DailyTime => "daily_time",
            Self::CompactNow => "compact_now",
        }
    }

    #[must_use]
    pub fn from_stored(text: &str) -> Option<Self> {
        [Self::ShareLevel, Self::DailyTime, Self::CompactNow]
            .into_iter()
            .find(|trigger| trigger.as_stored() == text)
    }
}

/// The text of a trigger in an action record: `share level <n>%`,
/// `daily time HH:MM`, or `compact now`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerText {
    ShareLevel(ShareLevel),
    DailyTime(DailyTime),
    CompactNow,
}

impl fmt::Display for TriggerText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShareLevel(level) => write!(formatter, "share level {level}%"),
            Self::DailyTime(time) => write!(formatter, "daily time {time}"),
            Self::CompactNow => write!(formatter, "compact now"),
        }
    }
}

#[cfg(test)]
#[path = "trigger.tests.rs"]
mod tests;
