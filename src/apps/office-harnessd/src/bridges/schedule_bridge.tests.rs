// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::tz::TimeZone;
use kernel::{ScheduleId, Timestamp};
use schedule_application::common::models::RunResult;
use schedule_application::services::MissedBatch;
use schedule_domain::{Actor, Changer, LastTemp, OffReason, Repeat, Schedule, Target};

use super::{
    LOST_AT_START_REASON, SETTLED_AT_START_REASON, WITHDRAWN_BY_PERSON,
    keeps_reason_when_target_is_lost, local_text, missed_reason, new_temp_subject, notifies,
};

const DAY_MILLIS: i64 = 86_400_000;

fn batch(count: u64, first: i64, last: i64) -> MissedBatch {
    MissedBatch {
        schedule_id: ScheduleId::generate(),
        count,
        first: Timestamp::from_unix_millis(first),
        last: Timestamp::from_unix_millis(last),
    }
}

#[test]
fn a_moment_reads_in_the_wall_clock_of_the_zone() {
    let berlin = TimeZone::get("Europe/Berlin").expect("zone");
    // 2023-11-14 22:13:20 UTC is 23:13 in Berlin (UTC+1).
    assert_eq!(
        local_text(Timestamp::from_unix_millis(1_700_000_000_000), &berlin),
        "2023-11-14 23:13"
    );
}

#[test]
fn a_missed_entry_names_the_count_and_the_first_and_last_time() {
    let utc = TimeZone::UTC;
    let reason = missed_reason(&batch(3, 0, 2 * DAY_MILLIS), &utc);
    assert_eq!(
        reason,
        "3 runs missed, first 1970-01-01 00:00, last 1970-01-03 00:00"
    );
    assert!(missed_reason(&batch(1, 0, 0), &utc).starts_with("1 run missed,"));
}

#[test]
fn a_result_notifies_unless_it_is_a_success_a_wait_or_a_loss_at_the_start() {
    for result in [
        RunResult::Skipped,
        RunResult::Failed,
        RunResult::Refused,
        RunResult::Unsubmitted,
    ] {
        assert!(notifies(result, Some("why")), "{}", result.as_str());
    }
    assert!(notifies(
        RunResult::Withdrawn,
        Some("not typed within 24 hours")
    ));
    assert!(!notifies(RunResult::Withdrawn, Some(LOST_AT_START_REASON)));
    assert!(!notifies(RunResult::Withdrawn, Some(WITHDRAWN_BY_PERSON)));
    assert!(!notifies(RunResult::Failed, Some(SETTLED_AT_START_REASON)));
    for result in [RunResult::Submitted, RunResult::Waiting, RunResult::Missed] {
        assert!(!notifies(result, None), "{}", result.as_str());
    }
}

#[test]
fn a_new_temp_notification_names_the_parent_and_the_temp_when_there_is_one() {
    let temp = LastTemp {
        id: kernel::AgentId::generate(),
        name: "nightly 3".to_owned(),
    };

    assert_eq!(
        new_temp_subject(Some("Lead"), Some(&temp)),
        "new temp nightly 3 under Lead"
    );
    assert_eq!(new_temp_subject(Some("Lead"), None), "new temp under Lead");
    assert_eq!(
        new_temp_subject(None, None),
        "new temp under a parent that is gone"
    );
}

fn off_for(reason: Option<OffReason>) -> Schedule {
    Schedule {
        id: ScheduleId::generate(),
        name: "nightly".to_owned(),
        text: "check".to_owned(),
        target: Target::Agent(kernel::AgentId::generate()),
        repeat: Repeat::EveryHours { hours: 4 },
        switched_on: false,
        anchor: Timestamp::from_unix_millis(0),
        next_due: None,
        last_handled_due: None,
        last_missed: None,
        off_reason: reason,
        notified_since_success: false,
        last_temp: None,
        reviewed_scope: None,
        maker: Actor::Person,
        last_changer: Changer::Person,
        version: 1,
    }
}

#[test]
fn a_lost_target_replaces_no_office_reason() {
    assert!(!keeps_reason_when_target_is_lost(&off_for(None)));
    assert!(
        !keeps_reason_when_target_is_lost(&off_for(Some(OffReason::AgentArchived))),
        "a permanent delete replaces the archived reason"
    );
    for reason in [
        OffReason::Imported,
        OffReason::AgentSwitchOff,
        OffReason::MakerGone,
        OffReason::SwitchedOffByPerson,
        OffReason::TemplateRefused,
    ] {
        assert!(
            keeps_reason_when_target_is_lost(&off_for(Some(reason))),
            "{reason:?} must stay"
        );
    }
}
