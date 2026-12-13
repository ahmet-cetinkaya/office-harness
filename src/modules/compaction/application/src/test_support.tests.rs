// SPDX-License-Identifier: AGPL-3.0-or-later

use compaction_domain::Trigger;

use super::*;

fn agent() -> AgentId {
    AgentId::from_u128(1)
}

fn new_run() -> NewRun {
    NewRun {
        agent_id: agent(),
        trigger: Trigger::CompactNow,
        actor: RunActor::User,
        level: None,
        session_run: None,
        share_before: None,
        asked_at: Timestamp::from_unix_millis(1),
    }
}

#[test]
fn an_ended_run_ends_once_and_a_missing_reason_is_refused() {
    let store = MemoryStore::shared();
    let id = store.insert_run(&new_run()).expect("insert");
    let at = Timestamp::from_unix_millis(2);
    assert!(store.end_run(id, RunResult::Skipped, None, at).is_err());
    assert_eq!(store.end_run(id, RunResult::Done, None, at), Ok(true));
    assert_eq!(store.end_run(id, RunResult::Done, None, at), Ok(false));
    assert_eq!(store.open_runs(), Ok(Vec::new()));
}

#[test]
fn a_rule_save_keeps_the_blocked_reason() {
    let store = MemoryStore::shared();
    let at = Timestamp::from_unix_millis(1);
    store
        .set_share_blocked(&agent(), Some("cli_unsupported"), at)
        .expect("blocked");
    store
        .save_rule(&agent(), ShareLevel::new(60).ok(), None, at)
        .expect("save");
    let stored = store.rule(&agent()).expect("rule").expect("row");
    assert_eq!(stored.share_blocked.as_deref(), Some("cli_unsupported"));
}

#[test]
fn the_clock_moves_both_times_together() {
    let clock = FakeClock::shared(Timestamp::from_unix_millis(1_000));
    let before = clock.instant();
    clock.advance(Duration::from_secs(2));
    assert_eq!(clock.now(), Timestamp::from_unix_millis(3_000));
    assert_eq!(clock.instant() - before, Duration::from_secs(2));
}

#[test]
fn the_queue_places_a_pushed_run_and_remembers_a_withdrawal() {
    let queue = FakeQueue::shared();
    assert_eq!(
        queue.push(&agent(), 7, RunActor::Office),
        PushAnswer::Waiting(1)
    );
    assert_eq!(queue.place(&agent(), 7), Some(1));
    queue.withdraw(&agent(), "session ended");
    assert_eq!(queue.withdrawals().len(), 1);
}

#[test]
fn the_other_fakes_answer_what_a_test_sets() {
    let facts = FakeAgentFacts::shared();
    facts.set_running(&agent(), false);
    facts.set_asleep(&agent(), true);
    facts.set_status(&agent(), Some(AgentStatus::Working));
    facts.set_command(&agent(), None);
    facts.set_sends_reports(&agent(), false);
    facts.set_last_prompted_wait(&agent(), None);
    facts.set_holds_text(&agent(), true);
    facts.set_session_run(&agent(), None);
    assert!(!facts.is_running(&agent()) && facts.is_asleep(&agent()));
    assert_eq!(facts.status(&agent()), Some(AgentStatus::Working));
    assert_eq!(facts.compaction_command(&agent()), None);
    assert!(!facts.sends_compaction_reports(&agent()) && facts.holds_office_text(&agent()));
    assert_eq!(facts.session_run(&agent()), None);
    assert_eq!(facts.name(&agent()).as_deref(), Some("Ada"));
    assert_eq!(facts.last_prompted_wait(&agent()), None);

    let holds = FakeHoldFacts::shared();
    holds.cover(&agent(), "paused");
    assert_eq!(holds.rule_run_delay(&agent()).as_deref(), Some("paused"));
    holds.uncover(&agent());
    assert_eq!(holds.rule_run_delay(&agent()), None);

    let share = FakeShareSource::shared();
    share.refuse(&agent(), "cli_unsupported");
    assert!(share.share_offer(&agent()).is_err());

    let due = FakeDailyDue::shared();
    let time = DailyTime::parse("07:05").expect("time");
    let after = Timestamp::from_unix_millis(1);
    due.set(time, after, Timestamp::from_unix_millis(9));
    assert_eq!(
        due.next_due_after(time, after),
        Some(Timestamp::from_unix_millis(9))
    );

    let actions = RecordingActions::shared();
    actions.record(&agent(), Actor::User, CompactionAction::CompactionRule, "x");
    assert_eq!(actions.entries().len(), 1);
    let events = RecordingEvents::shared();
    events.changed(&agent());
    assert_eq!(events.changes(), vec![agent()]);
    let note = RecordingNote::shared();
    note.set(&agent(), true);
    assert!(note.is_compacting(&agent()));
}
