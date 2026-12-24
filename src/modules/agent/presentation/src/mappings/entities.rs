// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::commands::delete_agent::WorktreeOutcome;
use agent_application::common::cli_check::CliCheckResult;
use agent_application::common::interfaces::WorktreeInfo;
use agent_application::common::model_lists::ModelListAnswer;
use agent_application::common::models::{
    AdditionsView, BriefingState, BriefingView, CeoGuideView, ChangeDelivery, ListedModel,
    SessionLine, SessionView, TaskSessionLine,
};
use agent_application::queries::get_system_prompt::{SystemPromptSource, SystemPromptView};
use agent_application::queries::worktrees::WorktreeStatusView;
use agent_domain::entities::{Agent, FinishedTemp, Project};
use agent_domain::value_objects::{
    AgentWorktree, ArchiveMark, OfficeAdditions, Persona, TaskText, TempMark, creator_text,
};
use serde_json::{Map, Value, json};

/// The agent with no task session: a new agent holds none.
#[must_use]
pub fn agent_json(agent: &Agent) -> Value {
    agent_json_with_task(agent, None)
}

/// The agent with `task_id` and `task_name` of its current task session, the
/// one its latest run holds; both are null when that run holds none
/// (0052 D14).
#[must_use]
pub fn agent_json_with_task(agent: &Agent, task: Option<&TaskSessionLine>) -> Value {
    // `last_line` stays null here because the entity holds no terminal line;
    // the key is present so the client reads one shape (panel-protocol.md),
    // and `agent.list` answers overwrite it with the terminal's real line.
    json!({
        "id": agent.id.to_string(),
        "name": agent.name.as_str(),
        "command": agent.command.as_str(),
        "working_folder": agent.working_folder.as_ref().map(|folder| folder.to_string_lossy()),
        "project_id": agent.project_id.map(|id| id.to_string()),
        "machine_id": agent.machine_id.to_string(),
        "status": agent.status.as_str(),
        "created_at": agent.created_at.as_unix_millis(),
        "last_line": Value::Null,
        "task": task_json(agent.task.as_ref()),
        "task_id": task.map(|task| task.task_session.task_id.as_str()),
        "task_name": task.map(|task| task.task_name.as_str()),
        "worktree": agent.worktree.as_ref().map_or(Value::Null, worktree_json),
        "temp": agent.temp.as_ref().map_or(Value::Null, temp_json),
        "persona": agent.persona.as_ref().map(Persona::as_str),
        "keep_awake": agent.keep_awake,
    })
}

/// The agent as `agent.list_archived` and the `agent.archived` event show it:
/// the agent object plus `archive: { at, by, set_id, last_place }`. The host
/// fills `last_place` from the hierarchy, which owns the place columns.
#[must_use]
pub fn archived_agent_json(agent: &Agent) -> Value {
    let mut object = agent_json(agent);
    object["archive"] = agent
        .archive
        .as_ref()
        .map_or(Value::Null, archive_mark_json);
    object
}

fn archive_mark_json(mark: &ArchiveMark) -> Value {
    json!({
        "at": mark.at.as_unix_millis(),
        "by": creator_text(mark.by),
        "set_id": mark.set_id.as_uuid_text(),
        "last_place": Value::Null,
    })
}

/// `{objective, creator, creator_label, creator_maker}` of a temp; the creator is `user` or an
/// agent id (0020 D1), and the label is the schedule's name at the run or null.
#[must_use]
pub fn temp_json(temp: &TempMark) -> Value {
    json!({
        "objective": temp.objective.as_str(),
        "creator": creator_text(temp.creator),
        "creator_label": temp.creator_label,
        "creator_maker": temp.creator_maker,
    })
}

/// One finished temp entry (0020 D11).
#[must_use]
pub fn finished_temp_json(entry: &FinishedTemp) -> Value {
    json!({
        "id": entry.id.to_string(),
        "agent_id": entry.agent_id.to_string(),
        "name": entry.name,
        "objective": entry.objective,
        "creator": creator_text(entry.creator),
        "creator_label": entry.creator_label,
        "creator_maker": entry.creator_maker,
        "parent_name": entry.parent_name,
        "started_at": entry.started_at.as_unix_millis(),
        "ended_at": entry.ended_at.as_unix_millis(),
        "reason": entry.reason,
        "report": entry
            .report
            .as_ref()
            .map(|report| json!({"kind": report.kind, "text": report.text})),
        "kept_folder": entry.kept_folder.as_ref().map(|folder| folder.to_string_lossy()),
        "kept_branch": entry.kept_branch,
        "removal_failure": entry.removal_failure,
    })
}

/// `{repository, base, branch, folder}` of an own worktree (0010 FR-003).
#[must_use]
pub fn worktree_json(worktree: &AgentWorktree) -> Value {
    json!({
        "repository": worktree.repository.to_string_lossy(),
        "base": worktree.base,
        "branch": worktree.branch,
        "folder": worktree.folder.to_string_lossy(),
    })
}

/// The `agent.worktree_info` answer (0010 D4).
#[must_use]
pub fn worktree_info_json(info: Option<&WorktreeInfo>) -> Value {
    info.map_or_else(
        || json!({"in_repository": false}),
        |info| {
            json!({
                "in_repository": true,
                "base": info.base,
                "base_is_branch": info.base_is_branch,
                "branches": info.branches,
                "branch_name": info.branch_name,
                "subfolder": info.subfolder,
                "shares_dependencies": info.shares_dependencies,
            })
        },
    )
}

/// One `agent.worktree_status` entry (0010 D6).
#[must_use]
pub fn worktree_status_json(view: &WorktreeStatusView) -> Value {
    json!({
        "agent_id": view.agent.id.to_string(),
        "name": view.agent.name.as_str(),
        "folder": view.worktree.folder.to_string_lossy(),
        "branch": view.worktree.branch,
        "base": view.worktree.base,
        "folder_exists": view.status.folder_exists,
        "reachable": view.status.reachable,
        "changed_files": view.status.changed_files,
        "status_hash": view.status.status_hash,
        "own_commits": view.status.own_commits,
        "base_exists": view.status.base_exists,
    })
}

/// The `agent.delete` answer: what happened to the worktrees (0010 FR-007).
#[must_use]
pub fn worktree_outcome_json(outcome: &WorktreeOutcome) -> Value {
    json!({
        "deleted_branches": outcome.deleted_branches,
        "kept_branches": outcome.kept_branches,
        "kept_folders": outcome.kept_folders,
    })
}

/// `{text, set_at, source}`, or `null` when the agent has no task text.
#[must_use]
pub fn task_json(task: Option<&TaskText>) -> Value {
    task.map_or(Value::Null, |task| {
        json!({
            "text": task.text(),
            "set_at": task.set_at().as_unix_millis(),
            "source": task.source().as_str(),
        })
    })
}

#[must_use]
pub fn project_json(project: &Project) -> Value {
    json!({
        "id": project.id.to_string(),
        "name": project.name.as_str(),
        "folder": project.folder.to_string_lossy(),
    })
}

/// The answer of `agent.cli_check`; `reason` is left out when there is none.
#[must_use]
pub fn cli_check_json(result: &CliCheckResult) -> Value {
    let mut fields = json!({
        "outcome": result.outcome.as_str(),
        "program": result.program,
    });
    if let (Some(reason), Some(fields)) = (&result.reason, fields.as_object_mut()) {
        fields.insert("reason".to_owned(), Value::String(reason.clone()));
    }
    fields
}

/// The answer of `agent.model_list`: the newest known list, if there is one,
/// and why the last run gave none.
#[must_use]
pub fn model_list_json(answer: &ModelListAnswer) -> Value {
    let mut fields = Map::new();
    if let Some(list) = &answer.list {
        let models = list.models.iter().map(listed_model_json).collect();
        fields.insert("models".to_owned(), Value::Array(models));
        fields.insert("read_at".to_owned(), json!(list.read_at.as_unix_millis()));
    }
    if let Some(failure) = answer.failure {
        fields.insert("failure".to_owned(), json!(failure.as_str()));
    }
    Value::Object(fields)
}

fn listed_model_json(model: &ListedModel) -> Value {
    json!({
        "name": model.name,
        "label": model.label,
        "levels": model.levels,
        "default_level": model.default_level,
    })
}

#[must_use]
pub fn setting_json(key: &str, value: &str) -> Value {
    json!({"key": key, "value": value})
}

fn additions_body(additions: &OfficeAdditions) -> Value {
    json!({
        "flags": additions.flags(),
        "env": additions
            .env()
            .iter()
            .map(|entry| json!({"name": entry.name(), "value": entry.value()}))
            .collect::<Vec<_>>(),
        "startup_prompt": additions.startup_prompt(),
    })
}

/// The additions, and whether an edit waits for the next session.
#[must_use]
pub fn additions_json(view: &AdditionsView) -> Value {
    let mut body = additions_body(&view.record.additions);
    body["updated_at"] = json!(view.record.updated_at.as_unix_millis());
    body["applies_next_session"] = json!(view.applies_next_session);
    body
}

/// The Briefing section of an agent for `agent.briefing.get` (0068 D14).
/// `way`, `given_at`, `reason`, `current_text`, and `delivery` are null when
/// the state has none; `cut_parts` lists the words of the parts that were cut.
#[must_use]
pub fn briefing_view_json(view: &BriefingView) -> Value {
    json!({
        "state": briefing_state_word(view.state),
        "text": view.text,
        "way": view.way.map(agent_domain::services::BriefingWay::as_str),
        "given_at": view.given_at.map(kernel::Timestamp::as_unix_millis),
        "reason": view.reason,
        "cut_parts": view.cut_parts.iter().map(|part| part.as_str()).collect::<Vec<_>>(),
        "current_text": view.current_text,
        "delivery": view.delivery.map(briefing_delivery_word),
        "note_text": view.note.as_ref().map(|note| note.text.as_str()),
        "noted_at": view.note.as_ref().map(|note| note.noted_at.as_unix_millis()),
    })
}

/// The answer of the four system prompt requests (0079 D9): the text in use
/// with stored secret values replaced, where it comes from, its length and
/// the limit, the Expert mode flag, and whether a restore has anything to do.
#[must_use]
pub fn system_prompt_view_json(view: &SystemPromptView) -> Value {
    json!({
        "agent_id": view.agent_id.to_string(),
        "text": view.text,
        "source": match view.source {
            SystemPromptSource::Default => "default",
            SystemPromptSource::Custom => "custom",
        },
        "length": view.length,
        "max_length": view.max_length,
        "is_expert_mode": view.is_expert_mode,
        "can_restore": view.can_restore,
    })
}

/// The answer of `ceo_guide.get`, `ceo_guide.save`, and `ceo_guide.reset`
/// (0073 D1): `saved_at` is null for the default guide, and both texts are
/// redacted and in visible form.
#[must_use]
pub fn ceo_guide_json(view: &CeoGuideView) -> Value {
    json!({
        "source": view.source.as_str(),
        "text": view.text,
        "length": view.length,
        "saved_at": view.saved_at.map(kernel::Timestamp::as_unix_millis),
        "has_newer_default": view.has_newer_default,
        "default_text": view.default_text,
    })
}

fn briefing_state_word(state: BriefingState) -> &'static str {
    match state {
        BriefingState::NeverBriefed => "never_briefed",
        BriefingState::Briefed => "briefed",
        BriefingState::Changed => "changed",
        BriefingState::NoBriefing => "no_briefing",
        BriefingState::CouldNotBeGiven => "could_not_be_given",
    }
}

fn briefing_delivery_word(delivery: ChangeDelivery) -> &'static str {
    match delivery {
        ChangeDelivery::NextUpdate => "next_update",
        ChangeDelivery::NextStart => "next_start",
    }
}

/// A session with `can_continue` and, when it is false, `reason`.
#[must_use]
pub fn session_json(view: &SessionView) -> Value {
    let session = &view.session;
    let mut body = json!({
        "id": session.id.to_string(),
        "agent_id": session.agent_id.to_string(),
        "cli_session_id": session.cli_session_id,
        "continued_from": session.continued_from.map(|id| id.to_string()),
        "additions_snapshot": additions_body(&session.additions_snapshot),
        "started_at": session.started_at.as_unix_millis(),
        "ended_at": session.ended_at.map(kernel::Timestamp::as_unix_millis),
        "exit_result": session.exit_result.as_ref().map(ToString::to_string),
        "can_continue": view.can_continue(),
    });
    if let Some(reason) = &view.cannot_continue_reason {
        body["reason"] = json!(reason);
    }
    body
}

/// One `session.list` line: a run as `session_json` shows it, and for a run
/// that holds a task session the fields of that task session, with its start
/// as `started_at` (0052 D14). A session with a name has it and whether the
/// CLI shows it (0102/FR-004).
#[must_use]
pub fn session_line_json(line: &SessionLine) -> Value {
    let mut body = session_json(&line.view);
    if let Some(task) = &line.task {
        add_task_session_fields(&mut body, task);
    }
    if let Some(name) = &line.name.name {
        body["session_name"] = json!(name);
        body["name_in_cli"] = json!(line.name.is_in_cli);
    }
    body
}

fn add_task_session_fields(body: &mut Value, task: &TaskSessionLine) {
    let task_session = &task.task_session;
    body["task_id"] = json!(task_session.task_id);
    body["task_name"] = json!(task.task_name);
    body["started_at"] = json!(task_session.started_at.as_unix_millis());
    body["last_used_at"] = json!(task_session.last_used_at.as_unix_millis());
    body["can_reopen"] = json!(task_session.can_reopen);
}

#[cfg(test)]
#[path = "entities.tests.rs"]
mod tests;
