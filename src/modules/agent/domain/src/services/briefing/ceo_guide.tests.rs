// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::Write;

use sha2::{Digest, Sha256};

use super::*;

/// The topics of FR-001, each under its own heading.
const HEADINGS: [&str; 7] = [
    "# The office",
    "# Requests you may send",
    "# What you do on your own",
    "# What you ask the person to confirm",
    "# What only the person does",
    "# Holds, limits, and refusals",
    "# Asking the person",
];

/// One request name for each of the 7 request groups of FR-001: read the
/// structure, projects and teams, team leads and members, moves, run and
/// tell, the board, and the schedules.
const GROUP_REQUESTS: [&str; 7] = [
    "structure.read",
    "team.create",
    "agent.create",
    "agent.move",
    "directive.send",
    "board.list",
    "schedule.save",
];

/// The structure switch and the 7 confirmed actions of FR-001.
const CONFIRMATION_TERMS: [&str; 8] = [
    "Agents may change the office structure",
    "agent.archive",
    "agent.restore",
    "agent.delete",
    "team.delete",
    "project.delete",
    "project.set_folder",
    "secret.grant",
];

/// The SHA-256 of the guide text of version 6. A change of the text with no
/// new version fails this test: change both in one commit.
const VERSION_6_SHA256: &str = "206b0b3b6bf40c877ced57fb449b7d52ff44c095b14d3fae2e807ffb7ec818c9";

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

#[test]
fn the_guide_has_each_topic_under_its_own_heading() {
    for heading in HEADINGS {
        assert!(DEFAULT_CEO_GUIDE.contains(heading), "{heading}");
    }
}

#[test]
fn the_guide_names_a_request_of_each_group() {
    for request in GROUP_REQUESTS {
        assert!(DEFAULT_CEO_GUIDE.contains(request), "{request}");
    }
}

#[test]
fn the_guide_names_the_structure_switch_and_the_confirmed_actions() {
    for term in CONFIRMATION_TERMS {
        assert!(DEFAULT_CEO_GUIDE.contains(term), "{term}");
    }
}

#[test]
fn the_guide_stays_short_and_plain() {
    assert!(DEFAULT_CEO_GUIDE.chars().count() <= 3_600);
    assert!(!DEFAULT_CEO_GUIDE.contains('\u{2014}'));
    assert!(
        DEFAULT_CEO_GUIDE
            .chars()
            .all(|character| !character.is_control() || character == '\n')
    );
}

#[test]
fn the_text_of_the_guide_matches_its_version() {
    assert_eq!(DEFAULT_CEO_GUIDE_VERSION, 6);
    assert_eq!(sha256_hex(DEFAULT_CEO_GUIDE), VERSION_6_SHA256);
}
