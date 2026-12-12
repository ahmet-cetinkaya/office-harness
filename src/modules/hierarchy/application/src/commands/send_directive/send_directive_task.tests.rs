// SPDX-License-Identifier: AGPL-3.0-or-later

//! Task directives (0052/FR-001, PB-1, PB-5): acceptance, refusals, and the
//! end of their deliveries.

use super::*;
use crate::commands::send_directive::TaskRequest;
use crate::common::ports::{RegisteredTask, TaskRegistry};

/// Tasks in memory, numbered `T-<n>` as the store numbers them, and every
/// delivery with how it ended.
#[derive(Default)]
pub(super) struct RecordingRegistry {
    tasks: Mutex<Vec<RegisteredTask>>,
    deliveries: Mutex<Vec<(String, AgentId, AgentId)>>,
    submitted: Mutex<Vec<String>>,
    withdrawn: Mutex<Vec<String>>,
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

fn send_task(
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
fn a_withdrawn_task_directive_ends_its_delivery_untyped() {
    let family = family();
    let (harness, registry) = with_registry(ready_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");

    harness
        .handler
        .withdraw_all("the office server is stopping");

    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert!(locked(&registry.submitted).is_empty());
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
