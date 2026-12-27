// SPDX-License-Identifier: AGPL-3.0-or-later

//! The schedule of a weekly review of a memory (0101/FR-010). The scope that it
//! names marks it: the office fixes its text, and no agent changes it.

use crate::{FieldError, REPEAT_FIELD, Repeat, Rule, Schedule, TARGET_FIELD, TEXT_FIELD, Target};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReviewedKind {
    Project,
    Team,
}

impl ReviewedKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Team => "team",
        }
    }

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Project, Self::Team]
            .into_iter()
            .find(|kind| kind.as_str() == text)
    }
}

/// The project or the team whose memory a schedule lets an agent review.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReviewedScope {
    pub kind: ReviewedKind,
    pub id: String,
}

/// The rules of a review schedule that every schedule does not have. `current`
/// is the schedule before an edit.
#[must_use]
pub fn validate_review(
    current: Option<&Schedule>,
    text: &str,
    target: &Target,
    repeat: &Repeat,
) -> Vec<FieldError> {
    let is_one_day = matches!(repeat, Repeat::Weekly { days, .. } if days.len() == 1);
    [
        (
            TEXT_FIELD,
            Rule::FixedText,
            current.is_none_or(|current| current.text == text),
        ),
        (
            TARGET_FIELD,
            Rule::ReviewNeedsAgent,
            matches!(target, Target::Agent(_)),
        ),
        (REPEAT_FIELD, Rule::ReviewIsWeekly, is_one_day),
    ]
    .into_iter()
    .filter(|(_, _, is_kept)| !is_kept)
    .map(|(field, rule, _)| FieldError { field, rule })
    .collect()
}
