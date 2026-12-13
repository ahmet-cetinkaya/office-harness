// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const START_MILLIS: i64 = 1_700_000_000_000;

fn at(offset: Duration) -> Timestamp {
    let millis = i64::try_from(offset.as_millis()).expect("small offset");
    Timestamp::from_unix_millis(START_MILLIS + millis)
}

fn target() -> AgentId {
    AgentId::from_u128(7)
}

fn waiting(text: &str, accepted_at: Timestamp) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Agent(AgentId::from_u128(1)),
        target(),
        text,
        accepted_at,
        Origin::Directive,
    )
}

fn report_from(sender: u128, text: &str, accepted_at: Timestamp) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Agent(AgentId::from_u128(sender)),
        target(),
        text,
        accepted_at,
        Origin::Report {
            text: text.to_owned(),
            kind: ReportKind::Done,
        },
    )
}

/// Pushes `text` and takes it out for typing, as a delivery round does.
fn push_and_take(queue: &DirectiveQueue, text: &str) -> WaitingDirective {
    queue.push(waiting(text, at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO))
        .head
        .expect("the head is claimed");
    assert!(queue.take_head(&claimed));
    claimed
}

fn texts_of(entries: &[WaitingDirective]) -> Vec<&str> {
    entries.iter().map(|entry| entry.text.as_str()).collect()
}

#[test]
fn an_empty_target_is_claimed_once_until_the_claim_ends() {
    let queue = DirectiveQueue::default();
    assert!(queue.claim_empty(target(), at(Duration::ZERO)));
    assert!(!queue.claim_empty(target(), at(Duration::ZERO)));
    queue.release(target());
    assert!(queue.claim_empty(target(), at(Duration::ZERO)));
}

#[test]
fn a_target_with_a_waiting_directive_is_not_claimed_empty() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("first", at(Duration::ZERO)));
    assert!(!queue.claim_empty(target(), at(Duration::ZERO)));
}

#[test]
fn places_count_from_one_in_the_order_of_arrival() {
    let queue = DirectiveQueue::default();
    assert_eq!(
        queue.push(waiting("first", at(Duration::ZERO))),
        DirectivePush::Added { position: 1 }
    );
    assert_eq!(
        queue.push(waiting("second", at(Duration::ZERO))),
        DirectivePush::Added { position: 2 }
    );
    assert_eq!(queue.waiting_count(target()), 2);
    let claim = queue.claim_head(target(), at(Duration::ZERO));
    assert_eq!(claim.head.map(|head| head.text).as_deref(), Some("first"));
}

#[test]
fn a_head_past_the_wait_limit_expires_and_the_next_is_claimed() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("old", at(Duration::ZERO)));
    queue.push(waiting("new", at(WAIT_LIMIT)));
    let claim = queue.claim_head(target(), at(WAIT_LIMIT));
    assert_eq!(claim.expired.len(), 1);
    assert_eq!(claim.expired[0].text, "old");
    assert_eq!(claim.head.map(|head| head.text).as_deref(), Some("new"));
}

#[test]
fn an_entry_past_the_wait_limit_behind_a_newer_head_expires_too() {
    let queue = DirectiveQueue::default();
    queue.push_report(report_from(2, "report", at(Duration::ZERO)));
    queue.push(waiting("old", at(Duration::from_secs(1))));
    // The newer report takes the place of the first at the head.
    queue.push_report(report_from(2, "newer report", at(WAIT_LIMIT)));
    let late = WAIT_LIMIT + Duration::from_secs(1);
    let claim = queue.claim_head(target(), at(late));
    let expired: Vec<_> = claim
        .expired
        .iter()
        .map(|entry| entry.text.as_str())
        .collect();
    assert_eq!(expired, ["old"]);
    assert_eq!(
        claim.head.map(|head| head.text).as_deref(),
        Some("newer report")
    );
}

#[test]
fn a_push_past_the_queue_limit_is_refused_under_the_same_lock() {
    let queue = DirectiveQueue::default();
    for _ in 0..QUEUE_LIMIT {
        queue.push(waiting("waits", at(Duration::ZERO)));
    }
    assert_eq!(
        queue.push(waiting("one too many", at(Duration::ZERO))),
        DirectivePush::Full
    );
    assert_eq!(queue.waiting_count(target()), QUEUE_LIMIT);
}

#[test]
fn the_next_delivery_waits_the_settle_gap() {
    let queue = DirectiveQueue::default();
    assert!(queue.claim_empty(target(), at(Duration::ZERO)));
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("next", at(Duration::ZERO)));
    let early = SETTLE_AFTER_TYPING
        .checked_sub(Duration::from_millis(1))
        .expect("the gap is longer than 1 ms");
    assert!(queue.claim_head(target(), at(early)).head.is_none());
    assert!(
        queue
            .claim_head(target(), at(SETTLE_AFTER_TYPING))
            .head
            .is_some()
    );
}

#[test]
fn a_claimed_head_is_not_claimed_twice() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("first", at(Duration::ZERO)));
    assert!(
        queue
            .claim_head(target(), at(Duration::ZERO))
            .head
            .is_some()
    );
    assert!(
        queue
            .claim_head(target(), at(Duration::ZERO))
            .head
            .is_none()
    );
}

#[test]
fn draining_empties_the_queues() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("first", at(Duration::ZERO)));
    queue.push(waiting("second", at(Duration::ZERO)));
    assert_eq!(queue.targets_with_waiting(), [target()]);
    assert_eq!(queue.drain(target()).len(), 2);
    queue.push(waiting("third", at(Duration::ZERO)));
    assert_eq!(queue.close().len(), 1);
    assert_eq!(queue.waiting_count(target()), 0);
    assert!(!queue.wait_for_work(Duration::from_millis(1)));
}

#[test]
fn a_closed_queue_takes_in_and_hands_out_nothing() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("claimed", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO))
        .head
        .expect("the head is claimed");

    assert_eq!(queue.close(), std::slice::from_ref(&claimed));

    assert!(!queue.take_head(&claimed));
    queue.release(target());
    assert_eq!(
        queue.push(waiting("late", at(Duration::ZERO))),
        DirectivePush::Closed
    );
    assert!(!queue.claim_empty(target(), at(Duration::ZERO)));
    assert!(
        queue
            .claim_head(target(), at(Duration::ZERO))
            .head
            .is_none()
    );
}

#[test]
fn a_second_report_of_a_sender_replaces_its_waiting_one_in_place_with_its_own_time() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("directive", at(Duration::ZERO)));
    let first = report_from(2, "first", at(Duration::ZERO));
    queue.push_report(first.clone());
    queue.push(waiting("after", at(Duration::ZERO)));

    let pushed = queue.push_report(report_from(2, "second", at(Duration::from_secs(5))));

    assert_eq!(
        pushed,
        ReportPush::Replaced {
            position: 2,
            replaced: first,
        }
    );
    assert_eq!(queue.waiting_count(target()), 3);
    let claim = queue.claim_head(target(), at(WAIT_LIMIT));
    let expired: Vec<&str> = claim
        .expired
        .iter()
        .map(|gone| gone.text.as_str())
        .collect();
    // "after" waited as long as "directive"; the newer report before it
    // does not keep it (0012/FR-005).
    assert_eq!(expired, ["directive", "after"]);
    assert_eq!(claim.head.map(|head| head.text), Some("second".to_owned()));
}

#[test]
fn a_report_never_replaces_the_claimed_head_and_joins_the_end_instead() {
    let queue = DirectiveQueue::default();
    queue.push_report(report_from(2, "first", at(Duration::ZERO)));
    let claim = queue.claim_head(target(), at(Duration::ZERO));
    let claimed = claim.head.expect("claimed head");
    assert_eq!(claimed.text, "first");

    let pushed = queue.push_report(report_from(2, "second", at(Duration::ZERO)));

    assert_eq!(pushed, ReportPush::Added { position: 2 });
    assert!(queue.take_head(&claimed));
}

#[test]
fn reports_take_at_most_their_share_and_directives_keep_the_rest() {
    let queue = DirectiveQueue::default();
    for sender in 0..u128::try_from(REPORT_SHARE).expect("small share") {
        let pushed = queue.push_report(report_from(100 + sender, "done", at(Duration::ZERO)));
        assert!(matches!(pushed, ReportPush::Added { .. }));
    }

    let refused = queue.push_report(report_from(999, "late", at(Duration::ZERO)));
    let directive_place = queue.push(waiting("from above", at(Duration::ZERO)));

    assert_eq!(refused, ReportPush::Refused(ReportRoom::NoRoomForReports));
    assert_eq!(
        directive_place,
        DirectivePush::Added {
            position: REPORT_SHARE + 1
        }
    );
}

#[test]
fn a_full_queue_refuses_a_new_report_but_a_replacement_still_fits() {
    let queue = DirectiveQueue::default();
    queue.push_report(report_from(2, "first", at(Duration::ZERO)));
    for _ in 1..QUEUE_LIMIT {
        queue.push(waiting("directive", at(Duration::ZERO)));
    }

    assert_eq!(
        queue.report_room(target(), AgentId::from_u128(3)),
        ReportRoom::Full
    );
    assert_eq!(
        queue.report_room(target(), AgentId::from_u128(2)),
        ReportRoom::Replace
    );
}

#[test]
fn a_taken_head_is_listed_first_at_place_1_and_has_begun_typing() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("typed", at(Duration::ZERO)));
    queue.push(waiting("next", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO))
        .head
        .expect("the head is claimed");
    assert!(!claimed.typing_begun);

    assert!(queue.take_head(&claimed));

    let entries = queue.entries(target());
    assert_eq!(texts_of(&entries), ["typed", "next"]);
    assert!(entries[0].typing_begun);
    assert!(!entries[1].typing_begun);
    assert_eq!(queue.waiting_count(target()), 1);
}

#[test]
fn a_push_behind_the_entry_being_typed_answers_the_place_the_list_shows() {
    let queue = DirectiveQueue::default();
    push_and_take(&queue, "typed");

    let directive = queue.push(waiting("directive", at(Duration::ZERO)));
    let report = queue.push_report(report_from(2, "report", at(Duration::ZERO)));
    let replacement = queue.push_report(report_from(2, "newer report", at(Duration::ZERO)));

    assert_eq!(directive, DirectivePush::Added { position: 2 });
    assert_eq!(report, ReportPush::Added { position: 3 });
    assert!(matches!(
        replacement,
        ReportPush::Replaced { position: 3, .. }
    ));
    let entries = queue.entries(target());
    assert_eq!(texts_of(&entries), ["typed", "directive", "newer report"]);
}

#[test]
fn the_cap_counts_only_the_waiting_entries_so_the_list_can_show_one_more() {
    let queue = DirectiveQueue::default();
    push_and_take(&queue, "typed");
    for _ in 0..QUEUE_LIMIT {
        assert!(matches!(
            queue.push(waiting("waits", at(Duration::ZERO))),
            DirectivePush::Added { .. }
        ));
    }

    assert_eq!(
        queue.push(waiting("one too many", at(Duration::ZERO))),
        DirectivePush::Full
    );
    assert_eq!(queue.waiting_count(target()), QUEUE_LIMIT);
    assert_eq!(queue.entries(target()).len(), QUEUE_LIMIT + 1);
}

#[test]
fn finish_leaves_the_entry_typing_until_typed_settled_clears_it() {
    let queue = DirectiveQueue::default();
    let typed = push_and_take(&queue, "typed");

    queue.finish(target(), at(Duration::ZERO));
    assert_eq!(texts_of(&queue.entries(target())), ["typed"]);

    queue.typed_settled(target(), typed.entry_id);
    let entries = queue.entries(target());
    assert!(entries.is_empty(), "{entries:?}");
}

#[test]
fn typed_settled_of_an_older_entry_leaves_a_newer_typing_entry_alone() {
    let queue = DirectiveQueue::default();
    let older = push_and_take(&queue, "older");
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("newer", at(SETTLE_AFTER_TYPING)));
    let newer = queue
        .claim_head(target(), at(SETTLE_AFTER_TYPING))
        .head
        .expect("the next head is claimed");
    assert!(queue.take_head(&newer));

    queue.typed_settled(target(), older.entry_id);

    assert_eq!(texts_of(&queue.entries(target())), ["newer"]);
    queue.typed_settled(target(), newer.entry_id);
    let entries = queue.entries(target());
    assert!(entries.is_empty(), "{entries:?}");
}

#[test]
fn release_leaves_the_typing_entry_of_an_earlier_round() {
    let queue = DirectiveQueue::default();
    let typed = push_and_take(&queue, "typed");
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("next", at(SETTLE_AFTER_TYPING)));
    queue
        .claim_head(target(), at(SETTLE_AFTER_TYPING))
        .head
        .expect("the next head is claimed");

    queue.release(target());

    assert_eq!(texts_of(&queue.entries(target())), ["typed", "next"]);
    queue.typed_settled(target(), typed.entry_id);
    assert_eq!(texts_of(&queue.entries(target())), ["next"]);
}

#[test]
fn a_target_whose_only_entry_is_being_typed_is_listed_by_targets_only() {
    let queue = DirectiveQueue::default();
    let targets = queue.targets();
    assert!(targets.is_empty(), "{targets:?}");
    push_and_take(&queue, "typed");

    assert_eq!(queue.targets(), [target()]);
    let waiting_targets = queue.targets_with_waiting();
    assert!(waiting_targets.is_empty(), "{waiting_targets:?}");
}

#[test]
fn drain_and_close_never_see_the_entry_being_typed() {
    let queue = DirectiveQueue::default();
    push_and_take(&queue, "typed");
    queue.push(waiting("waits", at(Duration::ZERO)));

    assert_eq!(queue.drain(target()).len(), 1);
    queue.push(waiting("late", at(Duration::ZERO)));
    assert_eq!(queue.close().len(), 1);

    assert_eq!(texts_of(&queue.entries(target())), ["typed"]);
}

#[test]
fn take_head_fails_after_the_version_of_the_head_changed() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("old text", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO))
        .head
        .expect("the head is claimed");
    queue.drain(target());
    let mut edited = claimed.clone();
    edited.text = "new text".to_owned();
    edited.version += 1;
    queue.push(edited);

    assert!(!queue.take_head(&claimed));
    assert!(!queue.take_head_untyped(&claimed));

    let entries = queue.entries(target());
    assert_eq!(texts_of(&entries), ["new text"]);
    assert!(!entries[0].typing_begun);
}

#[test]
fn take_head_untyped_pops_the_head_and_never_sets_typing() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("withdrawn", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO))
        .head
        .expect("the head is claimed");

    assert!(queue.take_head_untyped(&claimed));

    let entries = queue.entries(target());
    assert!(entries.is_empty(), "{entries:?}");
    let targets = queue.targets();
    assert!(targets.is_empty(), "{targets:?}");
}

#[test]
fn begin_steps_marks_the_head_and_keeps_it_waiting_at_its_place() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("task", at(Duration::ZERO)));
    queue.push(waiting("behind", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO))
        .head
        .expect("the head is claimed");

    assert!(queue.begin_steps(target(), claimed.entry_id, claimed.version));

    let entries = queue.entries(target());
    assert_eq!(texts_of(&entries), ["task", "behind"]);
    assert!(entries[0].typing_begun);
    assert!(!entries[1].typing_begun);
    assert_eq!(queue.waiting_count(target()), 2);
}

#[test]
fn begin_steps_fails_for_a_gone_or_edited_entry_and_marks_nothing() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("task", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO))
        .head
        .expect("the head is claimed");

    assert!(!queue.begin_steps(target(), claimed.entry_id, claimed.version + 1));
    assert!(!queue.entries(target())[0].typing_begun);
    queue.drain(target());
    assert!(!queue.begin_steps(target(), claimed.entry_id, claimed.version));
}

#[test]
fn a_report_lists_its_own_words_without_the_kind_start_of_its_record_text() {
    let report = Origin::Report {
        text: "blocked: need the key".to_owned(),
        kind: ReportKind::Blocked,
    };
    let other_kind_start = Origin::Report {
        text: "done: the key".to_owned(),
        kind: ReportKind::Blocked,
    };
    let notice = Origin::EndNotice {
        text: "[temp ended: Temp (1): done]".to_owned(),
    };

    assert_eq!(report.report_words(), Some("need the key"));
    assert_eq!(other_kind_start.report_words(), Some("done: the key"));
    assert_eq!(notice.report_words(), Some("[temp ended: Temp (1): done]"));
    assert_eq!(Origin::Directive.report_words(), None);
}

#[test]
fn two_entries_with_one_text_have_different_ids_and_a_replacing_report_a_new_one() {
    let queue = DirectiveQueue::default();
    queue.push(waiting("same", at(Duration::ZERO)));
    queue.push(waiting("same", at(Duration::ZERO)));
    queue.push_report(report_from(2, "first", at(Duration::ZERO)));
    let replaced_id = queue.entries(target())[2].entry_id;

    queue.push_report(report_from(2, "second", at(Duration::ZERO)));

    let entries = queue.entries(target());
    assert_ne!(entries[0].entry_id, entries[1].entry_id);
    assert_eq!(entries[2].text, "second");
    assert_ne!(entries[2].entry_id, replaced_id);
}
