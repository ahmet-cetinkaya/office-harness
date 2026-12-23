// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::AgentWorktree;

use super::*;
use crate::test_support::{Office, absolute_folder, agent_in_project, project_named};

/// A machine on which every folder but `gone` exists.
struct AllButGone;

impl FolderCheck for AllButGone {
    fn is_folder(&self, folder: &Path) -> bool {
        !folder.ends_with("gone")
    }
}

struct Fixture {
    office: Office,
    project: Project,
    handler: SetProjectFolderHandler,
}

fn fixture() -> Fixture {
    let office = Office::new();
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let handler = SetProjectFolderHandler::new(
        office.projects.clone(),
        office.agents.clone(),
        Arc::new(AllButGone),
        office.journal(),
    );
    Fixture {
        office,
        project,
        handler,
    }
}

impl Fixture {
    fn save(&self, folder: &Path) -> Result<ProjectFolderSaved, FolderRefusal> {
        self.handler.handle(&SetProjectFolderRequest {
            project_id: self.project.id,
            folder: folder.to_path_buf(),
            expected_folder: self.project.folder.clone(),
        })
    }

    fn stored_folder(&self) -> PathBuf {
        self.office.projects.all()[0].folder.clone()
    }

    fn add(&self, agent: &Agent) {
        self.office.agents.insert(agent).expect("agent");
    }
}

#[test]
fn a_new_folder_is_stored_and_recorded_for_each_agent_that_starts_in_it() {
    let fixture = fixture();
    let folder_agent = agent_in_project("Bo", fixture.project.id);
    let mut in_worktree = agent_in_project("Wu", fixture.project.id);
    in_worktree.worktree = Some(AgentWorktree {
        repository: absolute_folder("project"),
        base: "main".to_owned(),
        branch: "wu".to_owned(),
        folder: absolute_folder("wu"),
    });
    fixture.add(&folder_agent);
    fixture.add(&in_worktree);
    fixture.office.add_agent(
        "Own",
        "claude",
        &absolute_folder("own"),
        AgentStatus::Stopped,
    );
    let new_folder = absolute_folder("new-site");

    let saved = fixture.save(&new_folder).expect("saved");

    assert!(saved.is_changed);
    assert_eq!(saved.project.folder, new_folder);
    assert_eq!(fixture.stored_folder(), new_folder);
    let entries = fixture.office.recorder.entries();
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].agent_id, folder_agent.id);
    assert_eq!(entries[0].action, AgentAction::ProjectFolderChange);
    assert_eq!(
        entries[0].detail,
        Some(format!(
            "Site: from {} to {}",
            fixture.project.folder.display(),
            new_folder.display()
        ))
    );
}

#[test]
fn the_folder_of_now_changes_and_records_nothing_even_when_it_is_gone() {
    let fixture = fixture();
    fixture.add(&agent_in_project("Bo", fixture.project.id));

    let saved = fixture
        .save(&fixture.project.folder.clone())
        .expect("saved");

    assert!(!saved.is_changed);
    assert_eq!(fixture.office.recorder.entries(), []);
}

#[test]
fn a_relative_a_missing_and_an_outdated_folder_change_nothing() {
    let fixture = fixture();
    fixture.add(&agent_in_project("Bo", fixture.project.id));

    let relative = fixture.save(Path::new("site"));
    let missing = fixture.save(&absolute_folder("gone"));
    let outdated = fixture.handler.handle(&SetProjectFolderRequest {
        project_id: fixture.project.id,
        folder: absolute_folder("new-site"),
        expected_folder: absolute_folder("older"),
    });

    assert_eq!(relative, Err(FolderRefusal::Relative));
    assert_eq!(missing, Err(FolderRefusal::NotAFolder));
    assert_eq!(
        outdated,
        Err(FolderRefusal::Stale {
            current: fixture.project.folder.display().to_string()
        })
    );
    assert_eq!(fixture.stored_folder(), fixture.project.folder);
    assert_eq!(fixture.office.recorder.entries(), []);
}

#[test]
fn a_project_that_is_gone_is_not_found() {
    let fixture = fixture();
    fixture
        .office
        .projects
        .delete(fixture.project.id, &[])
        .expect("delete");

    let refusal = fixture.save(&absolute_folder("new-site"));

    assert!(
        matches!(
            refusal,
            Err(FolderRefusal::Other(ApplicationError::NotFound(_)))
        ),
        "{refusal:?}"
    );
}
