// SPDX-License-Identifier: AGPL-3.0-or-later

//! Gives the new name of a renamed session to its CLI and reads it back
//! (0102 D5 to D7): by the title command of the CLI, by a name command in the
//! directive queue, by the answer to its next prompt report, or by the start
//! option of a continue. It also says when the CLI gets a name that it does
//! not show yet (0109).

use std::sync::{Arc, OnceLock, Weak};
use std::thread;
use std::time::{Duration, Instant};

use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::continuation::adapter_of;
use agent_application::common::interfaces::{
    CliAdapters, ContinueNames, SessionNameStore, SessionTitler,
};
use agent_application::common::models::{AgentAction, RenameWay, StoredSessionName};
use agent_application::common::session_launcher::SessionLauncher;
use agent_domain::entities::{Agent, Session};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::SessionId;
use hierarchy_application::TreeQuery;
use hierarchy_application::commands::send_directive::{
    SendDirectiveHandler, Sender, WaitingDirective,
};
use hierarchy_application::common::ports::{NameCommandEnd, NameCommands, NameTyping};
use hierarchy_domain::Role;
use kernel::{Actor, AgentId};

use super::commands_on_the_way::CommandsOnTheWay;
use super::name_command_steps::NameCommandSteps;
use super::name_command_writer::{NameCommandWriter, NamePaste, PASTE_MODE_OFF};
use super::prompt_titles::PromptTitles;
use super::task_session_names::{
    KEPT_IN_OFFICE, NAMED_IN_CLI, NO_TITLE, OTHER_TITLE, TaskNameChecks, TaskSessionStores,
};
use super::{HookSessions, StructureAgentSettings};

/// The reason of every structure request while the switch is off (0074/FR-006).
pub const SWITCH_OFF_REFUSAL: &str =
    "the person switched off agent changes of the office structure";

const NAME_CLEARED: &str = "the person cleared the name of the session";
const NAME_SHOWN_ALREADY: &str = "the CLI shows the name already";
const NOT_RUNNING: &str = "the agent does not run";
const NO_CLI_SESSION: &str = "the CLI has not stored the session yet";
const NO_NAMES: &str = "the office cannot name a session of this CLI";
const NO_SETTINGS_FILE: &str = "the session runs without the settings file of the office, so the CLI gets the name when the session continues";
const OTHER_SESSION: &str = "another session is the current one";
const LOST_ROLE: &str = "the asking agent is no longer a CEO or a team lead";
const NOT_CONNECTED: &str = "the directive queue is not available";

/// How long the office looks for the name in the data of the CLI
/// (0102/FR-004).
const READ_BACK_LIMIT: Duration = Duration::from_secs(10);
const READ_BACK_POLL: Duration = Duration::from_millis(500);

/// Whether the CLI shows the name of the session (0102/FR-004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameInCli {
    Shown,
    /// The CLI gets the name when the agent is free or gets its next message.
    Waiting,
    /// Only the office has the name, for this reason.
    OfficeOnly(String),
}

impl NameInCli {
    fn office_only(reason: impl Into<String>) -> Self {
        Self::OfficeOnly(reason.into())
    }
}

/// When the CLI gets a name that it does not show yet (0109).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameArrival {
    /// The name command waits in the directive queue, or is on its way.
    WhenFree,
    /// The answer to the next prompt report carries it.
    WithNextMessage,
    /// The start option of the next continue carries it.
    AtNextContinue,
}

impl NameArrival {
    /// The word of the wire.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WhenFree => "when_free",
            Self::WithNextMessage => "with_next_message",
            Self::AtNextContinue => "at_next_continue",
        }
    }
}

/// What the giver reads and writes.
pub struct NameGiverParts {
    pub stores: TaskSessionStores,
    pub names: Arc<dyn SessionNameStore>,
    pub adapters: Arc<dyn CliAdapters>,
    /// Says where the CLI of a running agent keeps its sessions.
    pub launcher: SessionLauncher,
    pub titler: Arc<dyn SessionTitler>,
    pub writer: NameCommandWriter,
    pub hooks: HookSessions,
    /// The checks of the first name of a task session, which a rename ends.
    pub name_checks: TaskNameChecks,
    /// Held while a line is built from the stored name and typed, so that no
    /// secret is saved in between.
    pub texts: BriefingTextGate,
    pub switch: StructureAgentSettings,
    pub tree: Arc<TreeQuery>,
}

/// Clones share one record.
#[derive(Clone)]
pub struct SessionNameGiver {
    parts: Arc<NameGiverParts>,
    titles: PromptTitles,
    steps: NameCommandSteps,
    on_the_way: CommandsOnTheWay,
    /// The queue holds the giver, so the link back is weak.
    queue: Arc<OnceLock<Weak<SendDirectiveHandler>>>,
}

/// One session whose name a CLI should show.
struct NamedRun {
    agent: Agent,
    run: Session,
    cli_session_id: String,
}

impl SessionNameGiver {
    #[must_use]
    pub fn new(parts: NameGiverParts) -> Self {
        Self {
            parts: Arc::new(parts),
            titles: PromptTitles::default(),
            steps: NameCommandSteps::default(),
            on_the_way: CommandsOnTheWay::default(),
            queue: Arc::default(),
        }
    }

    /// Connects the queue of the name commands. Only the first call counts.
    pub fn connect_queue(&self, queue: &Arc<SendDirectiveHandler>) {
        let _ = self.queue.set(Arc::downgrade(queue));
    }

    /// Gives the stored name of the current session of `agent_id`, which
    /// `actor` just renamed, to its CLI. It waits at most 10 seconds, so the
    /// caller holds no lock.
    #[must_use]
    pub fn give(&self, agent_id: AgentId, actor: Actor) -> NameInCli {
        self.try_give(agent_id, actor)
            .unwrap_or_else(NameInCli::OfficeOnly)
    }

    fn try_give(&self, agent_id: AgentId, actor: Actor) -> Result<NameInCli, String> {
        let agent = self.agent(agent_id)?;
        let run = self.current_run(agent_id)?.ok_or(NO_CLI_SESSION)?;
        if let Some(task_session_id) = run.task_session_id {
            self.parts.name_checks.forget(agent_id, task_session_id);
        }
        // In this order: the end of an older command can still write a title
        // until the command counts as overtaken.
        self.on_the_way.renamed(agent_id);
        self.titles.forget(agent_id);
        let stored = self.stored_name(run.id)?;
        let is_cleared = actor == Actor::User && !stored.is_named_by_person;
        let Some(name) = stored.name.filter(|_| !is_cleared) else {
            self.withdraw(agent_id, NAME_CLEARED);
            return Ok(if stored.is_in_cli {
                NameInCli::Shown
            } else {
                NameInCli::office_only(NAME_CLEARED)
            });
        };
        if stored.is_in_cli {
            self.withdraw(agent_id, NAME_SHOWN_ALREADY);
            return Ok(NameInCli::Shown);
        }
        if !agent.status.is_running() {
            return Err(NOT_RUNNING.to_owned());
        }
        let way = self.rename_way(&agent)?;
        if way.typed_command(actor == Actor::User).is_some() {
            let run_id = run.id;
            let queued = self.queue_command(&named_run(agent, run)?, actor);
            return Ok(queued
                .unwrap_or_else(|reason| self.without_command(agent_id, run_id, actor, reason)));
        }
        match way {
            RenameWay::PromptAnswer { .. } => self.wait_for_prompt(agent_id, run.id, actor),
            RenameWay::Title => self.set_title(&named_run(agent, run)?, &name, actor),
            RenameWay::Typed { .. } | RenameWay::OfficeOnly => Err(NO_NAMES.to_owned()),
        }
    }

    /// When the CLI gets the name of the session `session` of `agent_id`, or
    /// `None` when the office has no way left or another session is the
    /// current one. The caller knows that the CLI does not show the name.
    #[must_use]
    pub fn arrival(&self, agent_id: AgentId, session: &str) -> Option<NameArrival> {
        let run = self.current_run(agent_id).ok()??;
        if run.id.to_string() != session {
            return None;
        }
        let is_queued = self
            .queue()
            .is_some_and(|queue| queue.has_waiting_rename(agent_id, session));
        if is_queued || (run.is_running() && self.on_the_way.has(agent_id, session)) {
            return Some(NameArrival::WhenFree);
        }
        // A name can still wait for a prompt report of a run that ended.
        if run.is_running() && self.has_title_for(agent_id, session) {
            return Some(NameArrival::WithNextMessage);
        }
        let agent = self.agent(agent_id).ok()?;
        adapter_of(&*self.parts.adapters, &agent.command)
            .is_ok_and(|adapter| adapter.session_naming().is_start_option())
            .then_some(NameArrival::AtNextContinue)
    }

    /// The state after the name command could not give the name, for `reason`:
    /// a CLI that also takes a name with a prompt report gets it there (0109).
    fn without_command(
        &self,
        agent_id: AgentId,
        run_id: SessionId,
        actor: Actor,
        reason: String,
    ) -> NameInCli {
        let is_answered_later = self
            .agent(agent_id)
            .and_then(|agent| self.rename_way(&agent))
            .is_ok_and(|way| matches!(way, RenameWay::PromptAnswer { .. }));
        if !is_answered_later {
            return NameInCli::OfficeOnly(reason);
        }
        self.wait_for_prompt(agent_id, run_id, actor)
            .unwrap_or(NameInCli::OfficeOnly(reason))
    }

    /// As `without_command`, for the queued command `entry`. A command that a
    /// later rename overtook leaves the name to that rename.
    fn without_queued_command(
        &self,
        entry: &WaitingDirective,
        run_id: SessionId,
        reason: String,
    ) -> NameInCli {
        let state = self.on_the_way.while_latest(entry, || {
            self.without_command(entry.target, run_id, actor_of(entry.sender), reason)
        });
        state.unwrap_or(NameInCli::Waiting)
    }

    fn wait_for_prompt(
        &self,
        agent_id: AgentId,
        run_id: SessionId,
        actor: Actor,
    ) -> Result<NameInCli, String> {
        if !self.parts.hooks.posts_reports(agent_id) {
            return Err(NO_SETTINGS_FILE.to_owned());
        }
        self.titles.wait(agent_id, run_id, actor);
        Ok(NameInCli::Waiting)
    }

    fn set_title(&self, named: &NamedRun, name: &str, actor: Actor) -> Result<NameInCli, String> {
        let place = self
            .parts
            .launcher
            .place_of(&named.agent)
            .map_err(|error| error.to_string())?;
        let set = self
            .parts
            .titler
            .set_title(&place.query(&named.cli_session_id, name));
        Ok(self.settle(named, name, actor, set))
    }

    fn queue_command(&self, named: &NamedRun, actor: Actor) -> Result<NameInCli, String> {
        let queue = self.queue().ok_or(NOT_CONNECTED)?;
        let asker = match actor {
            Actor::Agent(asker) => Some(asker),
            Actor::User | Actor::Office | Actor::Schedule(_) => None,
        };
        let entry_id = queue
            .queue_rename(named.agent.id, &named.run.id.to_string(), asker)
            .map_err(|error| error.to_string())?;
        if named.agent.status != AgentStatus::WaitingForInput {
            return Ok(NameInCli::Waiting);
        }
        Ok(self.steps.wait_for_end(entry_id))
    }

    fn withdraw(&self, agent_id: AgentId, reason: &str) {
        if let Some(queue) = self.queue() {
            queue.withdraw_rename(agent_id, reason);
        }
    }

    fn queue(&self) -> Option<Arc<SendDirectiveHandler>> {
        self.queue.get()?.upgrade()
    }

    /// The name that the answer to a prompt report of `session` may carry
    /// (0102 D5b). It reads one row, so the caller bounds the wait.
    #[must_use]
    pub fn title_for(&self, agent_id: AgentId, session: &str) -> Option<String> {
        let run_id = self.titles.run_of(agent_id, session)?;
        self.stored_name(run_id).ok()?.name
    }

    /// True while a name waits for the next prompt report of `session`.
    #[must_use]
    pub fn has_title_for(&self, agent_id: AgentId, session: &str) -> bool {
        self.titles.run_of(agent_id, session).is_some()
    }

    /// The answer to a prompt report of `session` carries `name`: the office
    /// looks for it in the data of the CLI. The look holds no caller.
    pub fn title_answered(&self, agent_id: AgentId, session: &str, name: String) {
        let Some(run_id) = self.titles.run_of(agent_id, session) else {
            return;
        };
        let Some(answer) = self.titles.answered(agent_id, run_id) else {
            return;
        };
        let giver = self.clone();
        thread::spawn(move || {
            let Ok(named) = giver.running(agent_id, run_id) else {
                return;
            };
            let read = giver.read_back(&named, &name);
            if read.is_err() && !answer.is_last {
                return;
            }
            let _ = giver.settle(&named, &name, answer.actor, read);
        });
    }

    /// Looks in the data of the CLI until it shows exactly `name`, or says why
    /// it does not within the limit. No text of the CLI is in the reason.
    fn read_back(&self, named: &NamedRun, name: &str) -> Result<(), String> {
        let place = self
            .parts
            .launcher
            .place_of(&named.agent)
            .map_err(|error| error.to_string())?;
        let query = place.presence_query(&named.cli_session_id);
        let deadline = Instant::now() + READ_BACK_LIMIT;
        loop {
            let not_shown = match self.parts.titler.stored_title(&query) {
                Ok(Some(title)) if title == name => return Ok(()),
                Ok(Some(_)) => OTHER_TITLE.to_owned(),
                Ok(None) => NO_TITLE.to_owned(),
                Err(reason) => reason,
            };
            if Instant::now() + READ_BACK_POLL >= deadline {
                return Err(not_shown);
            }
            thread::sleep(READ_BACK_POLL);
        }
    }

    /// Stores and records whether the CLI shows `name`. A session that has
    /// another name by now is left alone.
    fn settle(
        &self,
        named: &NamedRun,
        name: &str,
        actor: Actor,
        read: Result<(), String>,
    ) -> NameInCli {
        let failure = match read {
            Ok(()) => match self.parts.names.mark_in_cli(named.run.id, name) {
                Ok(true) => {
                    self.titles.shown(named.agent.id, named.run.id);
                    None
                }
                Ok(false) => return NameInCli::Waiting,
                Err(error) => Some(error.to_string()),
            },
            Err(reason) => Some(reason),
        };
        let (action, outcome) = if failure.is_none() {
            (AgentAction::TaskSessionNamed, NAMED_IN_CLI)
        } else {
            (AgentAction::TaskNameInOffice, KEPT_IN_OFFICE)
        };
        let detail = format!("session \"{name}\", {outcome}");
        self.parts.stores.record_as(
            actor,
            &[named.agent.id],
            action,
            failure.as_deref(),
            &detail,
        );
        failure.map_or(NameInCli::Shown, NameInCli::OfficeOnly)
    }

    fn agent(&self, agent_id: AgentId) -> Result<Agent, String> {
        let found = self.parts.stores.agents.find(agent_id);
        found
            .map_err(|error| error.to_string())?
            .ok_or_else(|| NOT_RUNNING.to_owned())
    }

    /// The latest run of the agent, when its CLI started.
    fn current_run(&self, agent_id: AgentId) -> Result<Option<Session>, String> {
        let latest = self.parts.stores.sessions.latest_for_agent(agent_id);
        Ok(latest
            .map_err(|error| error.to_string())?
            .filter(Session::has_started))
    }

    /// The session of `run_id`, while it is the current one of its agent.
    fn running(&self, agent_id: AgentId, run_id: SessionId) -> Result<NamedRun, String> {
        let agent = self.agent(agent_id)?;
        let run = self
            .current_run(agent_id)?
            .filter(|run| run.id == run_id)
            .ok_or(OTHER_SESSION)?;
        named_run(agent, run)
    }

    fn stored_name(&self, run_id: SessionId) -> Result<StoredSessionName, String> {
        let stored = self.parts.names.name_of(run_id);
        stored
            .map_err(|error| error.to_string())?
            .ok_or_else(|| NO_CLI_SESSION.to_owned())
    }

    fn rename_way(&self, agent: &Agent) -> Result<RenameWay, String> {
        adapter_of(&*self.parts.adapters, &agent.command)
            .map(|adapter| adapter.rename_way())
            .map_err(|error| error.to_string())
    }

    fn has_lost_role(&self, asker: AgentId) -> bool {
        let rows = self.parts.tree.store_snapshot().unwrap_or_default();
        !rows
            .iter()
            .any(|row| row.agent_id == asker && matches!(row.role, Some(Role::Ceo | Role::Lead)))
    }

    /// Builds the line from the stored name and pastes it as one step against
    /// the change of a secret (0102/FR-008), then sends or removes it.
    fn type_line(&self, target: AgentId, is_by_person: bool) -> Result<NameTyping, String> {
        let agent = self.agent(target)?;
        let Some(command) = self.rename_way(&agent)?.typed_command(is_by_person) else {
            return Ok(NameTyping::OfficeOnly(NO_NAMES.to_owned()));
        };
        let run = self.current_run(target)?.ok_or(OTHER_SESSION)?;
        let held = self.parts.texts.hold();
        let Some(name) = self.stored_name(run.id)?.name else {
            return Ok(NameTyping::OfficeOnly(NAME_CLEARED.to_owned()));
        };
        let pasted = self.parts.writer.paste(target, command, &name)?;
        drop(held);
        match pasted {
            NamePaste::Pasted(pasted) => self.parts.writer.settle(target, pasted),
            NamePaste::PasteModeOff => Ok(NameTyping::OfficeOnly(PASTE_MODE_OFF.to_owned())),
            NamePaste::LineInUse => Ok(NameTyping::LineInUse),
        }
    }

    /// Reads back the name of a name command that was sent.
    fn settle_sent_command(&self, entry: &WaitingDirective) -> Result<NameInCli, String> {
        let run = self.run_of(entry)?;
        let name = self.stored_name(run.id)?.name.ok_or(NAME_CLEARED)?;
        let named = self.running(entry.target, run.id)?;
        let actor = actor_of(entry.sender);
        let read = self.read_back(&named, &name);
        let Err(reason) = &read else {
            return Ok(self.settle(&named, &name, actor, read));
        };
        // Before the record: a client reads the sessions again on it.
        let state = self.without_queued_command(entry, run.id, reason.clone());
        self.on_the_way.ended(entry);
        let _ = self.settle(&named, &name, actor, read);
        Ok(state)
    }

    /// The renamed session of `entry`, while it is the current one.
    fn run_of(&self, entry: &WaitingDirective) -> Result<Session, String> {
        let rename = entry.origin.rename().ok_or(OTHER_SESSION)?;
        self.current_run(entry.target)?
            .filter(|run| run.id.to_string() == rename.run_id)
            .ok_or_else(|| OTHER_SESSION.to_owned())
    }
}

fn named_run(agent: Agent, run: Session) -> Result<NamedRun, String> {
    let cli_session_id = run
        .cli_session_id
        .clone()
        .ok_or_else(|| NO_CLI_SESSION.to_owned())?;
    Ok(NamedRun {
        agent,
        run,
        cli_session_id,
    })
}

fn actor_of(sender: Sender) -> Actor {
    match sender {
        Sender::Agent(agent_id) => Actor::Agent(agent_id),
        Sender::Schedule(schedule_id) => Actor::Schedule(schedule_id),
        Sender::Person => Actor::User,
        Sender::Office => Actor::Office,
    }
}

impl NameCommands for SessionNameGiver {
    /// A read that fails refuses the command: nothing is typed on a guess.
    fn refusal(&self, entry: &WaitingDirective) -> Option<String> {
        entry.origin.rename()?;
        if let Err(reason) = self.run_of(entry) {
            return Some(reason);
        }
        let Sender::Agent(asker) = entry.sender else {
            return None;
        };
        if !self.parts.switch.agents_change_structure() {
            return Some(SWITCH_OFF_REFUSAL.to_owned());
        }
        self.has_lost_role(asker).then(|| LOST_ROLE.to_owned())
    }

    fn type_command(&self, entry: &WaitingDirective) -> Result<NameTyping, String> {
        self.on_the_way.typing_began(entry);
        self.steps.typing_began(entry.entry_id);
        let typing = self.type_line(entry.target, entry.sender == Sender::Person)?;
        if typing == NameTyping::LineInUse {
            self.steps.ended(entry.entry_id, NameInCli::Waiting);
        }
        Ok(typing)
    }

    fn ended(&self, entry: &WaitingDirective, end: NameCommandEnd) {
        let not_sent = match end {
            NameCommandEnd::Submitted => None,
            NameCommandEnd::Withdrawn(reason) => Some(NameInCli::OfficeOnly(reason)),
            NameCommandEnd::NotGiven(reason) => Some(match self.run_of(entry) {
                Ok(run) => self.without_queued_command(entry, run.id, reason),
                Err(_) => NameInCli::OfficeOnly(reason),
            }),
        };
        if let Some(state) = not_sent {
            self.on_the_way.ended(entry);
            return self.steps.ended(entry.entry_id, state);
        }
        let (giver, entry) = (self.clone(), entry.clone());
        // The read back takes up to 10 seconds; the delivery of other
        // directives does not wait for it.
        thread::spawn(move || {
            let state = giver
                .settle_sent_command(&entry)
                .unwrap_or_else(NameInCli::OfficeOnly);
            giver.on_the_way.ended(&entry);
            giver.steps.ended(entry.entry_id, state);
        });
    }
}

impl ContinueNames for SessionNameGiver {
    fn name_to_give(&self, run_id: SessionId) -> Option<String> {
        let stored = self.stored_name(run_id).ok()?;
        stored.name.filter(|_| !stored.is_in_cli)
    }

    /// The look holds no start. A CLI that does not show the name after its
    /// start gets it once more with the answer to the next prompt report.
    fn given(&self, agent_id: AgentId, run_id: SessionId) {
        let giver = self.clone();
        thread::spawn(move || {
            let Ok(named) = giver.running(agent_id, run_id) else {
                return;
            };
            let Some(name) = giver.name_to_give(run_id) else {
                return;
            };
            let read = giver.read_back(&named, &name);
            if giver.name_to_give(run_id).as_ref() != Some(&name) {
                return;
            }
            let is_answered_later = read.is_err()
                && matches!(
                    giver.rename_way(&named.agent),
                    Ok(RenameWay::PromptAnswer { .. })
                );
            if is_answered_later {
                let _ = giver.wait_for_prompt(agent_id, run_id, Actor::Office);
                return;
            }
            let _ = giver.settle(&named, &name, Actor::Office, read);
        });
    }
}
