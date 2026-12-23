// SPDX-License-Identifier: AGPL-3.0-or-later

//! The repositories as the stores that the agent use cases declare.

use std::collections::HashMap;
use std::path::Path;

use agent_application::common::errors::{ApplicationError, PortError};
use agent_application::common::interfaces::{
    AdditionsStore, AgentStore, CeoGuideStore, FinishedTempStore, GivenBriefingStore, ProjectStore,
    SessionNameStore, SessionProcessStore, SessionStore, SettingsStore, SystemPromptWrite,
    TaskStore,
};
use agent_application::common::models::{
    GivenBriefing, ProcessKind, SessionNameChange, SessionNameWrite, SessionProcess,
    StoredCeoGuide, StoredProcess, StoredSessionName,
};
use agent_domain::entities::{
    AdditionsRecord, Agent, DefinitionOutcome, DeliveryEnd, FinishedTemp, Project, Session, Task,
    TaskDelivery, TaskSession,
};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{
    ApprovedField, ApprovedSettings, DefinitionApproval, DefinitionWrite, DisplayName, ExitResult,
    FinishedTempId, KeepAwakeRow, Objective, PendingValue, Persona, ProjectId, SessionId,
    SettingKey, Settings, SystemPrompt, TaskDeliveryId, TaskSessionId, TaskText,
};
use kernel::{AgentId, Timestamp};

use crate::persistence::{
    AdditionsRepository, AgentRepository, CeoGuideRepository, FinishedTempRepository,
    GivenBriefingRepository, PersistenceError, ProjectRepository, SessionNameRepository,
    SessionProcessRepository, SessionRepository, SettingsRepository, TaskRepository,
};

impl From<PersistenceError> for PortError {
    fn from(error: PersistenceError) -> Self {
        let is_disk_failure = error.is_storage_failure();
        match error {
            PersistenceError::Duplicate { what } => Self::Duplicate { what },
            PersistenceError::NotFound { what } => Self::NotFound { what },
            PersistenceError::ProjectInUse(in_use) => Self::ProjectInUse(in_use),
            PersistenceError::Invalid(_)
            | PersistenceError::InvalidAgentId(_)
            | PersistenceError::InvalidProjectId(_)
            | PersistenceError::InvalidJson(_) => Self::InvalidData {
                message: error.to_string(),
            },
            PersistenceError::Storage(_) => Self::Storage {
                message: error.to_string(),
                is_disk_failure,
            },
        }
    }
}

impl CeoGuideStore for CeoGuideRepository {
    fn find(&self) -> Result<Option<StoredCeoGuide>, PortError> {
        Ok(Self::find(self)?)
    }

    fn save(&self, guide: &StoredCeoGuide) -> Result<(), PortError> {
        Ok(Self::save(self, guide)?)
    }

    fn delete(&self) -> Result<(), PortError> {
        Ok(Self::delete(self)?)
    }
}

impl GivenBriefingStore for GivenBriefingRepository {
    fn find(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, PortError> {
        Ok(Self::find(self, agent_id)?)
    }

    fn record(&self, given: &GivenBriefing) -> Result<(), PortError> {
        Ok(Self::record(self, given)?)
    }
}

impl AgentStore for AgentRepository {
    fn insert(&self, agent: &Agent) -> Result<(), PortError> {
        Ok(Self::insert(self, agent)?)
    }

    fn find(&self, id: AgentId) -> Result<Option<Agent>, PortError> {
        Ok(Self::find(self, id)?)
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        Ok(Self::list(self)?)
    }

    fn update_status(&self, id: AgentId, status: AgentStatus) -> Result<(), PortError> {
        Ok(Self::update_status(self, id, status)?)
    }

    fn update_task(&self, id: AgentId, task: Option<&TaskText>) -> Result<(), PortError> {
        Ok(Self::update_task(self, id, task)?)
    }

    fn update_temp_objective(&self, id: AgentId, objective: &Objective) -> Result<(), PortError> {
        Ok(Self::update_temp_objective(self, id, objective)?)
    }

    fn update_status_at_version(
        &self,
        id: AgentId,
        status: AgentStatus,
        version: u32,
    ) -> Result<bool, PortError> {
        Ok(Self::update_status_at_version(self, id, status, version)?)
    }

    fn update_definition(
        &self,
        current: &Agent,
        next: &Agent,
    ) -> Result<DefinitionOutcome, PortError> {
        Ok(Self::update_definition(self, current, next)?)
    }

    fn update_definition_approved(
        &self,
        current: &Agent,
        next: &Agent,
        approval: &DefinitionApproval,
    ) -> Result<DefinitionWrite, PortError> {
        Ok(Self::update_definition_approved(
            self, current, next, approval,
        )?)
    }

    fn approve_current(&self, id: AgentId) -> Result<(), PortError> {
        Ok(Self::approve_current(self, id)?)
    }

    fn set_pending(
        &self,
        id: AgentId,
        field: ApprovedField,
        value: &str,
        item_id: &str,
    ) -> Result<(), PortError> {
        Ok(Self::set_pending(self, id, field, value, item_id)?)
    }

    fn take_pending(
        &self,
        id: AgentId,
        field: ApprovedField,
    ) -> Result<Option<PendingValue>, PortError> {
        Ok(Self::take_pending(self, id, field)?)
    }

    fn clear_pending(&self, id: AgentId, field: ApprovedField) -> Result<bool, PortError> {
        Ok(Self::clear_pending(self, id, field)?)
    }

    fn approved_settings(&self, id: AgentId) -> Result<Option<ApprovedSettings>, PortError> {
        Ok(Self::approved_settings(self, id)?)
    }

    fn write_persona(&self, id: AgentId, persona: Option<&Persona>) -> Result<(), PortError> {
        Ok(Self::write_persona(self, id, persona)?)
    }

    fn write_system_prompt(
        &self,
        id: AgentId,
        system_prompt: Option<&SystemPrompt>,
    ) -> Result<SystemPromptWrite, PortError> {
        Ok(Self::write_system_prompt(self, id, system_prompt)?)
    }

    fn write_expert_mode(&self, id: AgentId, is_on: bool) -> Result<(), PortError> {
        Ok(Self::write_expert_mode(self, id, is_on)?)
    }

    fn write_keep_awake(&self, id: AgentId, is_on: bool) -> Result<(), PortError> {
        Ok(Self::write_keep_awake(self, id, is_on)?)
    }

    fn keep_awake_row(&self, id: AgentId) -> Result<Option<KeepAwakeRow>, PortError> {
        Ok(Self::keep_awake_row(self, id)?)
    }

    fn save_keep_awake_row(&self, id: AgentId, row: &KeepAwakeRow) -> Result<(), PortError> {
        Ok(Self::save_keep_awake_row(self, id, row)?)
    }

    fn delete(&self, id: AgentId) -> Result<(), PortError> {
        Ok(Self::delete(self, id)?)
    }
}

impl FinishedTempStore for FinishedTempRepository {
    fn insert(&self, entry: &FinishedTemp) -> Result<(), PortError> {
        Ok(Self::insert(self, entry)?)
    }

    fn list(&self) -> Result<Vec<FinishedTemp>, PortError> {
        Ok(Self::list(self)?)
    }

    fn dismiss(&self, id: FinishedTempId) -> Result<bool, PortError> {
        Ok(Self::dismiss(self, id)?)
    }
}

impl ProjectStore for ProjectRepository {
    fn insert(&self, project: &Project) -> Result<(), PortError> {
        Ok(Self::insert(self, project)?)
    }

    fn find(&self, id: ProjectId) -> Result<Option<Project>, PortError> {
        Ok(Self::find(self, id)?)
    }

    fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(Self::list(self)?)
    }

    fn rename(&self, id: ProjectId, name: &DisplayName) -> Result<(), PortError> {
        Ok(Self::rename(self, id, name)?)
    }

    fn set_folder(&self, id: ProjectId, current: &Path, folder: &Path) -> Result<bool, PortError> {
        Ok(Self::set_folder(self, id, current, folder)?)
    }

    fn delete(&self, id: ProjectId, team_names: &[String]) -> Result<(), PortError> {
        Ok(Self::delete(self, id, team_names)?)
    }
}

impl SettingsStore for SettingsRepository {
    fn load(&self) -> Result<Settings, PortError> {
        Ok(Self::load(self)?)
    }

    fn save(&self, settings: &Settings) -> Result<(), PortError> {
        Ok(Self::save(self, settings)?)
    }

    fn change(&self, key: SettingKey, value: &str) -> Result<Settings, ApplicationError> {
        Ok(Self::change(self, key, value).map_err(PortError::from)??)
    }
}

impl AdditionsStore for AdditionsRepository {
    fn load(&self, agent_id: AgentId) -> Result<Option<AdditionsRecord>, PortError> {
        Ok(Self::load(self, agent_id)?)
    }

    fn save(&self, agent_id: AgentId, record: &AdditionsRecord) -> Result<(), PortError> {
        Ok(Self::save(self, agent_id, record)?)
    }
}

impl SessionStore for SessionRepository {
    fn insert(&self, session: &Session) -> Result<(), PortError> {
        Ok(Self::insert(self, session)?)
    }

    fn find(&self, id: SessionId) -> Result<Option<Session>, PortError> {
        Ok(Self::find(self, id)?)
    }

    fn list_for_agent(&self, agent_id: AgentId) -> Result<Vec<Session>, PortError> {
        Ok(Self::list_for_agent(self, agent_id)?)
    }

    fn latest_for_agent(&self, agent_id: AgentId) -> Result<Option<Session>, PortError> {
        Ok(Self::latest_for_agent(self, agent_id)?)
    }

    fn root_of(&self, id: SessionId) -> Result<SessionId, PortError> {
        Ok(Self::root_of(self, id)?)
    }

    fn set_cli_session_id(&self, id: SessionId, cli_session_id: &str) -> Result<(), PortError> {
        Ok(Self::set_cli_session_id(self, id, cli_session_id)?)
    }

    fn cli_session_id_exists(&self, cli_session_id: &str) -> Result<bool, PortError> {
        Ok(Self::cli_session_id_exists(self, cli_session_id)?)
    }

    fn set_task_session_id(
        &self,
        id: SessionId,
        task_session_id: TaskSessionId,
    ) -> Result<(), PortError> {
        Ok(Self::set_task_session_id(self, id, task_session_id)?)
    }

    fn running(&self) -> Result<Vec<Session>, PortError> {
        Ok(Self::running(self)?)
    }

    fn end_running(
        &self,
        agent_id: AgentId,
        result: &ExitResult,
        at: Timestamp,
    ) -> Result<bool, PortError> {
        Ok(Self::end_running(self, agent_id, result, at)?)
    }
}

impl SessionNameStore for SessionNameRepository {
    fn name_of(&self, run_id: SessionId) -> Result<Option<StoredSessionName>, PortError> {
        Ok(self.name_of(run_id)?)
    }

    fn names_of_agent(
        &self,
        agent_id: AgentId,
    ) -> Result<HashMap<SessionId, StoredSessionName>, PortError> {
        Ok(self.names_of_agent(agent_id)?)
    }

    fn rename(
        &self,
        run_id: SessionId,
        change: &SessionNameChange,
    ) -> Result<SessionNameWrite, PortError> {
        Ok(self.rename(run_id, change)?)
    }

    fn mark_in_cli(&self, run_id: SessionId, shown: &str) -> Result<bool, PortError> {
        Ok(self.mark_in_cli(run_id, shown)?)
    }
}

impl TaskStore for TaskRepository {
    fn find_task(&self, task_id: &str) -> Result<Option<Task>, PortError> {
        Ok(Self::find_task(self, task_id)?)
    }

    fn insert_or_find_task(
        &self,
        task_id: &str,
        name: &str,
        at: Timestamp,
    ) -> Result<Task, PortError> {
        Ok(Self::insert_or_find_task(self, task_id, name, at)?)
    }

    fn insert_numbered_task(&self, name: &str, at: Timestamp) -> Result<Task, PortError> {
        Ok(Self::insert_numbered_task(self, name, at)?)
    }

    fn insert_task_session(&self, session: &TaskSession) -> Result<(), PortError> {
        Ok(Self::insert_task_session(self, session)?)
    }

    fn find_task_session(&self, id: TaskSessionId) -> Result<Option<TaskSession>, PortError> {
        Ok(Self::find_task_session(self, id)?)
    }

    fn reopenable_task_session(
        &self,
        agent_id: AgentId,
        task_id: &str,
    ) -> Result<Option<TaskSession>, PortError> {
        Ok(Self::reopenable_task_session(self, agent_id, task_id)?)
    }

    fn task_sessions_of_agent(&self, agent_id: AgentId) -> Result<Vec<TaskSession>, PortError> {
        Ok(Self::task_sessions_of_agent(self, agent_id)?)
    }

    fn update_task_session(&self, session: &TaskSession) -> Result<(), PortError> {
        Ok(Self::update_task_session(self, session)?)
    }

    fn change_task_session(
        &self,
        id: TaskSessionId,
        change: &mut dyn FnMut(&mut TaskSession),
    ) -> Result<TaskSession, PortError> {
        Ok(Self::change_task_session(self, id, change)?)
    }

    fn insert_delivery(&self, delivery: &TaskDelivery) -> Result<(), PortError> {
        Ok(Self::insert_delivery(self, delivery)?)
    }

    fn set_delivery_session(
        &self,
        id: TaskDeliveryId,
        task_session_id: TaskSessionId,
    ) -> Result<(), PortError> {
        Ok(Self::set_delivery_session(self, id, task_session_id)?)
    }

    fn end_delivery(
        &self,
        id: TaskDeliveryId,
        reason: DeliveryEnd,
        at: Timestamp,
    ) -> Result<bool, PortError> {
        Ok(Self::end_delivery(self, id, reason, at)?)
    }

    fn open_deliveries(&self) -> Result<Vec<TaskDelivery>, PortError> {
        Ok(Self::open_deliveries(self)?)
    }
}

#[cfg(test)]
#[path = "port_adapters.tests.rs"]
mod tests;

impl SessionProcessStore for SessionProcessRepository {
    fn insert_open(
        &self,
        session_id: SessionId,
        kind: ProcessKind,
        process: &SessionProcess,
    ) -> Result<bool, PortError> {
        Ok(Self::insert_open(self, session_id, kind, process)?)
    }

    fn open_for_session(&self, session_id: SessionId) -> Result<Vec<StoredProcess>, PortError> {
        Ok(Self::open_for_session(self, session_id)?)
    }

    fn update_command(&self, id: i64, process: &SessionProcess) -> Result<(), PortError> {
        Ok(Self::update_command(self, id, process)?)
    }

    fn replace_cli(&self, id: i64, process: &SessionProcess) -> Result<(), PortError> {
        Ok(Self::replace_cli(self, id, process)?)
    }

    fn drop_helper(&self, id: i64) -> Result<(), PortError> {
        Ok(Self::drop_helper(self, id)?)
    }

    fn mark_helper_limit(&self, session_id: SessionId) -> Result<(), PortError> {
        Ok(Self::mark_helper_limit(self, session_id)?)
    }
}
