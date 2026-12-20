// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use agent_application::common::interfaces::ProcessProbe;
use agent_application::common::models::{ProbeError, SessionProcess};
use kernel::AgentId;
use terminal_application::common::interfaces::{ProcessInspector, ReadError, TerminalRuntime};
use terminal_application::common::models::ProcessIdentity;

use crate::confine::program_process::{command_of, is_shim_command, program_process};

/// The agent module's `ProcessProbe`, backed by the terminal module: the
/// runtime names the CLI process of an agent, and the inspector reads
/// processes. The probe only reads; it ends nothing.
pub struct ProcessProbeBridge {
    runtime: Arc<dyn TerminalRuntime>,
    inspector: Arc<dyn ProcessInspector>,
    shim_program: OsString,
}

/// How long the probe waits for the program behind the shim to start.
const PROGRAM_WAIT_ATTEMPTS: u32 = 40;
const PROGRAM_WAIT_PAUSE: Duration = Duration::from_millis(25);

impl ProcessProbeBridge {
    /// `shim_program` is the program that runs the steps of the shim.
    #[must_use]
    pub fn new(
        runtime: Arc<dyn TerminalRuntime>,
        inspector: Arc<dyn ProcessInspector>,
        shim_program: &Path,
    ) -> Self {
        Self {
            runtime,
            inspector,
            shim_program: shim_program.as_os_str().to_owned(),
        }
    }
}

impl ProcessProbe for ProcessProbeBridge {
    /// The agent's program, not the shim that starts it (0080 D7). While
    /// only the shim runs, it waits a little for the program, and then names
    /// the shim.
    fn cli_process_id(&self, agent_id: AgentId) -> Option<u32> {
        let root = self.runtime.process_id(agent_id)?;
        let is_shim_step = |pid: u32| is_shim_command(&command_of(pid), &self.shim_program);
        if !is_shim_step(root) {
            return Some(root);
        }
        for _ in 0..PROGRAM_WAIT_ATTEMPTS {
            let descendants = self.inspector.descendants(root);
            if let Some(program) = program_process(root, &descendants, is_shim_step) {
                return Some(program);
            }
            thread::sleep(PROGRAM_WAIT_PAUSE);
        }
        Some(root)
    }

    fn read(&self, pid: u32) -> Result<SessionProcess, ProbeError> {
        let handle = self.inspector.open(pid).map_err(probe_error)?;
        handle.identity().map(session_process).map_err(probe_error)
    }

    fn descendants(&self, root: u32) -> Vec<u32> {
        self.inspector.descendants(root)
    }
}

fn probe_error(error: ReadError) -> ProbeError {
    match error {
        ReadError::NotRunning => ProbeError::NotRunning,
        ReadError::NotReadable => ProbeError::NotReadable,
    }
}

fn session_process(identity: ProcessIdentity) -> SessionProcess {
    SessionProcess {
        pid: identity.pid,
        started_at: identity.started_at,
        command_hash: identity.command_hash,
        command_display: identity.command_display,
        boot: identity.boot,
    }
}

#[cfg(test)]
#[path = "process_probe_bridge.tests.rs"]
mod tests;
