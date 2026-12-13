// SPDX-License-Identifier: AGPL-3.0-or-later

//! Adapters between modules. Modules never name each other's types, so the
//! host joins them here.

mod action_recorder;
mod agent_definition_bridge;
mod agent_line_bridge;
mod agent_status_bridge;
mod board_directory;
mod board_journal;
mod definition_agent_settings_source;
mod directive_bridges;
mod hold_bridges;
mod hook_sessions;
mod hook_status_bridge;
mod idle_sleep_gate;
mod needs_you_bridge;
mod notification_bridge;
mod person_input;
mod person_refusal_journal;
mod person_reports;
mod place_change_bridges;
mod process_probe_bridge;
mod project_teams_bridge;
mod rate_limit_source;
mod redacting_stores;
mod role_requests;
mod saved_output;
mod schedule_agent_changes;
mod schedule_agent_settings_source;
mod schedule_bridge;
mod schedule_cap_source;
mod schedule_links;
mod schedule_maker;
mod schedule_run_job;
mod schedule_time;
mod secret_bridges;
mod sign_in_watch;
mod status_command_bridge;
mod status_hook_files;
mod status_line_settings;
mod subtree_requests;
mod system_clock;
mod task_bridges;
mod task_session_names;
mod task_session_opener;
mod temp_ender;
mod temp_endings;
mod temp_hooks;
mod temp_ledger;
mod temp_run_job;
mod template_create;
mod template_create_error;
mod template_plan;
mod terminal_events;
mod terminal_host;
mod terminal_launcher;
mod typed_input;
mod usage_service;
mod usage_session;
mod usage_snapshot;
mod usage_worker;
mod wait_tracker;
mod waiting_list_watch;

pub use action_recorder::{ActionRecorderBridge, take_recorded_events};
pub use agent_definition_bridge::AgentDefinitionBridge;
pub use agent_line_bridge::AgentLineBridge;
pub use agent_status_bridge::{AgentStatusBridge, StatusOrder, StoppingFlag};
pub use board_directory::BoardDirectory;
pub use board_journal::BoardJournal;
pub use definition_agent_settings_source::DefinitionAgentSettings;
pub use directive_bridges::{
    DirectiveJournalBridge, DirectiveReceiptBridge, DirectiveTargetBridge, DirectiveWriterBridge,
    TaskOrder, TempObjectiveBridge,
};
pub use hold_bridges::{HoldJournalBridge, HoldNotifierBridge};
pub use hook_sessions::{
    DETAIL_PERMISSION_ASKED, DETAIL_TURN_FAILED, DETAIL_TURN_STOPPED, HookSessions, HookState,
    StatusSource, TypingBlock,
};
pub use hook_status_bridge::HookStatusBridge;
pub use idle_sleep_gate::{GateInputs, IdleRule, IdleSleepGate, SleepingAgents};
pub use needs_you_bridge::{AgentNames, NeedsYouBridge};
pub use notification_bridge::NotificationBridge;
pub use person_input::{DirectiveHold, PERSON_TYPING_PAUSE, PersonInput};
pub use person_refusal_journal::PersonRefusalJournal;
pub use person_reports::PersonReportsBridge;
pub use place_change_bridges::{PlaceChangeJournalBridge, ProjectsBridge, TempAgentsBridge};
pub use process_probe_bridge::ProcessProbeBridge;
pub use project_teams_bridge::ProjectTeamsBridge;
pub use rate_limit_source::SettingsRateLimits;
pub use redacting_stores::{RedactingActionLog, RedactingProcessStore};
pub use role_requests::{AgentCreatorBridge, RoleRequestsBridge};
pub use saved_output::{SavedOutputError, SavedOutputs};
pub use schedule_agent_changes::{AgentChange, DELETED, kind_words};
pub use schedule_agent_settings_source::ScheduleAgentSettings;
pub use schedule_bridge::{ScheduleBridge, ScheduleParts};
pub use schedule_cap_source::SettingsScheduleCap;
pub use schedule_links::{ScheduleLabels, ScheduledOutcomeRelay, lasting_agent};
pub use schedule_time::{ScheduleTime, SharedScheduleTime, SystemScheduleTime};
pub use secret_bridges::{AgentDirectoryBridge, SecretJournal};
pub use sign_in_watch::{SignInEnds, SignInWatch, SignInWatchTiming};
pub use status_command_bridge::StatusCommandBridge;
pub use status_hook_files::{
    HOOK_SECRET_VARIABLE, HookPlan, OfficeSettingsFile, SETTINGS_OPTION, SessionPlace,
    StatusHookFiles, helper_command,
};
pub use status_line_settings::{PersonStatusLine, StatusLineOutcome, status_line_on_this_system};
pub use subtree_requests::{
    SubtreeRequestsBridge, delete_worktrees, subtree_worktrees, worktree_report,
};
pub use system_clock::{SteadyClock, SystemClock};
pub use task_bridges::TaskRegistryBridge;
pub use task_session_names::{TaskNameChecks, TaskSessionStores};
pub use task_session_opener::{OpenerServices, TaskSessionOpenerBridge};
pub use temp_ender::{EndOrder, EndOutcome, EndReason, TempEnder};
pub use temp_endings::{CreatingGuard, END_CHECK_REQUEST, ENDING_MESSAGE, TempEndings};
pub use temp_hooks::TempHooks;
pub use temp_ledger::{
    EndNote, KeptWork, TEMP_CHANGED_EVENT, TempLedger, TempSnapshot, temp_changed_event,
};
pub use template_create::{CreatedAgent, DirectPlace, TeamCreation, TemplateCreateBridge};
pub use template_create_error::TemplateCreateError;
pub use terminal_events::{AgentTerminalEvent, HeldLine, TerminalEvents};
pub use terminal_host::{AgentCalls, CallHelper, TerminalHostBridge};
pub use terminal_launcher::{
    LaunchError, LaunchOutcome, LaunchRequest, PrepareRequest, PreparedProgram, SpawnRequest,
    TerminalLauncher,
};
pub use usage_service::{
    AgentCallback, ClaudeFolders, FailureCallback, RecordReads, StoreAgentNames, UsageKind,
    UsageService, UsageServiceParts, UsageSessionStart, UsageTiming, ZoneSource,
};
pub use wait_tracker::{Change, StatusChange, WORK_BOUND_EXTRA, WaitTracker};
pub use waiting_list_watch::spawn_waiting_list_watch;
