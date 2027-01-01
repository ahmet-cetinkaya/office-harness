// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::common::ports::KeptRow;
use crate::common::ports::kept_entry_fake::{
    FAKE_STORE_FAILURE, FakeKeptAlerts, FakeKeptStore, KeptCall,
};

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

fn report_of(
    kind: ReportKind,
    sender: u128,
    text: &str,
    accepted_at: Timestamp,
) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Agent(AgentId::from_u128(sender)),
        target(),
        text,
        accepted_at,
        Origin::Report {
            text: text.to_owned(),
            kind,
        },
    )
}

fn report_from(sender: u128, text: &str, accepted_at: Timestamp) -> WaitingDirective {
    report_of(ReportKind::Done, sender, text, accepted_at)
}

fn info_from(sender: u128, text: &str, accepted_at: Timestamp) -> WaitingDirective {
    report_of(ReportKind::Info, sender, text, accepted_at)
}

fn end_notice_from(sender: u128) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Agent(AgentId::from_u128(sender)),
        target(),
        "ended",
        at(Duration::ZERO),
        Origin::EndNotice {
            text: "ended".to_owned(),
        },
    )
}

/// Pushes `text` and takes it out for typing, as a delivery round does.
fn push_and_take(queue: &DirectiveQueue, text: &str) -> WaitingDirective {
    queue.push(waiting(text, at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
        .head
        .expect("the head is claimed");
    assert!(queue.take_head(&claimed));
    claimed
}

fn queue_with_fakes() -> (DirectiveQueue, Arc<FakeKeptStore>, Arc<FakeKeptAlerts>) {
    let store = Arc::new(FakeKeptStore::default());
    let alerts = Arc::new(FakeKeptAlerts::default());
    let queue = DirectiveQueue::with_store(store.clone(), alerts.clone());
    (queue, store, alerts)
}

fn new_queue() -> DirectiveQueue {
    queue_with_fakes().0
}

fn texts_of(entries: &[WaitingDirective]) -> Vec<&str> {
    entries.iter().map(|entry| entry.text.as_str()).collect()
}

#[test]
fn an_empty_target_is_claimed_once_until_the_claim_ends() {
    let queue = new_queue();
    assert!(queue.claim_empty(target(), at(Duration::ZERO)));
    assert!(!queue.claim_empty(target(), at(Duration::ZERO)));
    queue.release(target());
    assert!(queue.claim_empty(target(), at(Duration::ZERO)));
}

#[test]
fn a_target_with_a_waiting_directive_is_not_claimed_empty() {
    let queue = new_queue();
    queue.push(waiting("first", at(Duration::ZERO)));
    assert!(!queue.claim_empty(target(), at(Duration::ZERO)));
}

#[test]
fn places_count_from_one_in_the_order_of_arrival() {
    let queue = new_queue();
    assert_eq!(
        queue.push(waiting("first", at(Duration::ZERO))),
        DirectivePush::Added { position: 1 }
    );
    assert_eq!(
        queue.push(waiting("second", at(Duration::ZERO))),
        DirectivePush::Added { position: 2 }
    );
    assert_eq!(queue.waiting_count(target()), 2);
    let claim = queue.claim_head(target(), at(Duration::ZERO), at(Duration::ZERO));
    assert_eq!(claim.head.map(|head| head.text).as_deref(), Some("first"));
}

#[test]
fn a_head_past_the_wait_limit_expires_and_the_next_is_claimed() {
    let queue = new_queue();
    queue.push(waiting("old", at(Duration::ZERO)));
    queue.push(waiting("new", at(WAIT_LIMIT)));
    let claim = queue.claim_head(target(), at(WAIT_LIMIT), at(WAIT_LIMIT));
    assert_eq!(claim.expired.len(), 1);
    assert_eq!(claim.expired[0].text, "old");
    assert_eq!(claim.head.map(|head| head.text).as_deref(), Some("new"));
}

#[test]
fn an_entry_past_the_wait_limit_behind_a_newer_head_expires_too() {
    let queue = new_queue();
    queue.push_report(info_from(2, "report", at(Duration::ZERO)));
    queue.push(waiting("old", at(Duration::from_secs(1))));
    // The newer report takes the place of the first at the head.
    queue.push_report(info_from(2, "newer report", at(WAIT_LIMIT)));
    let late = WAIT_LIMIT + Duration::from_secs(1);
    let claim = queue.claim_head(target(), at(late), at(late));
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
    let queue = new_queue();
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
    let queue = new_queue();
    assert!(queue.claim_empty(target(), at(Duration::ZERO)));
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("next", at(Duration::ZERO)));
    let early = SETTLE_AFTER_TYPING
        .checked_sub(Duration::from_millis(1))
        .expect("the gap is longer than 1 ms");
    assert!(
        queue
            .claim_head(target(), at(early), at(early))
            .head
            .is_none()
    );
    assert!(
        queue
            .claim_head(target(), at(SETTLE_AFTER_TYPING), at(SETTLE_AFTER_TYPING))
            .head
            .is_some()
    );
}

#[test]
fn a_claimed_head_is_not_claimed_twice() {
    let queue = new_queue();
    queue.push(waiting("first", at(Duration::ZERO)));
    assert!(
        queue
            .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
            .head
            .is_some()
    );
    assert!(
        queue
            .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
            .head
            .is_none()
    );
}

#[test]
fn draining_empties_the_queues() {
    let queue = new_queue();
    queue.push(waiting("first", at(Duration::ZERO)));
    queue.push(waiting("second", at(Duration::ZERO)));
    assert_eq!(queue.targets_with_waiting(), [target()]);
    assert_eq!(queue.drain(target()).len(), 2);
    assert_eq!(queue.waiting_count(target()), 0);
    assert!(!queue.wait_for_work(Duration::from_millis(1)));
}

#[test]
fn a_closed_queue_takes_in_and_hands_out_nothing_and_keeps_every_entry() {
    let (queue, store, _) = queue_with_fakes();
    queue.push(waiting("claimed", at(Duration::ZERO)));
    queue.push(waiting("kept", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
        .head
        .expect("the head is claimed");
    let calls_before = store.calls();

    queue.close();
    queue.release(target());

    assert_eq!(
        queue.push(waiting("late", at(Duration::ZERO))),
        DirectivePush::Closed
    );
    assert!(!queue.claim_empty(target(), at(Duration::ZERO)));
    assert!(
        queue
            .claim_head(
                target(),
                at(Duration::from_secs(60)),
                at(Duration::from_secs(60))
            )
            .head
            .is_none()
    );
    assert_eq!(texts_of(&queue.entries(target())), ["claimed", "kept"]);
    assert_eq!(store.calls(), calls_before);
    assert!(queue.targets_with_waiting().contains(&target()));
    assert_eq!(claimed.text, "claimed");
}

#[test]
fn a_closed_queue_claims_no_expired_entry_and_removes_no_row() {
    let (queue, store, _) = queue_with_fakes();
    queue.push(waiting("old", at(Duration::ZERO)));
    queue.close();

    let claim = queue.claim_head(target(), at(WAIT_LIMIT), at(WAIT_LIMIT));

    assert!(claim.expired.is_empty() && claim.head.is_none());
    assert_eq!(queue.waiting_count(target()), 1);
    assert_eq!(store.calls().len(), 1);
}

#[test]
fn a_closed_queue_refuses_take_head_and_begin_steps() {
    let queue = new_queue();
    queue.push(waiting("task", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
        .head
        .expect("head claimed");
    queue.close();
    assert!(!queue.take_head(&claimed));
    assert!(!queue.begin_steps(target(), claimed.entry_id, claimed.version));
}

#[test]
fn a_second_info_report_of_a_sender_replaces_its_waiting_one_in_place_with_its_own_time() {
    let queue = new_queue();
    queue.push(waiting("directive", at(Duration::ZERO)));
    let first = info_from(2, "first", at(Duration::ZERO));
    queue.push_report(first.clone());
    queue.push(waiting("after", at(Duration::ZERO)));

    let pushed = queue.push_report(info_from(2, "second", at(Duration::from_secs(5))));

    assert_eq!(
        pushed,
        ReportPush::Replaced {
            position: 2,
            replaced: first,
        }
    );
    assert_eq!(queue.waiting_count(target()), 3);
    let claim = queue.claim_head(target(), at(WAIT_LIMIT), at(WAIT_LIMIT));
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
fn an_info_report_never_replaces_the_claimed_head_and_joins_the_end_instead() {
    let queue = new_queue();
    queue.push_report(info_from(2, "first", at(Duration::ZERO)));
    let claim = queue.claim_head(target(), at(Duration::ZERO), at(Duration::ZERO));
    let claimed = claim.head.expect("claimed head");
    assert_eq!(claimed.text, "first");

    let pushed = queue.push_report(info_from(2, "second", at(Duration::ZERO)));

    assert_eq!(pushed, ReportPush::Added { position: 2 });
    assert!(queue.take_head(&claimed));
}

#[test]
fn of_two_waiting_info_reports_the_newer_one_is_replaced() {
    let queue = new_queue();
    let start = at(Duration::ZERO);
    queue.push_report(info_from(2, "first", start));
    queue.claim_head(target(), start, start);
    queue.push_report(info_from(2, "second", start));
    queue.release(target());

    let pushed = queue.push_report(info_from(2, "third", start));

    assert!(matches!(pushed, ReportPush::Replaced { position: 2, .. }));
    assert_eq!(texts_of(&queue.entries(target())), ["first", "third"]);
}

#[test]
fn reports_take_at_most_their_share_and_directives_keep_the_rest() {
    let queue = new_queue();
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
fn an_important_report_is_never_replaced_and_replaces_none() {
    let queue = new_queue();
    let start = at(Duration::ZERO);
    queue.push_report(info_from(2, "info", start));
    for (kind, text) in [
        (ReportKind::Done, "done"),
        (ReportKind::Question, "question"),
        (ReportKind::Blocked, "blocked"),
    ] {
        let pushed = queue.push_report(report_of(kind, 2, text, start));
        assert!(matches!(pushed, ReportPush::Added { .. }), "{text}");
    }

    let newer = queue.push_report(info_from(2, "newer info", start));

    assert!(matches!(newer, ReportPush::Replaced { position: 1, .. }));
    assert_eq!(
        texts_of(&queue.entries(target())),
        ["newer info", "done", "question", "blocked"]
    );
}

#[test]
fn a_fourth_important_report_of_a_sender_is_refused_and_others_still_fit() {
    let queue = new_queue();
    let start = at(Duration::ZERO);
    for text in ["one", "two", "three"] {
        queue.push_report(report_from(2, text, start));
    }

    let fourth = queue.push_report(report_from(2, "four", start));
    let info = queue.push_report(info_from(2, "info", start));
    let other = queue.push_report(report_from(3, "other", start));

    assert_eq!(fourth, ReportPush::Refused(ReportRoom::NoRoomForSender));
    assert_eq!(info, ReportPush::Added { position: 4 });
    assert_eq!(other, ReportPush::Added { position: 5 });
}

#[test]
fn the_last_words_of_a_temp_pass_both_report_numbers_but_not_a_full_queue() {
    let queue = new_queue();
    let start = at(Duration::ZERO);
    let mut last_report = report_from(2, "finished", start);
    last_report.from_temp = true;
    for text in ["one", "two", "three"] {
        queue.push_report(report_from(2, text, start));
    }
    for sender in 103..100 + u128::try_from(REPORT_SHARE).expect("small share") {
        queue.push_report(report_from(sender, "done", start));
    }

    assert_eq!(
        queue.push_report(last_report.clone()),
        ReportPush::Added { position: 11 }
    );
    assert_eq!(
        queue.push_report(end_notice_from(3)),
        ReportPush::Added { position: 12 }
    );

    fill_with_directives(&queue, QUEUE_LIMIT - 12);
    last_report.entry_id = EntryId::generate();
    for refused in [last_report, end_notice_from(4)] {
        assert_eq!(
            queue.push_report(refused),
            ReportPush::Refused(ReportRoom::Full)
        );
    }
}

#[test]
fn an_entry_expires_by_the_wall_clock_alone_and_a_name_command_never_does() {
    let queue = new_queue();
    let start = at(Duration::ZERO);
    let name_command = WaitingDirective::for_test(
        Sender::Person,
        target(),
        "",
        start,
        Origin::SessionRename(QueuedRename {
            run_id: "run".to_owned(),
            is_second_try: false,
        }),
    );
    queue.push(name_command);
    queue.push(waiting("old", start));

    let just_before = WAIT_LIMIT.saturating_sub(Duration::from_millis(1));
    let early = queue.claim_head(target(), at(WAIT_LIMIT * 2), at(just_before));
    assert!(early.expired.is_empty(), "{:?}", early.expired);
    queue.release(target());

    let late = queue.claim_head(target(), start, at(WAIT_LIMIT));
    assert_eq!(texts_of(&late.expired), ["old"]);
    assert_eq!(queue.waiting_count(target()), 1);
}

#[test]
fn a_full_queue_refuses_a_new_report_but_a_replacement_still_fits() {
    let queue = new_queue();
    queue.push_report(info_from(2, "first", at(Duration::ZERO)));
    for _ in 1..QUEUE_LIMIT {
        queue.push(waiting("directive", at(Duration::ZERO)));
    }

    assert_eq!(
        queue.report_room(target(), AgentId::from_u128(3), ReportClass::Info),
        ReportRoom::Full
    );
    assert_eq!(
        queue.report_room(target(), AgentId::from_u128(2), ReportClass::Info),
        ReportRoom::Replace
    );
}

#[test]
fn a_taken_head_is_listed_first_at_place_1_and_has_begun_typing() {
    let queue = new_queue();
    queue.push(waiting("typed", at(Duration::ZERO)));
    queue.push(waiting("next", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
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
    let queue = new_queue();
    push_and_take(&queue, "typed");

    let directive = queue.push(waiting("directive", at(Duration::ZERO)));
    let report = queue.push_report(info_from(2, "report", at(Duration::ZERO)));
    let replacement = queue.push_report(info_from(2, "newer report", at(Duration::ZERO)));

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
    let queue = new_queue();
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
    let queue = new_queue();
    let typed = push_and_take(&queue, "typed");

    queue.finish(target(), at(Duration::ZERO));
    assert_eq!(texts_of(&queue.entries(target())), ["typed"]);

    queue.typed_settled(target(), typed.entry_id);
    let entries = queue.entries(target());
    assert!(entries.is_empty(), "{entries:?}");
}

#[test]
fn typed_settled_of_an_older_entry_leaves_a_newer_typing_entry_alone() {
    let queue = new_queue();
    let older = push_and_take(&queue, "older");
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("newer", at(SETTLE_AFTER_TYPING)));
    let newer = queue
        .claim_head(target(), at(SETTLE_AFTER_TYPING), at(SETTLE_AFTER_TYPING))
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
    let queue = new_queue();
    let typed = push_and_take(&queue, "typed");
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("next", at(SETTLE_AFTER_TYPING)));
    queue
        .claim_head(target(), at(SETTLE_AFTER_TYPING), at(SETTLE_AFTER_TYPING))
        .head
        .expect("the next head is claimed");

    queue.release(target());

    assert_eq!(texts_of(&queue.entries(target())), ["typed", "next"]);
    queue.typed_settled(target(), typed.entry_id);
    assert_eq!(texts_of(&queue.entries(target())), ["next"]);
}

#[test]
fn a_target_whose_only_entry_is_being_typed_is_listed_by_targets_only() {
    let queue = new_queue();
    let targets = queue.targets();
    assert!(targets.is_empty(), "{targets:?}");
    push_and_take(&queue, "typed");

    assert_eq!(queue.targets(), [target()]);
    let waiting_targets = queue.targets_with_waiting();
    assert!(waiting_targets.is_empty(), "{waiting_targets:?}");
}

#[test]
fn drain_never_sees_the_entry_being_typed() {
    let queue = new_queue();
    push_and_take(&queue, "typed");
    queue.push(waiting("waits", at(Duration::ZERO)));

    assert_eq!(queue.drain(target()).len(), 1);

    assert_eq!(texts_of(&queue.entries(target())), ["typed"]);
}

#[test]
fn take_head_fails_after_the_version_of_the_head_changed() {
    let queue = new_queue();
    queue.push(waiting("old text", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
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
    let queue = new_queue();
    queue.push(waiting("withdrawn", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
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
    let queue = new_queue();
    queue.push(waiting("task", at(Duration::ZERO)));
    queue.push(waiting("behind", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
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
    let queue = new_queue();
    queue.push(waiting("task", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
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
    let queue = new_queue();
    queue.push(waiting("same", at(Duration::ZERO)));
    queue.push(waiting("same", at(Duration::ZERO)));
    queue.push_report(info_from(2, "first", at(Duration::ZERO)));
    let replaced_id = queue.entries(target())[2].entry_id;

    queue.push_report(info_from(2, "second", at(Duration::ZERO)));

    let entries = queue.entries(target());
    assert_ne!(entries[0].entry_id, entries[1].entry_id);
    assert_eq!(entries[2].text, "second");
    assert_ne!(entries[2].entry_id, replaced_id);
}

fn id_of(queue: &DirectiveQueue, index: usize) -> EntryId {
    queue.entries(target())[index].entry_id
}

#[test]
fn a_push_at_head_writes_the_head_insert_so_the_store_keeps_its_place() {
    let (queue, store, _) = queue_with_fakes();
    let first = waiting("first", at(Duration::ZERO));
    let head = waiting("head", at(Duration::ZERO));
    let (first_id, head_id) = (first.entry_id, head.entry_id);

    queue.push(first);
    queue.push_at_head(head);

    assert_eq!(
        store.calls(),
        [KeptCall::Insert(first_id), KeptCall::InsertAtHead(head_id)]
    );
    assert_eq!(id_of(&queue, 0), head_id);
}

fn briefing_update(accepted_at: Timestamp) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Office,
        target(),
        "briefing",
        accepted_at,
        Origin::BriefingUpdate,
    )
}

fn task_directive(accepted_at: Timestamp) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Agent(AgentId::from_u128(1)),
        target(),
        "task",
        accepted_at,
        Origin::TaskDirective(QueuedTask {
            task_id: "T-1".to_owned(),
            name: "fix login".to_owned(),
            delivery_id: "delivery-1".to_owned(),
        }),
    )
}

#[test]
fn a_task_goes_before_the_briefing_only_when_it_waits_right_behind_it() {
    let start = at(Duration::ZERO);
    let queue = new_queue();
    queue.push(briefing_update(start));
    assert!(!queue.put_task_before_briefing(target()));
    queue.push(task_directive(start));

    assert!(queue.put_task_before_briefing(target()));

    assert_eq!(texts_of(&queue.waiting_of(target())), ["task", "briefing"]);
    assert!(!queue.put_task_before_briefing(target()));

    let with_plain_between = new_queue();
    with_plain_between.push(briefing_update(start));
    with_plain_between.push(waiting("plain", start));
    with_plain_between.push(task_directive(start));

    assert!(!with_plain_between.put_task_before_briefing(target()));
}

#[test]
fn a_push_writes_the_insert_in_queue_order_before_the_entry_waits() {
    let (queue, store, _) = queue_with_fakes();
    let first = waiting("first", at(Duration::ZERO));
    let second = waiting("second", at(Duration::ZERO));
    let (first_id, second_id) = (first.entry_id, second.entry_id);

    queue.push(first);
    queue.push(second);

    assert_eq!(
        store.calls(),
        [KeptCall::Insert(first_id), KeptCall::Insert(second_id)]
    );
}

#[test]
fn a_refused_push_writes_nothing() {
    let (queue, store, _) = queue_with_fakes();
    for _ in 0..QUEUE_LIMIT {
        queue.push(waiting("waits", at(Duration::ZERO)));
    }
    let writes = store.calls().len();

    assert_eq!(
        queue.push(waiting("too many", at(Duration::ZERO))),
        DirectivePush::Full
    );
    queue.close();
    assert_eq!(
        queue.push(waiting("late", at(Duration::ZERO))),
        DirectivePush::Closed
    );

    assert_eq!(store.calls().len(), writes);
}

#[test]
fn a_failed_insert_leaves_nothing_waiting_and_raises_one_alert() {
    let (queue, store, alerts) = queue_with_fakes();
    store.fail_on("insert");

    let pushed = queue.push(waiting("lost", at(Duration::ZERO)));

    assert_eq!(pushed, DirectivePush::NotKept);
    assert_eq!(queue.waiting_count(target()), 0);
    let emptied = queue.entries(target());
    assert!(emptied.is_empty(), "{emptied:?}");
    let messages = alerts.messages();
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains(FAKE_STORE_FAILURE), "{messages:?}");
}

#[test]
fn a_report_that_replaces_writes_one_replace_and_one_that_joins_writes_an_insert() {
    let (queue, store, _) = queue_with_fakes();
    let first = info_from(2, "first", at(Duration::ZERO));
    let second = info_from(2, "second", at(Duration::ZERO));
    let other = info_from(3, "other", at(Duration::ZERO));
    let (first_id, second_id, other_id) = (first.entry_id, second.entry_id, other.entry_id);

    queue.push_report(first);
    queue.push_report(second);
    queue.push_report(other);

    assert_eq!(
        store.calls(),
        [
            KeptCall::Insert(first_id),
            KeptCall::Replace {
                old: first_id,
                new: second_id
            },
            KeptCall::Insert(other_id),
        ]
    );
}

#[test]
fn a_failed_report_write_leaves_the_queue_as_it_was() {
    let (queue, store, alerts) = queue_with_fakes();
    queue.push_report(info_from(2, "first", at(Duration::ZERO)));
    store.fail_on("replace");
    store.fail_on("insert");

    let replaced = queue.push_report(info_from(2, "second", at(Duration::ZERO)));
    let joined = queue.push_report(info_from(3, "other", at(Duration::ZERO)));

    assert_eq!(replaced, ReportPush::NotKept);
    assert_eq!(joined, ReportPush::NotKept);
    assert_eq!(texts_of(&queue.entries(target())), ["first"]);
    assert_eq!(alerts.messages().len(), 2);
}

#[test]
fn take_head_writes_typing_begun_first_and_a_failed_write_takes_nothing() {
    let (queue, store, alerts) = queue_with_fakes();
    queue.push(waiting("head", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
        .head
        .expect("the head is claimed");
    store.fail_on("mark_typing");

    assert!(!queue.take_head(&claimed));
    assert!(!queue.entries(target())[0].typing_begun);
    assert_eq!(queue.waiting_count(target()), 1);
    assert_eq!(alerts.messages().len(), 1);

    store.stop_failing("mark_typing");
    assert!(queue.take_head(&claimed));
    assert_eq!(
        store.calls().last(),
        Some(&KeptCall::MarkTyping(claimed.entry_id, true))
    );
    assert!(queue.entries(target())[0].typing_begun);
}

#[test]
fn begin_steps_writes_typing_begun_first_and_a_failed_write_begins_nothing() {
    let (queue, store, _) = queue_with_fakes();
    queue.push(waiting("task", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
        .head
        .expect("the head is claimed");
    store.fail_on("mark_typing");

    assert!(!queue.begin_steps(target(), claimed.entry_id, claimed.version));
    assert!(!queue.entries(target())[0].typing_begun);

    store.stop_failing("mark_typing");
    assert!(queue.begin_steps(target(), claimed.entry_id, claimed.version));
    assert!(queue.entries(target())[0].typing_begun);
}

#[test]
fn typed_settled_removes_the_row_after_the_take_and_clears_typing() {
    let (queue, store, _) = queue_with_fakes();
    let typed = push_and_take(&queue, "typed");
    queue.finish(target(), at(Duration::ZERO));

    queue.typed_settled(target(), typed.entry_id);

    let calls = store.calls();
    assert_eq!(
        calls[calls.len() - 2..],
        [
            KeptCall::MarkTyping(typed.entry_id, true),
            KeptCall::Remove(typed.entry_id)
        ]
    );
    let emptied = queue.entries(target());
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn a_failed_remove_of_a_typed_entry_still_clears_typing_alerts_once_and_retries() {
    let (queue, store, alerts) = queue_with_fakes();
    let typed = push_and_take(&queue, "typed");
    queue.finish(target(), at(Duration::ZERO));
    store.fail_on("remove");

    queue.typed_settled(target(), typed.entry_id);
    queue.retry_unremoved();
    queue.retry_unremoved();

    let emptied = queue.entries(target());

    assert!(emptied.is_empty(), "{emptied:?}");
    assert_eq!(alerts.messages().len(), 1);

    store.stop_failing("remove");
    let before = store.calls().len();
    queue.retry_unremoved();
    queue.retry_unremoved();
    let calls = store.calls();
    assert_eq!(calls[before..], [KeptCall::Remove(typed.entry_id)]);
}

#[test]
fn typed_settled_of_an_older_entry_removes_its_row_and_keeps_the_newer_typing_entry() {
    let (queue, store, _) = queue_with_fakes();
    let older = push_and_take(&queue, "older");
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("newer", at(Duration::ZERO)));
    let newer = queue
        .claim_head(
            target(),
            at(Duration::from_secs(5)),
            at(Duration::from_secs(5)),
        )
        .head
        .expect("the next head is claimed");
    assert!(queue.take_head(&newer));

    queue.typed_settled(target(), older.entry_id);

    assert_eq!(texts_of(&queue.entries(target())), ["newer"]);
    assert_eq!(
        store.calls().last(),
        Some(&KeptCall::Remove(older.entry_id))
    );
}

#[test]
fn an_expired_entry_whose_remove_failed_stays_and_is_never_claimed_with_one_alert() {
    let (queue, store, alerts) = queue_with_fakes();
    queue.push(waiting("old", at(Duration::ZERO)));
    queue.push(waiting("newer", at(WAIT_LIMIT)));
    let old_id = id_of(&queue, 0);
    store.fail_on("remove_all");

    for round in 0..3 {
        let claim = queue.claim_head(
            target(),
            at(WAIT_LIMIT + Duration::from_secs(round)),
            at(WAIT_LIMIT + Duration::from_secs(round)),
        );
        assert!(claim.expired.is_empty() && claim.head.is_none());
    }
    assert_eq!(queue.waiting_count(target()), 2);
    assert_eq!(alerts.messages().len(), 1);

    store.stop_failing("remove_all");
    let claim = queue.claim_head(
        target(),
        at(WAIT_LIMIT + Duration::from_secs(3)),
        at(WAIT_LIMIT + Duration::from_secs(3)),
    );
    assert_eq!(claim.expired.len(), 1);
    assert_eq!(claim.expired[0].entry_id, old_id);
    assert_eq!(claim.head.map(|head| head.text).as_deref(), Some("newer"));
    assert_eq!(
        store.calls().last(),
        Some(&KeptCall::RemoveAll(vec![old_id]))
    );
}

#[test]
fn a_failed_drain_keeps_every_entry_and_alerts_once_across_rounds() {
    let (queue, store, alerts) = queue_with_fakes();
    queue.push(waiting("first", at(Duration::ZERO)));
    queue.push(waiting("second", at(Duration::ZERO)));
    store.fail_on("remove_all");

    let emptied = queue.drain(target());

    assert!(emptied.is_empty(), "{emptied:?}");
    let emptied = queue.drain(target());
    assert!(emptied.is_empty(), "{emptied:?}");

    assert_eq!(queue.waiting_count(target()), 2);
    assert_eq!(alerts.messages().len(), 1);

    store.stop_failing("remove_all");
    assert_eq!(queue.drain(target()).len(), 2);
    assert_eq!(queue.waiting_count(target()), 0);
}

#[test]
fn a_failed_untyped_take_keeps_the_head_and_the_next_round_takes_it() {
    let (queue, store, alerts) = queue_with_fakes();
    queue.push(waiting("withdrawn", at(Duration::ZERO)));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
        .head
        .expect("the head is claimed");
    store.fail_on("remove");

    assert!(!queue.take_head_untyped(&claimed));
    assert!(!queue.take_head_untyped(&claimed));
    assert_eq!(queue.waiting_count(target()), 1);
    assert_eq!(alerts.messages().len(), 1);

    store.stop_failing("remove");
    assert!(queue.take_head_untyped(&claimed));
    assert_eq!(queue.waiting_count(target()), 0);
}

#[test]
fn the_person_withdraw_removes_the_row_first_and_a_failed_remove_refuses_not_kept() {
    let (queue, store, _) = queue_with_fakes();
    queue.push(waiting("one", at(Duration::ZERO)));
    let entry = queue.entries(target())[0].clone();
    store.fail_on("remove");

    let refused = queue.remove_by_person(target(), entry.entry_id, entry.version);

    assert_eq!(refused, Err(EntryRefusal::NotKept));
    assert_eq!(queue.entries(target()), std::slice::from_ref(&entry));

    store.stop_failing("remove");
    let removed = queue
        .remove_by_person(target(), entry.entry_id, entry.version)
        .expect("withdrawn");
    assert_eq!(removed, entry);
    assert_eq!(
        store.calls().last(),
        Some(&KeptCall::Remove(entry.entry_id))
    );
}

#[test]
fn the_person_edit_writes_the_body_first_and_a_failed_write_refuses_not_kept() {
    let (queue, store, _) = queue_with_fakes();
    queue.push(waiting("old text", at(Duration::ZERO)));
    let entry = queue.entries(target())[0].clone();
    store.fail_on("update_body");

    let refused =
        queue.replace_text_by_person(target(), entry.entry_id, entry.version, "new", Ok(()));

    assert_eq!(refused, Err(EntryRefusal::NotKept));
    assert_eq!(queue.entries(target()), std::slice::from_ref(&entry));

    store.stop_failing("update_body");
    let edited = queue
        .replace_text_by_person(target(), entry.entry_id, entry.version, "new", Ok(()))
        .expect("edited");
    assert_eq!(edited.old_text, "old text");
    assert_eq!(edited.entry.version, entry.version + 1);
    assert_eq!(
        store.calls().last(),
        Some(&KeptCall::UpdateBody(entry.entry_id))
    );
    assert_eq!(texts_of(&queue.entries(target())), ["new"]);
}

#[test]
fn a_refused_person_action_writes_nothing() {
    let (queue, store, _) = queue_with_fakes();
    queue.push(waiting("report", at(Duration::ZERO)));
    queue.push_report(report_from(2, "report", at(Duration::ZERO)));
    let report = queue.entries(target())[1].clone();
    let writes = store.calls().len();

    let refused =
        queue.replace_text_by_person(target(), report.entry_id, report.version, "x", Ok(()));
    let stale = queue.remove_by_person(target(), report.entry_id, report.version + 1);

    assert_eq!(refused, Err(EntryRefusal::NotEditable));
    assert_eq!(stale, Err(EntryRefusal::Changed));
    assert_eq!(store.calls().len(), writes);
}

#[test]
fn restore_queues_the_rows_in_order_with_their_accept_time_and_no_store_write() {
    let (queue, store, _) = queue_with_fakes();
    let rows = vec![
        KeptRow {
            entry: waiting("first", at(Duration::ZERO)),
            typing_begun: false,
        },
        KeptRow {
            entry: waiting("second", at(Duration::from_secs(9))),
            typing_begun: false,
        },
    ];

    queue.restore(rows);

    let entries = queue.entries(target());
    assert_eq!(texts_of(&entries), ["first", "second"]);
    assert_eq!(entries[0].accepted_wall, at(Duration::ZERO));
    assert_eq!(entries[1].accepted_wall, at(Duration::from_secs(9)));
    let emptied = store.calls();
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn the_wait_ends_when_the_last_delivery_and_its_outcome_end() {
    let queue = Arc::new(new_queue());
    let typed = push_and_take(&queue, "typed");
    assert!(!queue.wait_until_idle(Duration::from_millis(5)));

    queue.finish(target(), at(Duration::ZERO));
    assert!(!queue.wait_until_idle(Duration::from_millis(5)));

    queue.typed_settled(target(), typed.entry_id);
    assert!(queue.wait_until_idle(Duration::from_millis(5)));
}

#[test]
fn finish_release_and_typed_settled_each_wake_the_stop_wait() {
    for end in ["finish", "release", "typed_settled"] {
        let queue = Arc::new(new_queue());
        let typed = push_and_take(&queue, end);
        if end == "typed_settled" {
            queue.finish(target(), at(Duration::ZERO));
        }
        let waiter = {
            let queue = Arc::clone(&queue);
            std::thread::spawn(move || queue.wait_until_idle(Duration::from_secs(30)))
        };
        std::thread::sleep(Duration::from_millis(50));

        match end {
            "finish" => {
                queue.finish(target(), at(Duration::ZERO));
                queue.typed_settled(target(), typed.entry_id);
            }
            "release" => queue.release(target()),
            _ => queue.typed_settled(target(), typed.entry_id),
        }

        assert!(waiter.join().expect("the waiter ends"), "{end}");
    }
}

#[test]
fn a_release_of_a_claim_that_took_nothing_changes_no_unsettled_count() {
    let queue = new_queue();
    let typed = push_and_take(&queue, "typed");
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("next", at(Duration::ZERO)));
    queue
        .claim_head(
            target(),
            at(Duration::from_secs(5)),
            at(Duration::from_secs(5)),
        )
        .head
        .expect("claimed");

    queue.release(target());
    assert!(!queue.wait_until_idle(Duration::from_millis(5)));

    queue.typed_settled(target(), typed.entry_id);
    assert!(queue.wait_until_idle(Duration::from_millis(5)));
}

#[test]
fn the_wait_does_not_end_while_an_earlier_taken_entry_whose_typing_slot_was_overwritten_is_unsettled()
 {
    let queue = new_queue();
    let first = push_and_take(&queue, "first");
    queue.finish(target(), at(Duration::ZERO));
    queue.push(waiting("second", at(Duration::ZERO)));
    let second = queue
        .claim_head(target(), at(SETTLE_AFTER_TYPING), at(SETTLE_AFTER_TYPING))
        .head
        .expect("the second head is claimed");
    assert!(queue.take_head(&second));
    queue.finish(target(), at(SETTLE_AFTER_TYPING));

    queue.typed_settled(target(), second.entry_id);
    assert!(!queue.wait_until_idle(Duration::from_millis(5)));

    queue.typed_settled(target(), first.entry_id);
    assert!(queue.wait_until_idle(Duration::from_millis(5)));
}

#[test]
fn a_report_replace_arms_the_write_log_checkpoint() {
    let (queue, store, _alerts) = queue_with_fakes();
    queue.push_report(info_from(2, "first", at(Duration::ZERO)));
    queue.checkpoint_log_after_removal().expect("insert only");
    assert!(!store.calls().contains(&KeptCall::CheckpointLog));

    queue.push_report(info_from(2, "second", at(Duration::ZERO)));
    queue.checkpoint_log_after_removal().expect("checkpoint");

    assert_eq!(store.calls().last(), Some(&KeptCall::CheckpointLog));
}

fn answer(text: &str) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Person,
        target(),
        text,
        at(Duration::ZERO),
        Origin::Answer(AnswerEntry::for_test()),
    )
}

fn fill_with_directives(queue: &DirectiveQueue, count: usize) {
    for number in 0..count {
        queue.push(waiting(&format!("task {number}"), at(Duration::ZERO)));
    }
}

#[test]
fn an_answer_joins_the_end_of_a_full_queue_and_a_directive_is_then_refused() {
    let queue = new_queue();
    fill_with_directives(&queue, QUEUE_LIMIT);

    assert_eq!(
        queue.push_answer(answer("use option B")),
        AnswerPush::Added {
            position: QUEUE_LIMIT + 1
        }
    );

    assert_eq!(queue.waiting_count(target()), QUEUE_LIMIT + 1);
    assert_eq!(queue.limited_count(target()), QUEUE_LIMIT);
    assert_eq!(
        queue.push(waiting("one more", at(Duration::ZERO))),
        DirectivePush::Full
    );
    let last = queue.waiting_of(target()).pop().expect("the answer");
    assert_eq!(last.text, "use option B");
}

#[test]
fn a_full_report_share_and_ten_directives_still_leave_room_for_an_answer() {
    let queue = new_queue();
    for sender in 0..u128::try_from(REPORT_SHARE).expect("small share") {
        queue.push_report(report_from(sender + 100, "done", at(Duration::ZERO)));
    }
    fill_with_directives(&queue, QUEUE_LIMIT - REPORT_SHARE);

    assert_eq!(
        queue.push_answer(answer("go on")),
        AnswerPush::Added {
            position: QUEUE_LIMIT + 1
        }
    );
    assert_eq!(
        queue.report_room(target(), AgentId::from_u128(999), ReportClass::Info),
        ReportRoom::Full
    );
}

#[test]
fn an_answer_counts_toward_the_report_share_of_no_report() {
    let queue = new_queue();
    queue.push_answer(answer("go on"));
    for sender in 0..u128::try_from(REPORT_SHARE).expect("small share") {
        assert!(matches!(
            queue.push_report(report_from(sender + 100, "done", at(Duration::ZERO))),
            ReportPush::Added { .. }
        ));
    }
}

#[test]
fn a_second_answer_to_one_target_is_refused_and_another_target_takes_its_own() {
    let (queue, store, _alerts) = queue_with_fakes();
    queue.push_answer(answer("first"));
    let inserts = store.calls().len();

    assert_eq!(
        queue.push_answer(answer("second")),
        AnswerPush::AlreadyWaiting
    );

    assert_eq!(store.calls().len(), inserts, "nothing was stored");
    let mut other = answer("other");
    other.target = AgentId::from_u128(8);
    assert_eq!(queue.push_answer(other), AnswerPush::Added { position: 1 });
}

#[test]
fn an_answer_that_is_being_typed_still_blocks_a_second_one() {
    let queue = new_queue();
    queue.push_answer(answer("first"));
    let claimed = queue
        .claim_head(target(), at(Duration::ZERO), at(Duration::ZERO))
        .head
        .expect("the answer is the head");
    assert!(queue.take_head(&claimed));

    assert_eq!(
        queue.push_answer(answer("second")),
        AnswerPush::AlreadyWaiting
    );
}

#[test]
fn an_answer_the_store_cannot_keep_is_not_queued() {
    let (queue, store, alerts) = queue_with_fakes();
    store.fail_on("insert");

    assert_eq!(queue.push_answer(answer("first")), AnswerPush::NotKept);

    assert_eq!(queue.waiting_count(target()), 0);
    assert_eq!(alerts.messages().len(), 1);
}

#[test]
fn a_closed_queue_takes_no_answer() {
    let queue = new_queue();
    queue.close();

    assert_eq!(queue.push_answer(answer("first")), AnswerPush::Closed);
}

#[test]
fn taking_the_entries_of_agents_takes_those_sent_to_them_and_those_they_sent() {
    let queue = new_queue();
    let sent_to_set = waiting("to the set", at(Duration::ZERO));
    let sent_by_set = WaitingDirective {
        target: AgentId::from_u128(8),
        sender: Sender::Agent(target()),
        ..waiting("by the set", at(Duration::ZERO))
    };
    let unrelated = WaitingDirective {
        target: AgentId::from_u128(8),
        ..waiting("unrelated", at(Duration::ZERO))
    };
    queue.push(sent_to_set.clone());
    queue.push(sent_by_set.clone());
    queue.push(unrelated.clone());
    let agents: HashSet<AgentId> = [target()].into();

    let taken = queue.take_involving(&agents).expect("removed");

    assert_eq!(taken.len(), 2);
    assert!(taken.contains(&sent_to_set));
    assert!(taken.contains(&sent_by_set));
    assert_eq!(queue.waiting_count(AgentId::from_u128(8)), 1);
    assert_eq!(queue.waiting_count(target()), 0);
}

#[test]
fn a_failed_take_of_the_entries_of_agents_keeps_every_entry_and_alerts() {
    let (queue, store, alerts) = queue_with_fakes();
    queue.push(waiting("to the set", at(Duration::ZERO)));
    store.fail_on("remove_all");
    let agents: HashSet<AgentId> = [target()].into();

    assert_eq!(queue.take_involving(&agents), None);

    assert_eq!(queue.waiting_count(target()), 1);
    assert_eq!(alerts.messages().len(), 1);
    store.stop_failing("remove_all");
    assert_eq!(
        queue.take_involving(&agents).map(|taken| taken.len()),
        Some(1)
    );
}
