// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::*;
use hierarchy_domain::{Role, TreeRow};
use kernel::{Actor, ScheduleId, Timestamp};

use crate::commands::send_directive::{QUEUE_LIMIT, SETTLE_AFTER_TYPING, WAIT_LIMIT};

use crate::common::interfaces::{TreeExclusion, TreeSnapshot};
use crate::common::ports::kept_entry_fake::{FakeKeptAlerts, FakeKeptStore, KeptCall};
use crate::common::ports::{DirectiveReceipt, KeptChange, PersonChange, Receiving, WaitCause};

#[path = "send_directive_task.tests.rs"]
mod task_directives;

#[path = "send_directive_withdraw.tests.rs"]
mod withdraw_by_person;

#[path = "send_directive_edit.tests.rs"]
mod edit_by_person;

#[path = "send_directive_answer.tests.rs"]
mod answers;

#[path = "send_directive_rename.tests.rs"]
mod name_commands;

#[path = "send_directive_references.tests.rs"]
mod references;

#[path = "send_directive_kept.tests.rs"]
mod kept_entries;

#[path = "send_directive_briefing.tests.rs"]
mod briefing_updates;

#[path = "send_directive_answer_delivery.tests.rs"]
mod answer_delivery;

#[path = "send_directive_kept_delivery.tests.rs"]
mod kept_delivery;

#[path = "send_directive_kept_start.tests.rs"]
mod kept_start;

#[path = "send_directive_wake.tests.rs"]
mod wake_accept;

#[path = "send_directive_settle.tests.rs"]
mod wake_settle;

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The store reads are the only calls these tests make beyond the ports.
struct FixedRows {
    rows: Mutex<Vec<TreeRow>>,
    /// Makes every read of the tree fail.
    fails: AtomicBool,
    /// Never contended here; the exclusion exists so the trait stays whole.
    tree_writes: Mutex<()>,
}

impl HierarchyStore for FixedRows {
    fn snapshot(&self) -> Result<TreeSnapshot, HierarchyApplicationError> {
        if self.fails.load(AtomicOrdering::SeqCst) {
            return Err(HierarchyApplicationError::Storage(
                "the tree cannot be read".to_owned(),
            ));
        }
        Ok(TreeSnapshot {
            rows: locked(&self.rows).clone(),
            teams: Vec::new(),
        })
    }

    fn tree_exclusion(&self) -> TreeExclusion<'_> {
        TreeExclusion::new(&self.tree_writes)
    }

    fn team_name_taken(&self, _key: &str) -> Result<bool, HierarchyApplicationError> {
        panic!("not used in these tests")
    }

    fn save_team_and_place_lead_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _team: &hierarchy_domain::Team,
        _parent_agent_id: Option<AgentId>,
    ) -> Result<(), HierarchyApplicationError> {
        panic!("not used in these tests")
    }

    fn delete_team_and_unplace_held(
        &self,
        _exclusion: &TreeExclusion<'_>,
        _team_id: hierarchy_domain::TeamId,
    ) -> Result<(), HierarchyApplicationError> {
        panic!("not used in these tests")
    }

    fn place_agent(
        &self,
        _agent_id: AgentId,
        _role: Option<Role>,
        _parent_agent_id: Option<AgentId>,
        _team_id: Option<hierarchy_domain::TeamId>,
    ) -> Result<(), HierarchyApplicationError> {
        panic!("not used in these tests")
    }

    fn team_name_of(
        &self,
        _team_id: hierarchy_domain::TeamId,
    ) -> Result<Option<hierarchy_domain::TeamName>, HierarchyApplicationError> {
        panic!("not used in these tests")
    }
}

/// One written line, as the recorder holds it.
#[derive(Clone)]
struct Written {
    agent_id: AgentId,
    text: String,
}

/// One journaled attempt, as the recorder holds it.
#[derive(Clone)]
struct Journaled {
    sender: AgentId,
    target: AgentId,
    text: String,
    failure: Option<String>,
}

/// Targets everything unless told one agent is down, and knows the family's
/// names the way the real bridge does.
struct ToggledTargets {
    stopped: Mutex<Option<AgentId>>,
    names: Vec<(AgentId, &'static str)>,
    readiness: Mutex<Readiness>,
    asleep: Mutex<Option<AgentId>>,
    temps: Vec<AgentId>,
    /// What `keeps_entries` answers, for every agent.
    keeps: Mutex<Result<bool, String>>,
    deleted: AtomicBool,
    archived: Mutex<Vec<AgentId>>,
    /// What `receiving` answers; `None` answers from `is_running`.
    receiving: Mutex<Option<Receiving>>,
    /// What `wait_cause` answers; `None` answers from the readiness.
    cause: Mutex<Option<WaitCause>>,
}

impl ToggledTargets {
    fn all_running() -> Self {
        Self::with_names(Vec::new())
    }

    fn with_stopped(agent_id: AgentId) -> Self {
        Self::with_stopped_and_names(agent_id, Vec::new())
    }

    fn with_names(names: Vec<(AgentId, &'static str)>) -> Self {
        Self {
            stopped: Mutex::new(None),
            names,
            readiness: Mutex::new(Readiness::Ready),
            asleep: Mutex::new(None),
            temps: Vec::new(),
            keeps: Mutex::new(Ok(false)),
            deleted: AtomicBool::new(false),
            archived: Mutex::new(Vec::new()),
            receiving: Mutex::new(None),
            cause: Mutex::new(None),
        }
    }

    fn with_temp(mut self, agent_id: AgentId) -> Self {
        self.temps.push(agent_id);
        self
    }

    fn with_stopped_and_names(agent_id: AgentId, names: Vec<(AgentId, &'static str)>) -> Self {
        Self {
            stopped: Mutex::new(Some(agent_id)),
            names,
            readiness: Mutex::new(Readiness::Ready),
            asleep: Mutex::new(None),
            temps: Vec::new(),
            keeps: Mutex::new(Ok(false)),
            deleted: AtomicBool::new(false),
            archived: Mutex::new(Vec::new()),
            receiving: Mutex::new(None),
            cause: Mutex::new(None),
        }
    }
}

impl DirectiveTarget for ToggledTargets {
    fn is_running(&self, agent_id: AgentId) -> Result<bool, String> {
        Ok(*locked(&self.stopped) != Some(agent_id))
    }

    fn is_asleep(&self, agent_id: AgentId) -> bool {
        *locked(&self.asleep) == Some(agent_id)
    }

    fn is_temp(&self, agent_id: AgentId) -> bool {
        self.temps.contains(&agent_id)
    }

    fn is_deleted(&self, _agent_id: AgentId) -> bool {
        self.deleted.load(AtomicOrdering::SeqCst)
    }

    fn is_archived(&self, agent_id: AgentId) -> bool {
        locked(&self.archived).contains(&agent_id)
    }

    fn keeps_entries(&self, _agent_id: AgentId) -> Result<bool, String> {
        locked(&self.keeps).clone()
    }

    fn receiving(&self, agent_id: AgentId) -> Result<Receiving, String> {
        if let Some(receiving) = locked(&self.receiving).clone() {
            return Ok(receiving);
        }
        Ok(if self.is_running(agent_id)? {
            Receiving::Runs
        } else {
            Receiving::NotRunning
        })
    }

    fn name_of(&self, agent_id: AgentId) -> Option<String> {
        self.names
            .iter()
            .find(|(known, _)| *known == agent_id)
            .map(|(_, name)| (*name).to_owned())
    }

    fn wait_cause(&self, _agent_id: AgentId, _for_task: bool) -> Result<WaitCause, String> {
        if let Some(cause) = locked(&self.cause).clone() {
            return Ok(cause);
        }
        Ok(WaitCause::standing_for(*locked(&self.readiness)))
    }
}

/// Records every write; fails once told which agent cannot take text.
struct RecordingWriter {
    written: Mutex<Vec<Written>>,
    failing: Mutex<Option<AgentId>>,
    delivery: Mutex<Delivery>,
    /// A person came to the line after the target was found ready.
    line_in_use: Mutex<bool>,
    /// The next typing panics.
    breaks: Mutex<bool>,
    /// The next look at the line panics.
    line_breaks: Mutex<bool>,
}

impl RecordingWriter {
    fn new(failing: Option<AgentId>) -> Self {
        Self {
            written: Mutex::new(Vec::new()),
            failing: Mutex::new(failing),
            delivery: Mutex::new(Delivery::Submitted),
            line_in_use: Mutex::new(false),
            breaks: Mutex::new(false),
            line_breaks: Mutex::new(false),
        }
    }

    fn lines(&self) -> Vec<Written> {
        locked(&self.written).clone()
    }
}

impl DirectiveWriter for RecordingWriter {
    fn hold_line(&self, _target: AgentId, _is_for_task: bool) -> Option<Box<dyn HeldLine>> {
        assert!(
            !std::mem::take(&mut *locked(&self.line_breaks)),
            "the look at the line broke"
        );
        (!*locked(&self.line_in_use)).then(|| Box::new(()) as Box<dyn HeldLine>)
    }

    fn deliver(&self, agent_id: AgentId, text: &str) -> Result<Delivery, String> {
        if *locked(&self.failing) == Some(agent_id) {
            return Err("the session pipe is closed".to_owned());
        }
        assert!(
            !std::mem::take(&mut *locked(&self.breaks)),
            "the typing broke"
        );
        locked(&self.written).push(Written {
            agent_id,
            text: text.to_owned(),
        });
        Ok(*locked(&self.delivery))
    }
}

/// The two clocks, which the test moves by hand: together, as time does, or
/// the wall time alone, as a changed clock or a server that is off does.
struct ManualClock {
    millis: AtomicI64,
    wall_ahead_millis: AtomicI64,
    /// Runs once at the next read, to let a test change the world between
    /// two steps of one call.
    on_next_read: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl ManualClock {
    fn new() -> Self {
        Self {
            millis: AtomicI64::new(CLOCK_START_MILLIS),
            wall_ahead_millis: AtomicI64::new(WALL_AHEAD_MILLIS),
            on_next_read: Mutex::new(None),
        }
    }

    fn advance(&self, span: std::time::Duration) {
        let millis = i64::try_from(span.as_millis()).expect("small span");
        self.millis.fetch_add(millis, AtomicOrdering::SeqCst);
    }

    fn advance_wall_alone(&self, span: std::time::Duration) {
        let millis = i64::try_from(span.as_millis()).expect("small span");
        self.wall_ahead_millis
            .fetch_add(millis, AtomicOrdering::SeqCst);
    }
}

/// How far the wall time of `ManualClock` runs ahead of its steady time, so a
/// test sees which of the two an entry kept.
const WALL_AHEAD_MILLIS: i64 = 5_000;
const CLOCK_START_MILLIS: i64 = 1_700_000_000_000;

/// The wall time at the start of a test, the accept time of an entry that a
/// test puts back into a queue.
fn wall_start() -> Timestamp {
    Timestamp::from_unix_millis(CLOCK_START_MILLIS + WALL_AHEAD_MILLIS)
}

impl DirectiveClock for ManualClock {
    fn steady_now(&self) -> Timestamp {
        let hook = locked(&self.on_next_read).take();
        if let Some(hook) = hook {
            hook();
        }
        Timestamp::from_unix_millis(self.millis.load(AtomicOrdering::SeqCst))
    }

    fn wall_now(&self) -> Timestamp {
        Timestamp::from_unix_millis(
            self.millis.load(AtomicOrdering::SeqCst)
                + self.wall_ahead_millis.load(AtomicOrdering::SeqCst),
        )
    }
}

/// Records every attempt in call order.
#[derive(Default)]
struct RecordingJournal {
    attempts: Mutex<Vec<Journaled>>,
    objectives: Mutex<Vec<(Actor, AgentId)>>,
    scheduled: Mutex<Vec<ScheduledRecord>>,
    by_person: Mutex<Vec<(WaitingDirective, PersonChange)>>,
    kept: Mutex<Vec<(WaitingDirective, KeptChange)>>,
    /// How long `record` takes, to hold an outcome record open.
    record_hold: Mutex<Duration>,
    /// Set while `record` holds, so a test starts a stop meanwhile.
    is_recording: AtomicBool,
}

/// One scheduled directive's record: schedule, target, text, failure.
type ScheduledRecord = (ScheduleId, AgentId, String, String);

impl RecordingJournal {
    fn attempts(&self) -> Vec<Journaled> {
        locked(&self.attempts).clone()
    }

    fn scheduled(&self) -> Vec<ScheduledRecord> {
        locked(&self.scheduled).clone()
    }

    fn objectives(&self) -> Vec<(Actor, AgentId)> {
        locked(&self.objectives).clone()
    }

    fn by_person(&self) -> Vec<(WaitingDirective, PersonChange)> {
        locked(&self.by_person).clone()
    }

    fn kept(&self) -> Vec<(WaitingDirective, KeptChange)> {
        locked(&self.kept).clone()
    }
}

impl DirectiveJournal for RecordingJournal {
    fn record(&self, sender: AgentId, target: AgentId, text: &str, failure: Option<&str>) {
        let hold = *locked(&self.record_hold);
        if !hold.is_zero() {
            self.is_recording.store(true, AtomicOrdering::SeqCst);
            std::thread::sleep(hold);
        }
        locked(&self.attempts).push(Journaled {
            sender,
            target,
            text: text.to_owned(),
            failure: failure.map(str::to_owned),
        });
    }

    fn record_objective(&self, creator: Actor, temp: AgentId) {
        locked(&self.objectives).push((creator, temp));
    }

    fn record_scheduled(&self, schedule: ScheduleId, target: AgentId, text: &str, failure: &str) {
        locked(&self.scheduled).push((schedule, target, text.to_owned(), failure.to_owned()));
    }

    fn record_by_person(&self, entry: &WaitingDirective, change: PersonChange) {
        locked(&self.by_person).push((entry.clone(), change));
    }

    fn record_kept(&self, entry: &WaitingDirective, change: KeptChange) {
        locked(&self.kept).push((entry.clone(), change));
    }
}

/// Keeps every receipt in call order, and every write of the writer that
/// shares its log, so a test can compare the two orders.
#[derive(Default)]
struct RecordingReceipt {
    received: Mutex<Vec<Written>>,
}

impl RecordingReceipt {
    fn received(&self) -> Vec<Written> {
        locked(&self.received).clone()
    }
}

impl DirectiveReceipt for RecordingReceipt {
    fn received(&self, target: AgentId, text: &str) {
        locked(&self.received).push(Written {
            agent_id: target,
            text: text.to_owned(),
        });
    }
}

/// Keeps every outcome that the queue settled, and answers whether it
/// stored the run's result: yes, unless told it does not.
#[derive(Default)]
struct RecordingOutcomes {
    settled: Mutex<Vec<(i64, ScheduledOutcome)>>,
    stores_nothing: AtomicBool,
}

impl RecordingOutcomes {
    fn stores_nothing(&self) {
        self.stores_nothing.store(true, AtomicOrdering::SeqCst);
    }
}

impl ScheduledOutcomes for RecordingOutcomes {
    fn settled(&self, run_id: i64, outcome: ScheduledOutcome) -> bool {
        locked(&self.settled).push((run_id, outcome));
        !self.stores_nothing.load(AtomicOrdering::SeqCst)
    }
}

fn outcomes_of(outcomes: &RecordingOutcomes) -> Vec<(i64, ScheduledOutcome)> {
    locked(&outcomes.settled).clone()
}

/// ceo > lead > member, the smallest tree where a member is a descendant of
/// a lead but not of another lead.
#[derive(Clone)]
struct Family {
    lead: AgentId,
    other_lead: AgentId,
    member: AgentId,
    rows: Vec<TreeRow>,
}

fn family() -> Family {
    let ceo = AgentId::from_u128(1);
    let lead = AgentId::from_u128(2);
    let other_lead = AgentId::from_u128(3);
    let member = AgentId::from_u128(4);
    let row = |agent_id: AgentId, parent_agent_id: Option<AgentId>, role: Option<Role>| TreeRow {
        agent_id,
        name: agent_id.to_string(),
        role,
        parent_agent_id,
        team_id: None,
    };
    Family {
        lead,
        other_lead,
        member,
        rows: vec![
            row(ceo, None, Some(Role::Ceo)),
            row(lead, Some(ceo), Some(Role::Lead)),
            row(other_lead, Some(ceo), Some(Role::Lead)),
            row(member, Some(lead), Some(Role::Member)),
        ],
    }
}

struct Harness {
    handler: SendDirectiveHandler,
    store: Arc<FixedRows>,
    targets: Arc<ToggledTargets>,
    writer: Arc<RecordingWriter>,
    journal: Arc<RecordingJournal>,
    receipt: Arc<RecordingReceipt>,
    clock: Arc<ManualClock>,
    kept_store: Arc<FakeKeptStore>,
    kept_alerts: Arc<FakeKeptAlerts>,
}

impl Harness {
    fn set_readiness(&self, readiness: Readiness) {
        *locked(&self.targets.readiness) = readiness;
    }

    /// Runs delivery rounds, a settle gap apart, until nothing waits.
    fn deliver_all(&self) {
        for _ in 0..=QUEUE_LIMIT {
            self.clock.advance(SETTLE_AFTER_TYPING);
            self.handler.deliver_waiting();
        }
    }

    fn texts_written(&self) -> Vec<String> {
        self.writer
            .lines()
            .into_iter()
            .map(|line| line.text)
            .collect()
    }

    fn failures(&self) -> Vec<String> {
        self.journal
            .attempts()
            .into_iter()
            .filter_map(|attempt| attempt.failure)
            .collect()
    }
}

fn harness_for(family: &Family, targets: ToggledTargets, writer: RecordingWriter) -> Harness {
    harness_with_briefing(family, targets, writer, None)
}

fn harness_with_briefing(
    family: &Family,
    targets: ToggledTargets,
    writer: RecordingWriter,
    briefing_texts: Option<Arc<dyn BriefingTexts>>,
) -> Harness {
    let store = Arc::new(FixedRows {
        rows: Mutex::new(family.rows.clone()),
        fails: AtomicBool::new(false),
        tree_writes: Mutex::new(()),
    });
    let targets = Arc::new(targets);
    let writer = Arc::new(writer);
    let journal = Arc::new(RecordingJournal::default());
    let receipt = Arc::new(RecordingReceipt::default());
    let clock = Arc::new(ManualClock::new());
    let kept_store = Arc::new(FakeKeptStore::default());
    let kept_alerts = Arc::new(FakeKeptAlerts::default());
    let handler = SendDirectiveHandler::new(DirectivePorts {
        store: store.clone(),
        targets: targets.clone(),
        writer: writer.clone(),
        journal: journal.clone(),
        receipt: receipt.clone(),
        clock: clock.clone(),
        kept_store: kept_store.clone(),
        kept_alerts: kept_alerts.clone(),
        briefing_texts,
    });
    Harness {
        handler,
        store,
        targets,
        writer,
        journal,
        receipt,
        clock,
        kept_store,
        kept_alerts,
    }
}

#[test]
fn a_directive_to_a_running_descendant_is_written_and_journaled_clean() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::all_running(),
        RecordingWriter::new(None),
    );
    let outcome = harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect("descendant write ok");
    assert_eq!(outcome, DirectiveOutcome::Submitted);
    let lines = harness.writer.lines();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].agent_id, family.member);
    assert_eq!(lines[0].text, "please deploy");
    let attempts = harness.journal.attempts();
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0].sender, family.lead);
    assert_eq!(attempts[0].target, family.member);
    assert_eq!(attempts[0].text, "please deploy");
    assert_eq!(attempts[0].failure, None);
    let received = harness.receipt.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].agent_id, family.member);
    assert_eq!(received[0].text, "please deploy");
}

#[test]
fn a_non_descendant_target_is_refused_before_any_write() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::all_running(),
        RecordingWriter::new(None),
    );
    let error = harness
        .handler
        .handle(family.lead, family.other_lead, "please deploy")
        .expect_err("sibling lead is not a descendant");
    assert!(matches!(
        error,
        HierarchyApplicationError::Invalid(HierarchyError::NotADescendant { .. })
    ));
    assert!(harness.writer.lines().is_empty());
    let attempts = harness.journal.attempts();
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0].target, family.other_lead);
    assert!(attempts[0].failure.is_some());
}

#[test]
fn the_sender_cannot_direct_itself() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::all_running(),
        RecordingWriter::new(None),
    );
    let error = harness
        .handler
        .handle(family.lead, family.lead, "please deploy")
        .expect_err("self is not a descendant");
    assert!(matches!(
        error,
        HierarchyApplicationError::Invalid(HierarchyError::NotADescendant { .. })
    ));
    assert!(harness.writer.lines().is_empty());
    assert_eq!(harness.journal.attempts().len(), 1);
}

#[test]
fn blank_text_is_refused_before_any_write() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::all_running(),
        RecordingWriter::new(None),
    );
    for text in ["", "   \t  "] {
        let error = harness
            .handler
            .handle(family.lead, family.member, text)
            .expect_err("blank text is refused");
        assert!(matches!(
            error,
            HierarchyApplicationError::Invalid(HierarchyError::Empty { .. })
        ));
    }
    assert!(harness.writer.lines().is_empty());
    assert_eq!(harness.journal.attempts().len(), 2);
}

#[test]
fn a_control_character_is_refused_before_any_write() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::all_running(),
        RecordingWriter::new(None),
    );
    let error = harness
        .handler
        .handle(family.lead, family.member, "deploy\u{7}now")
        .expect_err("control character is refused");
    assert!(matches!(
        error,
        HierarchyApplicationError::Invalid(HierarchyError::ControlCharacter { .. })
    ));
    assert!(harness.writer.lines().is_empty());
    // The audit keeps the rejected text as it was sent.
    let attempts = harness.journal.attempts();
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0].text, "deploy\u{7}now");
    assert!(attempts[0].failure.is_some());
}

#[test]
fn a_stopped_target_is_refused_by_name_before_any_write() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::with_stopped_and_names(
            family.member,
            vec![(family.member, "docker-watcher")],
        ),
        RecordingWriter::new(None),
    );
    let error = harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect_err("a stopped target cannot take text");
    assert_eq!(
        error,
        HierarchyApplicationError::Invalid(HierarchyError::NotRunning {
            name: "docker-watcher".to_owned()
        })
    );
    assert!(harness.writer.lines().is_empty());
    let attempts = harness.journal.attempts();
    assert_eq!(attempts.len(), 1);
    assert_eq!(attempts[0].text, "please deploy");
    assert!(attempts[0].failure.is_some());
}

#[test]
fn an_asleep_target_is_refused_as_asleep_and_journaled() {
    let family = family();
    let targets = ToggledTargets::with_stopped_and_names(
        family.member,
        vec![(family.member, "docker-watcher")],
    );
    *locked(&targets.asleep) = Some(family.member);
    let harness = harness_for(&family, targets, RecordingWriter::new(None));

    let error = harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect_err("an asleep target cannot take text");

    assert_eq!(
        error,
        HierarchyApplicationError::Invalid(HierarchyError::Asleep {
            name: "docker-watcher".to_owned()
        })
    );
    assert!(harness.writer.lines().is_empty());
    assert_eq!(
        harness.failures(),
        ["invalid: the agent is not running, it is asleep: docker-watcher"]
    );
}

#[test]
fn a_stopped_unknown_target_is_refused_by_id_before_any_write() {
    // The id only fails to resolve when the agent is gone from the office,
    // for example deleted between the snapshot and the lookup; the refusal
    // still names something.
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::with_stopped(family.member),
        RecordingWriter::new(None),
    );
    let error = harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect_err("a stopped target cannot take text");
    assert_eq!(
        error,
        HierarchyApplicationError::Invalid(HierarchyError::NotRunning {
            name: family.member.to_string()
        })
    );
    assert!(harness.writer.lines().is_empty());
    assert_eq!(harness.journal.attempts().len(), 1);
}

#[test]
fn a_writer_failure_surfaces_the_host_message_and_is_journaled() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::all_running(),
        RecordingWriter::new(Some(family.member)),
    );
    let error = harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect_err("the write fails");
    assert_eq!(
        error,
        HierarchyApplicationError::Conflict("the session pipe is closed".to_owned())
    );
    let attempts = harness.journal.attempts();
    assert_eq!(attempts.len(), 1);
    assert_eq!(
        attempts[0].failure.as_deref(),
        Some("conflict: the session pipe is closed")
    );
}

#[test]
fn a_writer_failure_reports_no_receipt() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::all_running(),
        RecordingWriter::new(Some(family.member)),
    );

    harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect_err("the write fails");

    assert!(harness.receipt.received().is_empty());
}

#[test]
fn a_refused_directive_reports_no_receipt() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::with_stopped(family.member),
        RecordingWriter::new(None),
    );

    for (target, text) in [
        (family.other_lead, "please deploy"),
        (family.member, ""),
        (family.member, "deploy\u{7}now"),
        (family.member, "please deploy"),
    ] {
        harness
            .handler
            .handle(family.lead, target, text)
            .expect_err("refused");
    }

    assert!(harness.receipt.received().is_empty());
}

#[test]
fn directives_sent_at_once_are_received_in_the_order_they_were_written() {
    const SENDERS: usize = 8;
    let family = family();
    let harness = Arc::new(harness_for(
        &family,
        ToggledTargets::all_running(),
        RecordingWriter::new(None),
    ));

    std::thread::scope(|scope| {
        for number in 0..SENDERS {
            let harness = Arc::clone(&harness);
            let (lead, member) = (family.lead, family.member);
            scope.spawn(move || {
                harness
                    .handler
                    .handle(lead, member, &format!("task {number}"))
                    .expect("sent");
            });
        }
    });

    // The first takes the empty target; the others wait and follow.
    harness.deliver_all();
    let texts = |lines: Vec<Written>| lines.into_iter().map(|line| line.text).collect::<Vec<_>>();
    assert_eq!(texts(harness.receipt.received()).len(), SENDERS);
    assert_eq!(
        texts(harness.receipt.received()),
        texts(harness.writer.lines())
    );
}

fn ready_harness(family: &Family) -> Harness {
    harness_for(
        family,
        ToggledTargets::with_names(vec![(family.member, "Member")]),
        RecordingWriter::new(None),
    )
}

fn send(harness: &Harness, family: &Family, text: &str) -> DirectiveOutcome {
    harness
        .handler
        .handle(family.lead, family.member, text)
        .expect("accepted")
}

#[test]
fn a_busy_target_queues_the_directive_and_types_nothing() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);

    assert_eq!(
        send(&harness, &family, "please deploy"),
        DirectiveOutcome::Waiting { position: 1 }
    );
    assert_eq!(
        send(&harness, &family, "then test"),
        DirectiveOutcome::Waiting { position: 2 }
    );

    assert!(harness.writer.lines().is_empty());
    assert!(harness.receipt.received().is_empty());
    // The acceptance is the one entry of each directive (PB-2).
    let attempts = harness.journal.attempts();
    assert_eq!(attempts.len(), 2);
    assert!(attempts.iter().all(|attempt| attempt.failure.is_none()));
}

#[test]
fn a_waiting_directive_is_typed_once_the_target_is_ready() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    harness.handler.deliver_waiting();
    assert!(harness.writer.lines().is_empty());

    harness.set_readiness(Readiness::Ready);
    harness.handler.deliver_waiting();

    assert_eq!(harness.texts_written(), ["please deploy"]);
    assert_eq!(harness.receipt.received().len(), 1);
    assert_eq!(harness.journal.attempts().len(), 1);
}

#[test]
fn a_waiting_directive_is_not_typed_while_an_archive_names_its_target_or_sender() {
    let family = family();
    for archived in [family.member, family.lead] {
        let mut harness = ready_harness(&family);
        let archiving = ArchivingList::default();
        harness.handler = harness.handler.with_archiving(archiving.clone());
        harness.set_readiness(Readiness::Busy);
        send(&harness, &family, "please deploy");
        harness.set_readiness(Readiness::Ready);

        let guard = archiving.begin(&[archived]);
        harness.deliver_all();
        assert!(harness.writer.lines().is_empty(), "{archived} is archiving");

        // The archive failed and let the agents go: the directive goes on.
        drop(guard);
        harness.deliver_all();
        assert_eq!(harness.texts_written(), ["please deploy"]);
    }
}

#[test]
fn ten_waiting_directives_are_typed_once_each_in_the_order_sent() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    let sent: Vec<String> = (0..10).map(|number| format!("task {number}")).collect();
    for text in &sent {
        send(&harness, &family, text);
    }

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), sent);
}

#[test]
fn the_next_directive_waits_the_settle_gap_after_one_was_typed() {
    let family = family();
    let harness = ready_harness(&family);
    assert_eq!(
        send(&harness, &family, "first"),
        DirectiveOutcome::Submitted
    );
    assert_eq!(
        send(&harness, &family, "second"),
        DirectiveOutcome::Waiting { position: 1 }
    );
    harness.handler.deliver_waiting();
    assert_eq!(harness.texts_written(), ["first"]);

    harness.clock.advance(SETTLE_AFTER_TYPING);
    harness.handler.deliver_waiting();

    assert_eq!(harness.texts_written(), ["first", "second"]);
}

#[test]
fn a_full_queue_refuses_the_next_directive_and_records_it() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT {
        send(&harness, &family, &format!("task {number}"));
    }

    let error = harness
        .handler
        .handle(family.lead, family.member, "one more")
        .expect_err("the queue is full");

    let reason = format!("the queue of Member is full: {QUEUE_LIMIT} directives wait");
    assert_eq!(error, HierarchyApplicationError::Refused(reason.clone()));
    assert_eq!(harness.failures(), [reason]);
}

#[test]
fn a_directive_that_waits_24_hours_is_withdrawn_untyped() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");

    harness.clock.advance(WAIT_LIMIT);
    harness.handler.deliver_waiting();
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert!(harness.writer.lines().is_empty());
    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: not typed within 24 hours"]
    );
    let withdrawal = harness.journal.attempts().pop().expect("withdrawal");
    assert_eq!(withdrawal.sender, family.lead);
    assert_eq!(withdrawal.target, family.member);
    assert_eq!(withdrawal.text, "please deploy");
}

#[test]
fn a_target_that_stopped_withdraws_every_waiting_directive() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    send(&harness, &family, "second");

    harness.set_readiness(Readiness::Gone);
    harness.handler.deliver_waiting();

    assert!(harness.writer.lines().is_empty());
    assert_eq!(
        harness.failures(),
        [
            "withdrawn before typing: Member is no longer running",
            "withdrawn before typing: Member is no longer running",
        ]
    );
}

#[test]
fn a_target_that_went_to_sleep_withdraws_every_waiting_directive_as_asleep() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    send(&harness, &family, "second");
    assert_eq!(harness.handler.waiting_count(family.member), 2);

    harness.set_readiness(Readiness::Gone);
    *locked(&harness.targets.asleep) = Some(family.member);
    harness.handler.deliver_waiting();

    assert!(harness.writer.lines().is_empty());
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        harness.failures(),
        [
            "withdrawn before typing: the agent is not running, it is asleep: Member",
            "withdrawn before typing: the agent is not running, it is asleep: Member",
        ]
    );
}

#[test]
fn an_archive_withdraws_the_directives_that_wait_for_its_agents_and_leaves_the_others() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    send(&harness, &family, "second");

    harness.handler.withdraw_for(&[family.member]);

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        harness.failures(),
        [
            "withdrawn before typing: the agent was archived",
            "withdrawn before typing: the agent was archived",
        ]
    );
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert!(harness.writer.lines().is_empty(), "nothing is typed later");
}

/// Marks the agent archived as the agent store does, without the archive's
/// own withdrawal, as when the store could not remove the entries' rows.
fn mark_archived(harness: &Harness, agent_id: AgentId) {
    locked(&harness.targets.archived).push(agent_id);
}

#[test]
fn an_archive_withdrawal_that_the_store_refused_is_done_by_the_next_retry() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    mark_archived(&harness, family.lead);
    harness.kept_store.fail_on("remove_all");
    harness.handler.withdraw_for(&[family.lead]);
    assert_eq!(harness.handler.waiting_count(family.member), 1);

    harness.kept_store.stop_failing("remove_all");
    harness.handler.retry_unremoved();

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: the agent was archived"]
    );
}

#[test]
fn an_agent_restored_before_the_retry_keeps_its_entries() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    mark_archived(&harness, family.lead);
    harness.kept_store.fail_on("remove_all");
    harness.handler.withdraw_for(&[family.lead]);
    harness.kept_store.stop_failing("remove_all");
    locked(&harness.targets.archived).clear();

    harness.handler.retry_unremoved();

    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn a_directive_that_an_archived_agent_sent_is_withdrawn_and_never_typed() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    mark_archived(&harness, family.lead);

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert!(harness.writer.lines().is_empty());
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: the agent was archived"]
    );
}

#[test]
fn a_stopped_archived_target_drains_with_the_archived_reason() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    mark_archived(&harness, family.member);

    harness.set_readiness(Readiness::Gone);
    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: the agent was archived"]
    );
}

#[test]
fn an_archive_of_an_unrelated_agent_withdraws_nothing() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");

    harness.handler.withdraw_for(&[family.other_lead]);

    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn a_target_moved_out_of_the_subtree_withdraws_the_waiting_directive() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    for row in locked(&harness.store.rows).iter_mut() {
        if row.agent_id == family.member {
            row.parent_agent_id = Some(family.other_lead);
        }
    }

    harness.set_readiness(Readiness::Ready);
    harness.handler.deliver_waiting();

    assert!(harness.writer.lines().is_empty());
    let failures = harness.failures();
    assert_eq!(failures.len(), 1);
    assert!(
        failures[0].starts_with("withdrawn before typing: "),
        "{failures:?}"
    );
}

#[test]
fn a_directive_whose_text_does_not_show_is_left_unsubmitted() {
    let family = family();
    let harness = ready_harness(&family);
    *locked(&harness.writer.delivery) = Delivery::Unsubmitted;

    assert_eq!(
        send(&harness, &family, "please deploy"),
        DirectiveOutcome::Unsubmitted
    );

    assert!(harness.receipt.received().is_empty());
    let attempts = harness.journal.attempts();
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0].failure, None);
    assert_eq!(attempts[1].failure.as_deref(), Some(UNSUBMITTED));
}

/// 0110/FR-001: the last check finds a person at the line.
#[test]
fn a_directive_waits_in_the_queue_while_a_person_is_at_the_line() {
    let family = family();
    let harness = ready_harness(&family);
    *locked(&harness.writer.line_in_use) = true;

    assert_eq!(
        send(&harness, &family, "please deploy"),
        DirectiveOutcome::Waiting { position: 1 }
    );
    harness.handler.deliver_waiting();
    assert!(harness.writer.lines().is_empty());
    assert_eq!(harness.failures(), Vec::<String>::new());

    *locked(&harness.writer.line_in_use) = false;
    harness.handler.deliver_waiting();
    assert_eq!(harness.writer.lines().len(), 1);
}

/// 0110/FR-002: the record says that a person interrupted the text.
#[test]
fn an_interrupted_directive_is_recorded_with_its_own_reason() {
    let family = family();
    let harness = ready_harness(&family);
    *locked(&harness.writer.delivery) = Delivery::Interrupted;

    assert_eq!(
        send(&harness, &family, "please deploy"),
        DirectiveOutcome::Interrupted
    );
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please test");
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert!(harness.receipt.received().is_empty());
    assert_eq!(harness.failures(), [INTERRUPTED, INTERRUPTED]);
}

#[test]
fn a_waiting_directive_whose_text_does_not_show_is_recorded_unsubmitted() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    *locked(&harness.writer.delivery) = Delivery::Unsubmitted;

    harness.set_readiness(Readiness::Ready);
    harness.handler.deliver_waiting();

    assert!(harness.receipt.received().is_empty());
    assert_eq!(harness.failures(), [UNSUBMITTED]);
}

#[test]
fn a_server_stop_keeps_every_waiting_directive_and_records_nothing() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    send(&harness, &family, "second");

    let problems = harness.handler.stop_for_server_end(Duration::ZERO);

    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(harness.handler.waiting_count(family.member), 2);
    let emptied = harness.failures();
    assert!(emptied.is_empty(), "{emptied:?}");
    assert!(
        !harness
            .kept_store
            .calls()
            .iter()
            .any(|call| matches!(call, KeptCall::Remove(_) | KeptCall::RemoveAll(_)))
    );
}

#[test]
fn a_stop_while_the_head_waits_for_the_delivery_conditions_types_nothing_and_keeps_it() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");

    harness.handler.stop_for_server_end(Duration::ZERO);
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert!(harness.writer.lines().is_empty());
    let entries = harness.handler.queue.entries(family.member);
    assert_eq!(entries.len(), 1);
    assert!(!entries[0].typing_begun);
    let emptied = harness.failures();
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn a_directive_sent_after_a_server_stop_is_refused_and_recorded() {
    let family = family();
    let harness = ready_harness(&family);
    harness.handler.stop_for_server_end(Duration::ZERO);

    let error = harness
        .handler
        .handle(family.lead, family.member, "late task")
        .expect_err("the server is stopping");

    assert_eq!(
        error,
        HierarchyApplicationError::Refused(STOPPING.to_owned())
    );
    assert_eq!(harness.failures(), [STOPPING]);
    assert!(harness.writer.lines().is_empty());
    assert!(!harness.handler.wait_for_waiting(std::time::Duration::ZERO));
}

/// Holds the record of an outcome, so a stop that begins meanwhile has to wait
/// for it.
const RECORD_HOLD: Duration = Duration::from_millis(400);

#[test]
fn a_stop_during_a_typing_waits_for_its_record_and_the_row_removal() {
    let family = family();
    let harness = ready_harness(&family);
    *locked(&harness.writer.delivery) = Delivery::Unsubmitted;
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    harness.set_readiness(Readiness::Ready);
    // After the accept, whose record is not held.
    *locked(&harness.journal.record_hold) = RECORD_HOLD;
    let entry_id = harness.handler.queue.entries(family.member)[0].entry_id;

    let started = std::time::Instant::now();
    let problems = std::thread::scope(|scope| {
        scope.spawn(|| harness.handler.deliver_waiting());
        while !harness.journal.is_recording.load(AtomicOrdering::SeqCst) {
            std::thread::yield_now();
        }
        harness.handler.stop_for_server_end(Duration::from_secs(30))
    });

    assert!(problems.is_empty(), "{problems:?}");
    // The wait ended at the hold of the record, not at the cap.
    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!(harness.failures(), [UNSUBMITTED]);
    // The row went before the stop's own checkpoint, so no cut off follows.
    let calls = harness.kept_store.calls();
    assert_eq!(
        calls[calls.len() - 2..],
        [KeptCall::Remove(entry_id), KeptCall::CheckpointLog]
    );
    let emptied = harness.handler.queue.entries(family.member);
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn a_stop_at_the_cap_reports_it_and_goes_on_with_the_typed_entry_still_marked() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    let head = harness
        .handler
        .queue
        .claim_head(
            family.member,
            harness.clock.steady_now(),
            harness.clock.wall_now(),
        )
        .head
        .expect("the head is claimed");
    assert!(harness.handler.queue.take_head(&head));

    let problems = harness
        .handler
        .stop_for_server_end(Duration::from_millis(20));

    assert_eq!(
        problems,
        ["a delivery did not end within 0 seconds of the stop"]
    );
    let entries = harness.handler.queue.entries(family.member);
    assert!(entries[0].typing_begun);
}

const TEMP_REASON: &str = "idle for 30 minutes";

fn temp_harness(family: &Family, is_temp: bool) -> Harness {
    let mut targets = ToggledTargets::with_names(vec![(family.lead, "Lead")]);
    if is_temp {
        targets = targets.with_temp(family.member);
    }
    let harness = harness_for(family, targets, RecordingWriter::new(None));
    harness.set_readiness(Readiness::Busy);
    harness
}

fn parent_report(family: &Family) -> ParentReport {
    ParentReport {
        sender: family.member,
        parent: family.lead,
        line: "[report from Member: done] built".to_owned(),
        record_text: "done: built".to_owned(),
        kind: ReportKind::Done,
        arrival: Arrival::AtOnce,
    }
}

/// A report that a newer one of the same sender replaces.
fn info_report(family: &Family) -> ParentReport {
    ParentReport {
        line: "[report from Member: info] building".to_owned(),
        record_text: "info: building".to_owned(),
        kind: ReportKind::Info,
        ..parent_report(family)
    }
}

fn named_harness(family: &Family) -> Harness {
    harness_for(
        family,
        ToggledTargets::with_names(vec![(family.lead, "Lead"), (family.member, "Member")]),
        RecordingWriter::new(None),
    )
}

#[test]
fn every_push_gets_a_new_id_version_1_the_wall_time_and_the_sender_name() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);

    send(&harness, &family, "same text");
    send(&harness, &family, "same text");

    let entries = harness.handler.queue.entries(family.member);
    assert_eq!(entries.len(), 2);
    assert_ne!(entries[0].entry_id, entries[1].entry_id);
    for entry in &entries {
        assert_eq!(entry.version, 1);
        assert_eq!(entry.sender_name, "Lead");
        assert!(!entry.typing_begun);
        assert_eq!(entry.accepted_wall, harness.clock.wall_now());
    }
}

#[test]
fn a_report_lists_its_kind_its_own_words_and_the_name_of_its_sender() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);

    harness
        .handler
        .send_report(&parent_report(&family), &family.rows)
        .expect("queued");

    let entries = harness.handler.queue.entries(family.lead);
    assert!(matches!(
        entries[0].origin,
        Origin::Report {
            kind: ReportKind::Done,
            ..
        }
    ));
    assert_eq!(entries[0].origin.report_words(), Some("built"));
    assert_eq!(entries[0].sender_name, "Member");
}

#[test]
fn a_replaced_report_has_a_new_id_at_the_same_place() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    harness
        .handler
        .send_report(&info_report(&family), &family.rows)
        .expect("first");
    let first = harness.handler.queue.entries(family.lead);

    let second = harness
        .handler
        .send_report(&info_report(&family), &family.rows)
        .expect("replaces the first");

    let entries = harness.handler.queue.entries(family.lead);
    assert_eq!(second.outcome, DirectiveOutcome::Waiting { position: 1 });
    assert!(second.has_replaced);
    assert_eq!(entries.len(), 1);
    assert_ne!(entries[0].entry_id, first[0].entry_id);
    assert_eq!(entries[0].version, 1);
}

#[test]
fn the_end_notice_of_a_temp_lists_the_temp_as_its_sender() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);

    assert!(
        harness
            .handler
            .push_end_notice(family.member, family.lead, "[temp ended: Member]")
    );

    let entries = harness.handler.queue.entries(family.lead);
    assert_eq!(entries[0].sender_name, "Member");
}

/// Claims the head of `target` as a delivery round does, and hands back what
/// the round now owns.
fn claimed_head(harness: &Harness, target: AgentId) -> WaitingDirective {
    harness
        .handler
        .queue
        .claim_head(target, harness.clock.steady_now(), harness.clock.wall_now())
        .head
        .expect("the head is claimed")
}

/// Replaces the claimed entry in its queue with the same entry at the next
/// version, as an edit between the claim and the take does.
fn edit_after_claim(harness: &Harness, claimed: &WaitingDirective) {
    harness.handler.queue.drain(claimed.target);
    let mut edited = claimed.clone();
    edited.text = "edited text".to_owned();
    edited.version += 1;
    harness.handler.queue.push(edited);
}

#[test]
fn a_head_edited_after_the_claim_is_not_typed_and_the_next_round_types_the_new_text() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "old text");
    harness.set_readiness(Readiness::Ready);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    edit_after_claim(&harness, &claimed);

    harness.handler.deliver_head(&claimed);

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(harness.handler.queue.entries(family.member).len(), 1);
    harness.deliver_all();
    assert_eq!(harness.texts_written(), ["edited text"]);
}

#[test]
fn a_typed_directive_is_listed_as_being_typed_until_its_outcome_is_settled() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "typed text");
    harness.set_readiness(Readiness::Ready);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    assert!(harness.handler.queue.take_head(&claimed));
    harness
        .handler
        .queue
        .finish(family.member, harness.clock.steady_now());
    assert_eq!(harness.handler.queue.entries(family.member).len(), 1);

    harness
        .handler
        .settle_typed(&claimed, Ok(Delivery::Submitted));

    let entries = harness.handler.queue.entries(family.member);
    assert!(entries.is_empty(), "{entries:?}");
}

#[test]
fn every_path_of_a_delivery_ends_the_being_typed_state() {
    let family = family();
    let harness = named_harness(&family);
    let delivers_leaving_nothing = || {
        harness.set_readiness(Readiness::Busy);
        send(&harness, &family, "text");
        harness.set_readiness(Readiness::Ready);
        harness.deliver_all();
        let entries = harness.handler.queue.entries(family.member);
        assert!(entries.is_empty(), "{entries:?}");
    };

    delivers_leaving_nothing();
    *locked(&harness.writer.delivery) = Delivery::Unsubmitted;
    delivers_leaving_nothing();
    *locked(&harness.writer.failing) = Some(family.member);
    delivers_leaving_nothing();
}

#[test]
fn withdraw_head_never_shows_the_entry_as_being_typed() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "withdrawn");
    harness.set_readiness(Readiness::Ready);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);

    harness
        .handler
        .withdraw_head(&claimed, "the office stopped it");

    let entries = harness.handler.queue.entries(family.member);
    assert!(entries.is_empty(), "{entries:?}");
    let targets = harness.handler.queue.targets();
    assert!(targets.is_empty(), "{targets:?}");
    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: the office stopped it"]
    );
}

fn remove_member(harness: &Harness, family: &Family) {
    locked(&harness.store.rows).retain(|row| row.agent_id != family.member);
}

/// What waits for `target`, oldest first, left in the queue.
fn waiting_of(harness: &Harness, target: AgentId) -> Vec<WaitingDirective> {
    let waiting = harness.handler.queue.drain(target);
    for entry in &waiting {
        harness.handler.queue.push(entry.clone());
    }
    waiting
}

#[test]
fn an_objective_waits_for_its_own_temp_and_is_recorded_once_with_the_creator() {
    let family = family();
    let harness = temp_harness(&family, true);
    let temp = family.member;

    let position = harness
        .handler
        .queue_objective(temp, "build the parser", Actor::User)
        .expect("queued");

    assert_eq!(position, 1);
    assert_eq!(harness.journal.objectives(), [(Actor::User, temp)]);
    assert!(harness.journal.attempts().is_empty());
    assert_eq!(
        waiting_of(&harness, temp)[0].origin,
        Origin::Objective { by: Actor::User }
    );
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert_eq!(harness.texts_written(), ["build the parser"]);
    assert_eq!(harness.receipt.received().len(), 1);
    assert_eq!(harness.journal.objectives().len(), 1);
}

#[test]
fn an_objective_lists_the_creator_as_its_sender_and_not_the_temp() {
    let family = family();
    let harness = temp_harness(&family, true);
    let queued_by = |creator: Actor| {
        harness
            .handler
            .queue_objective(family.member, "build it", creator)
            .expect("queued");
        let entries = harness.handler.queue.entries(family.member);
        harness.handler.queue.drain(family.member);
        entries[0].sender_name.clone()
    };

    assert_eq!(queued_by(Actor::Agent(family.lead)), "Lead");
    assert_eq!(queued_by(Actor::User), "");
    assert_eq!(queued_by(Actor::Office), "");
}

#[test]
fn an_objective_is_refused_when_its_text_breaks_the_directive_rules() {
    let family = family();
    let harness = temp_harness(&family, true);

    let error = harness
        .handler
        .queue_objective(family.member, "", Actor::User)
        .expect_err("blank text");

    assert!(matches!(error, HierarchyApplicationError::Invalid(_)));
    assert_eq!(harness.journal.objectives(), Vec::<(Actor, AgentId)>::new());
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn a_waiting_report_of_a_removed_temp_stays_and_is_typed_as_a_report() {
    let family = family();
    let harness = temp_harness(&family, true);
    harness
        .handler
        .send_report(&parent_report(&family), &family.rows)
        .expect("queued");
    let waiting = waiting_of(&harness, family.lead);
    assert_eq!(
        waiting[0].origin,
        Origin::Report {
            text: "done: built".to_owned(),
            kind: ReportKind::Done,
        }
    );
    assert!(waiting[0].from_temp);

    remove_member(&harness, &family);
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(
        harness.texts_written(),
        ["[report from Member: done] built"]
    );
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn a_directive_behind_a_replaced_report_is_withdrawn_after_24_hours() {
    let family = family();
    let harness = temp_harness(&family, false);
    let ceo = AgentId::from_u128(1);
    harness
        .handler
        .send_report(&info_report(&family), &family.rows)
        .expect("queued");
    harness.clock.advance(std::time::Duration::from_secs(1));
    harness
        .handler
        .handle(ceo, family.lead, "please review")
        .expect("queued");
    harness.clock.advance(WAIT_LIMIT);
    // The newer report takes the head with its own time; the directive
    // behind it has waited past the limit all the same (0012/FR-005).
    harness
        .handler
        .send_report(&info_report(&family), &family.rows)
        .expect("replaced");

    harness.handler.deliver_waiting();

    let withdrawal = harness.journal.attempts().pop().expect("withdrawal");
    assert_eq!(withdrawal.sender, ceo);
    assert_eq!(withdrawal.text, "please review");
    assert_eq!(
        withdrawal.failure.as_deref(),
        Some("withdrawn before typing: not typed within 24 hours")
    );
    assert_eq!(harness.handler.waiting_count(family.lead), 1);
}

#[test]
fn a_directive_that_finds_the_queue_filled_since_its_count_is_refused_and_recorded() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT {
        send(&harness, &family, &format!("task {number}"));
    }

    // The push itself refuses, whatever count an earlier read gave.
    let error = harness
        .handler
        .accept(
            family.lead,
            family.member,
            "one more",
            None,
            Arrival::AtOnce,
        )
        .expect_err("the queue is full");

    let reason = format!("the queue of Member is full: {QUEUE_LIMIT} directives wait");
    assert_eq!(error, HierarchyApplicationError::Refused(reason.clone()));
    assert_eq!(harness.failures(), [reason]);
    assert_eq!(harness.handler.waiting_count(family.member), QUEUE_LIMIT);
}

#[test]
fn a_waiting_report_of_a_removed_non_temp_sender_is_withdrawn() {
    let family = family();
    let harness = temp_harness(&family, false);
    harness
        .handler
        .send_report(&parent_report(&family), &family.rows)
        .expect("queued");
    assert!(!waiting_of(&harness, family.lead)[0].from_temp);

    remove_member(&harness, &family);
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert!(harness.writer.lines().is_empty());
    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: the sender is no longer below Lead"]
    );
}

#[test]
fn an_end_notice_of_a_removed_temp_stays_and_is_typed_as_an_end_notice() {
    let family = family();
    let harness = temp_harness(&family, true);
    let line = hierarchy_domain::end_notice_line("Member", family.member, TEMP_REASON);

    assert!(
        harness
            .handler
            .push_end_notice(family.member, family.lead, &line)
    );
    let waiting = waiting_of(&harness, family.lead);
    assert_eq!(waiting[0].origin, Origin::EndNotice { text: line.clone() });
    assert!(waiting[0].from_temp);

    remove_member(&harness, &family);
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), [line]);
    assert_eq!(harness.failures(), Vec::<String>::new());
    assert!(harness.receipt.received().is_empty());
}

#[test]
fn an_end_notice_waits_beside_the_reports_of_its_sender() {
    let family = family();
    let harness = temp_harness(&family, true);
    for report in [info_report(&family), parent_report(&family)] {
        harness
            .handler
            .send_report(&report, &family.rows)
            .expect("queued");
    }

    assert!(
        harness
            .handler
            .push_end_notice(family.member, family.lead, "[temp ended]")
    );

    assert_eq!(harness.handler.waiting_count(family.lead), 3);
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn only_a_full_queue_or_a_server_stop_refuses_an_end_notice() {
    let family = family();
    let harness = temp_harness(&family, true);
    let other_temps = (100..).take(QUEUE_LIMIT).map(AgentId::from_u128);
    for temp in other_temps {
        assert!(
            harness
                .handler
                .push_end_notice(temp, family.lead, "[ended]")
        );
    }
    let push_one_more = || {
        harness
            .handler
            .push_end_notice(family.member, family.lead, "[ended]")
    };

    assert!(!push_one_more());

    harness.handler.queue.drain(family.lead);
    harness.handler.stop_for_server_end(Duration::ZERO);
    assert!(!push_one_more());
}

/// 0121/SC-001: 20 texts wait through a turn of 45 minutes and are typed once.
#[test]
fn every_text_outlives_a_turn_of_45_minutes_in_its_order() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    let mut sent = Vec::new();
    for number in 0..10 {
        send(&harness, &family, &format!("directive {number}"));
        sent.push(format!("directive {number}"));
    }
    for run_id in 0..5 {
        let text = format!("scheduled {run_id}");
        harness
            .handler
            .queue_scheduled(
                &ScheduledDirective {
                    schedule: ScheduleId::from_u128(9),
                    schedule_name: "Nightly".to_owned(),
                    target: family.member,
                    text: text.clone(),
                    run_id,
                },
                false,
            )
            .expect("accepted");
        sent.push(text);
    }
    for sender in (100..).take(5).map(AgentId::from_u128) {
        let line = format!("report of {sender}");
        let report = ParentReport {
            sender,
            line: line.clone(),
            ..parent_report(&family)
        };
        harness
            .handler
            .send_report(&report, &family.rows)
            .expect("queued");
        sent.push(line);
    }
    // The reports come from agents outside the small tree of this test.
    locked(&harness.store.rows).extend((100..).take(5).map(|sender| TreeRow {
        agent_id: AgentId::from_u128(sender),
        name: sender.to_string(),
        role: Some(Role::Member),
        parent_agent_id: Some(family.lead),
        team_id: None,
    }));

    harness.clock.advance(Duration::from_mins(45));
    harness.handler.deliver_waiting();
    assert_eq!(harness.texts_written(), Vec::<String>::new());
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    let mut written = harness.texts_written();
    let (reports, others): (Vec<_>, Vec<_>) = written
        .drain(..)
        .partition(|text| text.starts_with("report"));
    assert_eq!([others, reports].concat(), sent);
    assert_eq!(harness.failures(), Vec::<String>::new());
}

/// 0121/SC-002 for a target that works and for one that sleeps: the wall
/// clock decides, and nothing goes before the 24 hours ended.
#[test]
fn a_text_ends_exactly_24_hours_after_its_acceptance_by_the_wall_clock() {
    for is_asleep in [false, true] {
        let family = family();
        let harness = named_harness(&family);
        harness.set_readiness(Readiness::Busy);
        send(&harness, &family, "please deploy");
        if is_asleep {
            *locked(&harness.targets.asleep) = Some(family.member);
        }

        harness
            .clock
            .advance_wall_alone(WAIT_LIMIT.saturating_sub(Duration::from_secs(1)));
        harness.handler.deliver_waiting();
        assert_eq!(harness.handler.waiting_count(family.member), 1);

        harness.clock.advance_wall_alone(Duration::from_secs(1));
        harness.handler.deliver_waiting();
        assert_eq!(harness.handler.waiting_count(family.member), 0);
        assert_eq!(
            harness.failures(),
            ["withdrawn before typing: not typed within 24 hours"]
        );
    }
}

mod hold_guard {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use hierarchy_domain::{AUTO_HOLD_REFUSAL_COUNT, Hold, HoldScope, LimitRefusal, RateLimits};
    use kernel::Timestamp;

    use super::*;
    use crate::common::interfaces::HoldStore;
    use crate::common::ports::{HoldClock, HoldJournal, HoldNotifier, RateLimitSource};

    const NOW_MILLIS: i64 = 1_700_000_000_000;

    #[derive(Default)]
    struct NoStore;

    impl HoldStore for NoStore {
        fn load_holds(&self) -> Result<Vec<Hold>, HierarchyApplicationError> {
            Ok(Vec::new())
        }

        fn save_hold(&self, _hold: &Hold) -> Result<(), HierarchyApplicationError> {
            Ok(())
        }

        fn delete_hold(&self, _scope: HoldScope) -> Result<(), HierarchyApplicationError> {
            Ok(())
        }

        fn delete_agent_holds(
            &self,
            _agent_ids: &[AgentId],
        ) -> Result<(), HierarchyApplicationError> {
            Ok(())
        }
    }

    struct FixedLimits(RateLimits);

    impl RateLimitSource for FixedLimits {
        fn limits(&self) -> RateLimits {
            self.0
        }
    }

    struct FixedClock;

    impl HoldClock for FixedClock {
        fn now(&self) -> Timestamp {
            Timestamp::from_unix_millis(NOW_MILLIS)
        }

        fn steady_now(&self) -> Timestamp {
            Timestamp::from_unix_millis(NOW_MILLIS)
        }
    }

    /// Counts what the guard reports; the guard journals no refusal itself.
    #[derive(Default)]
    struct Counting {
        storage_failures: AtomicUsize,
        notifications: AtomicUsize,
    }

    impl HoldJournal for Counting {
        fn held(&self, _hold: &Hold) {}
        fn released(&self, _scope: HoldScope) {}
        fn storage_failed(&self, _message: &str) {
            self.storage_failures.fetch_add(1, Ordering::SeqCst);
        }
    }

    impl HoldNotifier for Counting {
        fn auto_held(&self, _agent: AgentId, _limit: &LimitRefusal) {
            self.notifications.fetch_add(1, Ordering::SeqCst);
        }

        fn resume_held(&self, _agent: AgentId, _reason: &str) {}
    }

    pub(super) struct Guarded {
        pub(super) harness: Harness,
        pub(super) service: Arc<HoldService>,
        counting: Arc<Counting>,
    }

    pub(super) fn guarded(family: &Family, targets: ToggledTargets) -> Guarded {
        guarded_with(family, targets, RateLimits::default())
    }

    pub(super) fn guarded_with(
        family: &Family,
        targets: ToggledTargets,
        limits: RateLimits,
    ) -> Guarded {
        let counting = Arc::new(Counting::default());
        let service = Arc::new(
            HoldService::new(
                Arc::new(NoStore),
                Arc::new(FixedLimits(limits)),
                counting.clone(),
                counting.clone(),
                Arc::new(FixedClock),
            )
            .expect("service"),
        );
        let mut harness = harness_for(family, targets, RecordingWriter::new(None));
        harness.handler = harness.handler.with_hold_guard(Arc::clone(&service));
        Guarded {
            harness,
            service,
            counting,
        }
    }

    #[test]
    fn a_held_office_refuses_a_directive_with_the_hold_reason() {
        let family = family();
        let guarded = guarded(&family, ToggledTargets::all_running());
        guarded.service.set_hold(HoldScope::Office).expect("hold");
        let error = guarded
            .harness
            .handler
            .handle(family.lead, family.member, "please deploy")
            .expect_err("the office is on hold");
        assert_eq!(
            error,
            HierarchyApplicationError::Refused("the office is on hold".to_owned())
        );
        assert!(guarded.harness.writer.lines().is_empty());
        let attempts = guarded.harness.journal.attempts();
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0].sender, family.lead);
        assert_eq!(attempts[0].target, family.member);
        assert_eq!(attempts[0].text, "please deploy");
        assert_eq!(
            attempts[0].failure.as_deref(),
            Some("the office is on hold")
        );
        assert_eq!(guarded.counting.storage_failures.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_push_the_store_could_not_keep_gives_its_rate_slot_back() {
        let family = family();
        let limits = RateLimits {
            directive: 1,
            directive_target: 1,
            ..RateLimits::default()
        };
        let guarded = guarded_with(&family, ToggledTargets::all_running(), limits);
        guarded.harness.set_readiness(Readiness::Busy);
        guarded.harness.kept_store.fail_on("insert");

        let refused = guarded
            .harness
            .handler
            .handle(family.lead, family.member, "first")
            .expect_err("not kept");
        assert!(matches!(refused, HierarchyApplicationError::Storage(_)));

        guarded.harness.kept_store.stop_failing("insert");
        let accepted = guarded
            .harness
            .handler
            .handle(family.lead, family.member, "second")
            .expect("the slot is free again");
        assert_eq!(accepted, DirectiveOutcome::Waiting { position: 1 });
    }

    #[test]
    fn a_report_the_store_could_not_keep_gives_its_rate_slot_back() {
        let family = family();
        let limits = RateLimits {
            report: 1,
            ..RateLimits::default()
        };
        let guarded = guarded_with(&family, ToggledTargets::all_running(), limits);
        guarded.harness.set_readiness(Readiness::Busy);
        guarded.harness.kept_store.fail_on("insert");

        let report = ParentReport {
            sender: family.member,
            parent: family.lead,
            line: "report text".to_owned(),
            record_text: "record".to_owned(),
            kind: ReportKind::Done,
            arrival: Arrival::AtOnce,
        };
        let refused = guarded
            .harness
            .handler
            .send_report(&report, &family.rows)
            .expect_err("not kept");
        assert!(matches!(refused, HierarchyApplicationError::Storage(_)));

        guarded.harness.kept_store.stop_failing("insert");
        let accepted = guarded
            .harness
            .handler
            .send_report(&report, &family.rows)
            .expect("the report slot is free again");
        assert!(matches!(accepted.outcome, DirectiveOutcome::Waiting { .. }));
    }

    #[test]
    fn a_scheduled_directive_the_store_could_not_keep_gives_its_rate_slot_back() {
        let family = family();
        let limits = RateLimits {
            directive_target: 1,
            ..RateLimits::default()
        };
        let guarded = guarded_with(&family, ToggledTargets::all_running(), limits);
        guarded.harness.set_readiness(Readiness::Busy);
        guarded.harness.kept_store.fail_on("insert");

        let directive = ScheduledDirective {
            schedule: ScheduleId::from_u128(1),
            schedule_name: "schedule".to_owned(),
            target: family.member,
            text: "scheduled task".to_owned(),
            run_id: 1,
        };
        let refused = guarded
            .harness
            .handler
            .queue_scheduled(&directive, false)
            .expect_err("not kept");
        assert!(matches!(refused, HierarchyApplicationError::Storage(_)));

        guarded.harness.kept_store.stop_failing("insert");
        let accepted = guarded
            .harness
            .handler
            .queue_scheduled(&directive, false)
            .expect("the scheduled slot is free again");
        assert!(matches!(
            accepted,
            ScheduledQueue::Outcome(DirectiveOutcome::Waiting { .. })
        ));
    }

    #[test]
    fn a_held_target_refuses_a_task_directive_and_stores_no_task() {
        let family = family();
        let mut guarded = guarded(&family, ToggledTargets::all_running());
        let (harness, registry) = super::task_directives::with_registry(guarded.harness);
        guarded.harness = harness;
        guarded.service.set_hold(HoldScope::Office).expect("hold");

        let error = guarded
            .harness
            .handler
            .handle_task(
                family.lead,
                family.member,
                "fix it",
                &super::task_directives::named("fix login"),
            )
            .expect_err("the office is on hold");

        assert_eq!(
            error,
            HierarchyApplicationError::Refused("the office is on hold".to_owned())
        );
        assert_eq!(registry.task_ids(), Vec::<String>::new());
        assert_eq!(guarded.harness.journal.attempts().len(), 1);
    }

    #[test]
    fn a_non_descendant_target_gets_the_tree_refusal_not_the_hold_reason() {
        let family = family();
        let guarded = guarded(&family, ToggledTargets::all_running());
        guarded.service.set_hold(HoldScope::Office).expect("hold");
        let error = guarded
            .harness
            .handler
            .handle(family.lead, family.other_lead, "please deploy")
            .expect_err("sibling lead is not a descendant");
        assert!(matches!(
            error,
            HierarchyApplicationError::Invalid(HierarchyError::NotADescendant { .. })
        ));
        // The tree refusal is the one journaled attempt; the guard added none.
        assert_eq!(guarded.harness.journal.attempts().len(), 1);
    }

    #[test]
    fn directives_to_a_stopped_target_count_nothing_and_never_auto_hold() {
        let family = family();
        let guarded = guarded(&family, ToggledTargets::with_stopped(family.member));
        for _ in 0..RateLimits::default().directive {
            let _ = guarded
                .harness
                .handler
                .handle(family.lead, family.member, "please deploy");
        }
        assert!(guarded.harness.journal.attempts().iter().all(|attempt| {
            attempt
                .failure
                .as_deref()
                .is_some_and(|text| text.contains("not running"))
        }));
        assert_eq!(guarded.counting.notifications.load(Ordering::SeqCst), 0);
        assert_eq!(guarded.service.list().agents.len(), 0);
    }

    #[test]
    fn the_target_limit_refuses_the_fourth_directive_and_the_third_refusal_holds() {
        let family = family();
        let guarded = guarded(&family, ToggledTargets::all_running());
        let send = || {
            guarded
                .harness
                .handler
                .handle(family.lead, family.member, "please deploy")
        };
        for _ in 0..RateLimits::default().directive_target {
            send().expect("within the target limit");
        }
        for _ in 0..AUTO_HOLD_REFUSAL_COUNT {
            assert!(matches!(send(), Err(HierarchyApplicationError::Refused(_))));
        }
        assert_eq!(guarded.counting.notifications.load(Ordering::SeqCst), 1);
        assert_eq!(guarded.service.list().agents.len(), 1);
        let refusals: Vec<_> = guarded
            .harness
            .journal
            .attempts()
            .into_iter()
            .filter(|attempt| attempt.failure.is_some())
            .collect();
        assert_eq!(refusals.len(), AUTO_HOLD_REFUSAL_COUNT);
        assert!(
            refusals
                .iter()
                .all(|attempt| attempt.text == "please deploy")
        );
    }

    #[test]
    fn a_hold_set_while_a_directive_waits_withdraws_it_and_counts_nothing() {
        let family = family();
        let guarded = guarded(&family, ToggledTargets::all_running());
        guarded.harness.set_readiness(Readiness::Busy);
        guarded
            .harness
            .handler
            .handle(family.lead, family.member, "please deploy")
            .expect("queued");
        guarded.service.set_hold(HoldScope::Office).expect("hold");

        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.handler.deliver_waiting();

        assert!(guarded.harness.writer.lines().is_empty());
        assert_eq!(
            guarded.harness.failures(),
            ["withdrawn before typing: the office is on hold"]
        );
        assert_eq!(guarded.counting.notifications.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_full_queue_refusal_never_counts_toward_a_rate_limit() {
        let family = family();
        let one_slot_over_the_queue = u32::try_from(QUEUE_LIMIT).expect("small") + 1;
        let limits = RateLimits {
            directive: one_slot_over_the_queue,
            directive_target: one_slot_over_the_queue,
            ..RateLimits::default()
        };
        let guarded = guarded_with(&family, ToggledTargets::all_running(), limits);
        guarded.harness.set_readiness(Readiness::Busy);
        let send = |text: &str| {
            guarded
                .harness
                .handler
                .handle(family.lead, family.member, text)
        };
        for number in 0..QUEUE_LIMIT {
            send(&format!("task {number}")).expect("within the queue and the limit");
        }
        for _ in 0..AUTO_HOLD_REFUSAL_COUNT {
            let refusal = send("one more").expect_err("the queue is full");
            assert!(refusal.to_string().contains("is full"), "{refusal}");
        }

        assert_eq!(guarded.counting.notifications.load(Ordering::SeqCst), 0);
        assert_eq!(guarded.service.list().agents.len(), 0);
        // The last rate-window slot is still free: the refusals took none.
        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.deliver_all();
        send("the last slot").expect("one slot is left");
    }

    #[test]
    fn a_late_sender_that_finds_the_queue_full_at_the_push_gives_its_slots_back() {
        let family = family();
        let one_slot_per_place = u32::try_from(QUEUE_LIMIT).expect("small");
        let limits = RateLimits {
            directive: one_slot_per_place,
            directive_target: one_slot_per_place,
            ..RateLimits::default()
        };
        let guarded = guarded_with(&family, ToggledTargets::all_running(), limits);
        guarded.harness.set_readiness(Readiness::Busy);
        let (lead, member) = (family.lead, family.member);
        let (targets, clock) = (guarded.harness.targets, guarded.harness.clock);
        let handler = Arc::new(guarded.harness.handler);
        for number in 0..QUEUE_LIMIT - 1 {
            handler
                .handle(lead, member, &format!("task {number}"))
                .expect("within the queue and the limit");
        }
        // Another sender takes the last place after this one passed the
        // queue count and the hold guard, and before its push.
        let rival = Arc::downgrade(&handler);
        *locked(&clock.on_next_read) = Some(Box::new(move || {
            let handler = rival.upgrade().expect("the handler lives");
            let pushed = handler.queue.push(WaitingDirective::for_test(
                Sender::Agent(lead),
                member,
                "the rival",
                Timestamp::from_unix_millis(NOW_MILLIS),
                Origin::Directive,
            ));
            assert_eq!(
                pushed,
                DirectivePush::Added {
                    position: QUEUE_LIMIT
                }
            );
        }));

        let refusal = handler
            .handle(lead, member, "too late")
            .expect_err("the queue filled before the push");
        assert!(refusal.to_string().contains("is full"), "{refusal}");

        *locked(&targets.readiness) = Readiness::Ready;
        for _ in 0..=QUEUE_LIMIT {
            clock.advance(SETTLE_AFTER_TYPING);
            handler.deliver_waiting();
        }
        handler
            .handle(lead, member, "after the queue emptied")
            .expect("the refused directive kept no slot");
    }

    #[test]
    fn a_hold_set_while_the_persons_objective_waits_does_not_withdraw_it() {
        let family = family();
        let guarded = guarded(&family, ToggledTargets::all_running());
        guarded.harness.set_readiness(Readiness::Busy);
        guarded
            .harness
            .handler
            .queue_objective(family.member, "build it", Actor::User)
            .expect("queued");
        guarded.service.set_hold(HoldScope::Office).expect("hold");

        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.handler.deliver_waiting();

        assert_eq!(guarded.harness.writer.lines().len(), 1);
        assert_eq!(guarded.harness.failures(), Vec::<String>::new());
    }

    #[test]
    fn a_hold_set_while_an_agents_objective_waits_withdraws_it() {
        let family = family();
        let guarded = guarded(&family, ToggledTargets::all_running());
        guarded.harness.set_readiness(Readiness::Busy);
        guarded
            .harness
            .handler
            .queue_objective(family.member, "build it", Actor::Agent(family.lead))
            .expect("queued");
        guarded.service.set_hold(HoldScope::Office).expect("hold");

        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.handler.deliver_waiting();

        assert!(guarded.harness.writer.lines().is_empty());
        assert_eq!(
            guarded.harness.failures(),
            ["withdrawn before typing: the office is on hold"]
        );
    }

    #[test]
    fn objectives_count_toward_no_directive_limit_and_pass_a_hold() {
        let family = family();
        let limits = RateLimits {
            directive: 1,
            directive_target: 1,
            ..RateLimits::default()
        };
        let guarded = guarded_with(&family, ToggledTargets::all_running(), limits);
        guarded.harness.set_readiness(Readiness::Busy);
        guarded.service.set_hold(HoldScope::Office).expect("hold");

        for _ in 0..=AUTO_HOLD_REFUSAL_COUNT {
            guarded
                .harness
                .handler
                .queue_objective(family.member, "build it", Actor::User)
                .expect("an objective meets no limit and no hold");
        }

        assert_eq!(guarded.counting.notifications.load(Ordering::SeqCst), 0);
        assert_eq!(guarded.service.list().agents.len(), 0);
        assert!(guarded.harness.journal.attempts().is_empty());
    }

    #[test]
    fn a_withdrawal_by_the_person_meets_no_hold_and_takes_no_rate_slot() {
        let family = family();
        let limits = RateLimits {
            directive: 2,
            directive_target: 2,
            ..RateLimits::default()
        };
        let guarded = guarded_with(&family, ToggledTargets::all_running(), limits);
        guarded.harness.set_readiness(Readiness::Busy);
        let handler = &guarded.harness.handler;
        handler
            .handle(family.lead, family.member, "first")
            .expect("slot 1 of 2");
        let entry = handler.queue.entries(family.member)[0].clone();
        guarded.service.set_hold(HoldScope::Office).expect("hold");
        guarded
            .service
            .set_hold(HoldScope::Agent(family.member))
            .expect("hold");

        handler
            .withdraw_by_person(family.member, entry.entry_id, entry.version)
            .expect("no hold stops the person");

        assert_eq!(guarded.counting.notifications.load(Ordering::SeqCst), 0);
        guarded
            .service
            .release_hold(HoldScope::Office)
            .expect("release");
        guarded
            .service
            .release_hold(HoldScope::Agent(family.member))
            .expect("release");
        handler
            .handle(family.lead, family.member, "second")
            .expect("slot 2 of 2: the withdrawal took none");
        assert!(matches!(
            handler.handle(family.lead, family.member, "third"),
            Err(HierarchyApplicationError::Refused(_))
        ));
        assert_eq!(guarded.harness.journal.by_person().len(), 1);
    }

    const SCHEDULE: u128 = 90;
    const RUN: i64 = 7;
    const SCHEDULE_NAME: &str = "Nightly";

    fn schedule() -> ScheduleId {
        ScheduleId::from_u128(SCHEDULE)
    }

    fn scheduled(family: &Family, text: &str) -> ScheduledDirective {
        ScheduledDirective {
            schedule: schedule(),
            schedule_name: SCHEDULE_NAME.to_owned(),
            target: family.member,
            text: text.to_owned(),
            run_id: RUN,
        }
    }

    fn scheduled_guarded(family: &Family, limits: RateLimits) -> (Guarded, Arc<RecordingOutcomes>) {
        let mut guarded = guarded_with(
            family,
            ToggledTargets::with_names(vec![(family.member, "Member")]),
            limits,
        );
        let outcomes = Arc::new(RecordingOutcomes::default());
        guarded.harness.handler = guarded
            .harness
            .handler
            .with_scheduled_outcomes(outcomes.clone());
        (guarded, outcomes)
    }

    #[test]
    fn a_scheduled_directive_to_a_ready_target_is_submitted_at_once_and_recorded_nowhere() {
        let family = family();
        let (guarded, outcomes) = scheduled_guarded(&family, RateLimits::default());

        let outcome = guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "nightly check"), false)
            .expect("accepted");

        assert_eq!(
            outcome,
            ScheduledQueue::Outcome(DirectiveOutcome::Submitted)
        );
        assert_eq!(guarded.harness.texts_written(), ["nightly check"]);
        assert_eq!(guarded.harness.receipt.received().len(), 1);
        assert!(guarded.harness.journal.attempts().is_empty());
        assert_eq!(guarded.harness.journal.scheduled().len(), 0);
        assert_eq!(outcomes_of(&outcomes).len(), 0);
    }

    #[test]
    fn a_waiting_scheduled_directive_names_the_schedule_as_sender_and_is_then_submitted_once() {
        let family = family();
        let (guarded, outcomes) = scheduled_guarded(&family, RateLimits::default());
        guarded.harness.set_readiness(Readiness::Busy);

        let outcome = guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "nightly check"), false)
            .expect("accepted");
        assert_eq!(
            outcome,
            ScheduledQueue::Outcome(DirectiveOutcome::Waiting { position: 1 })
        );
        let waiting = waiting_of(&guarded.harness, family.member);
        assert_eq!(waiting[0].sender, Sender::Schedule(schedule()));
        assert_eq!(
            waiting[0].origin,
            Origin::Scheduled {
                run_id: RUN,
                objective: false
            }
        );
        assert_eq!(waiting[0].sender_name, SCHEDULE_NAME);

        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.deliver_all();

        assert_eq!(guarded.harness.texts_written(), ["nightly check"]);
        assert_eq!(guarded.harness.receipt.received().len(), 1);
        assert_eq!(outcomes_of(&outcomes), [(RUN, ScheduledOutcome::Submitted)]);
        assert!(guarded.harness.journal.attempts().is_empty());
        assert_eq!(guarded.harness.journal.scheduled().len(), 0);
    }

    #[test]
    fn an_unsubmitted_scheduled_directive_is_recorded_once_for_the_schedule_in_both_paths() {
        let family = family();
        let (guarded, outcomes) = scheduled_guarded(&family, RateLimits::default());
        *locked(&guarded.harness.writer.delivery) = Delivery::Unsubmitted;

        let immediate = guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "first"), false)
            .expect("accepted");
        assert_eq!(
            immediate,
            ScheduledQueue::Outcome(DirectiveOutcome::Unsubmitted)
        );
        assert_eq!(
            guarded.harness.journal.scheduled(),
            [(
                schedule(),
                family.member,
                "first".to_owned(),
                UNSUBMITTED.to_owned()
            )]
        );
        assert_eq!(outcomes_of(&outcomes).len(), 0);

        guarded.harness.set_readiness(Readiness::Busy);
        guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "second"), false)
            .expect("accepted");
        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.deliver_all();

        assert_eq!(guarded.harness.journal.scheduled().len(), 2);
        assert_eq!(guarded.harness.journal.scheduled()[1].3, UNSUBMITTED);
        assert!(guarded.harness.journal.attempts().is_empty());
        assert_eq!(
            outcomes_of(&outcomes),
            [(RUN, ScheduledOutcome::Unsubmitted(UNSUBMITTED.to_owned()))]
        );
    }

    #[test]
    fn a_scheduled_directive_is_withdrawn_once_on_timeout_and_stop_and_a_server_stop_keeps_it() {
        let family = family();
        let (guarded, outcomes) = scheduled_guarded(&family, RateLimits::default());
        guarded.harness.set_readiness(Readiness::Busy);
        guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "slow"), false)
            .expect("accepted");
        guarded.harness.clock.advance(WAIT_LIMIT);
        guarded.harness.handler.deliver_waiting();

        guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "stopped"), false)
            .expect("accepted");
        guarded.harness.set_readiness(Readiness::Gone);
        guarded.harness.deliver_all();

        guarded.harness.set_readiness(Readiness::Busy);
        guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "stopping"), false)
            .expect("accepted");
        guarded.harness.handler.stop_for_server_end(Duration::ZERO);

        let records = guarded.harness.journal.scheduled();
        let texts: Vec<_> = records.iter().map(|record| record.2.as_str()).collect();
        assert_eq!(texts, ["slow", "stopped"]);
        assert!(records.iter().all(|record| record.0 == schedule()));
        assert_eq!(
            records[0].3,
            "withdrawn before typing: not typed within 24 hours"
        );
        assert_eq!(
            records[1].3,
            "withdrawn before typing: Member is no longer running"
        );
        assert_eq!(guarded.harness.handler.waiting_count(family.member), 1);
        assert!(guarded.harness.journal.attempts().is_empty());
        let settled = outcomes_of(&outcomes);
        assert_eq!(settled.len(), 2);
        assert_eq!(
            settled[0],
            (
                RUN,
                ScheduledOutcome::Withdrawn("not typed within 24 hours".to_owned())
            )
        );
        assert_eq!(guarded.harness.texts_written().len(), 0);
    }

    #[test]
    fn a_hold_set_while_a_scheduled_directive_waits_withdraws_it_with_the_hold_reason() {
        let family = family();
        let (guarded, outcomes) = scheduled_guarded(&family, RateLimits::default());
        guarded.harness.set_readiness(Readiness::Busy);
        guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "nightly check"), false)
            .expect("accepted");
        guarded
            .service
            .set_hold(HoldScope::Agent(family.lead))
            .expect("hold on an ancestor");

        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.deliver_all();

        assert_eq!(guarded.harness.texts_written().len(), 0);
        let reason = format!("the agent {} is on hold", family.lead);
        assert_eq!(
            guarded.harness.journal.scheduled()[0].3,
            format!("withdrawn before typing: {reason}")
        );
        assert_eq!(
            outcomes_of(&outcomes),
            [(RUN, ScheduledOutcome::Withdrawn(reason))]
        );
        assert_eq!(guarded.counting.notifications.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_waiting_scheduled_directive_survives_a_change_of_the_tree() {
        let family = family();
        let (guarded, outcomes) = scheduled_guarded(&family, RateLimits::default());
        guarded.harness.set_readiness(Readiness::Busy);
        guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "nightly check"), false)
            .expect("accepted");
        for row in locked(&guarded.harness.store.rows).iter_mut() {
            if row.agent_id == family.member {
                row.parent_agent_id = Some(family.other_lead);
            }
        }

        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.deliver_all();

        assert_eq!(guarded.harness.texts_written(), ["nightly check"]);
        assert_eq!(outcomes_of(&outcomes), [(RUN, ScheduledOutcome::Submitted)]);
    }

    #[test]
    fn a_full_queue_refuses_a_scheduled_directive_and_takes_no_window_slot() {
        let family = family();
        let one_over = u32::try_from(QUEUE_LIMIT).expect("small") + 1;
        let limits = RateLimits {
            directive_target: one_over,
            ..RateLimits::default()
        };
        let (guarded, _) = scheduled_guarded(&family, limits);
        guarded.harness.set_readiness(Readiness::Busy);
        for number in 0..QUEUE_LIMIT {
            guarded
                .harness
                .handler
                .queue_scheduled(&scheduled(&family, &format!("task {number}")), false)
                .expect("room");
        }

        let error = guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "one more"), false)
            .expect_err("full");

        let reason = format!("the queue of Member is full: {QUEUE_LIMIT} directives wait");
        assert_eq!(error, HierarchyApplicationError::Refused(reason));
        guarded.harness.set_readiness(Readiness::Ready);
        guarded.harness.deliver_all();
        guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "the last slot"), false)
            .expect("one slot is left");
        assert!(guarded.harness.journal.attempts().is_empty());
    }

    #[test]
    fn the_objective_of_a_scheduled_temp_lists_the_schedule_as_its_sender() {
        let family = family();
        let (guarded, _) = scheduled_guarded(&family, RateLimits::default());
        guarded.harness.set_readiness(Readiness::Busy);

        guarded
            .harness
            .handler
            .queue_scheduled_objective(&scheduled(&family, "build it"))
            .expect("queued");

        let entries = guarded.harness.handler.queue.entries(family.member);
        assert_eq!(
            entries[0].origin,
            Origin::Scheduled {
                run_id: RUN,
                objective: true
            }
        );
        assert_eq!(entries[0].sender, Sender::Schedule(schedule()));
        assert_eq!(entries[0].sender_name, SCHEDULE_NAME);
    }

    #[test]
    fn the_objective_of_a_scheduled_temp_takes_no_schedule_window_slot() {
        let family = family();
        let (guarded, _) = scheduled_guarded(&family, RateLimits::default());
        guarded.harness.set_readiness(Readiness::Busy);
        for number in 0..4 {
            guarded
                .harness
                .handler
                .queue_scheduled_objective(&scheduled(&family, &format!("objective {number}")))
                .expect("no window counts an objective (0034/FR-004)");
        }

        // The whole window is still free for the schedule's directives.
        for number in 0..3 {
            guarded
                .harness
                .handler
                .queue_scheduled(&scheduled(&family, &format!("task {number}")), false)
                .expect("within the limit");
        }
    }

    #[test]
    fn the_schedule_window_refuses_the_fourth_scheduled_directive_but_not_a_parent_directive() {
        let family = family();
        let (guarded, _) = scheduled_guarded(&family, RateLimits::default());
        guarded.harness.set_readiness(Readiness::Busy);
        for number in 0..3 {
            guarded
                .harness
                .handler
                .queue_scheduled(&scheduled(&family, &format!("task {number}")), false)
                .expect("within the limit");
        }

        let error = guarded
            .harness
            .handler
            .queue_scheduled(&scheduled(&family, "fourth"), false)
            .expect_err("limit");
        let HierarchyApplicationError::Refused(reason) = error else {
            panic!("expected a refusal");
        };
        assert!(
            reason.contains("directives sent to one target agent"),
            "{reason}"
        );
        assert!(reason.contains("allows 3"), "{reason}");

        for _ in 0..3 {
            guarded
                .harness
                .handler
                .handle(family.lead, family.member, "from the parent")
                .expect("the parent's window is untouched");
        }
        assert_eq!(guarded.counting.notifications.load(Ordering::SeqCst), 0);
        assert_eq!(guarded.service.list().agents.len(), 0);
    }

    #[test]
    fn a_hold_refuses_a_scheduled_directive_and_a_stopped_target_or_bad_text_is_invalid() {
        let family = family();
        let (guarded, _) = scheduled_guarded(&family, RateLimits::default());
        guarded.service.set_hold(HoldScope::Office).expect("hold");
        assert_eq!(
            guarded
                .harness
                .handler
                .queue_scheduled(&scheduled(&family, "nightly check"), false),
            Err(HierarchyApplicationError::Refused(
                "the office is on hold".to_owned()
            ))
        );

        assert!(matches!(
            guarded
                .harness
                .handler
                .queue_scheduled(&scheduled(&family, "  "), false),
            Err(HierarchyApplicationError::Invalid(_))
        ));
        *locked(&guarded.harness.targets.stopped) = Some(family.member);
        assert!(matches!(
            guarded
                .harness
                .handler
                .queue_scheduled(&scheduled(&family, "nightly check"), false),
            Err(HierarchyApplicationError::Invalid(
                HierarchyError::NotRunning { .. }
            ))
        ));
        assert!(guarded.harness.journal.attempts().is_empty());
        assert_eq!(guarded.harness.journal.scheduled().len(), 0);
    }
}

/// A lead that arrives puts itself between the sender and the CEO, which is
/// still above the sender, so the report that waits for the CEO stays (0098).
#[test]
fn a_waiting_report_stays_when_a_lead_arrives_between_sender_and_receiver() {
    let family = family();
    let ceo = AgentId::from_u128(1);
    let harness = temp_harness(&family, false);
    let report = ParentReport {
        parent: ceo,
        ..parent_report(&family)
    };
    harness
        .handler
        .send_report(&report, &family.rows)
        .expect("queued");

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.failures(), Vec::<String>::new());
    assert_eq!(harness.texts_written(), [report.line]);
}
