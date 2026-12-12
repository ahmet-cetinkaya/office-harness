// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::NameRule;

use super::*;
use crate::test_support::{MemoryAgents, MemoryProjects, project_named};

/// A store with the projects Docs and Site.
fn handler() -> (RenameProjectHandler, Arc<MemoryProjects>, Project) {
    let projects = Arc::new(MemoryProjects::new(Arc::new(MemoryAgents::default())));
    let docs = project_named("Docs");
    projects.insert(&docs).expect("insert");
    projects.insert(&project_named("Site")).expect("insert");
    (RenameProjectHandler::new(projects.clone()), projects, docs)
}

fn rename(project: &Project, name: &str) -> RenameProjectRequest {
    RenameProjectRequest {
        project_id: project.id,
        name: name.to_owned(),
        expected_name: "Docs".to_owned(),
    }
}

fn stored_name(projects: &MemoryProjects, project: &Project) -> String {
    projects
        .find(project.id)
        .expect("find")
        .expect("the project")
        .name
        .to_string()
}

#[test]
fn a_trimmed_name_of_64_characters_is_stored() {
    let (handler, projects, docs) = handler();
    let long_name = "a".repeat(64);

    let renamed = handler
        .handle(&rename(&docs, &format!("  {long_name} ")))
        .expect("rename");

    assert_eq!(renamed.name.as_str(), long_name);
    assert_eq!(stored_name(&projects, &docs), long_name);
}

#[test]
fn a_name_of_one_character_and_the_own_name_in_another_case_are_stored() {
    let (handler, projects, docs) = handler();

    handler.handle(&rename(&docs, "DOCS")).expect("own name");
    let mut one = rename(&docs, "D");
    one.expected_name = "DOCS".to_owned();
    handler.handle(&one).expect("one character");

    assert_eq!(stored_name(&projects, &docs), "D");
}

#[test]
fn an_empty_long_or_taken_name_names_its_rule_and_changes_nothing() {
    let (handler, projects, docs) = handler();

    let rules =
        ["  ", &"a".repeat(65), "site"].map(|name| match handler.handle(&rename(&docs, name)) {
            Err(RenameRefusal::Name { rule, .. }) => rule,
            other => panic!("expected a name refusal, got {other:?}"),
        });

    assert_eq!(rules, [NameRule::Empty, NameRule::TooLong, NameRule::Taken]);
    assert_eq!(stored_name(&projects, &docs), "Docs");
}

#[test]
fn a_stale_expected_name_answers_the_current_name() {
    let (handler, projects, docs) = handler();
    let mut stale = rename(&docs, "Guides");
    stale.expected_name = "Old docs".to_owned();

    let refusal = handler.handle(&stale).expect_err("stale");

    assert_eq!(
        refusal,
        RenameRefusal::Stale {
            current: "Docs".to_owned()
        }
    );
    assert_eq!(stored_name(&projects, &docs), "Docs");
}

#[test]
fn a_gone_project_is_not_found() {
    let (handler, _, _) = handler();
    let gone = project_named("Gone");

    let refusal = handler.handle(&rename(&gone, "Other")).expect_err("gone");

    assert!(matches!(
        refusal,
        RenameRefusal::Other(ApplicationError::NotFound(_))
    ));
}
