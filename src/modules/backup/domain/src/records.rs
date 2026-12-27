// SPDX-License-Identifier: AGPL-3.0-or-later

//! The records of the export file. Field order is the key order of the file.
//! Every record refuses an unknown key; a field that a later version adds
//! must be `#[serde(default)]` so that a version 1 file still reads.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::format::{FORMAT_NAME, FORMAT_VERSION, MEMORY_VERSION, TEAM_WITHOUT_LEAD_VERSION};
use crate::links::Link;

/// Unix milliseconds, the stored form of every time column.
pub type UnixMillis = i64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfficeDocument {
    pub format: String,
    pub version: u32,
    pub counts: Counts,
    pub settings: Settings,
    pub projects: Vec<Project>,
    pub agents: Vec<Agent>,
    pub teams: Vec<Team>,
    pub templates: Vec<Template>,
    pub schedules: Vec<Schedule>,
    pub cards: Vec<Card>,
    pub tasks: Vec<Task>,
    pub task_sessions: Vec<TaskSession>,
    /// Only a file of `MEMORY_VERSION` has this section.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub memory_entries: Vec<MemoryEntry>,
}

impl OfficeDocument {
    /// A document of this format and version with no record.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            format: FORMAT_NAME.to_owned(),
            version: FORMAT_VERSION,
            counts: Counts::default(),
            settings: Settings::default(),
            projects: Vec::new(),
            agents: Vec::new(),
            teams: Vec::new(),
            templates: Vec::new(),
            schedules: Vec::new(),
            cards: Vec::new(),
            tasks: Vec::new(),
            task_sessions: Vec::new(),
            memory_entries: Vec::new(),
        }
    }

    /// Sets `version` to the oldest one that can carry the records.
    pub fn refresh_version(&mut self) {
        let has_review = |schedule: &Schedule| schedule.reviewed_scope.is_some();
        self.version = if !self.memory_entries.is_empty() || self.schedules.iter().any(has_review) {
            MEMORY_VERSION
        } else if self.teams.iter().any(|team| team.lead.is_none()) {
            TEAM_WITHOUT_LEAD_VERSION
        } else {
            FORMAT_VERSION
        };
    }

    /// Sets `counts` from the records that the document holds.
    pub fn refresh_counts(&mut self) {
        self.counts = Counts::of(self);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    pub projects: u64,
    pub agents: u64,
    pub teams: u64,
    pub templates: u64,
    pub schedules: u64,
    pub cards: u64,
    pub tasks: u64,
    pub task_sessions: u64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub memory_entries: u64,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde calls it with a reference"
)]
const fn is_zero(count: &u64) -> bool {
    *count == 0
}

impl Counts {
    #[must_use]
    pub fn of(document: &OfficeDocument) -> Self {
        Self {
            projects: document.projects.len() as u64,
            agents: document.agents.len() as u64,
            teams: document.teams.len() as u64,
            templates: document.templates.len() as u64,
            schedules: document.schedules.len() as u64,
            cards: document.cards.len() as u64,
            tasks: document.tasks.len() as u64,
            task_sessions: document.task_sessions.len() as u64,
            memory_entries: document.memory_entries.len() as u64,
        }
    }
}

/// The carried settings, each as the stored text of its key. A key that is
/// not carried (a shortcut, the last view, the editor) is an unknown field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quiet_period_ms: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_line_limit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_grace_ms: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_sleep_minutes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hook_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree_dependency_links: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temp_cap: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temp_idle_minutes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_cap: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_schedules_per_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents_manage_schedules: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents_edit_definitions: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_directives_per_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_directives_per_target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_creates_per_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_lifecycle_per_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_reports_per_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_secret_reads_per_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_board_changes_per_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_schedule_changes_per_agent: Option<String>,
}

impl Settings {
    /// Every carried key with the stored text this document holds for it
    /// (`None` when the file does not set it), in the order of the file.
    #[must_use]
    pub fn entries(&self) -> [(&'static str, Option<&str>); 20] {
        [
            ("quiet_period_ms", self.quiet_period_ms.as_deref()),
            ("output_line_limit", self.output_line_limit.as_deref()),
            ("stop_grace_ms", self.stop_grace_ms.as_deref()),
            ("idle_sleep_minutes", self.idle_sleep_minutes.as_deref()),
            ("hook_status", self.hook_status.as_deref()),
            (
                "worktree_dependency_links",
                self.worktree_dependency_links.as_deref(),
            ),
            ("temp_cap", self.temp_cap.as_deref()),
            ("temp_idle_minutes", self.temp_idle_minutes.as_deref()),
            ("schedule_cap", self.schedule_cap.as_deref()),
            (
                "limit_schedules_per_agent",
                self.limit_schedules_per_agent.as_deref(),
            ),
            (
                "agents_manage_schedules",
                self.agents_manage_schedules.as_deref(),
            ),
            (
                "agents_edit_definitions",
                self.agents_edit_definitions.as_deref(),
            ),
            (
                "limit_directives_per_agent",
                self.limit_directives_per_agent.as_deref(),
            ),
            (
                "limit_directives_per_target",
                self.limit_directives_per_target.as_deref(),
            ),
            (
                "limit_creates_per_agent",
                self.limit_creates_per_agent.as_deref(),
            ),
            (
                "limit_lifecycle_per_agent",
                self.limit_lifecycle_per_agent.as_deref(),
            ),
            (
                "limit_reports_per_agent",
                self.limit_reports_per_agent.as_deref(),
            ),
            (
                "limit_secret_reads_per_agent",
                self.limit_secret_reads_per_agent.as_deref(),
            ),
            (
                "limit_board_changes_per_agent",
                self.limit_board_changes_per_agent.as_deref(),
            ),
            (
                "limit_schedule_changes_per_agent",
                self.limit_schedule_changes_per_agent.as_deref(),
            ),
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    #[serde(rename = "ref")]
    pub reference: String,
    pub name: String,
    pub folder: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentRole {
    Ceo,
    Lead,
    Member,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    #[serde(rename = "ref")]
    pub reference: String,
    pub name: String,
    pub command: String,
    pub working_folder: Option<String>,
    pub project: Option<String>,
    pub role: Option<AgentRole>,
    pub parent: Link,
    pub team: Option<String>,
    pub created_at: UnixMillis,
    pub flags: Vec<String>,
    pub startup_prompt: Option<String>,
    /// Names only: the file never holds an environment value.
    pub env_names: Vec<String>,
    pub holds: Vec<Hold>,
    pub archive: Option<Archive>,
    pub worktree_branch: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldSetter {
    Person,
    Office,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    pub set_by: HoldSetter,
    pub reason: Option<String>,
    pub since: UnixMillis,
}

/// The `archived_by` of every archive: only the person archives an agent
/// (0044/FR-001).
pub const ARCHIVED_BY_PERSON: &str = "person";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Archive {
    pub archived_at: UnixMillis,
    pub archived_by: String,
    /// A label local to the file; each label becomes one new set at import.
    pub archive_set: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Team {
    #[serde(rename = "ref")]
    pub reference: String,
    pub name: String,
    pub project: Option<String>,
    /// A ref, never a `not_carried` link: a team whose lead the file lacks is
    /// not written. `None` for a team that has no lead (0098).
    pub lead: Option<String>,
    pub members: Vec<String>,
    pub created_at: UnixMillis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateKind {
    Agent,
    Team,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    pub kind: TemplateKind,
    pub name: String,
    /// The template body as the template module stores it, every environment
    /// value `null`. The template rules read it at import.
    pub body: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub name: String,
    pub text: String,
    pub target: Target,
    pub repeat: Repeat,
    pub maker: Maker,
    /// The memory that a weekly review looks through; only a file of
    /// `MEMORY_VERSION` has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed_scope: Option<MemoryScope>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Agent(Link),
    NewTemp(NewTemp),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewTemp {
    pub parent: Link,
    pub command: String,
    pub working_folder: Option<String>,
    pub own_worktree: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatKind {
    Once,
    Daily,
    Weekly,
    EveryHours,
}

/// The repeat rule in the stored form of the `repeat_*` columns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repeat {
    pub kind: RepeatKind,
    /// `YYYY-MM-DD` for once.
    pub date: Option<String>,
    /// `HH:MM` for once, daily, and weekly.
    pub time: Option<String>,
    /// Comma-separated `mon` to `sun` for weekly.
    pub days: Option<String>,
    pub hours: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Maker {
    /// `{"person": true}`; `false` is refused by the structural checks.
    Person(bool),
    Agent(Link),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardColumn {
    Todo,
    Doing,
    Blocked,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub title: String,
    pub note: String,
    pub column: CardColumn,
    /// The position in the column.
    pub order: i64,
    pub project: Option<String>,
    pub assignee: Link,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub task_id: String,
    pub name: String,
    pub first_sent_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskSession {
    pub agent: Link,
    pub task_id: String,
    pub session_name: String,
    pub name_in_cli: bool,
    pub started_at: UnixMillis,
    pub last_used_at: UnixMillis,
    pub last_text: Option<String>,
}

/// The project or the team of the file that an entry belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryScope {
    Project(String),
    Team(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryState {
    Active,
    Proposed,
    Rejected,
    Archived,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MemoryKind {
    Fact,
    Decision,
    HowTo,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryAuthorKind {
    Person,
    Agent,
    Temp,
}

/// The author as it was at the write, by name only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryAuthor {
    pub kind: MemoryAuthorKind,
    pub name: String,
}

/// An entry of the memory in its current version (0100). Earlier versions are
/// not in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryEntry {
    pub scope: MemoryScope,
    pub state: MemoryState,
    pub title: String,
    pub text: String,
    pub kind: MemoryKind,
    pub source: Option<String>,
    pub author: MemoryAuthor,
    /// The person wrote or approved this version.
    pub has_person_word: bool,
    pub changed_at: UnixMillis,
    pub pinned_at: Option<UnixMillis>,
    /// The changes that wait for the person.
    pub changes: Vec<MemoryChange>,
    /// The removal that waits for the person.
    pub removal: Option<MemoryRemoval>,
}

/// Whether the entry is still in the version that the author of a change read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryBase {
    Current,
    Outdated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryChange {
    pub base: MemoryBase,
    pub title: String,
    pub text: String,
    pub kind: MemoryKind,
    pub source: Option<String>,
    pub author: MemoryAuthor,
    pub made_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryRemoval {
    pub base: MemoryBase,
    pub reason: String,
    pub author: MemoryAuthor,
    pub made_at: UnixMillis,
}
