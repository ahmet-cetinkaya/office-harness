// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const CLAUDE_LIMIT: Option<usize> = Some(200);

#[test]
fn the_parts_are_project_task_name_and_id_one_space_apart() {
    let name = SessionName::form(Some("web"), "fix login", "T-1", CLAUDE_LIMIT);
    assert_eq!(name.as_str(), "web fix login T-1");
}

#[test]
fn an_agent_with_no_project_leaves_the_project_out() {
    let name = SessionName::form(None, "fix login", "issue-318", None);
    assert_eq!(name.as_str(), "fix login issue-318");
}

#[test]
fn a_forbidden_project_character_becomes_a_space_and_the_ends_are_trimmed() {
    let name = SessionName::form(Some("\u{200B}web\napp\t"), "fix", "T-1", None);
    assert_eq!(name.as_str(), "web app fix T-1");
}

#[test]
fn a_project_that_is_empty_once_cleaned_is_left_out() {
    let name = SessionName::form(Some(" \u{202E}\n "), "fix", "T-1", None);
    assert_eq!(name.as_str(), "fix T-1");
}

#[test]
fn only_the_task_name_is_shortened_to_100_characters() {
    let task = "a".repeat(80);
    let project = "p".repeat(40);
    let name = SessionName::form(Some(&project), &task, "T-12", CLAUDE_LIMIT);
    assert_eq!(name.as_str().chars().count(), 100);
    assert!(name.as_str().starts_with(&format!("{project} ")));
    assert!(name.as_str().ends_with(" T-12"));
}

#[test]
fn a_cli_limit_below_100_shortens_the_task_name_to_it() {
    let name = SessionName::form(Some("web"), "fix the login form", "T-1", Some(16));
    assert_eq!(name.as_str(), "web fix the T-1");
    assert!(name.as_str().chars().count() <= 16);
}

#[test]
fn a_name_that_fits_is_not_shortened() {
    let task = "b".repeat(80);
    let name = SessionName::form(None, &task, "T-1", None);
    assert_eq!(name.as_str(), format!("{task} T-1"));
}

#[test]
fn the_task_name_keeps_one_character_and_the_project_is_shortened_after_it() {
    let project = "p".repeat(64);
    let id = "i".repeat(32);
    let name = SessionName::form(Some(&project), "fix", &id, Some(50));
    assert_eq!(name.as_str(), format!("{} f {id}", "p".repeat(15)));
}

#[test]
fn a_long_project_and_the_longest_id_stay_within_100_characters() {
    let project = "p".repeat(120);
    let id = "i".repeat(32);
    let name = SessionName::form(Some(&project), "fix login", &id, CLAUDE_LIMIT);
    assert_eq!(name.as_str().chars().count(), 100);
    assert!(name.as_str().ends_with(&format!(" f {id}")));
}

#[test]
fn a_project_with_no_room_left_is_left_out() {
    let id = "i".repeat(32);
    let name = SessionName::form(Some("web"), "fix", &id, Some(35));
    assert_eq!(name.as_str(), format!("f {id}"));
}
