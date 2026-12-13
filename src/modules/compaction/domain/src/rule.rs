// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;

use crate::{DailyTime, ShareLevel};

/// The compaction rule of one agent. A rule with neither value is off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rule {
    pub share_level: Option<ShareLevel>,
    pub daily_time: Option<DailyTime>,
}

impl Rule {
    #[must_use]
    pub const fn is_off(&self) -> bool {
        self.share_level.is_none() && self.daily_time.is_none()
    }
}

/// The text of a rule: `off`, `compact at <n>% context`, `daily at HH:MM`, or
/// both joined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleText(pub Rule);

impl fmt::Display for RuleText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.0.share_level, self.0.daily_time) {
            (None, None) => write!(formatter, "off"),
            (Some(level), None) => write!(formatter, "compact at {level}% context"),
            (None, Some(time)) => write!(formatter, "daily at {time}"),
            (Some(level), Some(time)) => {
                write!(
                    formatter,
                    "compact at {level}% context, and daily at {time}"
                )
            }
        }
    }
}

#[cfg(test)]
#[path = "rule.tests.rs"]
mod tests;
