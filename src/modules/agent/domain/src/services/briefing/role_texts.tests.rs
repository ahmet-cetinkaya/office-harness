// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::BTreeSet;

use crate::value_objects::SYSTEM_PROMPT_MAX_CHARS;

use super::*;

const AGENT_API_DOC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../docs/agent-api.md");

/// The seven topics of 0079/FR-003, each as the heading that opens it.
const HEADINGS: [&str; 7] = [
    "## Where you stand in the office",
    "## Requests you may send",
    "## What you do on your own",
    "## What you ask your lead or the person to decide",
    "## What only the person does",
    "## How a hold, a limit, and a refusal show",
    "## How to ask the person for a decision",
];

const SHIPPED: [(&str, &str); 2] = [("team lead", TEAM_LEAD_TEXT), ("member", MEMBER_TEXT)];

#[test]
fn each_shipped_text_has_the_seven_headings_in_order() {
    for (name, text) in SHIPPED {
        let positions: Vec<usize> = HEADINGS
            .iter()
            .map(|heading| {
                text.lines()
                    .position(|line| line == *heading)
                    .unwrap_or_else(|| panic!("the {name} text lacks {heading:?}"))
            })
            .collect();
        assert!(positions.is_sorted(), "{name}: {positions:?}");
        assert_eq!(
            text.lines().filter(|line| line.starts_with("## ")).count(),
            7
        );
    }
}

#[test]
fn each_shipped_text_fits_the_limit_of_a_custom_text() {
    for (name, text) in SHIPPED {
        assert!(
            text.chars().count() <= SYSTEM_PROMPT_MAX_CHARS,
            "{name}: {}",
            text.chars().count()
        );
        assert!(
            crate::value_objects::SystemPrompt::parse(text.trim_end()).is_ok(),
            "{name} breaks the rules of a custom text"
        );
    }
}

#[test]
fn no_shipped_text_holds_a_secret_or_a_call_credential() {
    for (name, text) in SHIPPED {
        assert!(!text.contains("[secret"), "{name}");
        assert!(!text.contains("AGENT_TOKEN"), "{name}");
        assert!(!text.contains("HOOK_SECRET"), "{name}");
        let longest_word = text
            .split(|character: char| !character.is_ascii_alphanumeric())
            .map(str::len)
            .max()
            .unwrap_or(0);
        assert!(
            longest_word < 24,
            "{name} holds a value that looks like a key"
        );
    }
}

/// A request name is the first word of a code span that has the form
/// `family.name`.
fn requests_named_in(text: &str) -> BTreeSet<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|span| span.split_whitespace().next())
        .filter(|word| {
            word.split_once('.').is_some_and(|(family, name)| {
                !family.is_empty()
                    && family.chars().all(|c| c.is_ascii_lowercase())
                    && !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c == '_' || c == '.')
            })
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_request_a_text_names_is_in_the_agent_api_document() {
    let document = std::fs::read_to_string(AGENT_API_DOC).expect("the agent API document");
    for (name, text) in SHIPPED {
        let requests = requests_named_in(text);
        assert!(requests.len() >= 4, "{name} names {requests:?}");
        for request in requests {
            assert!(
                document.contains(&format!("`{request}`"))
                    || document.contains(&format!("agent-call {request}")),
                "{name} names {request}, which docs/agent-api.md does not list"
            );
        }
    }
}

#[test]
fn the_team_lead_text_names_its_subtree_and_the_member_text_sends_no_directives() {
    assert!(TEAM_LEAD_TEXT.contains("your subtree"));
    assert!(TEAM_LEAD_TEXT.contains("`directive.send"));
    assert!(MEMBER_TEXT.contains("you send no directives"));
    assert!(!MEMBER_TEXT.contains("`directive.send"));
}

#[test]
fn a_role_gets_its_own_default_text() {
    let guide = "The guide of this office.";
    assert_eq!(
        default_text_of(BriefingRole::TeamLead, Some(guide)),
        Some(TEAM_LEAD_TEXT)
    );
    for role in [
        BriefingRole::Member,
        BriefingRole::Temp,
        BriefingRole::NoRole,
    ] {
        assert_eq!(default_text_of(role, Some(guide)), Some(MEMBER_TEXT));
    }
    assert_eq!(default_text_of(BriefingRole::Ceo, Some(guide)), Some(guide));
    assert_eq!(default_text_of(BriefingRole::Ceo, None), None);
}

#[test]
fn the_three_default_texts_differ() {
    let guide = "The guide of this office.";
    let texts = [
        BriefingRole::Ceo,
        BriefingRole::TeamLead,
        BriefingRole::Member,
    ]
    .map(|role| default_text_of(role, Some(guide)).expect("a text"));
    assert_ne!(texts[0], texts[1]);
    assert_ne!(texts[1], texts[2]);
    assert_ne!(texts[0], texts[2]);
}

#[test]
fn each_default_text_names_the_document_and_the_choices_with_their_limits() {
    let texts = [
        TEAM_LEAD_TEXT,
        MEMBER_TEXT,
        crate::services::DEFAULT_CEO_GUIDE,
    ];
    for text in texts {
        for term in [
            "document",
            ".md",
            ".html",
            "1 MiB",
            "4",
            "choices",
            "80 characters",
        ] {
            assert!(text.contains(term), "{term}");
        }
    }
}
