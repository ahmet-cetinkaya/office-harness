// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_domain::{OfficeDocument, Team, Template, TemplateKind};
use serde_json::json;

use super::find;
use crate::error::BackupError;

fn team(reference: &str, name: &str) -> Team {
    Team {
        reference: reference.to_owned(),
        name: name.to_owned(),
        project: None,
        lead: Some("a1".to_owned()),
        members: Vec::new(),
        created_at: 0,
    }
}

fn template(name: &str) -> Template {
    Template {
        kind: TemplateKind::Agent,
        name: name.to_owned(),
        body: json!({}),
    }
}

fn collision_kind(document: &OfficeDocument) -> Option<&'static str> {
    match find(document) {
        Err(BackupError::NameCollision { kind, .. }) => Some(kind),
        _ => None,
    }
}

#[test]
fn team_names_collide_ignoring_case_and_outer_spaces() {
    let mut document = OfficeDocument::empty();
    document.teams.push(team("t1", "Platform"));
    document.teams.push(team("t2", "  PLATFORM "));
    assert_eq!(collision_kind(&document), Some("teams"));
}

#[test]
fn template_names_collide_ignoring_case() {
    let mut document = OfficeDocument::empty();
    document.templates.push(template("Reviewer"));
    document.templates.push(template("REVIEWER"));
    assert_eq!(collision_kind(&document), Some("templates"));
}

#[test]
fn different_team_and_template_names_do_not_collide() {
    let mut document = OfficeDocument::empty();
    document.teams.push(team("t1", "One"));
    document.teams.push(team("t2", "Two"));
    document.templates.push(template("One"));
    document.templates.push(template("Two"));
    assert_eq!(collision_kind(&document), None);
}
