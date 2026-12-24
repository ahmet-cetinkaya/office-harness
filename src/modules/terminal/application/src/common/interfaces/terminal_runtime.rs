// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::time::Duration;

use kernel::AgentId;
use terminal_domain::value_objects::{OutputKey, ScreenView, TerminalSize};

use crate::common::errors::TerminalRuntimeError;
use crate::common::interfaces::OutputSubscriber;
use crate::common::models::{
    Attachment, RunId, ScreenQuestion, SpawnTerminalRequest, SubscriptionId,
};

/// The process side of the terminal module: one PTY and child per agent.
/// Operations block, so an async caller runs them on a blocking thread.
pub trait TerminalRuntime: Send + Sync {
    /// Starts the command in a new PTY.
    ///
    /// # Errors
    /// `AlreadyRunning` when the agent has a running terminal, `SpawnFailed`
    /// when the command cannot start.
    fn spawn(&self, request: &SpawnTerminalRequest) -> Result<(), TerminalRuntimeError>;

    /// Resizes to `size` (a no-op when equal), takes the snapshot, and, for a
    /// running terminal, subscribes `subscriber`, all in one step. For an
    /// agent that is not running, the snapshot is the saved output named by
    /// `saved_output`, and no subscription is made.
    ///
    /// # Errors
    /// `NoOutput` when the agent is not running and nothing is saved.
    fn attach(
        &self,
        agent_id: AgentId,
        saved_output: Option<&OutputKey>,
        size: TerminalSize,
        subscriber: Arc<dyn OutputSubscriber>,
    ) -> Result<Attachment, TerminalRuntimeError>;

    fn detach(&self, agent_id: AgentId, subscription: SubscriptionId);

    /// Writes the bytes to the child unchanged.
    ///
    /// # Errors
    /// `NotRunning` or `Io`.
    fn write_input(&self, agent_id: AgentId, bytes: &[u8]) -> Result<(), TerminalRuntimeError>;

    /// As `write_input`, but only into `run`, so that nothing reaches a later
    /// run of the agent.
    ///
    /// # Errors
    /// `NotRunning` or `Io`.
    fn write_to_run(
        &self,
        agent_id: AgentId,
        run: RunId,
        bytes: &[u8],
    ) -> Result<(), TerminalRuntimeError> {
        if self.current_run(agent_id) != Some(run) {
            return Err(TerminalRuntimeError::NotRunning(agent_id));
        }
        self.write_input(agent_id, bytes)
    }

    /// Writes text as a paste: wrapped in the bracketed-paste markers when the
    /// child has turned that mode on, so a line break does not submit early.
    ///
    /// # Errors
    /// `NotRunning` or `Io`.
    fn paste(&self, agent_id: AgentId, text: &str) -> Result<(), TerminalRuntimeError>;

    /// Pastes `text` only while the child has bracketed paste on, so that a
    /// line break of the text can never act as Enter. True when it pasted.
    /// A runtime that cannot tell never pastes.
    ///
    /// # Errors
    /// `NotRunning` or `Io`.
    fn paste_if_bracketed(
        &self,
        _agent_id: AgentId,
        _text: &str,
    ) -> Result<bool, TerminalRuntimeError> {
        Ok(false)
    }

    /// Returns whether the size changed. A resize to the current size is
    /// ignored and sends nothing to the child.
    ///
    /// # Errors
    /// `NotRunning` or `Io`.
    fn resize(&self, agent_id: AgentId, size: TerminalSize) -> Result<bool, TerminalRuntimeError>;

    /// Ends the child and everything it started: it asks, waits `grace`, and
    /// then forces.
    ///
    /// # Errors
    /// `NotRunning`, or `StopFailed` when the child is still alive.
    fn stop(&self, agent_id: AgentId, grace: Duration) -> Result<(), TerminalRuntimeError>;

    /// Sends the end request of a stop to the child alone, not to its whole
    /// group: the child relays it to the program, which would otherwise get
    /// it twice (0080 D7). The forced end still ends the whole group. A
    /// runtime without a child process of its own ignores it.
    fn ask_child_alone_to_end(&self, _agent_id: AgentId) {}

    fn is_running(&self, agent_id: AgentId) -> bool;

    /// The OS process id of the running child, or `None` when it does not
    /// run. A runtime without a child process of its own reads as `None`.
    fn process_id(&self, _agent_id: AgentId) -> Option<u32> {
        None
    }

    /// The run of the agent's latest start, also after its child exited, or
    /// `None` when it never started.
    fn current_run(&self, agent_id: AgentId) -> Option<RunId>;

    /// The visible rows of the agent's screen and its cursor row, or `None`
    /// when it is not running. A runtime without a screen copy reads as
    /// `None`, which a caller treats as "cannot tell".
    fn screen(&self, _agent_id: AgentId) -> Option<ScreenView> {
        None
    }

    /// Whether a question stands on the agent's screen now (0093 Terms), for a
    /// caller that may have missed an event. `None` when it is not running or
    /// the runtime does not look for questions.
    fn question_stands(&self, _agent_id: AgentId) -> Option<bool> {
        None
    }

    /// The question on the agent's screen, read at this moment, so that a
    /// question drawn just now counts. It publishes no event and moves none.
    /// `None` when it is not running or the runtime does not look for
    /// questions.
    fn screen_question(&self, _agent_id: AgentId) -> Option<ScreenQuestion> {
        None
    }

    /// The screen of `run`, also after its child exited, or `None` when it is
    /// not the agent's latest run or the runtime keeps no screen copy.
    fn screen_of_run(&self, _agent_id: AgentId, _run: RunId) -> Option<ScreenView> {
        None
    }

    /// How long the running child has written nothing: since its last output,
    /// or since its start when it wrote nothing yet. `None` when it does not
    /// run. Only the time leaves the terminal, never the output (0014).
    fn quiet_for(&self, agent_id: AgentId) -> Option<Duration>;
}
