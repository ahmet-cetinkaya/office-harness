// SPDX-License-Identifier: AGPL-3.0-or-later

//! The two delivery steps of a task directive (0052 D8): open its task
//! session, then submit the task into it. The directive stays at the head of
//! its target's queue between the steps, so no other office input reaches
//! the target before the submit (FR-002).

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{MutexGuard, PoisonError, TryLockError};

use kernel::AgentId;

use super::{QueuedTask, SendDirectiveHandler, Sender, WaitingDirective};
use crate::common::ports::{Delivery, OpenRequest, OpenedTaskSession, Opening, TaskSessionOpener};

/// The withdrawal reason when the target's run changed between the steps.
const RUN_CHANGED: &str = "another session started in the target before the task was submitted";

/// Where a task directive stands between its steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum TaskStep {
    /// Its task session is open and waits for the submit.
    Opened(OpenedTaskSession),
    /// The first task run did not start; the next round tries one more
    /// (FR-006, D9).
    RetryAfter(String),
}

impl SendDirectiveHandler {
    /// Whether the head goes through the two steps.
    pub(super) fn delivers_in_steps(&self, head: &WaitingDirective) -> bool {
        self.task_opener.is_some() && head.origin.task().is_some()
    }

    /// Whether the head is a task directive whose first task run did not
    /// start, so the next round tries one more run (FR-006, D9).
    pub(super) fn retries_start(&self, head: &WaitingDirective) -> bool {
        head.origin
            .task()
            .is_some_and(|task| matches!(self.task_step(task), Some(TaskStep::RetryAfter(_))))
    }

    /// Runs the next step of the task directive at the head: the open step
    /// first, the submit step once its task session is open.
    pub(super) fn deliver_task_step(
        &self,
        head: &WaitingDirective,
        task: &QueuedTask,
        task_opener: &dyn TaskSessionOpener,
    ) {
        match self.task_step(task) {
            Some(TaskStep::Opened(opened)) => self.submit_task(head, task, &opened, task_opener),
            Some(TaskStep::RetryAfter(reason)) => {
                self.open_task(head, task, task_opener, Some(&reason));
            }
            None => self.open_task(head, task, task_opener, None),
        }
    }

    fn open_task(
        &self,
        head: &WaitingDirective,
        task: &QueuedTask,
        task_opener: &dyn TaskSessionOpener,
        retry_after: Option<&str>,
    ) {
        let Sender::Agent(sender) = head.sender else {
            return self.withdraw_head(head, "a task directive needs an agent as sender");
        };
        // The checks of this round would be old after a wait: the target may
        // work or stand on hold by then. So the next round checks it again.
        let Some(_opening) = self.try_task_opening() else {
            return self.queue.release(head.target);
        };
        // The person withdrew or edited the entry since the claim: their
        // action is recorded, so nothing opens and nothing is recorded here.
        if !self
            .queue
            .begin_steps(head.target, head.entry_id, head.version)
        {
            return self.queue.release(head.target);
        }
        let request = OpenRequest {
            delivery_id: &task.delivery_id,
            task_id: &task.task_id,
            task_name: &task.name,
            sender,
            target: head.target,
            retry_after,
        };
        let opening = task_opener.open(&request, &|| self.may_still_deliver(head));
        match opening {
            Opening::Opened(opened) => {
                self.keep_task_step(head.target, task, TaskStep::Opened(opened));
                self.queue.release(head.target);
            }
            Opening::NotNow => {
                // A retry stays begun, as after its first start.
                if retry_after.is_none() {
                    self.queue.end_typing_begun(head.target, head.entry_id);
                }
                self.queue.release(head.target);
            }
            Opening::StartFailed(reason) if retry_after.is_none() => {
                self.keep_task_step(head.target, task, TaskStep::RetryAfter(reason));
                self.queue.release(head.target);
            }
            Opening::StartFailed(reason) | Opening::Refused(reason) => {
                self.withdraw_head(head, &reason);
            }
        }
    }

    /// The right to open a task session, unless one opens now.
    fn try_task_opening(&self) -> Option<MutexGuard<'_, ()>> {
        match self.task_opening.try_lock() {
            Ok(opening) => Some(opening),
            Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }

    /// Types the input before the task and the task as one input into the
    /// run that holds the task session, when that run is still current.
    fn submit_task(
        &self,
        head: &WaitingDirective,
        task: &QueuedTask,
        opened: &OpenedTaskSession,
        task_opener: &dyn TaskSessionOpener,
    ) {
        match task_opener.holds(head.target, opened) {
            Ok(true) => {}
            Ok(false) => return self.withdraw_head(head, RUN_CHANGED),
            Err(reason) => return self.withdraw_head(head, &reason),
        }
        let Some(_line) = self.writer.hold_line(head.target, true) else {
            self.queue.release(head.target);
            return;
        };
        // Not taken: the person withdrew or edited it, so it stays untyped.
        if !self.queue.take_head(head) {
            self.queue.release(head.target);
            return;
        }
        let input = format!("{}{}", opened.input_before_task, head.text);
        task_opener.before_submit(head.target, opened);
        let typed = self.type_claimed(head.target, &input, Some(&head.text));
        // Not before the typing: a panic on the way abandons the step.
        self.forget_task_step(task);
        if typed == Ok(Delivery::Submitted) {
            task_opener.submitted(head.target, opened, &head.text);
        } else {
            task_opener.abandoned(head.target, opened);
        }
        self.settle_typed(head, typed);
    }

    pub(super) fn task_step(&self, task: &QueuedTask) -> Option<TaskStep> {
        self.task_steps().get(&task.delivery_id).cloned()
    }

    /// Keeps the step, unless a server stop already ended the steps: then no
    /// delivery is left to finish the step, so an open task session of it is
    /// abandoned instead.
    pub(super) fn keep_task_step(&self, target: AgentId, task: &QueuedTask, step: TaskStep) {
        let refused = {
            let mut steps = self.task_steps();
            if self.task_steps_closed.load(Ordering::SeqCst) {
                Some(step)
            } else {
                steps.insert(task.delivery_id.clone(), step);
                None
            }
        };
        if let (Some(TaskStep::Opened(opened)), Some(task_opener)) = (refused, &self.task_opener) {
            task_opener.abandoned(target, &opened);
        }
    }

    /// Refuses every later step; the lock orders it against `keep_task_step`.
    pub(super) fn close_task_steps(&self) {
        let _steps = self.task_steps();
        self.task_steps_closed.store(true, Ordering::SeqCst);
    }

    fn forget_task_step(&self, task: &QueuedTask) {
        self.task_steps().remove(&task.delivery_id);
    }

    /// Forgets the step of a task directive that left the queue untyped; an
    /// opened task session of it gets no submit.
    pub(super) fn abandon_task_step(&self, target: AgentId, task: &QueuedTask) {
        let step = self.task_steps().remove(&task.delivery_id);
        if let (Some(TaskStep::Opened(opened)), Some(task_opener)) = (step, &self.task_opener) {
            task_opener.abandoned(target, &opened);
        }
    }

    fn task_steps(&self) -> MutexGuard<'_, HashMap<String, TaskStep>> {
        self.task_steps
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
