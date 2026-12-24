// SPDX-License-Identifier: AGPL-3.0-or-later

mod agent_command;
mod agent_language;
mod agent_worktree;
mod approved_settings;
mod archive_mark;
mod ceo_guide_text;
mod display_name;
mod entity_ids;
mod env_entry;
mod exit_result;
mod given_session_name;
mod keep_awake_row;
mod objective;
mod office_additions;
mod persona;
mod session_name;
mod settings;
mod setup_state;
mod system_prompt;
mod task_text;
mod temp_mark;
mod text_rules;

pub use agent_command::AgentCommand;
pub use agent_language::AgentLanguage;
pub use agent_worktree::{
    AgentWorktree, BRANCH_PREFIX, base_ref, branch_slug, free_branch_name, is_commit_id,
    is_office_branch_name,
};
pub use approved_settings::{
    AgentChangeMark, ApprovedField, ApprovedSettings, DefinitionApproval, DefinitionWrite,
    OwnChange, PendingValue,
};
pub use archive_mark::ArchiveMark;
pub use ceo_guide_text::{CEO_GUIDE_MAX_CHARS, CeoGuideText};
pub use display_name::DisplayName;
pub use entity_ids::{FinishedTempId, MachineId, SessionId, TaskDeliveryId, TaskSessionId};
pub use env_entry::{EnvEntry, RESERVED_ENV_PREFIX};
pub use exit_result::ExitResult;
pub use given_session_name::{GIVEN_SESSION_NAME_MAX_CHARS, GivenSessionName};
pub use keep_awake_row::KeepAwakeRow;
// The project id belongs to the shared kernel; the agent module re-exports it.
pub use kernel::ProjectId;
pub use objective::{OBJECTIVE_MAX_CHARS, Objective};
pub use office_additions::OfficeAdditions;
pub use persona::{PERSONA_MAX_CHARS, Persona};
pub use session_name::{SESSION_NAME_MAX_CHARS, SessionName};
pub use settings::{SettingKey, Settings};
pub use setup_state::setup_position;
pub use system_prompt::{SYSTEM_PROMPT_MAX_CHARS, SystemPrompt};
pub use task_text::{TASK_TEXT_MAX_CHARS, TaskSource, TaskText};
pub use temp_mark::{TempMark, creator_text, parse_creator};
