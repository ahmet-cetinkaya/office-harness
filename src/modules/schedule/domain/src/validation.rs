// SPDX-License-Identifier: AGPL-3.0-or-later

use icu_normalizer::ComposingNormalizerBorrowed;
use jiff::tz::TimeZone;
use kernel::{Timestamp, is_format_char};
use thiserror::Error;

use crate::due::local_due;
use crate::{Repeat, TempTemplate};

pub const NAME_MAX_CHARS: usize = 100;
pub const TEXT_MAX_CHARS: usize = 8192;
pub const MIN_HOURS: u32 = 1;
pub const MAX_HOURS: u32 = 168;

pub const NAME_FIELD: &str = "name";
pub const TEXT_FIELD: &str = "text";
pub const REPEAT_FIELD: &str = "repeat";
pub const TARGET_FIELD: &str = "target";
pub const PARENT_FIELD: &str = "temp_parent";
pub const TEMP_COMMAND_FIELD: &str = "temp_cli_command";
pub const TEMP_FOLDER_FIELD: &str = "temp_working_folder";

/// The name as the office keeps it: without the spaces at its ends and in
/// Unicode normalization form C, so "Nightly" and "Nightly " are one name and
/// a letter with an accent has one spelling.
#[must_use]
pub fn normalize_name(name: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(name.trim())
        .into_owned()
}

/// The rule that a field broke.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
pub enum Rule {
    #[error("must not be blank")]
    Blank,
    #[error("must have at most {max} characters")]
    TooLong { max: usize },
    #[error("must not have control characters")]
    ControlCharacter,
    #[error("must not have invisible or direction-changing characters")]
    FormatCharacter,
    #[error("a weekly repeat needs at least one day")]
    NoDay,
    #[error("hours must be a whole number from {MIN_HOURS} to {MAX_HOURS}")]
    HoursOutOfRange,
    #[error("a once repeat must name a future local time")]
    NotInFuture,
    #[error("a time must be hours and minutes, HH:MM")]
    BadTime,
    #[error("a date must be a real calendar date, YYYY-MM-DD")]
    BadDate,
    #[error("is used by another schedule")]
    NameTaken,
    #[error("must name an agent that exists")]
    TargetMissing,
    #[error("must name an agent that exists")]
    ParentMissing,
    #[error("must name an agent that is not archived")]
    TargetArchived,
    #[error("must name an agent that is not archived")]
    ParentArchived,
    #[error("must name a team lead")]
    ParentNotTeamLead,
    /// The reason is the one the person's create of an agent gives for a CLI
    /// command.
    #[error("{reason}")]
    CommandRefused { reason: &'static str },
    #[error("must be an existing folder")]
    FolderMissing,
    #[error("of a review is fixed by the office")]
    FixedText,
    #[error("of a review must be an agent, not a new temp")]
    ReviewNeedsAgent,
    #[error("of a review must be weekly on one day")]
    ReviewIsWeekly,
    #[error("must name an agent that can read this memory")]
    CannotReview,
}

/// One failing field and the rule it broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldError {
    pub field: &'static str,
    pub rule: Rule,
}

/// Checks every field of a schedule that the person saves and returns each
/// failure, in field order; empty means the fields are acceptable. Whether
/// another schedule has the same name is the store's check, not this one.
/// A once time must be in the future only while the schedule is on.
#[must_use]
pub fn validate_fields(
    name: &str,
    text: &str,
    repeat: &Repeat,
    switched_on: bool,
    now: Timestamp,
    zone: &TimeZone,
) -> Vec<FieldError> {
    let mut errors = validate_name_and_text(name, text);
    if let Some(rule) = repeat_rule(repeat, switched_on, now, zone) {
        errors.push(FieldError {
            field: REPEAT_FIELD,
            rule,
        });
    }
    errors
}

/// Checks the name and the text of a schedule, in field order, so a save
/// that fails on another field can name these failures in the same answer.
#[must_use]
pub fn validate_name_and_text(name: &str, text: &str) -> Vec<FieldError> {
    let mut errors = Vec::new();
    check_text(NAME_FIELD, name, NAME_MAX_CHARS, &mut errors);
    if !errors.iter().any(|error| error.field == NAME_FIELD) && name.chars().any(is_format_char) {
        errors.push(FieldError {
            field: NAME_FIELD,
            rule: Rule::FormatCharacter,
        });
    }
    check_text(TEXT_FIELD, text, TEXT_MAX_CHARS, &mut errors);
    errors
}

/// Checks the fields of a new temp's template that need no other part of the
/// office: a CLI command and a working folder are not blank. Whether the
/// parent is a team lead, the command passes the create rules, and the folder
/// exists are the application's checks.
#[must_use]
pub fn validate_template(template: &TempTemplate) -> Vec<FieldError> {
    [
        (TEMP_COMMAND_FIELD, &template.cli_command),
        (TEMP_FOLDER_FIELD, &template.working_folder),
    ]
    .into_iter()
    .filter(|(_, value)| value.trim().is_empty())
    .map(|(field, _)| FieldError {
        field,
        rule: Rule::Blank,
    })
    .collect()
}

// A line break counts as a control character here, as in a directive's text.
fn check_text(field: &'static str, value: &str, max: usize, errors: &mut Vec<FieldError>) {
    let rule = if value.trim().is_empty() {
        Rule::Blank
    } else if value.chars().count() > max {
        Rule::TooLong { max }
    } else if value.chars().any(char::is_control) {
        Rule::ControlCharacter
    } else {
        return;
    };
    errors.push(FieldError { field, rule });
}

fn repeat_rule(
    repeat: &Repeat,
    switched_on: bool,
    now: Timestamp,
    zone: &TimeZone,
) -> Option<Rule> {
    match repeat {
        Repeat::Weekly { days, .. } if days.is_empty() => Some(Rule::NoDay),
        Repeat::EveryHours { hours } if !(MIN_HOURS..=MAX_HOURS).contains(hours) => {
            Some(Rule::HoursOutOfRange)
        }
        Repeat::Once { date, time } if switched_on => {
            let is_future = local_due(zone, *date, *time).is_some_and(|due| due > now);
            (!is_future).then_some(Rule::NotInFuture)
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "validation.tests.rs"]
mod tests;
