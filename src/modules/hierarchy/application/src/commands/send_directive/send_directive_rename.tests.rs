// SPDX-License-Identifier: AGPL-3.0-or-later

//! The name command of a renamed session in the queue (0102 D4, D5a): its
//! one place, its second try, and every way it ends.

use std::collections::VecDeque;
use std::sync::mpsc;

use super::hold_guard::guarded;
use hierarchy_domain::HoldScope;

use super::*;
use crate::common::ports::{NameCommandEnd, NameCommands, NameTyping};

const RUN: &str = "run-1";
const OTHER_RUN: &str = "run-2";
const SWITCHED_OFF: &str = "the person switched off agent changes of the office structure";
const NOT_SHOWN: &str = "the CLI did not show the name command; the office removed its text again";

/// The host's side: answers each typing in turn and keeps what it was asked.
#[derive(Default)]
struct FakeNameCommands {
    typings: Mutex<VecDeque<Result<NameTyping, String>>>,
    typed_runs: Mutex<Vec<String>>,
    refusal: Mutex<Option<String>>,
    ends: Mutex<Vec<(String, NameCommandEnd)>>,
    /// Told when a typing began; the typing then waits for the answer.
    typing_gate: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
}

fn run_of(entry: &WaitingDirective) -> String {
    entry
        .origin
        .rename()
        .expect("a name command")
        .run_id
        .clone()
}

impl NameCommands for FakeNameCommands {
    fn refusal(&self, _entry: &WaitingDirective) -> Option<String> {
        locked(&self.refusal).clone()
    }

    fn type_command(&self, entry: &WaitingDirective) -> Result<NameTyping, String> {
        locked(&self.typed_runs).push(run_of(entry));
        if let Some((began, go_on)) = locked(&self.typing_gate).take() {
            began.send(()).expect("the test waits");
            go_on.recv().expect("the test answers");
        }
        locked(&self.typings)
            .pop_front()
            .unwrap_or(Ok(NameTyping::Submitted))
    }

    fn ended(&self, entry: &WaitingDirective, end: NameCommandEnd) {
        locked(&self.ends).push((run_of(entry), end));
    }
}

struct Fixture {
    harness: Harness,
    family: Family,
    commands: Arc<FakeNameCommands>,
}

impl Fixture {
    fn new() -> Self {
        let family = family();
        let harness = named_harness(&family);
        Self::around(family, harness)
    }

    fn around(family: Family, mut harness: Harness) -> Self {
        let commands = Arc::new(FakeNameCommands::default());
        harness.handler = harness.handler.with_name_commands(commands.clone());
        Self {
            harness,
            family,
            commands,
        }
    }

    fn lead_renames(&self, run_id: &str) {
        self.harness
            .handler
            .queue_rename(self.family.member, run_id, Some(self.family.lead))
            .expect("queued");
    }

    fn answers(&self, typings: impl IntoIterator<Item = NameTyping>) {
        *locked(&self.commands.typings) = typings.into_iter().map(Ok).collect();
    }

    fn typed_runs(&self) -> Vec<String> {
        locked(&self.commands.typed_runs).clone()
    }

    fn ends(&self) -> Vec<(String, NameCommandEnd)> {
        locked(&self.commands.ends).clone()
    }

    fn waiting(&self) -> usize {
        self.harness.handler.waiting_count(self.family.member)
    }

    /// The one end of the one name command is `reason`, and the record that
    /// names both agents says it.
    fn assert_dropped(&self, reason: &str) {
        assert_eq!(self.ends(), [(RUN.to_owned(), withdrawn(reason))]);
        let kept = self.harness.journal.kept();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].0.sender, Sender::Agent(self.family.lead));
        assert_eq!(kept[0].1, KeptChange::Withdrawn(reason.to_owned()));
        assert_eq!(self.typed_runs().len(), 0);
        assert_eq!(self.waiting(), 0);
    }
}

fn not_given(reason: &str) -> NameCommandEnd {
    NameCommandEnd::NotGiven(reason.to_owned())
}

fn withdrawn(reason: &str) -> NameCommandEnd {
    NameCommandEnd::Withdrawn(reason.to_owned())
}

#[test]
fn a_name_command_is_typed_once_and_is_no_task_and_no_directive() {
    let fixture = Fixture::new();
    fixture.lead_renames(RUN);

    fixture.harness.deliver_all();

    assert_eq!(fixture.typed_runs(), [RUN]);
    assert_eq!(
        fixture.ends(),
        [(RUN.to_owned(), NameCommandEnd::Submitted)]
    );
    assert!(fixture.harness.receipt.received().is_empty());
    assert!(fixture.harness.journal.attempts().is_empty());
    assert_eq!(fixture.harness.journal.kept().len(), 0);
    assert_eq!(fixture.waiting(), 0);
}

#[test]
fn a_busy_agent_keeps_the_name_command_waiting_past_the_wait_limit() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    fixture.lead_renames(RUN);

    fixture.harness.clock.advance(WAIT_LIMIT * 2);
    fixture.harness.handler.deliver_waiting();

    assert_eq!(fixture.waiting(), 1);
    assert_eq!(fixture.ends().len(), 0);
}

#[test]
fn a_newer_rename_takes_the_place_of_the_waiting_one() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    fixture.lead_renames(RUN);
    send(&fixture.harness, &fixture.family, "please deploy");
    fixture.lead_renames(OTHER_RUN);

    let list = fixture
        .harness
        .handler
        .waiting_list(fixture.family.member)
        .expect("list");
    let kinds: Vec<&str> = list.entries.iter().map(|entry| entry.kind.word()).collect();
    assert_eq!(kinds, ["session_rename", "directive"]);
    assert!(!list.entries[0].is_editable);
    fixture.harness.set_readiness(Readiness::Ready);
    fixture.harness.deliver_all();

    assert_eq!(fixture.typed_runs(), [OTHER_RUN]);
    assert_eq!(
        fixture.ends(),
        [
            (RUN.to_owned(), withdrawn("replaced by a newer rename")),
            (OTHER_RUN.to_owned(), NameCommandEnd::Submitted),
        ]
    );
}

#[test]
fn a_command_that_did_not_show_is_tried_once_more_before_the_next_directive() {
    let fixture = Fixture::new();
    fixture.answers([NameTyping::Removed, NameTyping::Removed]);
    fixture.lead_renames(RUN);
    fixture.harness.set_readiness(Readiness::Busy);
    send(&fixture.harness, &fixture.family, "please deploy");
    fixture.harness.set_readiness(Readiness::Ready);

    fixture.harness.clock.advance(SETTLE_AFTER_TYPING);
    fixture.harness.handler.deliver_waiting();
    assert_eq!(fixture.typed_runs().len(), 1);
    assert_eq!(fixture.waiting(), 2);
    assert_eq!(fixture.harness.texts_written().len(), 0);
    fixture.harness.deliver_all();

    assert_eq!(fixture.typed_runs().len(), 2);
    assert_eq!(fixture.ends(), [(RUN.to_owned(), not_given(NOT_SHOWN))]);
    let kept = fixture.harness.journal.kept();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].1, KeptChange::NameNotGiven(NOT_SHOWN.to_owned()));
    assert_eq!(fixture.harness.texts_written(), ["please deploy"]);
}

/// M1 of the code review: a command that was not typed keeps both of its tries.
#[test]
fn a_command_that_finds_the_person_at_the_line_waits_and_loses_no_try() {
    let fixture = Fixture::new();
    fixture.answers([
        NameTyping::LineInUse,
        NameTyping::Removed,
        NameTyping::LineInUse,
        NameTyping::Submitted,
    ]);
    fixture.lead_renames(RUN);

    fixture.harness.clock.advance(SETTLE_AFTER_TYPING);
    fixture.harness.handler.deliver_waiting();
    assert_eq!(fixture.waiting(), 1);
    assert_eq!(fixture.ends(), []);
    fixture.harness.deliver_all();

    assert_eq!(fixture.typed_runs(), [RUN; 4]);
    assert_eq!(
        fixture.ends(),
        [(RUN.to_owned(), NameCommandEnd::Submitted)]
    );
    assert_eq!(fixture.harness.journal.kept().len(), 0);
}

#[test]
fn a_command_the_host_gave_up_is_not_tried_again() {
    let fixture = Fixture::new();
    fixture.answers([NameTyping::OfficeOnly("paste mode is off".to_owned())]);
    fixture.lead_renames(RUN);

    fixture.harness.deliver_all();

    assert_eq!(fixture.typed_runs().len(), 1);
    assert_eq!(
        fixture.ends(),
        [(RUN.to_owned(), not_given("paste mode is off"))]
    );
}

/// C1 of the review: the target stays busy for the whole typing, so a
/// directive that arrives while the host looks at the line waits, and a newer
/// rename of that moment replaces the second try.
#[test]
fn nothing_else_is_typed_while_the_host_looks_at_the_line() {
    let fixture = Fixture::new();
    fixture.answers([NameTyping::Removed]);
    let (began, has_begun) = mpsc::channel();
    let (go_on, may_go_on) = mpsc::channel();
    *locked(&fixture.commands.typing_gate) = Some((began, may_go_on));
    fixture.lead_renames(RUN);
    fixture.harness.clock.advance(SETTLE_AFTER_TYPING);

    std::thread::scope(|scope| {
        let delivery = scope.spawn(|| fixture.harness.handler.deliver_waiting());
        has_begun.recv().expect("typing began");
        let outcome = fixture
            .harness
            .handler
            .handle(fixture.family.lead, fixture.family.member, "please deploy")
            .expect("accepted");
        assert!(matches!(outcome, DirectiveOutcome::Waiting { .. }));
        fixture.harness.handler.deliver_waiting();
        assert_eq!(fixture.harness.texts_written().len(), 0);
        fixture.lead_renames(OTHER_RUN);
        go_on.send(()).expect("typing waits");
        delivery.join().expect("delivery");
    });
    fixture.harness.deliver_all();

    assert_eq!(fixture.typed_runs(), [RUN, OTHER_RUN]);
    assert_eq!(fixture.ends().len(), 2);
    assert_eq!(fixture.harness.texts_written(), ["please deploy"]);
}

#[test]
fn a_right_that_the_asking_agent_lost_drops_the_command() {
    let fixture = Fixture::new();
    fixture.lead_renames(RUN);
    *locked(&fixture.commands.refusal) = Some(SWITCHED_OFF.to_owned());

    fixture.harness.deliver_all();

    fixture.assert_dropped(SWITCHED_OFF);
}

#[test]
fn a_target_that_left_the_subtree_drops_the_command() {
    let fixture = Fixture::new();
    fixture.lead_renames(RUN);
    let other_lead = fixture.family.other_lead;
    for row in locked(&fixture.harness.store.rows).iter_mut() {
        if row.agent_id == fixture.family.member {
            row.parent_agent_id = Some(other_lead);
        }
    }

    fixture.harness.deliver_all();

    let ends = fixture.ends();
    assert_eq!(ends.len(), 1);
    let NameCommandEnd::Withdrawn(reason) = &ends[0].1 else {
        panic!("{ends:?}");
    };
    assert!(reason.contains("is not a descendant of"), "{reason}");
    fixture.assert_dropped(reason);
}

#[test]
fn a_hold_drops_the_command_of_an_agent_and_not_the_one_of_the_person() {
    let family = family();
    let held = guarded(
        &family,
        ToggledTargets::with_names(vec![(family.lead, "Lead"), (family.member, "Member")]),
    );
    held.service.set_hold(HoldScope::Office).expect("hold");
    let fixture = Fixture::around(family, held.harness);
    fixture.lead_renames(RUN);
    fixture.harness.deliver_all();
    fixture.assert_dropped("the office is on hold");

    fixture
        .harness
        .handler
        .queue_rename(fixture.family.member, OTHER_RUN, None)
        .expect("queued");
    fixture.harness.deliver_all();
    assert_eq!(fixture.typed_runs(), [OTHER_RUN]);
}

#[test]
fn a_session_that_ended_drops_the_command() {
    let fixture = Fixture::new();
    fixture.lead_renames(RUN);
    fixture.harness.set_readiness(Readiness::Gone);

    fixture.harness.deliver_all();

    fixture.assert_dropped("Member is no longer running");
}

#[test]
fn the_person_withdraws_the_command_and_a_clear_drops_it() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    fixture.lead_renames(RUN);
    let member = fixture.family.member;
    let entry = fixture.harness.handler.queue.waiting_of(member).remove(0);

    fixture
        .harness
        .handler
        .withdraw_by_person(member, entry.entry_id, entry.version)
        .expect("withdrawn");

    assert_eq!(
        fixture.ends(),
        [(RUN.to_owned(), withdrawn("withdrawn by the person"))]
    );
    assert_eq!(fixture.harness.journal.by_person().len(), 1);
    assert!(!fixture.harness.handler.withdraw_rename(member, "cleared"));
    fixture.lead_renames(OTHER_RUN);
    assert!(fixture.harness.handler.withdraw_rename(member, "cleared"));
    assert_eq!(fixture.ends()[1].1, withdrawn("cleared"));
    assert_eq!(fixture.waiting(), 0);
}

#[test]
fn a_server_start_refuses_a_kept_name_command() {
    let fixture = Fixture::new();
    fixture.lead_renames(RUN);
    let entries = fixture
        .harness
        .handler
        .queue
        .waiting_of(fixture.family.member);

    let refused = fixture.harness.handler.refused_at_start(&entries);

    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].1, "the background server ended");
}

#[test]
fn a_full_queue_refuses_the_command() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT {
        send(&fixture.harness, &fixture.family, &format!("text {number}"));
    }

    let refused = fixture
        .harness
        .handler
        .queue_rename(fixture.family.member, RUN, None);

    assert!(matches!(
        refused,
        Err(HierarchyApplicationError::Refused(reason)) if reason.contains("is full")
    ));
}
