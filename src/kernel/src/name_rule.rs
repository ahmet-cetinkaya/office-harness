// SPDX-License-Identifier: AGPL-3.0-or-later

/// The rule a refused project, team, or agent name broke. The three share
/// one name rule (0040 D3), so a window reads one set of rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameRule {
    Empty,
    TooLong,
    Taken,
}

impl NameRule {
    /// The wire name of the rule.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::TooLong => "too_long",
            Self::Taken => "taken",
        }
    }
}
