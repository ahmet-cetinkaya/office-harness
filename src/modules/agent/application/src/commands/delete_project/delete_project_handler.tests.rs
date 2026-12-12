// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::common::errors::PortError;
use crate::common::interfaces::{AgentStore, ProjectTeams};
use crate::test_support::{MemoryAgents, MemoryProjects, agent_in_project, project_named};

#[test]
fn an_unused_project_is_deleted() {
    let projects = Arc::new(MemoryProjects::new(Arc::new(MemoryAgents::default())));
    let project = project_named("Docs");
    projects.insert(&project).expect("insert");

    DeleteProjectHandler::new(projects.clone())
        .handle(project.id)
        .expect("delete");

    assert_eq!(projects.all().len(), 0);
}

#[test]
fn a_project_in_use_conflicts_and_names_its_agents() {
    let agents = Arc::new(MemoryAgents::default());
    let projects = Arc::new(MemoryProjects::new(agents.clone()));
    let project = project_named("Docs");
    projects.insert(&project).expect("insert");
    agents
        .insert(&agent_in_project("Ana", project.id))
        .expect("agent");

    let error = DeleteProjectHandler::new(projects.clone())
        .handle(project.id)
        .expect_err("in use");

    assert!(matches!(&error, ApplicationError::Conflict(text) if text.contains("Ana")));
    assert_eq!(projects.all().len(), 1);
}

#[test]
fn an_unknown_project_is_not_found() {
    let projects = Arc::new(MemoryProjects::new(Arc::new(MemoryAgents::default())));

    let error = DeleteProjectHandler::new(projects)
        .handle(ProjectId::generate())
        .expect_err("unknown");

    assert!(matches!(error, ApplicationError::NotFound(_)));
}

struct FakeTeams(Vec<String>);

impl ProjectTeams for FakeTeams {
    fn team_names_using(&self, _project_id: ProjectId) -> Result<Vec<String>, PortError> {
        Ok(self.0.clone())
    }
}

#[test]
fn a_project_used_by_agents_and_teams_conflicts_and_names_all() {
    let agents = Arc::new(MemoryAgents::default());
    let projects = Arc::new(MemoryProjects::new(agents.clone()));
    let project = project_named("Docs");
    projects.insert(&project).expect("insert");
    agents
        .insert(&agent_in_project("Ana", project.id))
        .expect("agent");
    agents
        .insert(&agent_in_project("Bo", project.id))
        .expect("agent");

    let teams = Arc::new(FakeTeams(vec!["Web".to_owned()]));
    let error = DeleteProjectHandler::new(projects.clone())
        .with_teams(teams)
        .handle(project.id)
        .expect_err("in use");

    assert_eq!(
        error,
        ApplicationError::Conflict(
            "project Docs is still used by the agents Ana, Bo and the teams Web".to_owned()
        )
    );
    assert_eq!(projects.all().len(), 1);
}

#[test]
fn a_project_used_by_a_team_only_conflicts_and_names_the_team() {
    let projects = Arc::new(MemoryProjects::new(Arc::new(MemoryAgents::default())));
    let project = project_named("Docs");
    projects.insert(&project).expect("insert");

    let teams = Arc::new(FakeTeams(vec!["Core".to_owned()]));
    let error = DeleteProjectHandler::new(projects.clone())
        .with_teams(teams)
        .handle(project.id)
        .expect_err("in use");

    assert_eq!(
        error,
        ApplicationError::Conflict("project Docs is still used by the teams Core".to_owned())
    );
    assert_eq!(projects.all().len(), 1);
}
