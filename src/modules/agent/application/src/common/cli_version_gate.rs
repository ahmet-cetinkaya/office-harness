// SPDX-License-Identifier: AGPL-3.0-or-later

//! The version gate of a start (0053 D3): an adapter with a minimum version
//! starts as a general command when the installed CLI is older, gives no
//! version, or does not answer in time. The check can run before the start
//! takes its turn in the status order, as the sign-in check does, and the
//! answer then waits in a thread scope for that start.

use std::cell::RefCell;
use std::path::Path;
use std::sync::Arc;

use agent_domain::entities::Agent;
use agent_domain::services::command_program_stem;
use agent_domain::value_objects::OfficeAdditions;
use kernel::AgentId;

use crate::common::cli_version_probe::{CliVersionProbe, ProbedVersion, VERSION_CHECK_TIMEOUT};
use crate::common::command_line::split_command;
use crate::common::continuation::adapter_of;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{CliAdapters, StatusCommandRunner};
use crate::common::models::CliVersion;

/// What the version gate decided for one start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionDecision {
    /// The adapter of the CLI runs the start; with the version that the check
    /// found, when the adapter asks for one.
    Supported(Option<CliVersion>),
    /// The general adapter runs the start; the text is the status reason.
    General(String),
}

struct Checked {
    agent_id: AgentId,
    program: String,
    decision: VersionDecision,
}

thread_local! {
    static CHECKED: RefCell<Option<Checked>> = const { RefCell::new(None) };
}

/// Keeps one version check's answer until it drops at the end of the
/// request, so a later request on the same pooled thread never finds it.
#[must_use = "the answer is gone when the scope drops"]
pub struct VersionScope {
    _private: (),
}

impl VersionScope {
    fn enter(agent_id: AgentId, program: String, decision: VersionDecision) -> Self {
        CHECKED.with(|checked| {
            *checked.borrow_mut() = Some(Checked {
                agent_id,
                program,
                decision,
            });
        });
        Self { _private: () }
    }

    /// The decision kept for `program` of `agent_id`. It stays until the
    /// scope drops, so the new session that follows a refused continue in
    /// the same request does not ask the CLI again.
    fn kept(agent_id: AgentId, program: &str) -> Option<VersionDecision> {
        CHECKED.with(|checked| {
            let checked = checked.borrow();
            let kept = checked.as_ref()?;
            (kept.agent_id == agent_id && kept.program == program).then(|| kept.decision.clone())
        })
    }
}

impl Drop for VersionScope {
    fn drop(&mut self) {
        CHECKED.with(|checked| *checked.borrow_mut() = None);
    }
}

/// Decides, for a start, whether the CLI is new enough for its adapter.
#[derive(Clone)]
pub struct CliVersionGate {
    adapters: Arc<dyn CliAdapters>,
    probe: CliVersionProbe,
}

/// A check that a start would run: the program and the oldest version.
struct PlannedCheck {
    program: String,
    cli: String,
    minimum: CliVersion,
}

impl CliVersionGate {
    #[must_use]
    pub fn new(adapters: Arc<dyn CliAdapters>, runner: Arc<dyn StatusCommandRunner>) -> Self {
        Self {
            adapters,
            probe: CliVersionProbe::new(runner),
        }
    }

    /// The decision for a start that takes its turn now: the answer that a
    /// check before the turn left for this agent and program, else a check
    /// run here.
    ///
    /// # Errors
    /// `Invalid` when the agent's command cannot be split.
    pub fn decision_for_start(
        &self,
        agent: &Agent,
        folder: &Path,
        additions: &OfficeAdditions,
    ) -> Result<VersionDecision, ApplicationError> {
        let Some(planned) = self.planned(agent)? else {
            return Ok(VersionDecision::Supported(None));
        };
        Ok(VersionScope::kept(agent.id, &planned.program)
            .unwrap_or_else(|| self.decide(&planned, folder, additions)))
    }

    /// Runs the check before the start takes its turn, and keeps the answer
    /// for it on this thread. `None` when no check runs.
    #[must_use]
    pub fn check_ahead(
        &self,
        agent: &Agent,
        folder: &Path,
        additions: &OfficeAdditions,
    ) -> Option<VersionScope> {
        let planned = self.planned(agent).ok()??;
        let decision = self.decide(&planned, folder, additions);
        Some(VersionScope::enter(agent.id, planned.program, decision))
    }

    /// The check of a start, or `None` when the agent's adapter has no
    /// minimum version.
    fn planned(&self, agent: &Agent) -> Result<Option<PlannedCheck>, ApplicationError> {
        let Some(minimum) = adapter_of(&*self.adapters, &agent.command)?.minimum_version() else {
            return Ok(None);
        };
        let (program, _) = split_command(&agent.command)?;
        let cli = command_program_stem(&agent.command).unwrap_or_else(|| program.clone());
        Ok(Some(PlannedCheck {
            program,
            cli,
            minimum,
        }))
    }

    fn decide(
        &self,
        planned: &PlannedCheck,
        folder: &Path,
        additions: &OfficeAdditions,
    ) -> VersionDecision {
        let PlannedCheck { cli, minimum, .. } = planned;
        match self.probe.version(&planned.program, folder, additions) {
            ProbedVersion::Found(found) | ProbedVersion::FoundPreRelease(found, _)
                if found >= *minimum =>
            {
                VersionDecision::Supported(Some(found))
            }
            ProbedVersion::Found(found) | ProbedVersion::FoundPreRelease(found, _) => {
                VersionDecision::General(format!(
                    "{cli} {found} is older than {minimum}, so it runs as a general command"
                ))
            }
            ProbedVersion::NoVersion(_) => VersionDecision::General(format!(
                "{cli} gave no version, so it runs as a general command"
            )),
            ProbedVersion::TimedOut => VersionDecision::General(format!(
                "{cli} did not answer the version check within {} seconds, so it runs as a \
                 general command",
                VERSION_CHECK_TIMEOUT.as_secs()
            )),
        }
    }
}

#[cfg(test)]
#[path = "cli_version_gate.tests.rs"]
mod tests;
