// SPDX-License-Identifier: AGPL-3.0-or-later

use super::super::fit::{BRIEFING_MAX_CHARS, TOLD_MAX_CHARS};
use super::*;

fn part(name: PartName, text: &str) -> BriefingPart {
    BriefingPart {
        name,
        text: text.to_owned(),
    }
}

fn briefing(parts: &[BriefingPart]) -> Briefing {
    let texts: Vec<&str> = parts.iter().map(|part| part.text.as_str()).collect();
    Briefing {
        text: texts.join("\n"),
        compared_text: texts.join("\n"),
        cut_parts: Vec::new(),
        parts: parts.to_vec(),
    }
}

fn office() -> Vec<BriefingPart> {
    vec![
        part(PartName::SystemPrompt, &"Follow the office. ".repeat(20)),
        part(PartName::Lead, "Your lead is the person."),
        part(PartName::Persona, "Your persona:\nBrief."),
    ]
}

fn told(given: &Briefing, current: &Briefing) -> Telling {
    telling(
        current,
        Holding::Given {
            text: &given.text,
            parts: &given.parts,
        },
    )
}

#[test]
fn a_changed_part_is_told_alone() {
    let given = briefing(&office());
    let mut parts = office();
    parts[1] = part(PartName::Lead, "Your lead is Ada (team lead).");

    assert_eq!(
        told(&given, &briefing(&parts)),
        Telling::Note(
            "The office changed what you were told (lead). What follows replaces what you were \
             told before about these.\nYour lead is Ada (team lead)."
                .to_owned()
        )
    );
}

#[test]
fn a_removed_part_is_named_as_removed() {
    let given = briefing(&office());

    let Telling::Note(note) = told(&given, &briefing(&office()[..2])) else {
        panic!("a note");
    };

    assert!(note.contains("(persona)"), "{note}");
    assert!(note.ends_with("\npersona: none any more."), "{note}");
}

#[test]
fn a_note_that_is_not_shorter_gives_way_to_the_whole_briefing() {
    let given = briefing(&[part(PartName::Lead, "Your lead is the person.")]);
    let current = briefing(&[part(PartName::Lead, "Your lead is Ada.")]);

    let Telling::Whole(text) = told(&given, &current) else {
        panic!("the whole briefing");
    };

    assert!(text.contains("replaces all"), "{text}");
    assert!(text.ends_with("Your lead is Ada."), "{text}");
}

#[test]
fn unknown_given_parts_give_the_whole_briefing() {
    let current = briefing(&office());

    let holding = Holding::Given {
        text: "an older text",
        parts: &[],
    };

    assert!(matches!(telling(&current, holding), Telling::Whole(_)));
}

#[test]
fn a_change_that_was_taken_back_tells_nothing() {
    let given = briefing(&office());

    assert_eq!(told(&given, &given), Telling::Nothing);
}

#[test]
fn a_new_session_gets_the_briefing_as_it_is() {
    let current = briefing(&office());

    assert_eq!(
        telling(&current, Holding::Nothing),
        Telling::Whole(current.text.clone())
    );
}

#[test]
fn the_longest_briefing_stays_within_the_limit_with_the_lead_that_replaces_all() {
    let longest = part(PartName::SystemPrompt, &"x".repeat(BRIEFING_MAX_CHARS));

    let Telling::Whole(text) = telling(&briefing(&[longest]), Holding::Other) else {
        panic!("the whole briefing");
    };

    assert!(text.starts_with(CHANGE_LEAD));
    assert_eq!(text.chars().count(), TOLD_MAX_CHARS);
}
