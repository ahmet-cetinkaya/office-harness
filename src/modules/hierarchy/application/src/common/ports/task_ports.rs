// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// A task as the office keeps it (0052): the id as first stored, whatever
/// case a later sender writes it in, and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredTask {
    pub task_id: String,
    pub name: String,
}

/// The tasks of the office and the task directives on their way, kept by the
/// agent module (0052 D4). The host bridge owns the store and its failures:
/// a lookup or a write that fails answers its message, and an end that fails
/// is reported by the bridge, never to the sender.
pub trait TaskRegistry: Send + Sync {
    /// The task with the id, compared ignoring case.
    ///
    /// # Errors
    /// The store's message.
    fn find(&self, task_id: &str) -> Result<Option<RegisteredTask>, String>;

    /// Stores a task with the sender's id and name, or answers the task that
    /// already has the id, so the caller can compare the names.
    ///
    /// # Errors
    /// The store's message.
    fn register(&self, task_id: &str, name: &str) -> Result<RegisteredTask, String>;

    /// Stores a task under the next free id `T-<number>`.
    ///
    /// # Errors
    /// The store's message.
    fn register_numbered(&self, name: &str) -> Result<RegisteredTask, String>;

    /// Keeps an accepted task directive until it ends, and answers the id of
    /// its delivery (0052 D13).
    ///
    /// # Errors
    /// The store's message.
    fn accepted(&self, task_id: &str, sender: AgentId, target: AgentId) -> Result<String, String>;

    /// The task of the delivery was submitted.
    fn submitted(&self, delivery_id: &str);

    /// The task directive of the delivery left the queue untyped.
    fn withdrawn(&self, delivery_id: &str);

    /// Ends the delivery as cut off by the end of the server and writes no
    /// record: the start step writes the one record of the cut-off
    /// (0063/D9).
    fn cut_off(&self, delivery_id: &str);

    /// Whether the delivery has not ended yet (0063/D9).
    ///
    /// # Errors
    /// The store's message.
    fn is_open(&self, delivery_id: &str) -> Result<bool, String>;
}

/// What the open step of one task directive needs (0052 D8 step 1).
#[derive(Debug, Clone, Copy)]
pub struct OpenRequest<'a> {
    pub delivery_id: &'a str,
    pub task_id: &'a str,
    pub task_name: &'a str,
    pub sender: AgentId,
    pub target: AgentId,
    /// Why the first task run did not start, for the one more run of
    /// FR-006 (D9); absent for a first try.
    pub retry_after: Option<&'a str>,
}

/// A task session that is open in a run of the target and waits for the
/// submit step (0052 D8 step 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedTaskSession {
    pub task_session_id: String,
    /// The sender of the task directive, the actor of the submit's records.
    pub sender: AgentId,
    /// The run that holds the task session; the submit goes only into it.
    pub run_id: String,
    /// The input that the submit step types before the task text: the
    /// startup prompt and one empty line for a new run, an empty line after
    /// a startup prompt that already waits in the input line, or nothing.
    pub input_before_task: String,
}

/// What the open step did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    Opened(OpenedTaskSession),
    /// The target may not take the task any more, for example because it began
    /// to work. Nothing was done, and a later round tries again.
    NotNow,
    /// A task run did not start; the text says why. The office tries one
    /// more run (FR-006).
    StartFailed(String),
    /// The task session cannot be opened at all; the text says why, and
    /// the directive is withdrawn.
    Refused(String),
}

/// Opens task sessions in a target's CLI and keeps them up to date, through
/// the agent module (0052 D5, D8, D10). The host bridge owns the stores and
/// records every step in the action records.
pub trait TaskSessionOpener: Send + Sync {
    /// Reopens the task's session on the target, uses the target's run, or
    /// starts a task run. It asks `may_still_open` once the target's status
    /// cannot change any more, before it ends the target's run.
    fn open(&self, request: &OpenRequest<'_>, may_still_open: &dyn Fn() -> bool) -> Opening;

    /// Whether the target's current run is still the one that holds the
    /// opened task session: a person may start or continue another session
    /// between the two steps (US4 scenarios 5 and 6).
    ///
    /// # Errors
    /// The reason when the check could not be made, so the withdrawal says
    /// why instead of blaming another session.
    fn holds(&self, target: AgentId, opened: &OpenedTaskSession) -> Result<bool, String>;

    /// The submit step types the task next: what a CLI writes from now on
    /// belongs to this task session.
    fn before_submit(&self, target: AgentId, opened: &OpenedTaskSession);

    /// The submit step typed the task: keeps its text and times, and finds
    /// what a CLI shows only after a submit (amendments A1, A2).
    fn submitted(&self, target: AgentId, opened: &OpenedTaskSession, task_text: &str);

    /// The opened task session gets no submit: the directive was withdrawn,
    /// or its text was typed without the Enter. What waited for the submit
    /// is dropped.
    fn abandoned(&self, target: AgentId, opened: &OpenedTaskSession);
}
