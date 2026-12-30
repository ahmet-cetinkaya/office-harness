// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_domain::{Card, CardColumn, Hold, HoldSetter, Link, Maker, Target, TaskSession};

use super::*;
use crate::preview::tests::{agent, schedule};

fn outcome_for(document: &OfficeDocument, reasons: &[&str]) -> WriteOutcome {
    WriteOutcome {
        pinned_titles: crate::memory_summary::pinned_titles(document),
        counts: Counts::of(document),
        schedule_off_reasons: reasons.iter().map(|reason| (*reason).to_owned()).collect(),
        holds_in_force: true,
    }
}

fn card(title: &str, assignee: Link) -> Card {
    Card {
        title: title.to_owned(),
        note: String::new(),
        column: CardColumn::Todo,
        order: 0,
        project: None,
        assignee,
    }
}

fn result_of(document: &OfficeDocument, reasons: &[&str]) -> ImportResult {
    ImportResult::of(document, &outcome_for(document, reasons)).expect("the result is built")
}

#[test]
fn a_plain_office_lists_only_the_counts_and_the_secret_notice() {
    let mut document = OfficeDocument::empty();
    document.agents.push(agent("a1", "Ada"));

    let result = result_of(&document, &[]);

    assert_eq!(result.counts.agents, 1);
    assert!(result.secrets_not_carried);
    assert_eq!(
        result.card_data_not_carried,
        ["comments", "activity", "attachments"].map(str::to_owned)
    );
    assert_eq!(result.placeholders_nameless, 0);
    assert!(
        result.environment_variables_without_value.is_empty(),
        "an environment variable was listed"
    );
    assert!(result.schedules_off.is_empty(), "a schedule was listed");
    assert_eq!(result.links_not_carried, LinksNotCarried::default());
    assert!(result.agents_held.is_empty(), "an agent was listed as held");
    assert_eq!(
        result.left_to_do,
        [
            LEFT_START_AGENTS,
            LEFT_CREATE_SECRETS,
            LEFT_TURN_ON_SWITCHES,
            LEFT_SET_WHAT_THE_FILE_LACKS
        ]
        .map(str::to_owned)
    );
}

/// The file cannot say whether the person changed them, so the line always shows.
#[test]
fn an_import_names_what_to_set_again_because_the_file_does_not_hold_it() {
    let result = result_of(&OfficeDocument::empty(), &[]);

    let line = result
        .left_to_do
        .iter()
        .find(|line| line.ends_with("They are not in the file."))
        .expect("the line shows");
    for kind in [
        "personas",
        "changed system prompts",
        "Expert mode",
        "the CEO guide",
        "the agent language",
        "the limits of agents for structure changes and memory writes",
        "search by meaning",
    ] {
        assert!(line.contains(kind), "{kind} is not named");
    }
}

#[test]
fn nameless_placeholders_and_environment_names_are_listed() {
    let mut document = OfficeDocument::empty();
    let mut ada = agent("a1", "Ada");
    ada.env_names = vec!["API_KEY".to_owned(), "TOKEN".to_owned()];
    ada.startup_prompt = Some("use [secret] and [secret]".to_owned());
    document.agents.push(ada);

    let result = result_of(&document, &[]);

    assert_eq!(result.placeholders_nameless, 2);
    assert_eq!(
        result.environment_variables_without_value,
        [AgentEnvironment {
            agent: "Ada".to_owned(),
            names: vec!["API_KEY".to_owned(), "TOKEN".to_owned()],
        }]
    );
    assert!(result.left_to_do.contains(&LEFT_SET_ENVIRONMENT.to_owned()));
    assert!(
        result
            .left_to_do
            .contains(&LEFT_REPLACE_PLACEHOLDERS.to_owned())
    );
}

#[test]
fn a_schedule_with_every_link_is_not_listed_and_the_others_keep_their_reason() {
    let mut document = OfficeDocument::empty();
    document.agents.push(agent("a1", "Ada"));
    document.schedules.push(schedule(
        "Kept",
        "go",
        Target::Agent(Link::Ref("a1".to_owned())),
    ));
    document.schedules.push(schedule(
        "Lost",
        "go",
        Target::Agent(Link::NotCarried("Gone".to_owned())),
    ));

    let result = result_of(&document, &["imported", "target_deleted"]);

    assert_eq!(
        result.schedules_off,
        [ScheduleOff {
            name: "Lost".to_owned(),
            reason: "target_deleted".to_owned()
        }]
    );
    assert!(result.left_to_do.contains(&LEFT_EDIT_SCHEDULES.to_owned()));
}

#[test]
fn a_schedule_that_lost_target_and_maker_names_both_links() {
    let mut document = OfficeDocument::empty();
    let mut both = schedule(
        "Both",
        "go",
        Target::Agent(Link::NotCarried("Old target".to_owned())),
    );
    both.maker = Maker::Agent(Link::NotCarried("Old maker".to_owned()));
    document.schedules.push(both);

    let result = result_of(&document, &["target_deleted"]);

    let roles: Vec<(&str, &str)> = result
        .links_not_carried
        .schedules
        .iter()
        .map(|link| (link.role.as_str(), link.name.as_str()))
        .collect();
    assert_eq!(roles, [("target", "Old target"), ("maker", "Old maker")]);
    assert_eq!(result.schedules_off[0].reason, "target_deleted");
}

#[test]
fn a_card_and_a_task_session_of_a_temp_are_named() {
    let mut document = OfficeDocument::empty();
    document
        .cards
        .push(card("Fix it", Link::NotCarried("Tempy".to_owned())));
    document.cards.push(card("Kept", Link::None));
    document.task_sessions.push(TaskSession {
        agent: Link::NotCarried("Tempy".to_owned()),
        task_id: "T-1".to_owned(),
        session_name: "one".to_owned(),
        name_in_cli: false,
        started_at: 1,
        last_used_at: 2,
        last_text: None,
    });

    let result = result_of(&document, &[]);

    assert_eq!(result.links_not_carried.cards.len(), 1);
    assert_eq!(result.links_not_carried.cards[0].record, "Fix it");
    assert_eq!(result.links_not_carried.cards[0].name, "Tempy");
    assert_eq!(result.links_not_carried.task_sessions[0].record, "one");
    assert!(result.left_to_do.contains(&LEFT_CHECK_LINKS.to_owned()));
}

#[test]
fn held_agents_are_listed_with_who_set_each_hold() {
    let mut document = OfficeDocument::empty();
    let mut held = agent("a1", "Ada");
    held.holds = vec![
        Hold {
            set_by: HoldSetter::Person,
            reason: None,
            since: 1,
        },
        Hold {
            set_by: HoldSetter::Office,
            reason: Some("loop".to_owned()),
            since: 2,
        },
    ];
    document.agents.push(held);
    document.agents.push(agent("a2", "Bob"));

    let result = result_of(&document, &[]);

    assert_eq!(result.agents_held.len(), 1);
    assert_eq!(result.agents_held[0].agent, "Ada");
    assert_eq!(
        result.agents_held[0].holds,
        [
            HeldBy {
                set_by: "person".to_owned(),
                reason: None
            },
            HeldBy {
                set_by: "office".to_owned(),
                reason: Some("loop".to_owned())
            },
        ]
    );
    assert!(result.left_to_do.contains(&LEFT_RELEASE_HOLDS.to_owned()));
}

#[test]
fn a_text_with_a_control_character_is_shown_through_visible_text() {
    let mut document = OfficeDocument::empty();
    document.agents.push(agent("a1", "Ada\u{202e}x"));
    let mut held = agent("a2", "Bob");
    held.env_names = vec!["NAME".to_owned()];
    document.agents.push(held);

    let result = result_of(&document, &[]);
    let text = result.to_text().expect("text");

    assert!(
        !text.contains('\u{202e}'),
        "a bidirectional mark reached the text"
    );
}

#[test]
fn the_result_text_parses_back_to_the_result() {
    let mut document = OfficeDocument::empty();
    document.agents.push(agent("a1", "Ada"));
    let result = result_of(&document, &[]);

    let parsed: ImportResult =
        serde_json::from_str(&result.to_text().expect("text")).expect("parses");

    assert_eq!(parsed, result);
}

#[test]
fn holds_not_in_force_are_left_to_do() {
    let mut document = OfficeDocument::empty();
    document.agents.push(agent("a1", "Ada"));
    let outcome = WriteOutcome {
        holds_in_force: false,
        ..outcome_for(&document, &[])
    };

    let result = ImportResult::of(&document, &outcome).expect("the result is built");

    assert!(!result.holds_in_force);
    assert!(
        result
            .left_to_do
            .contains(&LEFT_RESTART_FOR_HOLDS.to_owned())
    );
}
