// SPDX-License-Identifier: AGPL-3.0-or-later

//! Schedule rules: the save rules of schedules without the folder check (a
//! folder may be on another machine, FR-004), and the name key that the
//! schedule store compares.

use backup_domain::{OfficeDocument, Refusal, Repeat, RepeatKind, Schedule, Target};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use schedule_domain::{
    FieldError, Repeat as StoredRepeat, TEMP_COMMAND_FIELD, TEMP_FOLDER_FIELD, TempTemplate,
    normalize_name, parse_time, parse_weekday, validate_fields, validate_template,
};

use super::names::{UniqueNames, record_of};

const SECTION: &str = "schedules";
const REPEAT_FIELD: &str = "repeat";
const UNREADABLE_REPEAT: &str = "the repeat rule is not readable";
const FOREIGN_REPEAT_FIELD: &str = "the repeat rule holds a field of another repeat kind";
const DAY_SEPARATOR: char = ',';

/// # Errors
/// The `Refusal` of the first schedule that the office would refuse.
pub fn check(document: &OfficeDocument, now_ms: i64) -> Result<(), Refusal> {
    let mut names = UniqueNames::new(SECTION);
    for (index, schedule) in document.schedules.iter().enumerate() {
        let place = record_of(SECTION, index);
        check_fields(&place, schedule, now_ms)?;
        check_new_temp(&place, schedule)?;
        names.add(index, normalize_name(&schedule.name).to_lowercase())?;
    }
    Ok(())
}

fn check_fields(place: &str, schedule: &Schedule, now_ms: i64) -> Result<(), Refusal> {
    if holds_foreign_field(&schedule.repeat) {
        return Err(Refusal::new(place, REPEAT_FIELD, FOREIGN_REPEAT_FIELD));
    }
    let repeat = stored_repeat(&schedule.repeat)
        .ok_or_else(|| Refusal::new(place, REPEAT_FIELD, UNREADABLE_REPEAT))?;
    // Switched off, because an import never switches a schedule on, so a once
    // time in the past is no reason.
    let errors = validate_fields(
        &normalize_name(&schedule.name),
        &schedule.text,
        &repeat,
        false,
        Timestamp::from_unix_millis(now_ms),
        &TimeZone::UTC,
    );
    first_refusal(place, &errors)
}

/// A new-temp target needs a command and a folder text; whether the folder
/// exists is not asked.
fn check_new_temp(place: &str, schedule: &Schedule) -> Result<(), Refusal> {
    let Target::NewTemp(temp) = &schedule.target else {
        return Ok(());
    };
    let template = TempTemplate {
        parent: AgentId::generate(),
        cli_command: temp.command.clone(),
        working_folder: temp.working_folder.clone().unwrap_or_default(),
        own_worktree: temp.own_worktree,
    };
    first_refusal(place, &validate_template(&template))
}

fn first_refusal(place: &str, errors: &[FieldError]) -> Result<(), Refusal> {
    match errors.first() {
        Some(error) => Err(Refusal::new(
            place,
            field_of(error.field),
            error.rule.to_string(),
        )),
        None => Ok(()),
    }
}

/// The name that the file gives the field.
fn field_of(stored_field: &str) -> &str {
    match stored_field {
        TEMP_COMMAND_FIELD => "target.new_temp.command",
        TEMP_FOLDER_FIELD => "target.new_temp.working_folder",
        other => other,
    }
}

/// The `repeat_*` columns of another kind must be empty: the store has a
/// CHECK on them, and the refusal should come at the preview, not at the
/// import.
const fn holds_foreign_field(repeat: &Repeat) -> bool {
    let kind = repeat.kind;
    let date_belongs = matches!(kind, RepeatKind::Once);
    let time_belongs = !matches!(kind, RepeatKind::EveryHours);
    let days_belong = matches!(kind, RepeatKind::Weekly);
    let hours_belong = matches!(kind, RepeatKind::EveryHours);
    (repeat.date.is_some() && !date_belongs)
        || (repeat.time.is_some() && !time_belongs)
        || (repeat.days.is_some() && !days_belong)
        || (repeat.hours.is_some() && !hours_belong)
}

fn stored_repeat(repeat: &Repeat) -> Option<StoredRepeat> {
    let time = || repeat.time.as_deref().and_then(parse_time);
    match repeat.kind {
        RepeatKind::Once => Some(StoredRepeat::Once {
            date: repeat.date.as_deref()?.parse::<Date>().ok()?,
            time: time()?,
        }),
        RepeatKind::Daily => Some(StoredRepeat::Daily { time: time()? }),
        RepeatKind::Weekly => Some(StoredRepeat::Weekly {
            days: repeat
                .days
                .as_deref()?
                .split(DAY_SEPARATOR)
                .map(parse_weekday)
                .collect::<Option<Vec<_>>>()?,
            time: time()?,
        }),
        RepeatKind::EveryHours => Some(StoredRepeat::EveryHours {
            hours: repeat.hours?,
        }),
    }
}
