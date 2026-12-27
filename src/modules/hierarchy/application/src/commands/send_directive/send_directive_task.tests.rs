// SPDX-License-Identifier: AGPL-3.0-or-later

//! Task directives (0052/FR-001, PB-1, PB-5): acceptance, refusals, and the
//! end of their deliveries.

use super::*;
use crate::commands::send_directive::TaskRequest;
use std::collections::VecDeque;

use crate::common::ports::{
    OpenRequest, OpenedTaskSession, Opening, Receiving, RegisteredTask, TaskRegistry,
    TaskSessionOpener, WaitCause,
};

/// Tasks in memory, numbered `T-<n>` as the store numbers them, and every
/// delivery with how it ended.
#[derive(Default)]
pub(super) struct RecordingRegistry {
    tasks: Mutex<Vec<RegisteredTask>>,
    deliveries: Mutex<Vec<(String, AgentId, AgentId)>>,
    submitted: Mutex<Vec<String>>,
    pub(super) withdrawn: Mutex<Vec<String>>,
    pub(super) cut_off: Mutex<Vec<String>>,
}

impl RecordingRegistry {
    pub(super) fn task_ids(&self) -> Vec<String> {
        locked(&self.tasks)
            .iter()
            .map(|task| task.task_id.clone())
            .collect()
    }

    fn delivery_count(&self) -> usize {
        locked(&self.deliveries).len()
    }
}

impl TaskRegistry for RecordingRegistry {
    fn find(&self, task_id: &str) -> Result<Option<RegisteredTask>, String> {
        Ok(locked(&self.tasks)
            .iter()
            .find(|task| task.task_id.eq_ignore_ascii_case(task_id))
            .cloned())
    }

    fn register(&self, task_id: &str, name: &str) -> Result<RegisteredTask, String> {
        if let Some(task) = self.find(task_id)? {
            return Ok(task);
        }
        let task = RegisteredTask {
            task_id: task_id.to_owned(),
            name: name.to_owned(),
        };
        locked(&self.tasks).push(task.clone());
        Ok(task)
    }

    fn register_numbered(&self, name: &str) -> Result<RegisteredTask, String> {
        let next = locked(&self.tasks).len() + 1;
        self.register(&format!("T-{next}"), name)
    }

    fn accepted(&self, task_id: &str, sender: AgentId, target: AgentId) -> Result<String, String> {
        let mut deliveries = locked(&self.deliveries);
        let delivery_id = format!("delivery-{}", deliveries.len() + 1);
        deliveries.push((task_id.to_owned(), sender, target));
        Ok(delivery_id)
    }

    fn submitted(&self, delivery_id: &str) {
        locked(&self.submitted).push(delivery_id.to_owned());
    }

    fn withdrawn(&self, delivery_id: &str) {
        locked(&self.withdrawn).push(delivery_id.to_owned());
    }

    fn cut_off(&self, delivery_id: &str) {
        locked(&self.cut_off).push(delivery_id.to_owned());
    }

    fn is_open(&self, delivery_id: &str) -> Result<bool, String> {
        let ended = [&self.submitted, &self.withdrawn, &self.cut_off]
            .into_iter()
            .any(|ends| locked(ends).iter().any(|id| id == delivery_id));
        Ok(!ended)
    }
}

pub(super) fn with_registry(mut harness: Harness) -> (Harness, Arc<RecordingRegistry>) {
    let registry = Arc::new(RecordingRegistry::default());
    harness.handler = harness.handler.with_task_registry(registry.clone());
    (harness, registry)
}

pub(super) fn named(name: &str) -> TaskRequest {
    TaskRequest {
        name: Some(name.to_owned()),
        task_id: None,
    }
}

fn by_id(task_id: &str) -> TaskRequest {
    TaskRequest {
        name: None,
        task_id: Some(task_id.to_owned()),
    }
}

fn by_id_and_name(task_id: &str, name: &str) -> TaskRequest {
    TaskRequest {
        name: Some(name.to_owned()),
        task_id: Some(task_id.to_owned()),
    }
}

pub(super) fn send_task(
    harness: &Harness,
    family: &Family,
    request: &TaskRequest,
) -> Result<TaskDirectiveAnswer, HierarchyApplicationError> {
    harness
        .handler
        .handle_task(family.lead, family.member, "fix the login form", request)
}

#[test]
fn a_name_alone_gets_t_1_then_t_2_and_the_task_waits() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));

    let first = send_task(&harness, &family, &named("fix login")).expect("first");
    let second = send_task(&harness, &family, &named("add search")).expect("second");

    assert_eq!(first.task_id, "T-1");
    assert_eq!(second.task_id, "T-2");
    // A task session opens before the task, so it never types at once.
    assert_eq!(first.outcome, DirectiveOutcome::Waiting { position: 1 });
    assert_eq!(second.outcome, DirectiveOutcome::Waiting { position: 2 });
    assert!(harness.writer.lines().is_empty());
    assert_eq!(registry.delivery_count(), 2);
    let attempts = harness.journal.attempts();
    assert_eq!(attempts.len(), 2);
    assert!(attempts.iter().all(|attempt| attempt.failure.is_none()));
}

#[test]
fn an_id_alone_for_a_stored_task_answers_the_stored_id() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    let request = TaskRequest {
        name: Some("fix login".to_owned()),
        task_id: Some("issue-318".to_owned()),
    };
    send_task(&harness, &family, &request).expect("new task");

    let again = send_task(&harness, &family, &by_id("ISSUE-318")).expect("same task");

    assert_eq!(again.task_id, "issue-318");
    assert_eq!(registry.task_ids(), ["issue-318"]);
}

#[test]
fn an_unknown_id_alone_is_refused_recorded_and_nothing_is_kept() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));

    let refusal = send_task(&harness, &family, &by_id("T-9")).expect_err("unknown");

    let reason = "no task has the id T-9: a new task needs a task name";
    assert_eq!(refusal.to_string(), format!("invalid: {reason}"));
    assert_eq!(harness.failures(), [format!("invalid: {reason}")]);
    assert_eq!(registry.task_ids(), Vec::<String>::new());
    assert_eq!(registry.delivery_count(), 0);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn each_invalid_task_field_is_refused_recorded_and_nothing_is_typed() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    let invalid = [
        named(""),
        named(&"x".repeat(81)),
        named("fix\nlogin"),
        named("fix\u{200B}login"),
        named("fix "),
        TaskRequest {
            name: Some("fix".to_owned()),
            task_id: Some("T/1".to_owned()),
        },
    ];

    for request in &invalid {
        let refusal = send_task(&harness, &family, request).expect_err("invalid");
        assert!(
            matches!(refusal, HierarchyApplicationError::Invalid(_)),
            "{refusal:?}"
        );
    }

    assert_eq!(harness.failures().len(), invalid.len());
    assert!(harness.writer.lines().is_empty());
    assert_eq!(registry.task_ids(), Vec::<String>::new());
}

#[test]
fn a_member_sender_is_refused_as_for_a_plain_directive() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));

    let refusal = harness
        .handler
        .handle_task(family.member, family.lead, "do it", &named("fix login"))
        .expect_err("not a descendant");

    assert!(matches!(
        refusal,
        HierarchyApplicationError::Invalid(HierarchyError::NotADescendant { .. })
    ));
    assert_eq!(registry.task_ids(), Vec::<String>::new());
}

#[test]
fn a_task_directive_counts_once_toward_the_queue_cap() {
    let family = family();
    let (harness, _registry) = with_registry(ready_harness(&family));
    harness.set_readiness(Readiness::Busy);
    for number in 1..QUEUE_LIMIT {
        send(&harness, &family, &format!("plain {number}"));
    }

    let task = send_task(&harness, &family, &named("fix login")).expect("last place");
    let refusal = send_task(&harness, &family, &named("add search")).expect_err("full");

    assert_eq!(
        task.outcome,
        DirectiveOutcome::Waiting {
            position: QUEUE_LIMIT
        }
    );
    assert_eq!(
        refusal,
        HierarchyApplicationError::Refused(format!(
            "the queue of Member is full: {QUEUE_LIMIT} directives wait"
        ))
    );
}

#[test]
fn a_plain_directive_keeps_its_answer_and_queue_entry() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));

    assert_eq!(
        send(&harness, &family, "please deploy"),
        DirectiveOutcome::Submitted
    );
    assert_eq!(harness.texts_written(), ["please deploy"]);
    assert_eq!(registry.task_ids(), Vec::<String>::new());
    assert_eq!(registry.delivery_count(), 0);
}

#[test]
fn a_host_without_tasks_refuses_a_task_directive_and_records_it() {
    let family = family();
    let harness = ready_harness(&family);

    let refusal = send_task(&harness, &family, &named("fix login")).expect_err("no tasks");

    assert_eq!(
        refusal,
        HierarchyApplicationError::Refused("this office keeps no tasks".to_owned())
    );
    assert_eq!(harness.failures(), ["this office keeps no tasks"]);
}

#[test]
fn a_server_stop_keeps_a_waiting_task_directive_and_its_delivery_open() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");

    harness.handler.stop_for_server_end(Duration::ZERO);

    assert!(locked(&registry.withdrawn).is_empty());
    assert!(locked(&registry.submitted).is_empty());
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}

const ARCHIVE_REASON: &str = "the agent was archived";

#[test]
fn an_archive_of_the_target_withdraws_a_waiting_task_directive_and_ends_its_delivery() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");

    harness.handler.withdraw_for(&[family.member]);

    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert!(locked(&registry.submitted).is_empty());
    assert_eq!(harness.failures(), withdrawn_failures(ARCHIVE_REASON));
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn an_archive_of_the_sender_withdraws_a_waiting_task_directive_and_ends_its_delivery() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");

    harness.handler.withdraw_for(&[family.lead]);

    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert_eq!(harness.failures(), withdrawn_failures(ARCHIVE_REASON));
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn an_archive_of_an_unrelated_agent_leaves_a_waiting_task_directive_and_its_delivery() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");

    harness.handler.withdraw_for(&[family.other_lead]);

    assert!(locked(&registry.withdrawn).is_empty());
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}

#[test]
fn a_typed_task_directive_ends_its_delivery_submitted() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    send_task(&harness, &family, &named("fix login")).expect("queued");

    harness.deliver_all();

    assert_eq!(harness.texts_written(), ["fix the login form"]);
    assert_eq!(*locked(&registry.submitted), ["delivery-1"]);
    assert!(locked(&registry.withdrawn).is_empty());
}

/// What the open step was asked, kept as owned values.
#[derive(Debug, Clone, PartialEq, Eq)]
struct OpenCall {
    delivery_id: String,
    task_id: String,
    task_name: String,
    sender: AgentId,
    target: AgentId,
    retry_after: Option<String>,
}

/// One call of the submit-step hook: target, opened session, task text.
pub(super) type SubmittedCall = (AgentId, OpenedTaskSession, String);

/// Answers the scripted openings in order, then refuses; keeps every call.
pub(super) struct ScriptedOpener {
    openings: Mutex<VecDeque<Opening>>,
    holding: Mutex<Result<bool, String>>,
    opens: Mutex<Vec<OpenCall>>,
    before_submit: Mutex<Vec<OpenedTaskSession>>,
    submitted: Mutex<Vec<SubmittedCall>>,
    abandoned: Mutex<Vec<OpenedTaskSession>>,
    /// Runs once, after the checks of the round and before the open.
    before_open: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// The next submit panics before its text is typed.
    submit_breaks: Mutex<bool>,
}

impl ScriptedOpener {
    fn new(openings: Vec<Opening>) -> Arc<Self> {
        Arc::new(Self {
            openings: Mutex::new(openings.into()),
            holding: Mutex::new(Ok(true)),
            opens: Mutex::new(Vec::new()),
            before_submit: Mutex::new(Vec::new()),
            submitted: Mutex::new(Vec::new()),
            abandoned: Mutex::new(Vec::new()),
            before_open: Mutex::default(),
            submit_breaks: Mutex::default(),
        })
    }

    fn abandoned(&self) -> Vec<OpenedTaskSession> {
        locked(&self.abandoned).clone()
    }

    fn announced_submits(&self) -> Vec<OpenedTaskSession> {
        locked(&self.before_submit).clone()
    }

    fn opens(&self) -> Vec<OpenCall> {
        locked(&self.opens).clone()
    }

    pub(super) fn submitted(&self) -> Vec<SubmittedCall> {
        locked(&self.submitted).clone()
    }

    fn set_holding(&self, holding: Result<bool, String>) {
        *locked(&self.holding) = holding;
    }
}

impl TaskSessionOpener for ScriptedOpener {
    fn open(&self, request: &OpenRequest<'_>, may_still_open: &dyn Fn() -> bool) -> Opening {
        let before_open = locked(&self.before_open).take();
        if let Some(before_open) = before_open {
            before_open();
        }
        if !may_still_open() {
            return Opening::NotNow;
        }
        locked(&self.opens).push(OpenCall {
            delivery_id: request.delivery_id.to_owned(),
            task_id: request.task_id.to_owned(),
            task_name: request.task_name.to_owned(),
            sender: request.sender,
            target: request.target,
            retry_after: request.retry_after.map(str::to_owned),
        });
        locked(&self.openings)
            .pop_front()
            .unwrap_or_else(|| Opening::Refused("no opening scripted".to_owned()))
    }

    fn holds(&self, _target: AgentId, _opened: &OpenedTaskSession) -> Result<bool, String> {
        locked(&self.holding).clone()
    }

    fn before_submit(&self, _target: AgentId, opened: &OpenedTaskSession) {
        locked(&self.before_submit).push(opened.clone());
        assert!(
            !std::mem::take(&mut *locked(&self.submit_breaks)),
            "the submit broke"
        );
    }

    fn submitted(&self, target: AgentId, opened: &OpenedTaskSession, task_text: &str) {
        locked(&self.submitted).push((target, opened.clone(), task_text.to_owned()));
    }

    fn abandoned(&self, _target: AgentId, opened: &OpenedTaskSession) {
        locked(&self.abandoned).push(opened.clone());
    }
}

const TASK_TEXT: &str = "fix the login form";
const STARTUP_INPUT: &str = "startup prompt\n\n";

pub(super) fn opened_session(family: &Family, input_before_task: &str) -> OpenedTaskSession {
    OpenedTaskSession {
        task_session_id: "session-1".to_owned(),
        sender: family.lead,
        run_id: "run-1".to_owned(),
        input_before_task: input_before_task.to_owned(),
    }
}

pub(super) fn with_opener(
    harness: Harness,
    openings: Vec<Opening>,
) -> (Harness, Arc<RecordingRegistry>, Arc<ScriptedOpener>) {
    let (mut harness, registry) = with_registry(harness);
    let opener = ScriptedOpener::new(openings);
    harness.handler = harness.handler.with_task_opener(opener.clone());
    (harness, registry, opener)
}

/// One delivery round, a settle gap after the last one.
pub(super) fn round(harness: &Harness) {
    harness.clock.advance(SETTLE_AFTER_TYPING);
    harness.handler.deliver_waiting();
}

/// The withdrawal entry of the first task, `T-1`, named in both records.
fn withdrawn_failures(reason: &str) -> Vec<String> {
    vec![format!("task T-1: withdrawn before typing: {reason}")]
}

#[test]
fn the_first_round_of_a_task_directive_opens_its_session_and_types_nothing() {
    let family = family();
    let session = opened_session(&family, "");
    let (harness, _registry, opener) =
        with_opener(ready_harness(&family), vec![Opening::Opened(session)]);
    send_task(&harness, &family, &by_id_and_name("issue-318", "fix login")).expect("queued");

    round(&harness);

    assert_eq!(
        opener.opens(),
        [OpenCall {
            delivery_id: "delivery-1".to_owned(),
            task_id: "issue-318".to_owned(),
            task_name: "fix login".to_owned(),
            sender: family.lead,
            target: family.member,
            retry_after: None,
        }]
    );
    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}

#[test]
fn the_next_round_types_the_input_before_the_task_and_the_task_as_one_input() {
    let family = family();
    let session = opened_session(&family, STARTUP_INPUT);
    let (harness, registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(session.clone())],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");

    round(&harness);
    round(&harness);

    assert_eq!(
        harness.texts_written(),
        [format!("{STARTUP_INPUT}{TASK_TEXT}")]
    );
    assert_eq!(opener.opens().len(), 1);
    assert_eq!(opener.announced_submits(), std::slice::from_ref(&session));
    assert_eq!(
        opener.submitted(),
        [(family.member, session, TASK_TEXT.to_owned())]
    );
    assert_eq!(*locked(&registry.submitted), ["delivery-1"]);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn the_receipt_and_records_of_a_task_directive_carry_the_task_text_only() {
    let family = family();
    let session = opened_session(&family, STARTUP_INPUT);
    let (harness, _registry, _opener) =
        with_opener(ready_harness(&family), vec![Opening::Opened(session)]);
    send_task(&harness, &family, &named("fix login")).expect("queued");

    round(&harness);
    round(&harness);

    let received: Vec<String> = harness
        .receipt
        .received()
        .into_iter()
        .map(|receipt| receipt.text)
        .collect();
    assert_eq!(received, [TASK_TEXT]);
    let recorded: Vec<String> = harness
        .journal
        .attempts()
        .into_iter()
        .map(|attempt| attempt.text)
        .collect();
    assert_eq!(recorded, [TASK_TEXT]);
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn a_run_that_changed_between_the_steps_withdraws_the_task_directive_untyped() {
    let family = family();
    let session = opened_session(&family, STARTUP_INPUT);
    let (harness, registry, opener) =
        with_opener(ready_harness(&family), vec![Opening::Opened(session)]);
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);

    opener.set_holding(Ok(false));
    round(&harness);

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(
        harness.failures(),
        withdrawn_failures("another session started in the target before the task was submitted")
    );
    assert_eq!(opener.submitted(), Vec::<SubmittedCall>::new());
    assert_eq!(opener.announced_submits(), Vec::<OpenedTaskSession>::new());
    assert_eq!(opener.abandoned(), [opened_session(&family, STARTUP_INPUT)]);
    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn a_run_check_that_fails_withdraws_the_task_directive_with_its_reason() {
    let family = family();
    let session = opened_session(&family, STARTUP_INPUT);
    let (harness, _registry, opener) =
        with_opener(ready_harness(&family), vec![Opening::Opened(session)]);
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);

    opener.set_holding(Err("the target's run could not be read: disk".to_owned()));
    round(&harness);

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(
        harness.failures(),
        withdrawn_failures("the target's run could not be read: disk")
    );
    assert_eq!(opener.abandoned(), [opened_session(&family, STARTUP_INPUT)]);
}

#[test]
fn an_open_task_directive_withdrawn_while_its_target_is_gone_drops_its_waits() {
    let family = family();
    let session = opened_session(&family, "");
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(session.clone())],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);

    harness.set_readiness(Readiness::Gone);
    round(&harness);

    assert_eq!(opener.abandoned(), [session]);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn an_archive_of_the_target_drops_the_session_that_an_open_task_directive_holds() {
    let family = family();
    let session = opened_session(&family, "");
    let (harness, registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(session.clone())],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);

    harness.handler.withdraw_for(&[family.member]);

    assert_eq!(opener.abandoned(), [session]);
    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert_eq!(harness.failures(), withdrawn_failures(ARCHIVE_REASON));
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn a_first_failed_start_makes_the_next_round_open_again_after_that_reason() {
    let family = family();
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![
            Opening::StartFailed("x".to_owned()),
            Opening::Opened(opened_session(&family, "")),
        ],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");

    round(&harness);
    round(&harness);

    let retries: Vec<Option<String>> = opener
        .opens()
        .into_iter()
        .map(|call| call.retry_after)
        .collect();
    assert_eq!(retries, [None, Some("x".to_owned())]);
    assert_eq!(harness.failures(), Vec::<String>::new());
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}

#[test]
fn the_one_more_run_starts_even_when_the_failed_start_left_the_target_stopped() {
    let family = family();
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![
            Opening::StartFailed("x".to_owned()),
            Opening::Opened(opened_session(&family, "")),
        ],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");

    round(&harness);
    harness.set_readiness(Readiness::Gone);
    round(&harness);

    let retries: Vec<Option<String>> = opener
        .opens()
        .into_iter()
        .map(|call| call.retry_after)
        .collect();
    assert_eq!(retries, [None, Some("x".to_owned())]);
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn the_one_more_run_waits_while_a_run_that_a_person_started_is_busy() {
    let family = family();
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![
            Opening::StartFailed("x".to_owned()),
            Opening::Opened(opened_session(&family, "")),
        ],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");

    round(&harness);
    harness.set_readiness(Readiness::Busy);
    round(&harness);
    let opens_while_busy = opener.opens().len();
    harness.set_readiness(Readiness::Ready);
    round(&harness);

    assert_eq!(opens_while_busy, 1);
    assert_eq!(opener.opens().len(), 2);
}

#[test]
fn a_second_failed_start_withdraws_the_task_directive_with_its_reason() {
    let family = family();
    let (harness, registry, opener) = with_opener(
        ready_harness(&family),
        vec![
            Opening::StartFailed("x".to_owned()),
            Opening::StartFailed("z".to_owned()),
        ],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");

    round(&harness);
    round(&harness);
    round(&harness);

    assert_eq!(opener.opens().len(), 2);
    assert_eq!(harness.failures(), withdrawn_failures("z"));
    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn a_refused_opening_withdraws_the_task_directive_with_its_reason() {
    let family = family();
    let (harness, registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Refused("y".to_owned())],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");

    round(&harness);

    assert_eq!(opener.opens().len(), 1);
    assert_eq!(harness.failures(), withdrawn_failures("y"));
    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert_eq!(harness.texts_written(), Vec::<String>::new());
}

#[test]
fn a_plain_directive_behind_a_task_directive_is_typed_only_after_the_task_submit() {
    let family = family();
    let session = opened_session(&family, STARTUP_INPUT);
    let (harness, _registry, _opener) =
        with_opener(ready_harness(&family), vec![Opening::Opened(session)]);
    send_task(&harness, &family, &named("fix login")).expect("queued");
    assert_eq!(
        send(&harness, &family, "plain"),
        DirectiveOutcome::Waiting { position: 2 }
    );

    round(&harness);
    assert_eq!(harness.texts_written(), Vec::<String>::new());
    round(&harness);
    assert_eq!(
        harness.texts_written(),
        [format!("{STARTUP_INPUT}{TASK_TEXT}")]
    );
    round(&harness);

    assert_eq!(
        harness.texts_written(),
        [format!("{STARTUP_INPUT}{TASK_TEXT}"), "plain".to_owned()]
    );
    assert!(
        harness
            .writer
            .lines()
            .iter()
            .all(|line| line.agent_id == family.member)
    );
}

/// Ready for everyone; remembers which readiness question each head asked.
#[derive(Default)]
struct AskedTargets {
    asked: Mutex<Vec<&'static str>>,
}

impl DirectiveTarget for AskedTargets {
    fn is_running(&self, _agent_id: AgentId) -> Result<bool, String> {
        Ok(true)
    }

    fn is_asleep(&self, _agent_id: AgentId) -> bool {
        false
    }

    fn receiving(&self, _agent_id: AgentId) -> Result<Receiving, String> {
        Ok(Receiving::Runs)
    }

    fn name_of(&self, _agent_id: AgentId) -> Option<String> {
        Some("Member".to_owned())
    }

    fn wait_cause(&self, _agent_id: AgentId, for_task: bool) -> Result<WaitCause, String> {
        locked(&self.asked).push(if for_task { "task" } else { "plain" });
        Ok(WaitCause::Ready)
    }
}

#[test]
fn a_task_head_asks_readiness_for_task_and_a_plain_head_asks_readiness() {
    let family = family();
    let mut harness = ready_harness(&family);
    let targets = Arc::new(AskedTargets::default());
    harness.handler = SendDirectiveHandler::new(DirectivePorts {
        store: harness.store.clone(),
        targets: targets.clone(),
        writer: harness.writer.clone(),
        journal: harness.journal.clone(),
        receipt: harness.receipt.clone(),
        clock: harness.clock.clone(),
        kept_store: harness.kept_store.clone(),
        kept_alerts: harness.kept_alerts.clone(),
        briefing_texts: None,
    })
    .with_task_registry(Arc::new(RecordingRegistry::default()))
    .with_task_opener(ScriptedOpener::new(vec![Opening::Opened(opened_session(
        &family, "",
    ))]));
    send_task(&harness, &family, &named("fix login")).expect("queued");
    send(&harness, &family, "plain");

    round(&harness);
    round(&harness);
    round(&harness);

    // The round asks, the open asks once more, and then the submit round asks.
    assert_eq!(*locked(&targets.asked), ["task", "task", "task", "plain"]);
}

#[test]
fn a_stop_during_the_open_step_starts_no_submit_clears_typing_begun_and_keeps_the_entry() {
    let family = family();
    let open_session = opened_session(&family, "");
    let (harness, registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(open_session.clone())],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);
    let kept = harness.handler.queue.entries(family.member);
    assert!(kept[0].typing_begun);
    assert_eq!(locked(&harness.handler.task_steps).len(), 1);

    harness.handler.stop_for_server_end(Duration::ZERO);
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(locked(&harness.handler.task_steps).len(), 0);
    assert_eq!(opener.abandoned(), [open_session]);
    let emptied = opener.announced_submits();
    assert!(emptied.is_empty(), "{emptied:?}");
    assert!(harness.writer.lines().is_empty());
    assert!(locked(&registry.withdrawn).is_empty());
    let entries = harness.handler.queue.entries(family.member);
    assert_eq!(entries.len(), 1);
    assert!(!entries[0].typing_begun);
    assert!(
        harness
            .kept_store
            .calls()
            .contains(&KeptCall::MarkTyping(entries[0].entry_id, false))
    );
}

#[test]
fn a_task_directive_opens_nothing_while_another_session_opens() {
    let family = family();
    let (harness, _registry, opener) = with_opener(ready_harness(&family), Vec::new());
    send_task(&harness, &family, &named("fix login")).expect("queued");
    harness.set_readiness(Readiness::Ready);
    let handler = &harness.handler;

    let other_opening = locked(&handler.task_opening);
    handler.deliver_next(family.member);

    assert_eq!(opener.opens().len(), 0);
    assert!(handler.wait_until_idle(Duration::ZERO));
    let entries = handler.queue.entries(family.member);
    assert_eq!(entries.len(), 1);
    assert!(!entries[0].typing_begun);

    drop(other_opening);
    handler.deliver_next(family.member);
    assert_eq!(opener.opens().len(), 1);
}

/// A person writes to the target while the session of another target opens.
#[test]
fn a_target_that_turns_busy_during_another_opening_keeps_its_run() {
    let family = family();
    let (harness, _registry, opener) = with_opener(ready_harness(&family), Vec::new());
    send_task(&harness, &family, &named("fix login")).expect("queued");
    harness.set_readiness(Readiness::Ready);
    let handler = &harness.handler;

    let other_opening = locked(&handler.task_opening);
    std::thread::scope(|rounds| {
        let round = rounds.spawn(|| handler.deliver_next(family.member));
        // Time to pass the checks, for a round that would wait after them.
        let checked_by = std::time::Instant::now() + Duration::from_millis(200);
        while !round.is_finished() && std::time::Instant::now() < checked_by {
            std::thread::sleep(Duration::from_millis(1));
        }
        harness.set_readiness(Readiness::Busy);
        drop(other_opening);
    });
    handler.deliver_next(family.member);
    assert_eq!(opener.opens().len(), 0);

    harness.set_readiness(Readiness::Ready);
    handler.deliver_next(family.member);
    assert_eq!(opener.opens().len(), 1);
}

/// A person writes to the target while the office checks its CLI.
#[test]
fn a_target_that_turns_busy_right_before_the_open_keeps_its_run() {
    let family = family();
    let session = opened_session(&family, "");
    let (harness, _registry, opener) =
        with_opener(ready_harness(&family), vec![Opening::Opened(session)]);
    send_task(&harness, &family, &named("fix login")).expect("queued");
    let targets = harness.targets.clone();
    *locked(&opener.before_open) = Some(Box::new(move || {
        *locked(&targets.readiness) = Readiness::Busy;
    }));

    round(&harness);

    assert_eq!(opener.opens().len(), 0);
    let entries = harness.handler.queue.entries(family.member);
    assert_eq!(entries.len(), 1);
    assert!(!entries[0].typing_begun);

    harness.set_readiness(Readiness::Ready);
    round(&harness);
    assert_eq!(opener.opens().len(), 1);
}

#[test]
fn a_target_that_leaves_the_sender_right_before_the_open_keeps_its_run() {
    let family = family();
    let (harness, _registry, opener) = with_opener(ready_harness(&family), Vec::new());
    send_task(&harness, &family, &named("fix login")).expect("queued");
    let store = harness.store.clone();
    *locked(&opener.before_open) = Some(Box::new(move || locked(&store.rows).clear()));

    round(&harness);
    assert_eq!(opener.opens().len(), 0);
    assert_eq!(harness.handler.waiting_count(family.member), 1);

    round(&harness);
    assert_eq!(opener.opens().len(), 0);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

fn broken_round(harness: &Harness) {
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let round = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        harness.handler.deliver_waiting();
    }));
    assert!(round.is_err());
}

#[test]
fn an_open_that_panics_withdraws_its_task_and_the_next_text_goes_on() {
    let family = family();
    let (harness, registry, opener) = with_opener(ready_harness(&family), Vec::new());
    send_task(&harness, &family, &named("fix login")).expect("queued");
    harness
        .handler
        .handle(family.lead, family.member, "ship it")
        .expect("queued");
    *locked(&opener.before_open) = Some(Box::new(|| panic!("the open broke")));

    broken_round(&harness);

    assert!(harness.handler.wait_until_idle(Duration::ZERO));
    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    round(&harness);
    assert_eq!(harness.texts_written(), ["ship it"]);
}

#[test]
fn a_typing_that_panics_ends_with_a_record_and_the_next_text_goes_on() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    for text in ["ship it", "test it"] {
        harness
            .handler
            .handle(family.lead, family.member, text)
            .expect("queued");
    }
    harness.set_readiness(Readiness::Ready);
    *locked(&harness.writer.breaks) = true;

    round(&harness);

    assert!(harness.handler.wait_until_idle(Duration::ZERO));
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert!(
        harness
            .journal
            .attempts()
            .iter()
            .filter_map(|attempt| attempt.failure.as_deref())
            .any(|failure| failure.contains("internal error")),
    );
    round(&harness);
    assert_eq!(harness.texts_written(), ["test it"]);
}

#[test]
fn a_task_that_breaks_at_its_submit_abandons_the_session_that_it_opened() {
    let family = family();
    for breaks_before_the_typing in [true, false] {
        let session = opened_session(&family, "");
        let (harness, registry, opener) = with_opener(
            ready_harness(&family),
            vec![Opening::Opened(session.clone())],
        );
        send_task(&harness, &family, &named("fix login")).expect("queued");
        round(&harness);
        if breaks_before_the_typing {
            *locked(&opener.submit_breaks) = true;
            broken_round(&harness);
        } else {
            *locked(&harness.writer.breaks) = true;
            round(&harness);
        }

        assert_eq!(*locked(&opener.abandoned), [session]);
        assert_eq!(locked(&opener.submitted).len(), 0);
        assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
        assert!(harness.handler.wait_until_idle(Duration::ZERO));
    }
}

#[test]
fn a_text_that_breaks_on_its_way_to_a_free_agent_leaves_nothing_taken() {
    let family = family();
    let harness = ready_harness(&family);
    let send = |text| harness.handler.handle(family.lead, family.member, text);

    *locked(&harness.writer.breaks) = true;
    assert!(matches!(
        send("ship it"),
        Err(HierarchyApplicationError::Conflict(reason)) if reason.contains("internal error")
    ));
    assert!(harness.handler.wait_until_idle(Duration::ZERO));

    harness.clock.advance(SETTLE_AFTER_TYPING);
    *locked(&harness.writer.line_breaks) = true;
    assert_eq!(
        send("test it").expect("queued"),
        DirectiveOutcome::Waiting { position: 1 }
    );
    round(&harness);
    assert_eq!(harness.texts_written(), ["test it"]);
}

#[test]
fn a_stop_while_a_task_directive_waits_for_its_retry_forgets_the_step_and_abandons_nothing() {
    let family = family();
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::StartFailed("x".to_owned())],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);
    assert_eq!(locked(&harness.handler.task_steps).len(), 1);

    harness.handler.stop_for_server_end(Duration::ZERO);

    assert_eq!(locked(&harness.handler.task_steps).len(), 0);
    let emptied = opener.abandoned();
    assert!(emptied.is_empty(), "{emptied:?}");
    assert!(!harness.handler.queue.entries(family.member)[0].typing_begun);
}

#[test]
fn a_failed_typing_mark_clearing_at_the_stop_leaves_the_entry_marked_for_the_next_start() {
    let family = family();
    let open_session = opened_session(&family, "");
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(open_session.clone())],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);
    harness.kept_store.fail_on("mark_typing");

    harness.handler.stop_for_server_end(Duration::ZERO);

    assert!(harness.handler.queue.entries(family.member)[0].typing_begun);
    assert_eq!(locked(&harness.handler.task_steps).len(), 0);
    assert_eq!(opener.abandoned(), [open_session]);
}

#[test]
fn after_a_stop_the_closed_queue_begins_no_step_and_keeps_typing_begun_clear() {
    let family = family();
    let (harness, _registry, _opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);
    harness.handler.stop_for_server_end(Duration::ZERO);
    let entry = harness.handler.queue.entries(family.member)[0].clone();
    assert!(!entry.typing_begun);

    assert!(
        !harness
            .handler
            .queue
            .begin_steps(family.member, entry.entry_id, entry.version)
    );

    assert!(!harness.handler.queue.entries(family.member)[0].typing_begun);
}

#[test]
fn a_step_kept_after_the_server_stop_is_withdrawn_instead_of_stored() {
    let family = family();
    let (harness, _registry, opener) = with_opener(ready_harness(&family), Vec::new());
    send_task(&harness, &family, &named("fix login")).expect("queued");
    let task = QueuedTask {
        delivery_id: "delivery-1".to_owned(),
        task_id: "T-1".to_owned(),
        name: "fix login".to_owned(),
    };
    harness.handler.stop_for_server_end(Duration::ZERO);
    let open_session = opened_session(&family, "");

    harness
        .handler
        .keep_task_step(family.member, &task, TaskStep::Opened(open_session.clone()));
    harness
        .handler
        .keep_task_step(family.member, &task, TaskStep::RetryAfter("x".to_owned()));

    assert_eq!(locked(&harness.handler.task_steps).len(), 0);
    assert_eq!(opener.abandoned(), [open_session]);
}

#[test]
fn a_task_directive_withdrawn_while_waiting_for_a_retry_does_not_taint_the_next_one() {
    let family = family();
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![
            Opening::StartFailed("x".to_owned()),
            Opening::Opened(opened_session(&family, "")),
        ],
    );
    send_task(&harness, &family, &named("fix login")).expect("first");
    round(&harness);
    // A target put to sleep gets no more run, so the retry is withdrawn.
    harness.set_readiness(Readiness::Gone);
    *locked(&harness.targets.asleep) = Some(family.member);
    round(&harness);
    assert_eq!(locked(&harness.handler.task_steps).len(), 0);
    *locked(&harness.targets.asleep) = None;
    harness.set_readiness(Readiness::Ready);

    send_task(&harness, &family, &named("add search")).expect("second");
    round(&harness);

    let calls = opener.opens();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].delivery_id, "delivery-2");
    assert_eq!(calls[1].retry_after, None);
}

#[test]
fn a_task_directive_from_a_sender_that_is_not_an_agent_is_withdrawn_without_opening() {
    let family = family();
    let (harness, registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    let schedule = ScheduleId::from_u128(90);
    let task = QueuedTask {
        task_id: "T-1".to_owned(),
        name: "fix login".to_owned(),
        delivery_id: "delivery-1".to_owned(),
    };
    harness.handler.queue.push(WaitingDirective::for_test(
        Sender::Schedule(schedule),
        family.member,
        TASK_TEXT,
        harness.clock.steady_now(),
        Origin::TaskDirective(task),
    ));

    round(&harness);

    assert_eq!(opener.opens(), Vec::<OpenCall>::new());
    assert_eq!(
        harness.journal.scheduled(),
        [(
            schedule,
            family.member,
            TASK_TEXT.to_owned(),
            "task T-1: withdrawn before typing: a task directive needs an agent as sender"
                .to_owned()
        )]
    );
    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert_eq!(harness.texts_written(), Vec::<String>::new());
}

#[test]
fn a_task_directive_keeps_typing_begun_across_the_release_between_the_steps_and_a_retry() {
    let family = family();
    let (harness, _registry, _opener) = with_opener(
        ready_harness(&family),
        vec![
            Opening::StartFailed("x".to_owned()),
            Opening::Opened(opened_session(&family, "")),
        ],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    assert!(!harness.handler.queue.entries(family.member)[0].typing_begun);

    round(&harness);
    assert!(harness.handler.queue.entries(family.member)[0].typing_begun);
    round(&harness);
    assert!(harness.handler.queue.entries(family.member)[0].typing_begun);
    round(&harness);

    let entries = harness.handler.queue.entries(family.member);
    assert!(entries.is_empty(), "{entries:?}");
    assert_eq!(harness.texts_written(), [TASK_TEXT]);
}

#[test]
fn a_task_directive_is_listed_as_being_typed_from_its_first_step_at_its_own_place() {
    let family = family();
    let (harness, _registry, _opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    send(&harness, &family, "plain");

    round(&harness);

    let entries = harness.handler.queue.entries(family.member);
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.typing_begun)
            .collect::<Vec<_>>(),
        [true, false]
    );
}

#[test]
fn a_task_directive_withdrawn_before_its_first_step_opens_nothing_and_keeps_no_step() {
    let family = family();
    let (harness, registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    harness.handler.queue.drain(family.member);

    harness.handler.deliver_head(&claimed);

    assert_eq!(opener.opens(), Vec::<OpenCall>::new());
    assert_eq!(locked(&harness.handler.task_steps).len(), 0);
    assert_eq!(harness.failures(), Vec::<String>::new());
    assert!(locked(&registry.withdrawn).is_empty());
    assert!(
        harness
            .handler
            .queue
            .claim_empty(family.member, harness.clock.steady_now())
    );
}

#[test]
fn a_task_directive_edited_before_its_first_step_opens_nothing_and_keeps_no_step() {
    let family = family();
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    edit_after_claim(&harness, &claimed);

    harness.handler.deliver_head(&claimed);

    assert_eq!(opener.opens(), Vec::<OpenCall>::new());
    assert_eq!(locked(&harness.handler.task_steps).len(), 0);
    assert_eq!(harness.failures(), Vec::<String>::new());
    assert!(!harness.handler.queue.entries(family.member)[0].typing_begun);
}

#[test]
fn a_task_directive_withdrawn_by_the_person_ends_its_delivery_and_writes_the_persons_record_only() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");
    let entry = harness.handler.queue.entries(family.member)[0].clone();

    harness
        .handler
        .withdraw_by_person(family.member, entry.entry_id, entry.version)
        .expect("the entry waits and is not typed");

    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert!(locked(&registry.submitted).is_empty());
    assert_eq!(
        harness.journal.by_person(),
        [(entry, PersonChange::Withdrawn)]
    );
    assert_eq!(harness.failures(), Vec::<String>::new());
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert_eq!(harness.texts_written(), Vec::<String>::new());
}

#[test]
fn a_task_directive_that_began_its_steps_is_refused_as_typing_begun_with_any_version() {
    let family = family();
    let (harness, _registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    round(&harness);
    let entry = harness.handler.queue.entries(family.member)[0].clone();
    assert!(entry.typing_begun);

    for version in [entry.version, entry.version + 1] {
        assert_eq!(
            harness
                .handler
                .withdraw_by_person(family.member, entry.entry_id, version),
            Err(EntryRefusal::TypingBegun)
        );
    }

    assert_eq!(harness.handler.queue.entries(family.member).len(), 1);
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
    let abandoned = opener.abandoned();
    assert!(abandoned.is_empty(), "{abandoned:?}");
}

#[test]
fn a_task_directive_withdrawn_between_the_claim_and_its_first_step_opens_nothing_and_keeps_no_step()
{
    let family = family();
    let (harness, registry, opener) = with_opener(
        ready_harness(&family),
        vec![Opening::Opened(opened_session(&family, ""))],
    );
    send_task(&harness, &family, &named("fix login")).expect("queued");
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    harness
        .handler
        .withdraw_by_person(family.member, claimed.entry_id, claimed.version)
        .expect("the steps did not begin");

    harness.handler.deliver_head(&claimed);

    assert_eq!(opener.opens(), Vec::<OpenCall>::new());
    assert_eq!(locked(&harness.handler.task_steps).len(), 0);
    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert_eq!(harness.failures(), Vec::<String>::new());
    assert_eq!(harness.journal.by_person().len(), 1);
}
