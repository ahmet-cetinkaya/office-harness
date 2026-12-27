// SPDX-License-Identifier: AGPL-3.0-or-later

//! Schedule module domain: what a schedule is, when it is due (local time,
//! daylight saving, every-N-hours), and the rules each field must meet. No
//! I/O: the zone comes in through `ZoneSource` and the time as a parameter.

mod actor;
mod change;
mod due;
mod repeat;
mod review;
mod schedule;
mod schedule_cap;
mod target;
mod validation;
mod zone_source;

pub use actor::{Actor, Changer};
pub use change::{ChangeKind, ScheduleChange};
pub use due::{
    DueWindow, MAX_STEPS, Missed, Split, TAIL_LEN, classify, due_times_in, next_due_after,
};
pub use repeat::{Repeat, parse_time, parse_weekday, time_text, weekday_code};
pub use review::{ReviewedKind, ReviewedScope, validate_review};
pub use schedule::{FIRST_VERSION, OffReason, SWITCH_FIELD, Schedule, TEMP_WORKTREE_FIELD};
pub use schedule_cap::{ScheduleCap, ScheduleCapError};
pub use target::{DEFAULT_OWN_WORKTREE, LastTemp, Target, TempTemplate};
pub use validation::{
    FieldError, NAME_FIELD, NAME_MAX_CHARS, PARENT_FIELD, REPEAT_FIELD, Rule, TARGET_FIELD,
    TEMP_COMMAND_FIELD, TEMP_FOLDER_FIELD, TEXT_FIELD, TEXT_MAX_CHARS, normalize_name,
    validate_fields, validate_name_and_text, validate_template,
};
pub use zone_source::ZoneSource;
