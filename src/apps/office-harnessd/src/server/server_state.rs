// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use access_application::commands::authenticate_agent_call::AgentAuthenticationHandler;
use access_application::commands::authenticate_connection::AuthenticationHandler;
use agent_application::common::briefing_service::BriefingService;
use agent_application::queries::file_view::FileViewHandler;
use hierarchy_application::commands::hold::HoldService;
use hierarchy_application::commands::send_directive::SendDirectiveHandler;
use hierarchy_application::commands::send_report::SendReportHandler;
use hierarchy_application::queries::tree::TreeQuery;
use kernel::TextRedactor;
use tokio::sync::{Semaphore, watch};

use crate::bridges::{
    BoardJournal, DefinitionAgentSettings, DirectiveJournalBridge, NeedsYouBridge,
    NotificationBridge, ScheduleAgentSettings, SessionNameGiver, StructureAgentSettings,
};

use super::agent_requests::AgentGateway;
use super::answer_requests::AnswerGateway;
use super::archive_guard::ArchiveGuard;
use super::board_requests::BoardGateway;
use super::dispatcher::Dispatcher;
use super::event_hub::EventHub;
use super::hierarchy_requests::HierarchyGateway;
use super::hold_requests::HoldGateway;
use super::hook_requests::HookGateway;
use super::notification_requests::NotificationGateway;
use super::office_backup_requests::OfficeBackupGateway;
use super::protection_requests::ProtectionGateway;
use super::references_requests::ReferencesGateway;
use super::restart_signal::RestartSignal;
use super::resume_requests::ResumeGateway;
use super::schedule_requests::ScheduleGateway;
use super::secret_requests::SecretGateway;
use super::server_options::ServerOptions;
use super::temp_requests::TempGateway;
use super::template_requests::TemplateGateway;
use super::terminal_requests::TerminalGateway;
use super::waiting_requests::WaitingGateway;
use crate::bootstrap::{MemoryServices, ServerLog};
use crate::bridges::DocumentIntake;

/// What every connection needs; cloned for each of them.
#[derive(Clone)]
pub struct ServerState {
    pub port: u16,
    pub options: ServerOptions,
    pub authentication: AuthenticationHandler,
    pub agent_authentication: AgentAuthenticationHandler,
    pub dispatcher: Arc<Dispatcher>,
    pub terminals: Arc<TerminalGateway>,
    pub agents: AgentGateway,
    pub hierarchy: HierarchyGateway,
    /// The user's `hold.*` and `office.actions` requests. Only the user
    /// connection routes to it; the agent connection never does (0007).
    pub holds: HoldGateway,
    /// The gate the agent-call gateway asks before an office request runs.
    pub hold_service: Arc<HoldService>,
    /// Sends one directive from this agent to its member (FR-009), answered
    /// on the agent connections.
    pub send_directive: Arc<SendDirectiveHandler>,
    /// Sends `report.send` upward (0015).
    pub send_report: Arc<SendReportHandler>,
    /// The tree the agent-call gateway reads for the descendant rule
    /// (FR-008): a request an agent sends names an agent in its own subtree,
    /// or it never reaches a use case.
    pub hierarchy_tree: Arc<TreeQuery>,
    /// The briefing of each agent and the answer of "who am I" (0068 D10,
    /// D11).
    pub briefing: BriefingService,
    /// Tells the paths of an agent, a hook, and a terminal whether an agent
    /// is archived (0044 D10, D11).
    pub archive_guard: ArchiveGuard,
    /// Finds the folder that an agent works in now.
    pub agent_files: FileViewHandler,
    /// Journals the refusals the agent-call gateway itself rejects; the use
    /// case journals the attempts it runs.
    pub directive_journal: Arc<DirectiveJournalBridge>,
    /// The status-hook reports of the `claude` sessions (0024). The route
    /// answers with the session secret, never with the office token.
    pub hooks: HookGateway,
    /// The names that the answer to a prompt report carries (0102/FR-007).
    pub session_names: SessionNameGiver,
    pub notification: NotificationGateway,
    /// The user's `needs_you.answer` request, routed ahead of the
    /// notification gateway (0055).
    pub answer: AnswerGateway,
    /// The user's `agent.references.send` request (0091). The agent
    /// connection never routes it (0091/PB-5).
    pub references: ReferencesGateway,
    /// The user's `office.export.*` and `office.import.*` requests (0061).
    /// The agent connection never routes requests to it.
    pub office_backup: OfficeBackupGateway,
    /// The user's `office.protection` and `office.shared_service` requests
    /// (0080/FR-005, 0116/FR-001). The agent connection never routes requests
    /// to it.
    pub protection: ProtectionGateway,
    /// The user's `secret.*` requests and the agent's `secret.available` and
    /// `secret.get` (0026). Only the agent connection routes the second pair.
    pub secrets: SecretGateway,
    /// Replaces secret values in the text an agent sends, before any use case
    /// stores or passes it on (0026/FR-012).
    pub redactor: Arc<dyn TextRedactor>,
    /// The user's `template.*` requests. Only the user connection routes to
    /// it; the agent connection never does (0009).
    pub templates: TemplateGateway,
    /// The user's `resume.*` requests (0013). Only the user connection routes
    /// to it; the agent connection never does (A10).
    pub resume: ResumeGateway,
    /// The user's `temp.*` requests, and the ender that the done report of a
    /// temp calls (0020). The agent connection never routes requests to it.
    pub temps: TempGateway,
    /// Takes the documents of confirmed requests (0107).
    pub documents: Arc<DocumentIntake>,
    /// The user's `schedule.*` requests (0025). The agent connection never
    /// routes requests to it; the agent-call gateway refuses them.
    pub schedules: ScheduleGateway,
    /// The office settings that decide what an agent may do with schedules
    /// (0035).
    pub schedule_agent_settings: Arc<ScheduleAgentSettings>,
    /// The office setting that decides whether an agent edits definitions
    /// (0037).
    pub definition_agent_settings: Arc<DefinitionAgentSettings>,
    /// The office setting that decides whether an agent changes the office
    /// structure (0074).
    pub structure_agent_settings: Arc<StructureAgentSettings>,
    /// Taken by an agent's definition change and by the accept of a grant
    /// item from its fingerprint check to its approval, so no change lands
    /// between the values the person saw and the grant (0074 B1).
    pub definition_turn: Arc<tokio::sync::Mutex<()>>,
    /// Tells the person of a definition change by an agent (0037/FR-008).
    pub notifications: Arc<NotificationBridge>,
    /// Opens, decides, and lists the confirmation items of agents' requests
    /// (0074 D7).
    pub needs_you: Arc<NeedsYouBridge>,
    /// The `board.*` requests (0027). The user's connection routes them here;
    /// the agent connection reaches it only through the agent board path
    /// (0030), after the role, hold, and limit checks.
    pub board: BoardGateway,
    /// The memory of the projects and the teams (0100). The agent connection
    /// reaches it through `agent_memory`, after the hold and limit checks.
    pub memory: MemoryServices,
    /// The user's `directive.waiting.*` requests (0058). The agent
    /// connection never routes them: they are not in its allowlist.
    pub waiting: WaitingGateway,
    /// Writes the deletes of cards by agents into the action record (0030).
    pub board_journal: Arc<BoardJournal>,
    pub events: EventHub,
    /// Raised by `server.restart`.
    pub restart: RestartSignal,
    /// The latest token generation. A connection that authenticated with an
    /// older one closes.
    pub token_generations: watch::Receiver<u64>,
    /// Turns true when the server stops.
    pub shutdown: watch::Receiver<bool>,
    /// One permit per connection that may be in the handshake.
    pub handshake_permits: Arc<Semaphore>,
    pub log: ServerLog,
}
