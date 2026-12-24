// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Mutex;

use agent_domain::entities::{DefinitionOutcome, Project};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{
    AgentCommand, AgentWorktree, ApprovedField, ApprovedSettings, DisplayName, OwnChange, ProjectId,
};
use kernel::{Actor, Timestamp};
use tempfile::TempDir;

use super::*;
use crate::common::actor_scope::ActorScope;
use crate::test_support::{FakeWorktrees, MemoryAgents, Office, absolute_folder, project_named};

fn command_change(command: &str) -> OwnChange<'_> {
    OwnChange {
        command: Some(command),
        folder: None,
    }
}

fn folder_change(folder: &str) -> OwnChange<'_> {
    OwnChange {
        command: None,
        folder: Some(folder),
    }
}

const LOCKING_STATUSES: [AgentStatus; 4] = [
    AgentStatus::Starting,
    AgentStatus::Working,
    AgentStatus::WaitingForInput,
    AgentStatus::Asleep,
];

fn add_agent(office: &Office, status: AgentStatus) -> Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent("Ada", "claude", folder.path(), status)
}

fn add_agent_with_worktree(office: &Office, worktree: AgentWorktree) -> Agent {
    let mut agent = Agent::new(
        AgentId::generate(),
        DisplayName::parse("agent name", "Ada").expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(absolute_folder("ada")),
        None,
        office.machine_id,
        Timestamp::from_unix_millis(1),
    )
    .expect("agent");
    agent.worktree = Some(worktree);
    office.agents.insert(&agent).expect("insert");
    agent
}

fn rename(name: &str) -> DefinitionChange {
    DefinitionChange {
        name: Some(name.to_owned()),
        ..DefinitionChange::default()
    }
}

fn new_command(command: &str) -> DefinitionChange {
    DefinitionChange {
        command: Some(command.to_owned()),
        ..DefinitionChange::default()
    }
}

fn pairs(failures: &[FieldFailure]) -> Vec<(DefinitionField, DefinitionRule)> {
    failures
        .iter()
        .map(|failure| (failure.field, failure.rule))
        .collect()
}

fn invalid_pairs(error: DefinitionError) -> Vec<(DefinitionField, DefinitionRule)> {
    match error {
        DefinitionError::Invalid(failures) => pairs(&failures),
        other => panic!("expected invalid, got {other:?}"),
    }
}

fn refused_pairs(error: DefinitionError) -> Vec<(DefinitionField, DefinitionRule)> {
    match error {
        DefinitionError::Refused(failures) => pairs(&failures),
        other => panic!("expected refused, got {other:?}"),
    }
}

fn add_project(office: &Office) -> Project {
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    project
}

fn stored(office: &Office, agent: &Agent) -> Agent {
    office
        .agents
        .find(agent.id)
        .expect("find")
        .expect("stored agent")
}

#[test]
fn a_rename_is_kept_and_answers_the_agent_and_the_changed_field() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    let saved = office
        .update_definition()
        .handle(agent.id, &rename("  Grace "))
        .expect("kept");

    assert_eq!(saved.agent.name.as_str(), "Grace");
    assert_eq!(saved.changed, [DefinitionField::Name]);
    assert_eq!(stored(&office, &agent).name.as_str(), "Grace");
}

#[test]
fn a_request_that_names_no_field_is_invalid() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    let error = office
        .update_definition()
        .handle(agent.id, &DefinitionChange::default())
        .expect_err("no field");

    assert!(matches!(
        error,
        DefinitionError::Failed(ApplicationError::Invalid(_))
    ));
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn an_unknown_agent_is_not_found() {
    let office = Office::new();

    let error = office
        .update_definition()
        .handle(AgentId::generate(), &rename("Grace"))
        .expect_err("unknown");

    assert!(matches!(
        error,
        DefinitionError::Failed(ApplicationError::NotFound(_))
    ));
}

#[test]
fn each_broken_rule_names_its_field() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office.add_agent(
        "Bea",
        "claude",
        &absolute_folder("bea"),
        AgentStatus::Stopped,
    );
    let cases = [
        (rename("  "), DefinitionField::Name, DefinitionRule::Empty),
        (
            rename(&"n".repeat(65)),
            DefinitionField::Name,
            DefinitionRule::TooLong,
        ),
        (rename("BEA"), DefinitionField::Name, DefinitionRule::Taken),
        (
            new_command(" "),
            DefinitionField::Command,
            DefinitionRule::Empty,
        ),
        (
            new_command("claude \"never closed"),
            DefinitionField::Command,
            DefinitionRule::Unreadable,
        ),
        (
            DefinitionChange {
                working_folder: Some(PathBuf::from("relative/folder")),
                ..DefinitionChange::default()
            },
            DefinitionField::WorkingFolder,
            DefinitionRule::Relative,
        ),
        (
            DefinitionChange {
                project_id: Some(Some(ProjectId::generate())),
                ..DefinitionChange::default()
            },
            DefinitionField::Project,
            DefinitionRule::UnknownProject,
        ),
        (
            DefinitionChange {
                working_folder: Some(PathBuf::new()),
                ..DefinitionChange::default()
            },
            DefinitionField::WorkingFolder,
            DefinitionRule::NoFolderOrProject,
        ),
    ];

    for (change, field, rule) in cases {
        let error = office
            .update_definition()
            .handle(agent.id, &change)
            .expect_err("invalid");

        assert_eq!(invalid_pairs(error), [(field, rule)], "{change:?}");
    }
    assert_eq!(stored(&office, &agent).name.as_str(), "Ada");
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn a_case_only_rename_of_the_same_agent_is_kept() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    let saved = office
        .update_definition()
        .handle(agent.id, &rename("ADA"))
        .expect("kept");

    assert_eq!(saved.agent.name.as_str(), "ADA");
}

#[test]
fn a_locked_status_refuses_command_folder_and_project_and_keeps_a_rename() {
    for status in LOCKING_STATUSES {
        let office = Office::new();
        let agent = add_agent(&office, status);
        let own_project = add_project(&office);
        let changes = [
            (new_command("codex"), DefinitionField::Command),
            (
                DefinitionChange {
                    working_folder: Some(absolute_folder("elsewhere")),
                    ..DefinitionChange::default()
                },
                DefinitionField::WorkingFolder,
            ),
            (
                DefinitionChange {
                    project_id: Some(Some(own_project.id)),
                    ..DefinitionChange::default()
                },
                DefinitionField::Project,
            ),
        ];

        for (change, field) in changes {
            let error = office
                .update_definition()
                .handle(agent.id, &change)
                .expect_err("locked");

            assert_eq!(
                refused_pairs(error),
                [(field, DefinitionRule::Locked)],
                "{status:?}"
            );
        }
        assert_eq!(stored(&office, &agent).command.as_str(), "claude");
        assert_eq!(office.recorder.entries().len(), 0);

        let saved = office
            .update_definition()
            .handle(agent.id, &rename("Grace"))
            .expect("a rename is kept");

        assert_eq!(saved.agent.name.as_str(), "Grace", "{status:?}");
        assert_eq!(office.recorder.entries().len(), 1);
    }
}

#[test]
fn the_folder_and_project_of_an_agent_with_its_own_worktree_are_locked() {
    let office = Office::new();
    let worktrees = FakeWorktrees::new(&absolute_folder("trees"));
    let agent = add_agent_with_worktree(&office, worktrees.worktree());
    let project = add_project(&office);
    let change = DefinitionChange {
        working_folder: Some(absolute_folder("elsewhere")),
        project_id: Some(Some(project.id)),
        ..DefinitionChange::default()
    };

    let error = office
        .update_definition()
        .handle(agent.id, &change)
        .expect_err("locked");

    assert_eq!(
        refused_pairs(error),
        [
            (DefinitionField::WorkingFolder, DefinitionRule::Locked),
            (DefinitionField::Project, DefinitionRule::Locked)
        ]
    );
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn a_taken_name_is_listed_beside_the_other_failing_fields() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office.add_agent(
        "Bea",
        "claude",
        &absolute_folder("bea"),
        AgentStatus::Stopped,
    );
    let change = DefinitionChange {
        name: Some("bea".to_owned()),
        command: Some(" ".to_owned()),
        ..DefinitionChange::default()
    };

    let error = office
        .update_definition()
        .handle(agent.id, &change)
        .expect_err("invalid");

    assert_eq!(
        invalid_pairs(error),
        [
            (DefinitionField::Name, DefinitionRule::Taken),
            (DefinitionField::Command, DefinitionRule::Empty)
        ]
    );
}

#[test]
fn a_refusal_lists_every_status_locked_field_the_request_changes() {
    let office = Office::new();
    let worktrees = FakeWorktrees::new(&absolute_folder("trees"));
    let agent = add_agent_with_worktree(&office, worktrees.worktree());
    office
        .agents
        .update_status(agent.id, AgentStatus::Working)
        .expect("status");
    let change = DefinitionChange {
        command: Some("codex".to_owned()),
        working_folder: Some(absolute_folder("elsewhere")),
        ..DefinitionChange::default()
    };

    let error = office
        .update_definition()
        .handle(agent.id, &change)
        .expect_err("refused");

    assert_eq!(
        refused_pairs(error),
        [
            (DefinitionField::Command, DefinitionRule::Locked),
            (DefinitionField::WorkingFolder, DefinitionRule::Locked)
        ]
    );
}

#[test]
fn a_rename_of_an_agent_with_its_own_worktree_keeps_the_worktree() {
    let office = Office::new();
    let worktrees = FakeWorktrees::new(&absolute_folder("trees"));
    let agent = add_agent_with_worktree(&office, worktrees.worktree());

    let saved = office
        .update_definition()
        .handle(agent.id, &rename("Grace"))
        .expect("kept");

    assert_eq!(saved.agent.worktree, agent.worktree);
    assert_eq!(stored(&office, &agent).worktree, agent.worktree);
}

#[test]
fn a_value_equal_to_the_stored_one_is_no_change_and_writes_no_record() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Working);
    let change = DefinitionChange {
        name: Some("Ada".to_owned()),
        command: Some(" claude ".to_owned()),
        working_folder: agent.working_folder.clone(),
        ..DefinitionChange::default()
    };

    let saved = office
        .update_definition()
        .handle(agent.id, &change)
        .expect("nothing to change");

    assert_eq!(saved.changed, []);
    assert_eq!(saved.agent, agent);
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn a_kept_save_writes_one_record_entry_that_names_fields_and_no_command() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    let project = add_project(&office);
    let change = DefinitionChange {
        name: Some("Grace".to_owned()),
        command: Some("codex --secret-flag=hunter2".to_owned()),
        project_id: Some(Some(project.id)),
        ..DefinitionChange::default()
    };

    office
        .update_definition()
        .handle(agent.id, &change)
        .expect("kept");

    let entries = office.recorder.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, AgentAction::DefinitionChange);
    assert_eq!(entries[0].agent_id, agent.id);
    assert_eq!(entries[0].failure, None);
    let detail = entries[0].detail.as_deref().expect("detail");
    assert_eq!(detail, "fields: name, command, project; name: Ada -> Grace");
    assert!(!detail.contains("hunter2"));
}

#[test]
fn a_record_without_a_rename_has_no_name_part() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    office
        .update_definition()
        .handle(agent.id, &new_command("codex"))
        .expect("kept");

    let entries = office.recorder.entries();
    assert_eq!(entries[0].detail.as_deref(), Some("fields: command"));
}

#[test]
fn two_saves_of_different_fields_are_both_kept() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    office
        .update_definition()
        .handle(agent.id, &rename("Grace"))
        .expect("first");
    office
        .update_definition()
        .handle(agent.id, &new_command("codex"))
        .expect("second");

    let kept = stored(&office, &agent);
    assert_eq!(kept.name.as_str(), "Grace");
    assert_eq!(kept.command.as_str(), "codex");
    assert_eq!(office.recorder.entries().len(), 2);
}

/// A store that lets another save win a set number of times between the
/// read of the agent and the write.
struct RacingAgents {
    inner: std::sync::Arc<MemoryAgents>,
    races_left: Mutex<u32>,
}

impl RacingAgents {
    fn race_once(&self, current: &Agent) {
        let mut races_left = self.races_left.lock().expect("races");
        if *races_left == 0 {
            return;
        }
        *races_left -= 1;
        let rival = current
            .redefine(&rename(&format!("Rival {races_left}")))
            .expect("rival");
        let outcome = self
            .inner
            .update_definition(current, &rival)
            .expect("rival save");
        assert!(matches!(outcome, DefinitionOutcome::Kept(_)));
    }
}

impl AgentStore for RacingAgents {
    fn insert(&self, agent: &Agent) -> Result<(), PortError> {
        self.inner.insert(agent)
    }

    fn find(&self, id: AgentId) -> Result<Option<Agent>, PortError> {
        self.inner.find(id)
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        self.inner.list()
    }

    fn update_status(&self, id: AgentId, status: AgentStatus) -> Result<(), PortError> {
        self.inner.update_status(id, status)
    }

    fn update_task(
        &self,
        id: AgentId,
        task: Option<&agent_domain::value_objects::TaskText>,
    ) -> Result<(), PortError> {
        self.inner.update_task(id, task)
    }

    fn update_temp_objective(
        &self,
        id: AgentId,
        objective: &agent_domain::value_objects::Objective,
    ) -> Result<(), PortError> {
        self.inner.update_temp_objective(id, objective)
    }

    fn update_definition(
        &self,
        current: &Agent,
        next: &Agent,
    ) -> Result<DefinitionOutcome, PortError> {
        self.race_once(current);
        self.inner.update_definition(current, next)
    }

    fn delete(&self, id: AgentId) -> Result<(), PortError> {
        self.inner.delete(id)
    }
}

fn racing_handler(office: &Office, races: u32) -> UpdateDefinitionHandler {
    let agents = RacingAgents {
        inner: office.agents.clone(),
        races_left: Mutex::new(races),
    };
    UpdateDefinitionHandler::new(
        std::sync::Arc::new(agents),
        office.projects.clone(),
        office.journal(),
    )
}

#[test]
fn a_save_whose_version_moved_reads_again_and_is_kept_with_the_other_save() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    let saved = racing_handler(&office, 1)
        .handle(agent.id, &new_command("codex"))
        .expect("kept after one retry");

    assert_eq!(saved.agent.name.as_str(), "Rival 0");
    assert_eq!(saved.agent.command.as_str(), "codex");
    assert_eq!(office.recorder.entries().len(), 1);
}

#[test]
fn a_save_whose_version_moves_twice_is_a_conflict_and_writes_no_record() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    let error = racing_handler(&office, 2)
        .handle(agent.id, &new_command("codex"))
        .expect_err("conflict");

    assert!(matches!(
        error,
        DefinitionError::Failed(ApplicationError::Conflict(_))
    ));
    assert_eq!(stored(&office, &agent).command.as_str(), "claude");
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn a_retry_drops_a_field_that_the_other_save_already_set() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    let handler = racing_handler(&office, 1);

    let saved = handler.handle(agent.id, &rename("Rival 0")).expect("kept");

    assert_eq!(saved.changed, []);
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn a_rename_expecting_another_name_is_a_conflict_and_keeps_the_agent() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    let error = office
        .update_definition()
        .handle_if_named(agent.id, &rename("Grace"), Some("Bo"))
        .expect_err("stale");

    assert_eq!(
        error,
        DefinitionError::Failed(ApplicationError::Conflict(format!(
            "the agent is now named {}",
            agent.name
        )))
    );
    assert_eq!(stored(&office, &agent).name, agent.name);
}

#[test]
fn an_archived_agent_is_not_changed_and_the_refusal_names_the_archive() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office.agents.archive(agent.id);

    let error = office
        .update_definition()
        .handle(agent.id, &rename("Grace"))
        .expect_err("archived");

    assert_eq!(
        error,
        DefinitionError::Failed(ApplicationError::Archived(
            "Ada is archived; restore it first".to_owned()
        ))
    );
    assert_eq!(stored(&office, &agent).name.as_str(), "Ada");
    assert_eq!(office.recorder.entries().len(), 0);
}

const SHARED_CLOCK_MILLIS: i64 = 1_700_000_000_000;

fn settings_of(office: &Office, agent: &Agent) -> ApprovedSettings {
    office
        .agents
        .approved_settings(agent.id)
        .expect("read")
        .expect("settings of the stored agent")
}

fn new_folder(folder: &str) -> DefinitionChange {
    DefinitionChange {
        working_folder: Some(absolute_folder(folder)),
        ..DefinitionChange::default()
    }
}

#[test]
fn a_person_save_with_the_flag_writes_the_approved_value_and_clears_the_agent_mark() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    let other = AgentId::generate();
    {
        let _scope = ActorScope::enter(Actor::Agent(other));
        office
            .update_definition()
            .handle(agent.id, &new_command("codex"))
            .expect("agent change");
    }
    assert!(
        settings_of(&office, &agent)
            .command_changed_by_agent
            .is_some()
    );

    office
        .update_definition()
        .handle_approved_if_named(agent.id, &new_command("gemini"), None)
        .expect("person save");

    let settings = settings_of(&office, &agent);
    assert_eq!(settings.command.as_deref(), Some("gemini"));
    assert_eq!(settings.command_changed_by_agent, None);
}

#[test]
fn a_person_save_of_the_folder_writes_the_approved_folder() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    office
        .update_definition()
        .handle_approved_if_named(agent.id, &new_folder("moved"), None)
        .expect("person save");

    let settings = settings_of(&office, &agent);
    assert_eq!(
        settings.folder,
        Some(absolute_folder("moved").to_string_lossy().into_owned())
    );
    assert_eq!(settings.command, None);
}

#[test]
fn a_save_without_the_flag_under_the_default_actor_writes_no_approved_value() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    office
        .update_definition()
        .handle(agent.id, &new_command("codex"))
        .expect("kept");

    let settings = settings_of(&office, &agent);
    assert_eq!(settings.command, None);
    assert_eq!(settings.command_changed_by_agent, None);
}

#[test]
fn an_agent_change_of_the_command_sets_the_mark_with_the_agent_and_the_time() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    let asker = AgentId::generate();

    {
        let _scope = ActorScope::enter(Actor::Agent(asker));
        office
            .update_definition()
            .handle(agent.id, &new_command("codex"))
            .expect("kept");
    }

    let settings = settings_of(&office, &agent);
    let mark = settings.command_changed_by_agent.expect("mark");
    assert_eq!(mark.agent_id, asker);
    assert_eq!(mark.at, Timestamp::from_unix_millis(SHARED_CLOCK_MILLIS));
    assert_eq!(settings.folder_changed_by_agent, None);
    assert_eq!(settings.command, None);
}

#[test]
fn an_agent_actor_with_the_flag_is_not_an_agent_change_and_a_rename_sets_no_mark() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    {
        let _scope = ActorScope::enter(Actor::Agent(AgentId::generate()));
        office
            .update_definition()
            .handle(agent.id, &rename("Grace"))
            .expect("kept");
    }

    assert_eq!(settings_of(&office, &agent), ApprovedSettings::default());
}

#[test]
fn a_flagged_person_save_drops_the_pending_value_of_its_field_and_reports_it() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office
        .agents
        .set_pending(agent.id, command_change("codex"), "item-1")
        .expect("pending command");
    office
        .agents
        .set_pending(agent.id, folder_change("/other"), "item-1")
        .expect("pending folder");

    let saved = office
        .update_definition()
        .handle_approved_if_named(agent.id, &new_command("gemini"), None)
        .expect("person save");

    assert_eq!(saved.dropped_pending, [ApprovedField::Command]);
    let settings = settings_of(&office, &agent);
    assert_eq!(settings.pending_command, None);
    assert!(settings.pending_folder.is_some());
}

#[test]
fn a_save_without_the_flag_keeps_a_pending_value() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office
        .agents
        .set_pending(agent.id, command_change("codex"), "item-1")
        .expect("pending");

    let saved = office
        .update_definition()
        .handle(agent.id, &new_command("gemini"))
        .expect("kept");

    assert_eq!(saved.dropped_pending, []);
    assert!(settings_of(&office, &agent).pending_command.is_some());
}
