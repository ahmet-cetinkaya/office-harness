// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::path::PathBuf;

use agent_application::commands::create_agent::OwnWorktree;
use agent_application::commands::delete_agent::DeleteWorktrees;
use agent_application::commands::sleep_agent::SleepReason;
use agent_application::common::additions_input::AdditionsInput;
use agent_application::common::models::ModelListProgram;
use agent_domain::entities::DefinitionChange;
use agent_domain::value_objects::ProjectId;
use kernel::AgentId;
use serde_json::{Map, Value};

use super::{Fields, read_additions};

/// The `role` object of `agent.create` (contract 0002, FR-003). Absent means
/// the no-role behavior of 0001 (PB-1).
#[derive(Debug)]
pub struct RolePlacement {
    pub kind: String,
    pub parent_agent_id: Option<String>,
    pub team_id: Option<String>,
}

/// `agent.create`.
#[derive(Debug)]
pub struct CreateAgentRequest {
    pub name: String,
    pub command: String,
    pub working_folder: Option<String>,
    pub project_id: Option<String>,
    pub additions: Option<AdditionsInput>,
    pub role: Option<RolePlacement>,
    /// The own worktree choice (0010); `None` without `own_worktree: true`.
    pub worktree: Option<OwnWorktree>,
    /// The objective of a temp (0020); `None` without `temp: true`.
    pub temp_objective: Option<String>,
    /// The persona as typed (0068 D6); null or absent means none.
    pub persona: Option<String>,
}

impl CreateAgentRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            name: fields.required_text("name")?,
            command: fields.required_text("command")?,
            working_folder: fields.optional_text("working_folder")?,
            project_id: fields.optional_text("project_id")?,
            additions: match body.get("additions") {
                None | Some(Value::Null) => None,
                Some(value) => Some(read_additions(value)?),
            },
            role: match body.get("role") {
                None | Some(Value::Null) => None,
                Some(value) => Some(read_role(value)?),
            },
            worktree: read_own_worktree(&fields)?,
            temp_objective: read_temp_objective(&fields)?,
            persona: fields.optional_text("persona")?,
        })
    }
}

/// `own_worktree`, `base`, and `branch_name` (0010 D5). The two names are
/// taken only with the choice on, so a stray one never acts on its own.
fn read_own_worktree(fields: &Fields<'_>) -> Result<Option<OwnWorktree>, String> {
    let base = fields.optional_text("base")?;
    let branch_name = fields.optional_text("branch_name")?;
    if fields.optional_bool("own_worktree")? == Some(true) {
        return Ok(Some(OwnWorktree { base, branch_name }));
    }
    match (&base, &branch_name) {
        (None, None) => Ok(None),
        (Some(_), _) => Err("base is only taken with own_worktree".to_owned()),
        (None, Some(_)) => Err("branch_name is only taken with own_worktree".to_owned()),
    }
}

/// `temp` and `objective` (0020 D3). A temp needs its objective, and an
/// objective alone is refused, so a stray one never acts on its own.
fn read_temp_objective(fields: &Fields<'_>) -> Result<Option<String>, String> {
    let objective = fields.optional_text("objective")?;
    match (fields.optional_bool("temp")?, objective) {
        (Some(true), Some(objective)) => Ok(Some(objective)),
        (Some(true), None) => Err("a temp needs an objective".to_owned()),
        (_, None) => Ok(None),
        (_, Some(_)) => Err("objective is only taken with temp".to_owned()),
    }
}

/// `agent.worktree_info` (0010 D4).
#[derive(Debug)]
pub struct WorktreeInfoRequest {
    pub folder: Option<String>,
    pub project_id: Option<String>,
    pub name: String,
}

impl WorktreeInfoRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            folder: fields.optional_text("folder")?,
            project_id: fields.optional_text("project_id")?,
            name: fields.required_text("name")?,
        })
    }
}

/// `agent.worktree_status` (0010 D6).
#[derive(Debug)]
pub struct WorktreeStatusRequest {
    pub agent_ids: Vec<AgentId>,
}

impl WorktreeStatusRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let Some(Value::Array(ids)) = body.get("agent_ids") else {
            return Err("agent_ids must be a list of agent ids".to_owned());
        };
        let agent_ids = ids
            .iter()
            .map(|id| id.as_str().and_then(AgentId::from_uuid_text))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| "agent_ids must be a list of agent ids".to_owned())?;
        Ok(Self { agent_ids })
    }
}

/// `agent.delete`: the agent and the worktree choice (0010 D6).
#[derive(Debug)]
pub struct DeleteAgentRequest {
    pub agent_id: String,
    pub worktrees: DeleteWorktrees,
}

impl DeleteAgentRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        let worktrees = match fields.optional_text("worktrees")?.as_deref() {
            None | Some("keep") => DeleteWorktrees::Keep,
            Some("remove") => DeleteWorktrees::Remove(read_confirmed_status(body)?),
            Some(_) => return Err("worktrees must be keep or remove".to_owned()),
        };
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            worktrees,
        })
    }
}

/// `confirmed_status`: the status hash the question showed, per agent id.
fn read_confirmed_status(body: &Map<String, Value>) -> Result<HashMap<AgentId, String>, String> {
    const SHAPE: &str = "confirmed_status must map agent ids to status hashes";
    match body.get("confirmed_status") {
        None | Some(Value::Null) => Ok(HashMap::new()),
        Some(Value::Object(entries)) => entries
            .iter()
            .map(|(id, hash)| {
                let id = AgentId::from_uuid_text(id).ok_or_else(|| SHAPE.to_owned())?;
                let hash = hash.as_str().ok_or_else(|| SHAPE.to_owned())?;
                Ok((id, hash.to_owned()))
            })
            .collect(),
        Some(_) => Err(SHAPE.to_owned()),
    }
}

/// Reads the `role` object: `kind` names the role, the other two fields are
/// optional ids. Every failure names the field at fault.
///
/// # Errors
/// The text names the field at fault.
fn read_role(value: &Value) -> Result<RolePlacement, String> {
    let Value::Object(role) = value else {
        return Err("role must be an object".to_owned());
    };
    let fields = Fields(role);
    Ok(RolePlacement {
        kind: fields
            .required_text("kind")
            .map_err(|error| format!("role.{error}"))?,
        parent_agent_id: fields
            .optional_text("parent_agent_id")
            .map_err(|error| format!("role.{error}"))?,
        team_id: fields
            .optional_text("team_id")
            .map_err(|error| format!("role.{error}"))?,
    })
}

/// `agent.delete`, `agent.start`, `agent.stop`, `agent.new_task`,
/// `agent.additions.get`, and `session.list`.
#[derive(Debug)]
pub struct AgentIdRequest {
    pub agent_id: String,
}

impl AgentIdRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            agent_id: Fields(body).required_text("agent_id")?,
        })
    }
}

/// `agent.resume`: the agent, and for the fallback step the session that the
/// CLI refused.
#[derive(Debug)]
pub struct ResumeAgentRequest {
    pub agent_id: String,
    pub after_session: Option<String>,
}

impl ResumeAgentRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("agent.resume", &["agent_id", "after_session"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            after_session: fields.optional_text("after_session")?,
        })
    }
}

/// `session.rename`: the agent whose current session gets the name. A `null`
/// clears the name; a request without the field is a mistake and clears
/// nothing.
#[derive(Debug)]
pub struct RenameSessionRequest {
    pub agent_id: String,
    pub name: Option<String>,
}

impl RenameSessionRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("session.rename", &["agent_id", "name"])?;
        let agent_id = fields.required_text("agent_id")?;
        if !body.contains_key("name") {
            return Err("name is required".to_owned());
        }
        Ok(Self {
            agent_id,
            name: fields.optional_text("name")?,
        })
    }
}

/// `agent.wake`: the agent to wake. Only the office sends `continue_only`
/// (never a new session) and the `detail` that the record keeps (0059).
#[derive(Debug)]
pub struct WakeAgentRequest {
    pub agent_id: String,
    pub continue_only: bool,
    pub detail: Option<String>,
}

impl WakeAgentRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("agent.wake", &["agent_id", "continue_only", "detail"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            continue_only: fields.optional_bool("continue_only")?.unwrap_or(false),
            detail: fields.optional_text("detail")?,
        })
    }
}

/// `agent.sleep`: the agent and why it sleeps, either the idle time that the
/// record keeps as the reason or the name of the agent that asked (0088/FR-007).
/// Only the office sends it.
#[derive(Debug)]
pub struct SleepAgentRequest {
    pub agent_id: String,
    pub reason: SleepReason,
}

impl SleepAgentRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("agent.sleep", &["agent_id", "idle_minutes", "asked_by"])?;
        let reason = match (
            fields.optional_u32("idle_minutes")?,
            fields.optional_text("asked_by")?,
        ) {
            (Some(minutes), None) => SleepReason::Idle { minutes },
            (None, Some(name)) => SleepReason::AskedBy { name },
            (None, None) => return Err("idle_minutes is required".to_owned()),
            (Some(_), Some(_)) => {
                return Err("idle_minutes and asked_by do not go together".to_owned());
            }
        };
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            reason,
        })
    }
}

/// `temp.end`: the temp to end, nothing else.
#[derive(Debug)]
pub struct TempEndRequest {
    pub agent_id: String,
}

impl TempEndRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("temp.end", &["agent_id"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
        })
    }
}

/// `temp.dismiss`: the finished entry to remove, nothing else.
#[derive(Debug)]
pub struct TempDismissRequest {
    pub entry_id: String,
}

impl TempDismissRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("temp.dismiss", &["entry_id"])?;
        Ok(Self {
            entry_id: fields.required_text("entry_id")?,
        })
    }
}

#[derive(Debug)]
pub struct CreateProjectRequest {
    pub name: String,
    pub folder: String,
}

impl CreateProjectRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            name: fields.required_text("name")?,
            folder: fields.required_text("folder")?,
        })
    }
}

#[derive(Debug)]
pub struct RenameProjectBody {
    pub project_id: String,
    pub name: String,
    pub expected_name: String,
}

impl RenameProjectBody {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            project_id: fields.required_text("project_id")?,
            name: fields.required_text("name")?,
            expected_name: fields.required_text("expected_name")?,
        })
    }
}

#[derive(Debug)]
pub struct SetProjectFolderBody {
    pub project_id: String,
    pub folder: String,
    pub expected_folder: String,
}

impl SetProjectFolderBody {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            project_id: fields.required_text("project_id")?,
            folder: fields.required_text("folder")?,
            expected_folder: fields.required_text("expected_folder")?,
        })
    }
}

#[derive(Debug)]
pub struct ProjectIdRequest {
    pub project_id: String,
}

impl ProjectIdRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            project_id: Fields(body).required_text("project_id")?,
        })
    }
}

/// `agent.cli_check` (0078).
#[derive(Debug)]
pub struct CliCheckRequest {
    pub command: String,
}

impl CliCheckRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            command: Fields(body).required_text("command")?,
        })
    }
}

/// `agent.model_list` (0103). The preset only picks one of the fixed list
/// commands.
#[derive(Debug)]
pub struct ModelListRequest {
    pub program: ModelListProgram,
    /// The agent whose saved variables the program gets.
    pub agent_id: Option<String>,
    /// Asks the program also when a fresh list is known.
    pub is_refresh: bool,
}

impl ModelListRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("agent.model_list", &["preset", "agent_id", "refresh"])?;
        let program = ModelListProgram::of_preset(&fields.required_text("preset")?)
            .ok_or("preset must be codex, antigravity, opencode, or pi")?;
        Ok(Self {
            program,
            agent_id: fields.optional_text("agent_id")?,
            is_refresh: fields.optional_bool("refresh")?.unwrap_or(false),
        })
    }
}

/// `settings.get`.
#[derive(Debug)]
pub struct SettingKeyRequest {
    pub key: String,
}

impl SettingKeyRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            key: Fields(body).required_text("key")?,
        })
    }
}

/// `settings.set`.
#[derive(Debug)]
pub struct SettingRequest {
    pub key: String,
    pub value: String,
}

impl SettingRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            key: fields.required_text("key")?,
            value: fields.required_text("value")?,
        })
    }
}

/// `agent.additions.set`.
#[derive(Debug)]
pub struct AdditionsRequest {
    pub agent_id: String,
    pub additions: AdditionsInput,
}

impl AdditionsRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let additions = body
            .get("additions")
            .ok_or_else(|| "additions is required".to_owned())?;
        Ok(Self {
            agent_id: Fields(body).required_text("agent_id")?,
            additions: read_additions(additions)?,
        })
    }
}

/// `agent.update`: the fields a save names. A field left out does not
/// change; an empty `working_folder` means "use the project"; a `null`
/// `project_id` clears the project. `expected_name`, when given, is the name
/// the window showed: the save goes through only while the agent still has
/// it (0040 FR-005).
#[derive(Debug)]
pub struct DefinitionRequest {
    pub agent_id: String,
    pub name: Option<String>,
    pub command: Option<String>,
    pub working_folder: Option<String>,
    pub project: ProjectEdit,
    pub expected_name: Option<String>,
}

/// What `project_id` asks for: a left-out field and a `null` differ.
#[derive(Debug, PartialEq, Eq)]
pub enum ProjectEdit {
    Keep,
    Clear,
    Set(String),
}

impl DefinitionRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than(
            "agent.update",
            &[
                "agent_id",
                "name",
                "command",
                "working_folder",
                "project_id",
                "expected_name",
            ],
        )?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            name: fields.optional_text("name")?,
            command: fields.optional_text("command")?,
            working_folder: fields.optional_text("working_folder")?,
            project: read_project_edit(body)?,
            expected_name: fields.optional_text("expected_name")?,
        })
    }

    /// The change that the request asks for.
    ///
    /// # Errors
    /// The project id is not an identifier.
    pub fn change(&self) -> Result<DefinitionChange, String> {
        let project_id = match &self.project {
            ProjectEdit::Keep => None,
            ProjectEdit::Clear => Some(None),
            ProjectEdit::Set(text) => {
                Some(Some(text.parse::<ProjectId>().map_err(|_| {
                    format!("project_id is not a valid identifier: {text}")
                })?))
            }
        };
        Ok(DefinitionChange {
            name: self.name.clone(),
            command: self.command.clone(),
            working_folder: self.working_folder.as_ref().map(PathBuf::from),
            project_id,
        })
    }
}

/// Tells a left-out `project_id` from a `null`, which `Fields` reads alike.
fn read_project_edit(body: &Map<String, Value>) -> Result<ProjectEdit, String> {
    match body.get("project_id") {
        None => Ok(ProjectEdit::Keep),
        Some(Value::Null) => Ok(ProjectEdit::Clear),
        Some(Value::String(text)) => Ok(ProjectEdit::Set(text.clone())),
        Some(_) => Err("project_id must be text or null".to_owned()),
    }
}

/// `agent.task.set`. An empty `text` is valid: it clears the task.
#[derive(Debug)]
pub struct TaskTextRequest {
    pub agent_id: String,
    pub text: String,
}

impl TaskTextRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            text: fields.required_text("text")?,
        })
    }
}

/// `agent.persona.set` (0068 D6): `persona` null or absent clears it.
#[derive(Debug)]
pub struct PersonaRequest {
    pub agent_id: String,
    pub persona: Option<String>,
}

impl PersonaRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("agent.persona.set", &["agent_id", "persona"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            persona: fields.optional_text("persona")?,
        })
    }
}

/// `agent.system_prompt.get` and `agent.system_prompt.restore` (0079 D9):
/// the agent and nothing else.
#[derive(Debug)]
pub struct SystemPromptAgentRequest {
    pub agent_id: String,
}

impl SystemPromptAgentRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(request: &str, body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than(request, &["agent_id"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
        })
    }
}

/// `agent.system_prompt.set` (0079 D9). The text is required; a blank text is
/// refused by the rules of the text, so a restore is the way back.
#[derive(Debug)]
pub struct SystemPromptSetRequest {
    pub agent_id: String,
    pub text: String,
}

impl SystemPromptSetRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("agent.system_prompt.set", &["agent_id", "text"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            text: fields.required_text("text")?,
        })
    }
}

/// `agent.expert_mode.set` (0079 D9).
#[derive(Debug)]
pub struct ExpertModeRequest {
    pub agent_id: String,
    pub is_on: bool,
}

impl ExpertModeRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("agent.expert_mode.set", &["agent_id", "is_on"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            is_on: fields
                .optional_bool("is_on")?
                .ok_or_else(|| "is_on is required".to_owned())?,
        })
    }
}

/// `agent.keep_awake.set` (0088): `on` is true or false.
#[derive(Debug)]
pub struct KeepAwakeRequest {
    pub agent_id: String,
    pub is_on: bool,
}

impl KeepAwakeRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("agent.keep_awake.set", &["agent_id", "on"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            is_on: fields
                .optional_bool("on")?
                .ok_or_else(|| "on is required".to_owned())?,
        })
    }
}

/// `ceo_guide.save` (0073): the whole text of the guide.
#[derive(Debug)]
pub struct CeoGuideSaveRequest {
    pub text: String,
}

impl CeoGuideSaveRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than("ceo_guide.save", &["text"])?;
        Ok(Self {
            text: fields.required_text("text")?,
        })
    }
}

/// `session.continue`.
#[derive(Debug)]
pub struct SessionIdRequest {
    pub session_id: String,
}

impl SessionIdRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            session_id: Fields(body).required_text("session_id")?,
        })
    }
}
