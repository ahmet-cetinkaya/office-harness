// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

use agent_domain::value_objects::SessionId;
use kernel::AgentId;

use crate::common::errors::TerminalHostError;
use crate::common::models::{PrepareLaunch, PreparedLaunch, StartTerminal};

/// The terminal that runs an agent's CLI. The host app implements it with the
/// terminal module (the bridge). Operations block, so an async caller runs
/// them on a blocking thread.
pub trait TerminalHost: Send + Sync {
    /// Resolves the login environment, applies the additions, and finds the
    /// program on the resulting `PATH`.
    ///
    /// # Errors
    /// `Failed` with the text to show (for example a command that is not on
    /// the login `PATH`).
    fn prepare(&self, request: &PrepareLaunch) -> Result<PreparedLaunch, TerminalHostError>;

    /// Checks the arguments against the rules of the program that `prepared`
    /// found, before anything starts.
    ///
    /// # Errors
    /// `Refused`, naming the argument and the character at fault.
    fn validate_arguments(
        &self,
        prepared: &PreparedLaunch,
        arguments: &[String],
    ) -> Result<(), TerminalHostError>;

    /// Writes the instructions file of a session right before its start, with
    /// each stored secret value replaced (0106/FR-002). The file goes when the
    /// session ends, or when `start` fails.
    ///
    /// # Errors
    /// `Failed` when the file cannot be written; none is left behind.
    fn write_instructions(
        &self,
        _agent_id: AgentId,
        _session_id: SessionId,
        _text: &str,
    ) -> Result<(), TerminalHostError> {
        Err(TerminalHostError::Failed(
            "the host keeps no instructions files".to_owned(),
        ))
    }

    /// Removes the instructions file of an agent whose start stopped before
    /// `start` was asked.
    fn remove_instructions(&self, _agent_id: AgentId) {}

    /// Starts the command. The terminal's events later drive the status.
    ///
    /// # Errors
    /// `AlreadyRunning`, or `Failed` with the text to show.
    fn start(&self, request: &StartTerminal) -> Result<(), TerminalHostError>;

    /// Ends the CLI and everything it started: asks, waits `grace`, then
    /// forces.
    ///
    /// # Errors
    /// `NotRunning`, or `Failed` when the child is still alive.
    fn stop(&self, agent_id: AgentId, grace: Duration) -> Result<(), TerminalHostError>;

    /// Takes the agent's pending retry of a start whose status options were
    /// not accepted (0057 D11): true when one waited, which this stop now
    /// ends instead. The caller holds the status order.
    fn take_pending_retry(&self, _agent_id: AgentId) -> bool {
        false
    }
}
