// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use hierarchy_domain::{HierarchyError, Hold, HoldScope, LimitRefusal, RateLimits, Role, TreeRow};
use kernel::Timestamp;

use super::*;
use crate::commands::send_directive::{DirectivePorts, REPORT_SHARE, SETTLE_AFTER_TYPING};
use crate::common::interfaces::{HoldStore, TreeExclusion, TreeSnapshot};
use crate::common::ports::kept_entry_fake::{FakeKeptAlerts, FakeKeptStore};
use crate::common::ports::{
    DeliveredReport, Delivery, DirectiveClock, DirectiveJournal, DirectiveReceipt, DirectiveWriter,
    HoldClock, HoldJournal, HoldNotifier, KeptDocument, PersonReport, RateLimitSource, Readiness,
    Receiving, WaitCause,
};

const CEO: u128 = 1;
const LEAD: u128 = 2;
const MEMBER: u128 = 3;
const OTHER_LEAD: u128 = 4;
/// The first of the extra members the queue-share test places under LEAD.
const FIRST_EXTRA_MEMBER: u128 = 100;
const NOW_MILLIS: i64 = 1_700_000_000_000;

fn id(value: u128) -> AgentId {
    AgentId::from_u128(value)
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn row(agent: u128, role: Role, parent: Option<u128>) -> TreeRow {
    TreeRow {
        agent_id: id(agent),
        name: agent.to_string(),
        role: Some(role),
        parent_agent_id: parent.map(id),
        team_id: None,
    }
}

fn company() -> Vec<TreeRow> {
    vec![
        row(CEO, Role::Ceo, None),
        row(LEAD, Role::Lead, Some(CEO)),
        row(OTHER_LEAD, Role::Lead, Some(CEO)),
        row(MEMBER, Role::Member, Some(LEAD)),
    ]
}

/// The tree as a test sets it; a test may move an agent between reads.
struct SettableRows {
    rows: Mutex<Vec<TreeRow>>,
    tree_writes: Mutex<()>,
}

impl HierarchyStore for SettableRows {
    fn snapshot(&self) -> Result<TreeSnapshot, HierarchyApplicationError> {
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

/// Every agent runs and is ready unless a test says otherwise.
#[derive(Default)]
struct Targets {
    stopped: Mutex<Option<AgentId>>,
    asleep: Mutex<Option<AgentId>>,
    busy: Mutex<bool>,
    gone: Mutex<bool>,
    temp: Mutex<Option<AgentId>>,
    /// What `receiving` answers; `None` answers from `is_running`.
    receiving: Mutex<Option<Receiving>>,
}

impl DirectiveTarget for Targets {
    fn is_temp(&self, agent_id: AgentId) -> bool {
        *locked(&self.temp) == Some(agent_id)
    }

    fn is_running(&self, agent_id: AgentId) -> Result<bool, String> {
        Ok(*locked(&self.stopped) != Some(agent_id))
    }

    fn is_asleep(&self, agent_id: AgentId) -> bool {
        *locked(&self.asleep) == Some(agent_id)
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
        Some(format!(
            "agent-{}",
            agent_id.to_string().get(..8).unwrap_or("?")
        ))
    }

    fn wait_cause(&self, _agent_id: AgentId, _for_task: bool) -> Result<WaitCause, String> {
        Ok(WaitCause::standing_for(if *locked(&self.gone) {
            Readiness::Gone
        } else if *locked(&self.busy) {
            Readiness::Busy
        } else {
            Readiness::Ready
        }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
    Accepted {
        sender: AgentId,
        receiver: AgentId,
        text: String,
    },
    Refused {
        sender: AgentId,
        parent: Option<AgentId>,
        reason: String,
    },
}

/// Records every port call a test reads back.
#[derive(Default)]
struct Recorder {
    refuses_document: Mutex<Option<String>>,
    entries: Mutex<Vec<Entry>>,
    delivered: Mutex<Vec<(AgentId, ReportKind, String)>>,
    typed: Mutex<Vec<(AgentId, String)>>,
    received: Mutex<Vec<AgentId>>,
    directives: Mutex<Vec<(AgentId, Option<String>)>>,
    /// Set when the typed text must not show at the input line.
    hides_text: Mutex<bool>,
    /// The texts the refusals were journaled with.
    refused_texts: Mutex<Vec<String>>,
}

impl ReportJournal for Recorder {
    fn accepted(&self, sender: AgentId, receiver: AgentId, record_text: &str) {
        locked(&self.entries).push(Entry::Accepted {
            sender,
            receiver,
            text: record_text.to_owned(),
        });
    }

    fn refused(&self, sender: AgentId, parent: Option<AgentId>, text: &str, reason: &str) {
        locked(&self.refused_texts).push(text.to_owned());
        locked(&self.entries).push(Entry::Refused {
            sender,
            parent,
            reason: reason.to_owned(),
        });
    }
}

impl PersonReports for Recorder {
    fn deliver(&self, report: &PersonReport<'_>) -> Result<DeliveredReport, String> {
        if let Some(reason) = locked(&self.refuses_document).clone() {
            return Err(reason);
        }
        locked(&self.delivered).push((report.sender, report.kind, report.text.to_owned()));
        Ok(DeliveredReport {
            choices: report.choices.to_vec(),
            document: report.document.map(|path| KeptDocument {
                name: path.to_owned(),
                size: 3,
                fingerprint: "abc".to_owned(),
                copied_at: Timestamp::from_unix_millis(NOW_MILLIS),
            }),
        })
    }
}

impl DirectiveWriter for Recorder {
    fn deliver(&self, agent_id: AgentId, text: &str) -> Result<Delivery, String> {
        locked(&self.typed).push((agent_id, text.to_owned()));
        Ok(if *locked(&self.hides_text) {
            Delivery::Unsubmitted
        } else {
            Delivery::Submitted
        })
    }
}

impl DirectiveReceipt for Recorder {
    fn received(&self, target: AgentId, _text: &str) {
        locked(&self.received).push(target);
    }
}

impl DirectiveJournal for Recorder {
    fn record(&self, sender: AgentId, _target: AgentId, _text: &str, failure: Option<&str>) {
        locked(&self.directives).push((sender, failure.map(str::to_owned)));
    }

    fn record_objective(&self, _creator: kernel::Actor, _temp: AgentId) {}

    fn record_by_person(
        &self,
        _entry: &crate::commands::send_directive::WaitingDirective,
        _change: crate::common::ports::PersonChange,
    ) {
    }

    fn record_kept(
        &self,
        _entry: &crate::commands::send_directive::WaitingDirective,
        _change: crate::common::ports::KeptChange,
    ) {
    }
}

struct NoHoldStore;

impl HoldStore for NoHoldStore {
    fn load_holds(&self) -> Result<Vec<Hold>, HierarchyApplicationError> {
        Ok(Vec::new())
    }

    fn save_hold(&self, _hold: &Hold) -> Result<(), HierarchyApplicationError> {
        Ok(())
    }

    fn delete_hold(&self, _scope: HoldScope) -> Result<(), HierarchyApplicationError> {
        Ok(())
    }

    fn delete_agent_holds(&self, _agent_ids: &[AgentId]) -> Result<(), HierarchyApplicationError> {
        Ok(())
    }
}

struct DefaultLimits;

impl RateLimitSource for DefaultLimits {
    fn limits(&self) -> RateLimits {
        RateLimits::default()
    }
}

/// One clock for the holds and the queue. It stands still until a test moves
/// it, so the settle gap after a typing is not over by itself.
#[derive(Default)]
struct StandingClock {
    ahead_millis: AtomicI64,
}

impl StandingClock {
    fn advance(&self, span: Duration) {
        let millis = i64::try_from(span.as_millis()).expect("small span");
        self.ahead_millis.fetch_add(millis, Ordering::SeqCst);
    }

    fn time(&self) -> Timestamp {
        Timestamp::from_unix_millis(NOW_MILLIS + self.ahead_millis.load(Ordering::SeqCst))
    }
}

impl HoldClock for StandingClock {
    fn now(&self) -> Timestamp {
        self.time()
    }

    fn steady_now(&self) -> Timestamp {
        self.time()
    }
}

impl DirectiveClock for StandingClock {
    fn steady_now(&self) -> Timestamp {
        self.time()
    }

    fn wall_now(&self) -> Timestamp {
        self.time()
    }
}

struct Quiet;

impl HoldJournal for Quiet {
    fn held(&self, _hold: &Hold) {}
    fn released(&self, _scope: HoldScope) {}
    fn storage_failed(&self, _message: &str) {}
}

impl HoldNotifier for Quiet {
    fn auto_held(&self, _agent: AgentId, _limit: &LimitRefusal) {}
    fn resume_held(&self, _agent: AgentId, _reason: &str) {}
}

struct Harness {
    handler: SendReportHandler,
    directives: Arc<SendDirectiveHandler>,
    recorder: Arc<Recorder>,
    targets: Arc<Targets>,
    store: Arc<SettableRows>,
    holds: Arc<HoldService>,
    clock: Arc<StandingClock>,
}

fn harness_with(rows: Vec<TreeRow>) -> Harness {
    let clock = Arc::new(StandingClock::default());
    let recorder = Arc::new(Recorder::default());
    let targets = Arc::new(Targets::default());
    let store = Arc::new(SettableRows {
        rows: Mutex::new(rows),
        tree_writes: Mutex::new(()),
    });
    let holds = Arc::new(
        HoldService::new(
            Arc::new(NoHoldStore),
            Arc::new(DefaultLimits),
            Arc::new(Quiet),
            Arc::new(Quiet),
            clock.clone(),
        )
        .expect("hold service"),
    );
    let directives = Arc::new(
        SendDirectiveHandler::new(DirectivePorts {
            store: store.clone(),
            targets: targets.clone(),
            writer: recorder.clone(),
            journal: recorder.clone(),
            receipt: recorder.clone(),
            clock: clock.clone(),
            kept_store: Arc::new(FakeKeptStore::default()),
            kept_alerts: Arc::new(FakeKeptAlerts::default()),
            briefing_texts: None,
        })
        .with_hold_guard(Arc::clone(&holds))
        .with_report_journal(recorder.clone()),
    );
    let handler = SendReportHandler::new(ReportPorts {
        store: store.clone(),
        targets: targets.clone(),
        journal: recorder.clone(),
        person: recorder.clone(),
        parent_delivery: Arc::clone(&directives),
    })
    .with_hold_guard(Arc::clone(&holds));
    Harness {
        handler,
        directives,
        recorder,
        targets,
        store,
        holds,
        clock,
    }
}

fn harness() -> Harness {
    harness_with(company())
}

fn report(sender: u128, text: &str, for_person: bool) -> Report {
    Report {
        sender: id(sender),
        kind: ReportKind::Question,
        text: text.to_owned(),
        for_person,
        choices: Vec::new(),
        document: None,
    }
}

fn report_of(kind: ReportKind, sender: u128, text: &str) -> Report {
    Report {
        kind,
        ..report(sender, text, false)
    }
}

/// The delivery of a report that replaced none.
fn parent_got(outcome: DirectiveOutcome) -> ReportDelivery {
    ReportDelivery::Parent(SentReport::replacing_none(outcome))
}

fn refusal_reasons(recorder: &Recorder) -> Vec<String> {
    locked(&recorder.entries)
        .iter()
        .filter_map(|entry| match entry {
            Entry::Refused { reason, .. } => Some(reason.clone()),
            Entry::Accepted { .. } => None,
        })
        .collect()
}

#[test]
fn the_ceo_reaches_the_person_in_its_lines_and_the_record_stays_one_line() {
    let harness = harness();

    let delivery =
        harness
            .handler
            .handle(&report(CEO, "pick\r\nA \u{1b}[31m or\n\u{202e}B", false));

    assert_eq!(delivery, Ok(ReportDelivery::NeedsYou(None)));
    assert_eq!(
        *locked(&harness.recorder.delivered),
        vec![(
            id(CEO),
            ReportKind::Question,
            "pick\nA ␛[31m or\n\\u202EB".to_owned()
        )]
    );
    assert_eq!(
        *locked(&harness.recorder.entries),
        vec![Entry::Accepted {
            sender: id(CEO),
            receiver: id(CEO),
            text: "question: pick␍␊A ␛[31m or␊\\u202EB".to_owned(),
        }]
    );
}

#[test]
fn a_member_reaches_the_person_when_it_asks_for_the_person() {
    let harness = harness();

    let delivery = harness.handler.handle(&report(MEMBER, "a key?", true));

    assert_eq!(delivery, Ok(ReportDelivery::NeedsYou(None)));
    assert_eq!(locked(&harness.recorder.delivered).len(), 1);
    assert!(locked(&harness.recorder.typed).is_empty());
}

#[test]
fn a_report_to_a_ready_parent_is_typed_as_one_line_and_sets_no_task_text() {
    let harness = harness();

    let delivery = harness.handler.handle(&report(MEMBER, "done?\nyes", false));

    assert_eq!(delivery, Ok(parent_got(DirectiveOutcome::Submitted)));
    let typed = locked(&harness.recorder.typed).clone();
    assert_eq!(typed.len(), 1);
    assert_eq!(typed[0].0, id(LEAD));
    assert!(
        typed[0].1.starts_with("[report from agent-"),
        "{}",
        typed[0].1
    );
    assert!(
        typed[0]
            .1
            .ends_with(&format!("({}): question] done?␊yes", id(MEMBER))),
        "{}",
        typed[0].1
    );
    assert!(locked(&harness.recorder.received).is_empty());
    assert!(
        locked(&harness.recorder.entries).contains(&Entry::Accepted {
            sender: id(MEMBER),
            receiver: id(LEAD),
            text: "question: done?␊yes".to_owned(),
        })
    );
}

#[test]
fn an_info_report_to_a_busy_parent_waits_and_a_second_one_replaces_it_in_place() {
    let harness = harness();
    *locked(&harness.targets.busy) = true;

    let first = harness
        .handler
        .handle(&report_of(ReportKind::Info, MEMBER, "first"));
    let second = harness
        .handler
        .handle(&report_of(ReportKind::Info, MEMBER, "second"));

    let at_first_place = DirectiveOutcome::Waiting { position: 1 };
    assert_eq!(first, Ok(parent_got(at_first_place)));
    assert_eq!(
        second,
        Ok(ReportDelivery::Parent(SentReport {
            outcome: at_first_place,
            has_replaced: true,
        }))
    );
    assert!(locked(&harness.recorder.typed).is_empty());
    assert!(
        refusal_reasons(&harness.recorder)
            .contains(&"withdrawn before typing: replaced by a newer report".to_owned())
    );

    *locked(&harness.targets.busy) = false;
    harness.directives.deliver_waiting();

    let typed = locked(&harness.recorder.typed).clone();
    assert_eq!(typed.len(), 1);
    assert!(typed[0].1.ends_with("info] second"), "{}", typed[0].1);
    assert!(locked(&harness.recorder.received).is_empty());
}

#[test]
fn ten_waiting_reports_leave_room_for_a_directive_from_above_and_refuse_an_eleventh() {
    let extra_members = u128::try_from(REPORT_SHARE).expect("small share") + 1;
    let mut rows = company();
    rows.extend(
        (0..extra_members).map(|index| row(FIRST_EXTRA_MEMBER + index, Role::Member, Some(LEAD))),
    );
    let harness = harness_with(rows);
    *locked(&harness.targets.busy) = true;
    for index in 0..extra_members - 1 {
        let accepted = harness
            .handler
            .handle(&report(FIRST_EXTRA_MEMBER + index, "done", false));
        assert!(
            matches!(accepted, Ok(ReportDelivery::Parent(_))),
            "{accepted:?}"
        );
    }
    let last_member = FIRST_EXTRA_MEMBER + extra_members - 1;

    let refused = harness.handler.handle(&report(last_member, "late", false));
    let directive = harness.directives.handle(id(CEO), id(LEAD), "next task");

    let Err(HierarchyApplicationError::Refused(reason)) = refused else {
        panic!("expected a no-room refusal, got {refused:?}");
    };
    assert!(reason.contains("no room for reports"), "{reason}");
    assert_eq!(
        directive,
        Ok(DirectiveOutcome::Waiting {
            position: REPORT_SHARE + 1
        })
    );
}

/// 0121/SC-009 and US4: what waits beside what, and what is refused.
#[test]
fn important_reports_wait_side_by_side_and_the_fourth_is_refused_with_the_rule() {
    let harness = harness_with([company(), vec![row(5, Role::Member, Some(LEAD))]].concat());
    *locked(&harness.targets.busy) = true;
    let send = |kind, sender, text| harness.handler.handle(&report_of(kind, sender, text));
    for (kind, text) in [
        (ReportKind::Done, "one"),
        (ReportKind::Question, "two"),
        (ReportKind::Blocked, "three"),
        (ReportKind::Info, "four"),
    ] {
        send(kind, MEMBER, text).expect("waits");
    }

    let refused = send(ReportKind::Done, MEMBER, "five");
    for (kind, text) in [
        (ReportKind::Info, "old info"),
        (ReportKind::Done, "done"),
        (ReportKind::Info, "new info"),
    ] {
        send(kind, 5, text).expect("waits");
    }

    assert_eq!(
        refused,
        Err(HierarchyApplicationError::Refused(
            "not delivered: 3 of your reports wait for agent-00000000; send it again after your turn, or \
             put the result into an info report"
                .to_owned()
        ))
    );
    *locked(&harness.targets.busy) = false;
    let typed_words = || {
        locked(&harness.recorder.typed)
            .iter()
            .map(|(_, line)| line.rsplit("] ").next().unwrap_or_default().to_owned())
            .collect::<Vec<_>>()
    };
    for _ in 0..harness.directives.waiting_count(id(LEAD)) {
        harness.directives.deliver_waiting();
        harness.clock.advance(SETTLE_AFTER_TYPING);
    }
    assert_eq!(
        typed_words(),
        ["one", "two", "three", "four", "new info", "done"]
    );
}

#[test]
fn a_no_room_refusal_takes_no_slot_of_the_reports_limit() {
    let extra_members = u128::try_from(REPORT_SHARE).expect("small share") + 1;
    let mut rows = company();
    rows.extend(
        (0..extra_members).map(|index| row(FIRST_EXTRA_MEMBER + index, Role::Member, Some(LEAD))),
    );
    let harness = harness_with(rows);
    *locked(&harness.targets.busy) = true;
    for index in 0..extra_members - 1 {
        harness
            .handler
            .handle(&report(FIRST_EXTRA_MEMBER + index, "done", false))
            .expect("room");
    }
    let last_member = FIRST_EXTRA_MEMBER + extra_members - 1;
    for _ in 0..=RateLimits::default().report {
        assert!(
            harness
                .handler
                .handle(&report(last_member, "late", false))
                .is_err()
        );
    }

    let for_person = harness.handler.handle(&report(last_member, "help", true));

    assert_eq!(for_person, Ok(ReportDelivery::NeedsYou(None)));
}

#[test]
fn a_waiting_report_of_a_moved_sender_is_withdrawn_untyped() {
    let harness = harness();
    *locked(&harness.targets.busy) = true;
    harness
        .handler
        .handle(&report(MEMBER, "status", false))
        .expect("waits");
    for row in locked(&harness.store.rows).iter_mut() {
        if row.agent_id == id(MEMBER) {
            row.parent_agent_id = Some(id(OTHER_LEAD));
        }
    }

    *locked(&harness.targets.busy) = false;
    harness.directives.deliver_waiting();

    assert!(locked(&harness.recorder.typed).is_empty());
    assert!(
        refusal_reasons(&harness.recorder)
            .iter()
            .any(|reason| reason
                .starts_with("withdrawn before typing: the sender is no longer below")),
        "{:?}",
        refusal_reasons(&harness.recorder)
    );
}

#[test]
fn a_report_to_a_stopped_parent_is_refused_in_both_records() {
    let harness = harness();
    *locked(&harness.targets.stopped) = Some(id(LEAD));

    let refused = harness.handler.handle(&report(MEMBER, "done", false));

    assert!(matches!(
        refused,
        Err(HierarchyApplicationError::Invalid(
            HierarchyError::NotRunning { .. }
        ))
    ));
    assert!(matches!(
        locked(&harness.recorder.entries).as_slice(),
        [Entry::Refused { sender, parent: Some(parent), .. }]
            if *sender == id(MEMBER) && *parent == id(LEAD)
    ));
}

#[test]
fn a_report_to_an_asleep_parent_is_refused_as_asleep_in_both_records() {
    let harness = harness();
    *locked(&harness.targets.stopped) = Some(id(LEAD));
    *locked(&harness.targets.asleep) = Some(id(LEAD));

    let refused = harness.handler.handle(&report(MEMBER, "done", false));

    assert!(matches!(
        refused,
        Err(HierarchyApplicationError::Invalid(
            HierarchyError::Asleep { .. }
        ))
    ));
    assert!(matches!(
        locked(&harness.recorder.entries).as_slice(),
        [Entry::Refused { sender, parent: Some(parent), .. }]
            if *sender == id(MEMBER) && *parent == id(LEAD)
    ));
    assert!(
        refusal_reasons(&harness.recorder)[0]
            .ends_with("the agent is not running, it is asleep: agent-00000000"),
        "{:?}",
        refusal_reasons(&harness.recorder)
    );
}

#[test]
fn a_report_to_an_asleep_parent_that_can_continue_waits_for_its_wake_and_types_nothing() {
    let harness = harness();
    *locked(&harness.targets.receiving) = Some(Receiving::Wakes {
        going_to_sleep: false,
    });

    let delivery = harness.handler.handle(&report(MEMBER, "status", false));

    assert_eq!(
        delivery,
        Ok(parent_got(DirectiveOutcome::WaitingForWake { position: 1 }))
    );
    assert!(locked(&harness.recorder.typed).is_empty());
    assert!(matches!(
        locked(&harness.recorder.entries).as_slice(),
        [Entry::Accepted { sender, receiver, .. }]
            if *sender == id(MEMBER) && *receiver == id(LEAD)
    ));
}

#[test]
fn a_report_to_an_asleep_parent_that_cannot_continue_is_refused_in_both_records() {
    let harness = harness();
    *locked(&harness.targets.receiving) = Some(Receiving::CannotContinue {
        reason: "the agent's command does not support continuing a session".to_owned(),
    });

    let refused = harness.handler.handle(&report(MEMBER, "status", false));

    assert!(matches!(
        refused,
        Err(HierarchyApplicationError::Invalid(
            HierarchyError::AsleepCannotContinue { .. }
        ))
    ));
    assert!(
        refusal_reasons(&harness.recorder)[0].ends_with(
            "the agent is asleep and its session cannot be continued: agent-00000000 (the agent's command does not support continuing a session)"
        ),
        "{:?}",
        refusal_reasons(&harness.recorder)
    );
    assert!(locked(&harness.recorder.typed).is_empty());
}

#[test]
fn a_waiting_report_of_a_parent_that_went_to_sleep_is_withdrawn_as_asleep() {
    let harness = harness();
    *locked(&harness.targets.busy) = true;
    harness
        .handler
        .handle(&report(MEMBER, "status", false))
        .expect("waits");

    *locked(&harness.targets.asleep) = Some(id(LEAD));
    *locked(&harness.targets.gone) = true;
    harness.directives.deliver_waiting();

    assert!(locked(&harness.recorder.typed).is_empty());
    assert!(
        refusal_reasons(&harness.recorder)
            .iter()
            .any(|reason| reason
                .starts_with("withdrawn before typing: the agent is not running, it is asleep")),
        "{:?}",
        refusal_reasons(&harness.recorder)
    );
}

#[test]
fn a_blank_or_long_report_is_refused_and_takes_no_limit_slot() {
    let harness = harness();
    let long = "x".repeat(hierarchy_domain::REPORT_MAX_CHARS + 1);

    let blank = harness.handler.handle(&report(CEO, "  ", false));
    let too_long = harness.handler.handle(&report(CEO, &long, false));

    assert!(matches!(
        blank,
        Err(HierarchyApplicationError::Invalid(
            HierarchyError::Empty { .. }
        ))
    ));
    assert!(matches!(
        too_long,
        Err(HierarchyApplicationError::Invalid(
            HierarchyError::TooLong { .. }
        ))
    ));
    for _ in 0..RateLimits::default().report {
        assert_eq!(
            harness.handler.handle(&report(CEO, "ok", false)),
            Ok(ReportDelivery::NeedsYou(None))
        );
    }
}

#[test]
fn the_report_past_the_limit_is_refused_with_the_limit_name() {
    let harness = harness();
    for _ in 0..RateLimits::default().report {
        harness
            .handler
            .handle(&report_of(ReportKind::Info, MEMBER, "step"))
            .expect("within the limit");
    }

    let refused = harness.handler.handle(&report(MEMBER, "one more", true));

    let Err(HierarchyApplicationError::Refused(reason)) = refused else {
        panic!("expected a limit refusal, got {refused:?}");
    };
    assert!(reason.contains("reports sent by one agent"), "{reason}");
}

#[test]
fn an_office_hold_refuses_a_report_to_the_person_and_to_a_parent() {
    let harness = harness();
    harness
        .holds
        .set_hold(HoldScope::Office)
        .expect("office hold");

    let to_person = harness.handler.handle(&report(CEO, "status", false));
    let to_parent = harness.handler.handle(&report(MEMBER, "status", false));

    assert!(matches!(
        to_person,
        Err(HierarchyApplicationError::Refused(_))
    ));
    assert!(matches!(
        to_parent,
        Err(HierarchyApplicationError::Refused(_))
    ));
    assert!(locked(&harness.recorder.delivered).is_empty());
    assert!(locked(&harness.recorder.typed).is_empty());
}

#[test]
fn a_hold_on_the_parent_refuses_its_childs_report() {
    let harness = harness();
    harness
        .holds
        .set_hold(HoldScope::Agent(id(LEAD)))
        .expect("lead hold");

    let refused = harness.handler.handle(&report(MEMBER, "a key?", true));

    assert!(matches!(
        refused,
        Err(HierarchyApplicationError::Refused(_))
    ));
}

#[test]
fn a_report_that_does_not_show_at_the_input_line_is_recorded_as_unsubmitted() {
    let harness = harness();
    *locked(&harness.recorder.hides_text) = true;

    let delivery = harness.handler.handle(&report(MEMBER, "done", false));

    assert_eq!(delivery, Ok(parent_got(DirectiveOutcome::Unsubmitted)));
    let entries = locked(&harness.recorder.entries).clone();
    assert!(entries.contains(&Entry::Accepted {
        sender: id(MEMBER),
        receiver: id(LEAD),
        text: "question: done".to_owned(),
    }));
    assert!(entries.contains(&Entry::Refused {
        sender: id(MEMBER),
        parent: Some(id(LEAD)),
        reason: UNSUBMITTED.to_owned(),
    }));
}

#[test]
fn a_refused_report_is_journaled_in_visible_form() {
    let harness = harness();
    *locked(&harness.targets.stopped) = Some(id(LEAD));

    let refused = harness
        .handler
        .handle(&report(MEMBER, "\u{202e}evil \u{1b}[2J", false));

    assert!(refused.is_err());
    assert_eq!(
        *locked(&harness.recorder.refused_texts),
        vec!["\\u202Eevil ␛[2J".to_owned()]
    );
}

fn report_with_document(sender: u128, for_person: bool) -> Report {
    Report {
        choices: vec!["Keep".to_owned(), "Remove".to_owned()],
        document: Some("plan.md".to_owned()),
        ..report(sender, "keep?", for_person)
    }
}

#[test]
fn a_report_for_the_person_tells_the_kept_document_and_records_it_first() {
    let harness = harness();

    let delivery = harness
        .handler
        .handle(&report_with_document(MEMBER, true))
        .expect("accepted");

    let ReportDelivery::NeedsYou(Some(document)) = delivery else {
        panic!("no document: {delivery:?}");
    };
    assert_eq!(document.name, "plan.md");
    assert_eq!(
        *locked(&harness.recorder.entries),
        vec![Entry::Accepted {
            sender: id(MEMBER),
            receiver: id(MEMBER),
            text: "[document plan.md, 3 bytes, abc] [2 choices] question: keep? \
                   | choices: Keep; Remove"
                .to_owned(),
        }]
    );
}

#[test]
fn a_document_or_a_choice_for_a_parent_is_refused_before_the_person_hears() {
    let harness = harness();
    let only_choices = Report {
        document: None,
        ..report_with_document(MEMBER, false)
    };

    for refused in [report_with_document(MEMBER, false), only_choices] {
        assert_eq!(
            harness.handler.handle(&refused),
            Err(HierarchyApplicationError::Refused(
                FOR_PERSON_ONLY.to_owned()
            ))
        );
    }

    assert!(locked(&harness.recorder.typed).is_empty());
    assert_eq!(refusal_reasons(&harness.recorder), [FOR_PERSON_ONLY; 2]);
}

#[test]
fn the_done_report_of_a_temp_takes_no_document_and_an_info_report_does() {
    let harness = harness();
    *locked(&harness.targets.temp) = Some(id(MEMBER));
    let with_kind = |kind| Report {
        kind,
        ..report_with_document(MEMBER, true)
    };

    assert_eq!(
        harness.handler.handle(&with_kind(ReportKind::Done)),
        Err(HierarchyApplicationError::Refused(
            NOT_WITH_THE_END.to_owned()
        ))
    );
    assert!(harness.handler.handle(&with_kind(ReportKind::Info)).is_ok());
}

#[test]
fn a_refused_document_uses_no_slot_and_is_recorded() {
    let harness = harness();
    *locked(&harness.recorder.refuses_document) = Some("the document is empty".to_owned());
    for _ in 0..20 {
        assert_eq!(
            harness.handler.handle(&report_with_document(MEMBER, true)),
            Err(HierarchyApplicationError::Refused(
                "the document is empty".to_owned()
            ))
        );
    }
    *locked(&harness.recorder.refuses_document) = None;

    assert!(
        harness
            .handler
            .handle(&report_with_document(MEMBER, true))
            .is_ok()
    );
    assert_eq!(refusal_reasons(&harness.recorder).len(), 20);
}
