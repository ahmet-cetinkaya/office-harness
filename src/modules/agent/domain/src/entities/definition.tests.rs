// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};

use super::*;
use crate::enums::AgentStatus;
use crate::value_objects::{AgentWorktree, MachineId};

#[cfg(unix)]
const FOLDER: &str = "/work/ana";
#[cfg(unix)]
const OTHER_FOLDER: &str = "/work/bea";
#[cfg(windows)]
const FOLDER: &str = "C:\\work\\ana";
#[cfg(windows)]
const OTHER_FOLDER: &str = "C:\\work\\bea";

fn ana() -> Agent {
    Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", "Ana").expect("name"),
        AgentCommand::parse("claude --verbose").expect("command"),
        Some(PathBuf::from(FOLDER)),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(1),
    )
    .expect("agent")
}

fn change() -> DefinitionChange {
    DefinitionChange::default()
}

fn failures_of(agent: &Agent, change: &DefinitionChange) -> Vec<(DefinitionField, DefinitionRule)> {
    agent
        .redefine(change)
        .expect_err("failures")
        .into_iter()
        .map(|failure| (failure.field, failure.rule))
        .collect()
}

#[test]
fn a_valid_change_gives_the_new_definition_and_keeps_the_rest() {
    let mut agent = ana();
    agent.status = AgentStatus::Failed;
    let project = ProjectId::generate();

    let next = agent
        .redefine(&DefinitionChange {
            name: Some("  Grace ".to_owned()),
            command: Some("codex".to_owned()),
            working_folder: Some(PathBuf::from(OTHER_FOLDER)),
            project_id: Some(Some(project)),
        })
        .expect("kept");

    assert_eq!(next.name.as_str(), "Grace");
    assert_eq!(next.command.as_str(), "codex");
    assert_eq!(next.working_folder, Some(PathBuf::from(OTHER_FOLDER)));
    assert_eq!(next.project_id, Some(project));
    assert_eq!(next.id, agent.id);
    assert_eq!(next.status, AgentStatus::Failed);
    assert_eq!(next.created_at, agent.created_at);
}

#[test]
fn an_empty_name_fails_alone() {
    let change = DefinitionChange {
        name: Some("   ".to_owned()),
        ..change()
    };

    assert_eq!(
        failures_of(&ana(), &change),
        [(DefinitionField::Name, DefinitionRule::Empty)]
    );
}

#[test]
fn a_name_of_65_characters_fails_alone_and_64_pass() {
    let long = DefinitionChange {
        name: Some("a".repeat(65)),
        ..change()
    };
    let longest = DefinitionChange {
        name: Some("a".repeat(64)),
        ..change()
    };

    assert_eq!(
        failures_of(&ana(), &long),
        [(DefinitionField::Name, DefinitionRule::TooLong)]
    );
    assert!(ana().redefine(&longest).is_ok());
}

#[test]
fn an_empty_command_fails_alone() {
    let change = DefinitionChange {
        command: Some(" ".to_owned()),
        ..change()
    };

    assert_eq!(
        failures_of(&ana(), &change),
        [(DefinitionField::Command, DefinitionRule::Empty)]
    );
}

#[test]
fn a_command_that_cannot_be_read_fails_alone() {
    let change = DefinitionChange {
        command: Some("claude \"never closed".to_owned()),
        ..change()
    };

    assert_eq!(
        failures_of(&ana(), &change),
        [(DefinitionField::Command, DefinitionRule::Unreadable)]
    );
}

#[test]
fn a_relative_folder_fails_alone() {
    let change = DefinitionChange {
        working_folder: Some(PathBuf::from("work/ana")),
        ..change()
    };

    assert_eq!(
        failures_of(&ana(), &change),
        [(DefinitionField::WorkingFolder, DefinitionRule::Relative)]
    );
}

#[test]
fn clearing_the_folder_of_an_agent_without_a_project_fails_alone() {
    let change = DefinitionChange {
        working_folder: Some(PathBuf::new()),
        ..change()
    };

    assert_eq!(
        failures_of(&ana(), &change),
        [(
            DefinitionField::WorkingFolder,
            DefinitionRule::NoFolderOrProject
        )]
    );
}

#[test]
fn clearing_the_folder_for_a_project_passes() {
    let project = ProjectId::generate();
    let change = DefinitionChange {
        working_folder: Some(PathBuf::new()),
        project_id: Some(Some(project)),
        ..change()
    };

    let next = ana().redefine(&change).expect("kept");

    assert_eq!(next.working_folder, None);
    assert_eq!(next.project_id, Some(project));
}

#[test]
fn clearing_the_project_of_an_agent_with_only_a_project_fails() {
    let mut agent = ana();
    agent.working_folder = None;
    agent.project_id = Some(ProjectId::generate());
    let change = DefinitionChange {
        project_id: Some(None),
        ..change()
    };

    assert_eq!(
        failures_of(&agent, &change),
        [(
            DefinitionField::WorkingFolder,
            DefinitionRule::NoFolderOrProject
        )]
    );
}

#[test]
fn every_failing_field_is_named_together() {
    let change = DefinitionChange {
        name: Some(String::new()),
        command: Some("claude \"open".to_owned()),
        working_folder: Some(PathBuf::from("relative")),
        project_id: None,
    };

    assert_eq!(
        failures_of(&ana(), &change),
        [
            (DefinitionField::Name, DefinitionRule::Empty),
            (DefinitionField::Command, DefinitionRule::Unreadable),
            (DefinitionField::WorkingFolder, DefinitionRule::Relative),
        ]
    );
}

#[test]
fn an_empty_name_an_empty_command_and_no_place_fail_in_one_answer() {
    let change = DefinitionChange {
        name: Some(String::new()),
        command: Some(String::new()),
        working_folder: Some(PathBuf::new()),
        project_id: None,
    };

    assert_eq!(
        failures_of(&ana(), &change),
        [
            (DefinitionField::Name, DefinitionRule::Empty),
            (DefinitionField::Command, DefinitionRule::Empty),
            (
                DefinitionField::WorkingFolder,
                DefinitionRule::NoFolderOrProject
            ),
        ]
    );
}

#[test]
fn a_change_of_letter_case_alone_is_a_change_of_the_name() {
    let agent = ana();
    let change = DefinitionChange {
        name: Some("ANA".to_owned()),
        ..change()
    };

    let next = agent.redefine(&change).expect("kept");

    assert_eq!(next.name.as_str(), "ANA");
    assert_eq!(next.name.uniqueness_key(), agent.name.uniqueness_key());
    assert_eq!(agent.changed_fields(&next), [DefinitionField::Name]);
}

#[test]
fn fields_equal_to_the_stored_ones_are_dropped_before_the_check() {
    let agent = ana();
    let change = DefinitionChange {
        name: Some(" Ana ".to_owned()),
        command: Some("claude --verbose".to_owned()),
        working_folder: Some(PathBuf::from(FOLDER)),
        project_id: Some(None),
    };

    let next = agent.redefine(&change).expect("kept");

    assert_eq!(next, agent);
    assert_eq!(agent.changed_fields(&next), Vec::new());
}

#[test]
fn a_change_names_only_the_fields_that_differ() {
    let agent = ana();
    let change = DefinitionChange {
        name: Some("Ana".to_owned()),
        command: Some("codex".to_owned()),
        ..change()
    };

    let next = agent.redefine(&change).expect("kept");

    assert_eq!(agent.changed_fields(&next), [DefinitionField::Command]);
}

fn with_worktree(mut agent: Agent) -> Agent {
    agent.worktree = Some(AgentWorktree {
        repository: PathBuf::from(FOLDER),
        base: "main".to_owned(),
        branch: "agent/ana".to_owned(),
        folder: PathBuf::from(FOLDER),
    });
    agent
}

#[test]
fn an_agent_with_its_own_worktree_locks_the_folder_and_the_project() {
    let agent = with_worktree(ana());
    let change = DefinitionChange {
        working_folder: Some(PathBuf::from(OTHER_FOLDER)),
        project_id: Some(Some(ProjectId::generate())),
        ..change()
    };

    assert_eq!(
        failures_of(&agent, &change),
        [
            (DefinitionField::WorkingFolder, DefinitionRule::Locked),
            (DefinitionField::Project, DefinitionRule::Locked),
        ]
    );
}

#[test]
fn an_agent_with_its_own_worktree_still_takes_a_name_and_a_command() {
    let agent = with_worktree(ana());
    let change = DefinitionChange {
        name: Some("Grace".to_owned()),
        command: Some("codex".to_owned()),
        working_folder: Some(PathBuf::from(FOLDER)),
        ..change()
    };

    let next = agent.redefine(&change).expect("kept");

    assert_eq!(next.name.as_str(), "Grace");
    assert_eq!(next.command.as_str(), "codex");
    assert_eq!(next.worktree, agent.worktree);
}

#[test]
fn the_name_is_the_only_field_that_a_running_agent_may_change() {
    assert!(!DefinitionField::Name.is_locked_by_status());
    assert!(DefinitionField::Command.is_locked_by_status());
    assert!(DefinitionField::WorkingFolder.is_locked_by_status());
    assert!(DefinitionField::Project.is_locked_by_status());
}

#[test]
fn an_unknown_project_failure_names_the_project_field() {
    let failure = FieldFailure::unknown_project();

    assert_eq!(failure.field.as_str(), "project_id");
    assert_eq!(failure.rule.as_str(), "unknown_project");
}

#[test]
fn a_command_equal_to_the_stored_one_is_dropped_before_the_check() {
    let mut agent = ana();
    agent.command = AgentCommand::parse("claude \"open").expect("stored");
    let change = DefinitionChange {
        command: Some("  claude \"open ".to_owned()),
        ..change()
    };

    assert_eq!(agent.redefine(&change).expect("dropped"), agent);
}

#[test]
fn an_empty_folder_for_an_agent_with_its_own_worktree_is_locked() {
    let agent = with_worktree(ana());
    let change = DefinitionChange {
        working_folder: Some(PathBuf::new()),
        ..change()
    };

    assert_eq!(
        failures_of(&agent, &change),
        [(DefinitionField::WorkingFolder, DefinitionRule::Locked)]
    );
}

#[test]
fn the_project_field_is_labeled_project_and_the_others_keep_their_wire_name() {
    assert_eq!(DefinitionField::Project.label(), "project");
    assert_eq!(DefinitionField::Project.as_str(), "project_id");
    assert_eq!(DefinitionField::Command.label(), "command");
    assert_eq!(DefinitionField::WorkingFolder.label(), "working_folder");
    assert_eq!(DefinitionField::Name.label(), "name");
}
