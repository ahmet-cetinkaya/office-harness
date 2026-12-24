// SPDX-License-Identifier: AGPL-3.0-or-later

mod action_recorder;
mod additions_store;
mod agent_store;
mod briefing;
mod ceo_guide_store;
mod check_host;
mod cli_adapter;
mod clock;
mod continue_names;
mod failure_reporter;
mod file_view;
mod finished_temp_store;
mod folder_check;
mod model_list_runner;
mod office_action_recorder;
mod process_probe;
mod project_store;
mod project_teams;
mod session_keys;
mod session_name_store;
mod session_presence;
mod session_process_store;
mod session_store;
mod session_titler;
mod settings_store;
mod sleep_gate;
mod status_command_runner;
mod task_store;
mod terminal_host;
mod worktree_manager;

pub use action_recorder::ActionRecorder;
pub use additions_store::AdditionsStore;
pub use agent_store::{AgentStore, SystemPromptWrite};
pub use briefing::{
    BriefingFactsSource, BriefingQueue, Briefings, CeoGuideSource, FactsByAgent,
    GivenBriefingStore, LateBriefingQueue, LateBriefings, SessionBriefings,
};
pub use ceo_guide_store::CeoGuideStore;
pub use check_host::CheckHost;
pub use cli_adapter::{CliAdapter, CliAdapters, InstructionsStart, RunVariables, SessionTracking};
pub use clock::Clock;
pub use continue_names::{ContinueNames, LateContinueNames};
pub use failure_reporter::FailureReporter;
pub use file_view::{DiffRequest, FileView, FileViewError};
pub use finished_temp_store::FinishedTempStore;
pub use folder_check::FolderCheck;
pub use model_list_runner::ModelListRunner;
pub use office_action_recorder::OfficeActionRecorder;
pub use process_probe::ProcessProbe;
pub use project_store::ProjectStore;
pub use project_teams::{LateProjectTeams, ProjectTeams};
pub use session_keys::SessionKeys;
pub use session_name_store::SessionNameStore;
pub use session_presence::{Presence, PresenceQuery, SessionPresence};
pub use session_process_store::SessionProcessStore;
pub use session_store::SessionStore;
pub use session_titler::{SessionTitler, TitleQuery};
pub use settings_store::SettingsStore;
pub use sleep_gate::SleepGate;
pub use status_command_runner::StatusCommandRunner;
pub use task_store::TaskStore;
pub use terminal_host::TerminalHost;
pub use worktree_manager::{
    CreatedWorktree, DEPENDENCY_LINKS_SUPPORTED, WorktreeCreate, WorktreeError, WorktreeInfo,
    WorktreeManager, WorktreeStatus,
};
