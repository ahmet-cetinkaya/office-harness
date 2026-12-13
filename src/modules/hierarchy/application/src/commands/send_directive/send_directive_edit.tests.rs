// SPDX-License-Identifier: AGPL-3.0-or-later

//! Edit by the person (0058/D8, D8a, FR-004, FR-005): which text is accepted,
//! which refusal comes first, what stays, and who writes the records.

use std::sync::Barrier;

use hierarchy_domain::DIRECTIVE_MAX_CHARS;

use super::task_directives::{named, opened_session, round, send_task, with_opener, with_registry};
use super::withdraw_by_person::{SCHEDULED_TEXT, queue_scheduled, queued, with_outcomes};
use super::*;
use crate::common::ports::{Opening, TempObjectives};

/// How often the two windows race.
const RACE_ROUNDS: usize = 200;

const NEW_TEXT: &str = "the newer words";

/// Keeps every objective that the handler stored again, in call order.
#[derive(Default)]
struct RecordingObjectives {
    replaced: Mutex<Vec<(AgentId, String)>>,
}

impl RecordingObjectives {
    fn replaced(&self) -> Vec<(AgentId, String)> {
        locked(&self.replaced).clone()
    }
}

impl TempObjectives for RecordingObjectives {
    fn replace(&self, temp: AgentId, text: &str) {
        locked(&self.replaced).push((temp, text.to_owned()));
    }
}

fn with_objectives(mut harness: Harness) -> (Harness, Arc<RecordingObjectives>) {
    let objectives = Arc::new(RecordingObjectives::default());
    harness.handler = harness.handler.with_temp_objectives(objectives.clone());
    (harness, objectives)
}

fn edit(
    harness: &Harness,
    target: AgentId,
    entry: &WaitingDirective,
    text: &str,
) -> Result<u32, EntryRefusal> {
    harness
        .handler
        .edit_by_person(target, entry.entry_id, entry.version, text)
}

fn invalid(rule: &str) -> Result<u32, EntryRefusal> {
    Err(EntryRefusal::Invalid {
        rule: rule.to_owned(),
    })
}

fn queue_report(harness: &Harness, family: &Family) -> WaitingDirective {
    harness.set_readiness(Readiness::Busy);
    harness
        .handler
        .send_report(&parent_report(family), &family.rows)
        .expect("queued");
    harness.handler.queue.entries(family.lead)[0].clone()
}

fn queue_end_notice(harness: &Harness, family: &Family) -> WaitingDirective {
    harness.set_readiness(Readiness::Busy);
    assert!(
        harness
            .handler
            .push_end_notice(family.member, family.lead, "[temp ended: Member]")
    );
    harness.handler.queue.entries(family.lead)[0].clone()
}

#[test]
fn each_text_that_breaks_a_rule_is_refused_invalid_with_its_rule_and_changes_nothing() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one", "two"]);
    let too_long = "x".repeat(DIRECTIVE_MAX_CHARS + 1);
    let cases = [
        ("", "the text is blank"),
        ("  ", "the text is blank"),
        (
            too_long.as_str(),
            "the text is longer than 8,192 characters",
        ),
        ("a\nb", "the text has a control character"),
        ("a\u{7f}b", "the text has a control character"),
        ("a\u{85}b", "the text has a control character"),
    ];

    for (text, rule) in cases {
        assert_eq!(
            edit(&harness, family.member, &entries[1], text),
            invalid(rule)
        );
    }

    assert_eq!(harness.handler.queue.entries(family.member), entries);
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
    assert_eq!(EntryRefusal::NotEditable.code(), "not_editable");
    assert_eq!(invalid("x").expect_err("refused").code(), "invalid");
}

#[test]
fn a_text_of_8192_characters_is_accepted() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one"]);
    let longest = "x".repeat(DIRECTIVE_MAX_CHARS);

    assert_eq!(edit(&harness, family.member, &entries[0], &longest), Ok(2));

    assert_eq!(
        harness.handler.queue.entries(family.member)[0].text,
        longest
    );
}

#[test]
fn a_report_and_an_end_notice_are_refused_not_editable_and_change_nothing() {
    let family = family();
    let harness = named_harness(&family);
    let report = queue_report(&harness, &family);
    let notice_harness = named_harness(&family);
    let notice = queue_end_notice(&notice_harness, &family);

    assert_eq!(
        edit(&harness, family.lead, &report, NEW_TEXT),
        Err(EntryRefusal::NotEditable)
    );
    assert_eq!(
        edit(&notice_harness, family.lead, &notice, NEW_TEXT),
        Err(EntryRefusal::NotEditable)
    );

    assert_eq!(harness.handler.queue.entries(family.lead), [report]);
    assert_eq!(notice_harness.handler.queue.entries(family.lead), [notice]);
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
    let notice_changes = notice_harness.journal.by_person();
    assert!(notice_changes.is_empty(), "{notice_changes:?}");
}

#[test]
fn the_refusal_order_holds_with_a_bad_text_too() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one", "two"]);
    let report = queue_report(&harness, &family);
    let left = WaitingDirective {
        entry_id: EntryId::generate(),
        ..entries[1].clone()
    };
    let stale = WaitingDirective {
        version: entries[1].version + 1,
        ..entries[1].clone()
    };

    assert_eq!(
        edit(&harness, family.member, &left, ""),
        Err(EntryRefusal::LeftQueue)
    );
    assert_eq!(
        edit(&harness, family.lead, &report, ""),
        Err(EntryRefusal::NotEditable)
    );
    assert_eq!(
        edit(&harness, family.member, &stale, ""),
        Err(EntryRefusal::Changed)
    );
    harness.set_readiness(Readiness::Ready);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    assert!(harness.handler.queue.take_head(&claimed));
    assert_eq!(
        edit(&harness, family.member, &claimed, ""),
        Err(EntryRefusal::TypingBegun)
    );
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
}

#[test]
fn a_task_directive_that_began_its_steps_is_refused_typing_begun_even_with_a_bad_text() {
    let family = family();
    let (harness, _registry, _opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);
    let entry = harness.handler.queue.entries(family.member)[0].clone();
    assert!(entry.typing_begun);

    for text in [NEW_TEXT, ""] {
        assert_eq!(
            edit(&harness, family.member, &entry, text),
            Err(EntryRefusal::TypingBegun)
        );
    }

    assert_eq!(harness.handler.queue.entries(family.member), [entry]);
}

#[test]
fn an_edit_keeps_id_place_times_and_task_and_raises_the_version() {
    let family = family();
    let (harness, _registry) = with_registry(named_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "one");
    send_task(&harness, &family, &named("fix login")).expect("queued");
    send(&harness, &family, "three");
    let before = harness.handler.queue.entries(family.member);

    for index in [0, 1, 2] {
        assert_eq!(
            edit(&harness, family.member, &before[index], NEW_TEXT),
            Ok(2)
        );
    }

    let expected: Vec<_> = before
        .into_iter()
        .map(|entry| WaitingDirective {
            text: NEW_TEXT.to_owned(),
            version: 2,
            ..entry
        })
        .collect();
    assert_eq!(harness.handler.queue.entries(family.member), expected);
    assert_eq!(expected[1].origin.task().expect("task").name, "fix login");
}

#[test]
fn the_office_types_the_new_text_only_and_the_task_line_changes_after_the_submit() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["old words"]);

    edit(&harness, family.member, &entries[0], NEW_TEXT).expect("waits");

    assert!(harness.receipt.received().is_empty());
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert_eq!(harness.texts_written(), [NEW_TEXT]);
    let received: Vec<_> = harness
        .receipt
        .received()
        .into_iter()
        .map(|receipt| receipt.text)
        .collect();
    assert_eq!(received, [NEW_TEXT]);
}

#[test]
fn the_task_directive_submits_the_new_text_and_the_task_line_waits_for_it() {
    let family = family();
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");
    let entry = harness.handler.queue.entries(family.member)[0].clone();
    edit(&harness, family.member, &entry, NEW_TEXT).expect("waits");

    harness.set_readiness(Readiness::Ready);
    round(&harness);
    assert!(harness.receipt.received().is_empty());
    round(&harness);

    assert_eq!(harness.texts_written(), [NEW_TEXT]);
    assert_eq!(
        opener
            .submitted()
            .iter()
            .map(|call| call.2.as_str())
            .collect::<Vec<_>>(),
        [NEW_TEXT]
    );
    assert_eq!(harness.receipt.received().len(), 1);
    assert_eq!(harness.receipt.received()[0].text, NEW_TEXT);
}

#[test]
fn a_second_edit_with_the_old_version_is_refused_changed() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one"]);
    edit(&harness, family.member, &entries[0], "first").expect("waits");

    assert_eq!(
        edit(&harness, family.member, &entries[0], "second"),
        Err(EntryRefusal::Changed)
    );

    assert_eq!(
        harness.handler.queue.entries(family.member)[0].text,
        "first"
    );
    assert_eq!(harness.journal.by_person().len(), 1);
}

#[test]
fn an_edit_after_take_head_is_refused_typing_begun_and_the_typed_text_stays() {
    let family = family();
    let harness = named_harness(&family);
    queued(&harness, &family, &["one"]);
    harness.set_readiness(Readiness::Ready);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    assert!(harness.handler.queue.take_head(&claimed));

    assert_eq!(
        edit(&harness, family.member, &claimed, NEW_TEXT),
        Err(EntryRefusal::TypingBegun)
    );

    assert_eq!(harness.handler.queue.entries(family.member)[0].text, "one");
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
}

#[test]
fn an_edit_between_the_claim_and_the_take_types_nothing_then_the_next_round_types_the_new_text() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["old words"]);
    harness.set_readiness(Readiness::Ready);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    edit(&harness, family.member, &entries[0], NEW_TEXT).expect("not taken yet");

    harness.handler.deliver_head(&claimed);
    assert_eq!(harness.texts_written(), Vec::<String>::new());
    harness.deliver_all();

    assert_eq!(harness.texts_written(), [NEW_TEXT]);
}

#[test]
fn a_scheduled_edit_changes_the_entry_and_the_record_but_tells_the_run_nothing() {
    for objective in [false, true] {
        let family = family();
        let (harness, outcomes) = with_outcomes(named_harness(&family));
        let entry = queue_scheduled(&harness, &family, objective);

        assert_eq!(edit(&harness, family.member, &entry, NEW_TEXT), Ok(2));

        let settled = outcomes_of(&outcomes);
        assert!(settled.is_empty(), "{settled:?}");
        let edited = harness.handler.queue.entries(family.member)[0].clone();
        assert_eq!(
            harness.journal.by_person(),
            [(
                edited,
                PersonChange::Edited {
                    old: SCHEDULED_TEXT.to_owned(),
                    new: NEW_TEXT.to_owned()
                }
            )]
        );
        let scheduled = harness.journal.scheduled();
        assert!(scheduled.is_empty(), "{scheduled:?}");
    }
}

#[test]
fn a_temp_objective_of_each_origin_is_stored_again_and_no_other_entry_is() {
    let family = family();
    for creator in [Actor::User, Actor::Office, Actor::Agent(family.lead)] {
        let (harness, objectives) = with_objectives(temp_harness(&family, true));
        harness
            .handler
            .queue_objective(family.member, "build it", creator)
            .expect("queued");
        let entry = harness.handler.queue.entries(family.member)[0].clone();

        edit(&harness, family.member, &entry, NEW_TEXT).expect("waits");

        assert_eq!(
            objectives.replaced(),
            [(family.member, NEW_TEXT.to_owned())]
        );
    }
    let (harness, objectives) = with_objectives(named_harness(&family));
    let scheduled_objective = queue_scheduled(&harness, &family, true);
    edit(&harness, family.member, &scheduled_objective, NEW_TEXT).expect("waits");
    assert_eq!(
        objectives.replaced(),
        [(family.member, NEW_TEXT.to_owned())]
    );

    let (harness, objectives) = with_objectives(named_harness(&family));
    let entries = queued(&harness, &family, &["one"]);
    edit(&harness, family.member, &entries[0], NEW_TEXT).expect("waits");
    assert_eq!(objectives.replaced(), Vec::<(AgentId, String)>::new());
    let (harness, objectives) = with_objectives(named_harness(&family));
    let scheduled_directive = queue_scheduled(&harness, &family, false);
    edit(&harness, family.member, &scheduled_directive, NEW_TEXT).expect("waits");
    assert_eq!(objectives.replaced(), Vec::<(AgentId, String)>::new());
}

#[test]
fn a_refused_edit_of_a_temp_objective_stores_nothing() {
    let family = family();
    let (harness, objectives) = with_objectives(temp_harness(&family, true));
    harness
        .handler
        .queue_objective(family.member, "build it", Actor::User)
        .expect("queued");
    let entry = harness.handler.queue.entries(family.member)[0].clone();

    assert_eq!(
        edit(&harness, family.member, &entry, ""),
        invalid("the text is blank")
    );

    assert_eq!(objectives.replaced(), Vec::<(AgentId, String)>::new());
}

#[test]
fn two_edits_from_two_windows_leave_the_stored_objective_at_the_newer_text() {
    let family = family();
    for _ in 0..RACE_ROUNDS {
        let (harness, objectives) = with_objectives(temp_harness(&family, true));
        harness
            .handler
            .queue_objective(family.member, "build it", Actor::User)
            .expect("queued");
        let start = Barrier::new(2);

        std::thread::scope(|scope| {
            for window in ["window one", "window two"] {
                scope.spawn(|| {
                    start.wait();
                    edit_until_accepted(&harness, family.member, window);
                });
            }
        });

        let entry = harness.handler.queue.entries(family.member)[0].clone();
        let stored = objectives.replaced();
        assert_eq!(entry.version, 3);
        assert_eq!(stored.len(), 2);
        assert_eq!(stored[1].1, entry.text);
        let recorded = harness.journal.by_person();
        assert_eq!(recorded.len(), 2);
        assert_eq!(
            recorded[1].1,
            PersonChange::Edited {
                old: stored[0].1.clone(),
                new: entry.text
            }
        );
    }
}

/// A window that reads the list again after each `changed`, as the person
/// does.
fn edit_until_accepted(harness: &Harness, target: AgentId, text: &str) {
    loop {
        let current = harness.handler.queue.entries(target)[0].clone();
        match edit(harness, target, &current, text) {
            Ok(_) => return,
            Err(EntryRefusal::Changed) => {}
            Err(other) => panic!("{other:?}"),
        }
    }
}

#[test]
fn the_record_holds_the_old_and_the_new_text_even_when_both_are_8192_characters() {
    let family = family();
    let old = "o".repeat(DIRECTIVE_MAX_CHARS);
    let new = "n".repeat(DIRECTIVE_MAX_CHARS);
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &[old.as_str()]);

    edit(&harness, family.member, &entries[0], &new).expect("waits");

    let recorded = harness.journal.by_person();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].0.text, new);
    assert_eq!(recorded[0].1, PersonChange::Edited { old, new });
}
