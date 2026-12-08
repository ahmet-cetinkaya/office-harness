// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::ScheduleId;

use super::*;

#[test]
fn a_schedule_creator_shows_its_label_and_that_the_person_made_it() {
    let creator = Actor::Schedule(ScheduleId::from_u128(9));

    assert_eq!(
        creator_name(creator, Some("Nightly"), None, &[]).as_deref(),
        Some("Nightly (schedule, made by the person)")
    );
}

#[test]
fn a_schedule_creator_shows_the_agent_that_made_it() {
    let creator = Actor::Schedule(ScheduleId::from_u128(9));

    assert_eq!(
        creator_name(creator, Some("Nightly"), Some("Lead"), &[]).as_deref(),
        Some("Nightly (schedule, made by Lead)")
    );
}

#[test]
fn a_schedule_creator_without_a_label_shows_its_id_as_before() {
    let id = ScheduleId::from_u128(9);

    assert_eq!(
        creator_name(Actor::Schedule(id), None, None, &[]),
        Some(format!("schedule {id}"))
    );
}

#[test]
fn a_person_or_the_office_shows_as_before_whatever_the_label() {
    assert_eq!(
        creator_name(Actor::User, None, None, &[]).as_deref(),
        Some(THE_PERSON)
    );
    assert_eq!(
        creator_name(Actor::Office, Some("ignored"), Some("Ana"), &[]).as_deref(),
        Some(THE_OFFICE)
    );
}
