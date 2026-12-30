// SPDX-License-Identifier: AGPL-3.0-or-later

//! Adapters between modules. Modules never name each other's types, so the
//! host joins them here.

mod action_recorder;
mod agent_attachment_files;
mod agent_definition_bridge;
mod agent_line_bridge;
mod agent_meaning_search;
mod agent_named_path;
mod agent_status_bridge;
mod answer_bridge;
mod answer_outcomes;
mod answer_wake;
mod archive_bridges;
mod attachment_copy_folder;
mod backup_failpoints;
pub mod backup_mapping;
pub mod backup_rules;
mod board_directory;
mod board_journal;
mod briefing_facts;
mod briefing_watch;
mod call_folder;
mod change_entries;
mod commands_on_the_way;
mod current_sessions;
mod definition_agent_settings_source;
mod directive_bridges;
mod directive_wake;
mod document_intake;
mod hold_bridges;
mod hook_sessions;
mod hook_status_bridge;
mod idle_sleep_gate;
mod instructions_files;
mod kept_entry_journal;
mod meaning_host;
mod memory_news;
mod memory_reach;
mod memory_refusals;
mod memory_reminder;
mod memory_reviews;
mod memory_scopes;
mod model_list_bridge;
mod name_command_steps;
mod name_command_writer;
mod needs_you_answers;
mod needs_you_bridge;
mod needs_you_confirmations;
mod notification_bridge;
mod office_backup_bridge;
#[cfg(test)]
mod office_backup_fixtures;
mod office_backup_journal;
mod office_backup_rules_bridge;
mod office_data_folder;
mod office_import_plan;
mod options_retry;
mod pending_retries;
mod person_input;
mod person_message_relay;
mod person_refusal_journal;
mod person_reports;
mod place_change_bridges;
mod process_probe_bridge;
mod program_status_plan;
mod project_teams_bridge;
mod prompt_titles;
mod rate_limit_source;
mod redacting_stores;
mod reference_outcomes;
mod references_bridge;
mod reviewed_memories;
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
mod screen_asks;
mod secret_bridges;
mod session_confinement;
mod session_name_giver;
mod shared_service;
mod sign_in_watch;
mod status_command_bridge;
mod status_hook_files;
mod status_hook_launch;
mod status_hook_options;
mod stored_texts_bridge;
mod structure_agent_settings_source;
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
mod wait_tracker;
mod waiting_list_watch;
mod wake_book;

pub use action_recorder::{ActionRecorderBridge, take_recorded_events};
pub use agent_attachment_files::{WorkingFolder, open_agent_file};
pub use agent_definition_bridge::AgentDefinitionBridge;
pub use agent_line_bridge::AgentLineBridge;
pub use agent_meaning_search::AgentMeaningSearch;
pub use agent_named_path::{may_open_agent_folders, may_open_agent_path};
pub use agent_status_bridge::{AgentStatusBridge, StatusOrder, StoppingFlag};
pub use answer_bridge::{
    AcceptedAnswer, AnswerBridge, AnswerFailure, AnswerRequest, AnswerServices,
};
pub use answer_outcomes::AnswerOutcomesBridge;
pub use answer_wake::{AnswerWake, WakeStages};
pub use archive_bridges::{ArchiveAgentsBridge, ArchiveJournalBridge};
pub use attachment_copy_folder::COPY_FOLDER_NAME;
pub use board_directory::BoardDirectory;
pub use board_journal::{BoardJournal, MeaningChange};
pub use briefing_facts::{AppliedCeoGuide, BriefingFactsBridge};
pub use briefing_watch::{BriefingQueueBridge, spawn_briefing_watch};
pub use call_folder::CallFolder;
pub use current_sessions::{CurrentSessions, SessionChangeListener, SessionChanged};
pub use definition_agent_settings_source::DefinitionAgentSettings;
pub use directive_bridges::{
    BriefingTextsBridge, ContinueCheck, DirectiveJournalBridge, DirectiveReceiptBridge,
    DirectiveTargetBridge, DirectiveWriterBridge, TaskOrder, TempObjectiveBridge,
};
pub use directive_wake::{
    DirectiveWakeServices, DirectiveWakeSettler, DirectiveWakes, WakeRecorder,
};
pub use document_intake::{DocumentIntake, NOT_ONE_FILE};
pub use hold_bridges::{HoldJournalBridge, HoldNotifierBridge};
pub use hook_sessions::{
    DETAIL_PERMISSION_ASKED, DETAIL_TURN_FAILED, DETAIL_TURN_STOPPED, HelperAsks, HookSessions,
    HookState, SessionStart, StatusChannel, StatusSource, TypingBlock,
};
pub use hook_status_bridge::{HookStatusBridge, ProgramStatusFollower};
pub use idle_sleep_gate::{
    GOING_TO_SLEEP_LIMIT, GOING_TO_SLEEP_POLL, GateInputs, IdleRule, IdleSleepGate, SleepingAgents,
};
pub use instructions_files::InstructionsFiles;
pub use kept_entry_journal::KeptEntryJournal;
pub use meaning_host::{MeaningHost, MeaningOptions, MeaningStop, ModelInUse};
pub use memory_news::MemoryNews;
pub use memory_reach::MemoryReach;
pub use memory_refusals::{MemoryRefusals, RefusalRecord};
pub use memory_reminder::MemoryReminder;
pub use memory_reviews::{MemoryReviews, ReviewServices};
pub use memory_scopes::{DeleteTarget, DeleteTurn, EXPECTED_ENTRIES_FIELD, MemoryScopes};
pub use model_list_bridge::ModelListBridge;
pub use name_command_writer::NameCommandWriter;
pub use needs_you_bridge::{AgentNames, AnswerTurn, NeedsYouBridge};
pub use needs_you_confirmations::{
    ARCHIVED_REASON, DELETED_REASON, PROJECT_DELETED_REASON, TEAM_DELETED_REASON, outcome_line,
};
pub use notification_bridge::{NewReport, NotificationBridge, RetriedEnds};
pub use office_backup_bridge::{
    IdleTimeSink, OfficeBackupBridge, OfficeChange, OfficeChangePublisher,
};
pub use office_backup_journal::OfficeBackupJournal;
pub use office_backup_rules_bridge::OfficeRulesBridge;
pub use office_data_folder::DataFolderGuard;
pub use options_retry::{ExitWithOptions, OptionsExit, OptionsRetry};
pub use pending_retries::{
    OFFICE_ONLY_RETRY, PendingRetries, PendingRetry, RETRY_START_REQUEST, RETRY_WINDOW,
    RefusedOption, SpawnedRun,
};
pub use person_input::{DirectiveHold, PERSON_TYPING_PAUSE, PersonInput, PersonLine};
pub use person_message_relay::PersonMessageRelay;
pub use person_refusal_journal::PersonRefusalJournal;
pub use person_reports::PersonReportsBridge;
pub use place_change_bridges::{PlaceChangeJournalBridge, ProjectsBridge, TempAgentsBridge};
pub use process_probe_bridge::ProcessProbeBridge;
pub use project_teams_bridge::ProjectTeamsBridge;
pub use rate_limit_source::SettingsRateLimits;
pub use redacting_stores::{RedactingActionLog, RedactingProcessStore};
pub use reference_outcomes::{ReferenceOutcomesBridge, SETTLED_EVENT as REFERENCES_SETTLED_EVENT};
pub use references_bridge::{
    AcceptedReferences, ReferencesBridge, ReferencesFailure, ReferencesRequest, ReferencesServices,
};
pub use reviewed_memories::{ReviewedMemoriesBridge, memory_scope_of, reviewed_scope_of};
pub use role_requests::{AgentCreatorBridge, RoleRequestsBridge};
pub use saved_output::{SavedOutputError, SavedOutputs};
pub use schedule_agent_changes::{AgentChange, DELETED, kind_words};
pub use schedule_agent_settings_source::ScheduleAgentSettings;
pub use schedule_bridge::{RunAdoption, ScheduleBridge, ScheduleParts};
pub use schedule_cap_source::SettingsScheduleCap;
pub use schedule_links::{ScheduleLabels, ScheduledOutcomeRelay, lasting_agent};
pub use schedule_time::{ScheduleTime, SharedScheduleTime, SystemScheduleTime};
pub use screen_asks::{ScreenAskNotices, ScreenAsks};
pub use secret_bridges::{AgentDirectoryBridge, SecretJournal};
pub use session_confinement::{
    ConfinedLaunch, ConfinementParts, NotHiddenReason, Protection, ProtectionState,
    SessionConfinement, helper_launch,
};
pub use session_name_giver::{
    NameArrival, NameGiverParts, NameInCli, SWITCH_OFF_REFUSAL, SessionNameGiver,
};
pub use shared_service::shared_service_runs;
pub use sign_in_watch::{SignInEnds, SignInWatch, SignInWatchTiming};
pub use status_command_bridge::StatusCommandBridge;
pub use status_hook_files::{SETTINGS_OPTION, StatusHookFiles};
pub use status_hook_launch::{HOOK_SECRET_VARIABLE, HOOK_URL_VARIABLE, HookPlan, StatusHookLaunch};
pub use status_hook_options::status_options_offer;
pub use stored_texts_bridge::{SecretValuesBridge, StoredTextsBridge};
pub use structure_agent_settings_source::StructureAgentSettings;
pub use subtree_requests::{
    SubtreeRequestsBridge, delete_worktrees, subtree_worktrees, worktree_report,
};
pub use system_clock::{SteadyClock, SystemClock};
pub use task_bridges::TaskRegistryBridge;
pub use task_session_names::{TaskNameChecks, TaskSessionStores};
pub use task_session_opener::{OpenerServices, PendingApplyHook, TaskSessionOpenerBridge};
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
pub use typed_input::NOT_TYPED_NOTE;
pub use wait_tracker::{Change, StatusChange, WORK_BOUND_EXTRA, WaitTracker};
pub use waiting_list_watch::{WaitingListListener, spawn_waiting_list_watch};
pub use wake_book::{
    Claim, SettleKind, SettleMark, SettleScope, TicketKey, WakeBook, WakeCause, WakeEnded,
    WakeSettler, WakeStage, WakeTicket,
};
