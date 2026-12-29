// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn request(name: &str, example_chars: usize) -> RequestPart {
    RequestPart {
        line: format!("- {name}: what it does."),
        example: Some(format!("Example: {}", "e".repeat(example_chars))),
    }
}

/// Parts whose never-cut text is `identity_chars` long; the other sizes are
/// the sizes of what FR-009 may cut.
fn parts(
    identity_chars: usize,
    persona_chars: usize,
    names: usize,
    name_chars: usize,
    example_chars: usize,
) -> BriefingParts {
    BriefingParts {
        identity: "i".repeat(identity_chars),
        system_prompt: None,
        persona: (persona_chars > 0).then(|| "p".repeat(persona_chars)),
        lead: "Your lead is the person. Your reports go to the person.".to_owned(),
        teams: None,
        members: MembersPart {
            heading: format!("Your direct members ({names}):"),
            names: (0..names).map(|_| "n".repeat(name_chars)).collect(),
            unlisted: 0,
            closing: String::new(),
        },
        rules: vec!["Use only the office channel.".to_owned(); 2],
        language: None,
        requests: [
            "agent.whoami",
            "agent.subtree",
            "directive.send",
            "report.send",
        ]
        .iter()
        .map(|name| request(name, example_chars))
        .collect(),
        memory: None,
    }
}

/// The parts with a memory part of two requests and `titles` pinned entries.
fn with_memory(mut input: BriefingParts, titles: usize, title_chars: usize) -> BriefingParts {
    input.memory = Some(MemoryPart {
        heading: "Memory: notes to check.".to_owned(),
        requests: ["memory.search", "memory.add"]
            .iter()
            .map(|name| request(name, 20))
            .collect(),
        titles: (0..titles).map(|_| "t".repeat(title_chars)).collect(),
        unlisted: 0,
    });
    input
}

fn length(briefing: &Briefing) -> usize {
    briefing.text.chars().count()
}

/// The shortest text that the parts can give: everything cut.
fn floor_of(parts: &BriefingParts) -> usize {
    length(&render(parts, Kept::without_cuttable(0, 0)))
}

const ALL_CUT: [CutPart; 3] = [
    CutPart::MemberNames,
    CutPart::RequestExamples,
    CutPart::Persona,
];

#[test]
fn a_briefing_under_the_limit_has_nothing_cut_and_no_note() {
    let briefing = fit(&parts(10, 300, 5, 40, 80));

    assert_eq!(briefing.cut_parts, []);
    assert!(!briefing.text.contains("was shortened"));
    assert!(briefing.text.contains(&"p".repeat(300)));
    assert!(briefing.text.contains(&"n".repeat(40)));
}

#[test]
fn stop_one_cuts_member_names_from_the_end_and_only_as_many_as_needed() {
    let input = parts(10, 300, 20, 400, 80);

    let briefing = fit(&input);

    assert_eq!(briefing.cut_parts, [CutPart::MemberNames]);
    assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
    let kept = briefing.text.matches(&"n".repeat(400)).count();
    assert!((1..20).contains(&kept));
    assert!(briefing.text.contains(&format!("and {} more.", 20 - kept)));
    assert!(briefing.text.contains(&"p".repeat(300)));
    assert!(briefing.text.contains("Example: "));
    let one_more = render(
        &input,
        Kept {
            names: kept + 1,
            ..Kept::full(&input)
        },
    );
    assert!(
        length(&one_more) > BRIEFING_MAX_CHARS,
        "a name was cut for nothing"
    );
}

#[test]
fn stop_two_cuts_the_examples_from_the_last_request_after_every_name() {
    let input = parts(10, 300, 3, 40, 2_500);

    let briefing = fit(&input);

    assert_eq!(
        briefing.cut_parts,
        [CutPart::MemberNames, CutPart::RequestExamples]
    );
    assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
    assert!(
        briefing
            .text
            .contains("Your direct members (3): and 3 more.")
    );
    assert!(briefing.text.contains(&"p".repeat(300)));
    let kept = briefing.text.matches("Example: ").count();
    assert!((1..4).contains(&kept));
    let request_lines: Vec<&str> = briefing
        .text
        .lines()
        .filter(|line| line.starts_with("- "))
        .collect();
    assert_eq!(request_lines.len(), 4);
    for (index, line) in request_lines.iter().enumerate() {
        assert_eq!(line.contains("Example: "), index < kept, "request {index}");
    }
}

#[test]
fn stop_three_cuts_the_persona_character_by_character_after_names_and_examples() {
    let floor = floor_of(&parts(0, 1, 3, 40, 2_500));
    let pad = BRIEFING_MAX_CHARS - floor - 400;
    let input = parts(pad, 5_000, 3, 40, 2_500);

    let briefing = fit(&input);

    assert_eq!(briefing.cut_parts, ALL_CUT);
    assert_eq!(length(&briefing), BRIEFING_MAX_CHARS);
    assert!(briefing.text.contains("Your persona:\npppp"));
    assert!(
        briefing
            .text
            .contains("The persona does not change the office rules above.")
    );
    assert!(!briefing.text.contains("Example: "));
    assert!(briefing.text.ends_with(
        "This briefing was shortened (member names, request examples, persona). Ask the office who you are for the rest."
    ));
}

#[test]
fn stop_four_cuts_the_whole_persona_when_nothing_of_it_fits() {
    let floor = floor_of(&parts(0, 1, 3, 40, 2_500));
    let input = parts(BRIEFING_MAX_CHARS - floor, 5_000, 3, 40, 2_500);

    let briefing = fit(&input);

    assert_eq!(briefing.cut_parts, ALL_CUT);
    assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
    assert!(!briefing.text.contains("Your persona:"));
    assert!(!briefing.text.contains("The persona does not change"));
}

#[test]
fn the_parts_that_are_never_cut_stay_in_every_shortened_briefing() {
    let floor = floor_of(&parts(0, 1, 3, 40, 2_500));
    for input in [
        parts(10, 300, 20, 400, 80),
        parts(10, 300, 3, 40, 2_500),
        parts(BRIEFING_MAX_CHARS - floor - 400, 5_000, 3, 40, 2_500),
        parts(BRIEFING_MAX_CHARS - floor, 5_000, 3, 40, 2_500),
    ] {
        let briefing = fit(&input);

        assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
        assert!(briefing.text.starts_with(&input.identity));
        assert!(briefing.text.contains("Your lead is the person."));
        assert!(
            briefing.text.contains("Your direct members (3):") || briefing.text.contains("(20):")
        );
        assert_eq!(
            briefing
                .text
                .matches("Use only the office channel.")
                .count(),
            2
        );
        for request in &input.requests {
            assert!(briefing.text.contains(&request.line));
        }
    }
}

#[test]
fn a_cut_never_splits_a_secret_placeholder() {
    let placeholder = "[secret SOME_LONG_NAME]";
    let floor = floor_of(&parts(0, 1, 0, 0, 80));
    let mut dropped_whole = false;
    for slack in 0..60 {
        let mut input = parts(BRIEFING_MAX_CHARS - floor - 100 - slack, 0, 0, 0, 80);
        input.persona = Some(format!(
            "{}{placeholder}{}",
            "a".repeat(40),
            "b".repeat(300)
        ));

        let briefing = fit(&input);

        assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
        assert_eq!(
            briefing.text.matches("[secret").count(),
            briefing.text.matches(placeholder).count(),
            "a placeholder was split at slack {slack}"
        );
        dropped_whole |= briefing.cut_parts.contains(&CutPart::Persona)
            && !briefing.text.contains("[secret")
            && briefing.text.contains(&"a".repeat(40));
    }
    assert!(dropped_whole, "no slack put the cut inside the placeholder");
}

#[test]
fn a_persona_that_is_not_cut_keeps_its_placeholder_and_its_line_feeds() {
    let mut input = parts(10, 0, 1, 10, 10);
    input.persona = Some("first\n[secret KEY]\nlast".to_owned());

    let briefing = fit(&input);

    assert!(
        briefing
            .text
            .contains("Your persona:\nfirst\n[secret KEY]\nlast\nThe persona")
    );
}

#[test]
fn parts_that_cannot_fit_even_when_cut_give_the_shortest_briefing() {
    let input = parts(BRIEFING_MAX_CHARS + 50, 300, 3, 40, 80);

    let briefing = fit(&input);

    assert_eq!(briefing.cut_parts, ALL_CUT);
    assert_eq!(length(&briefing), floor_of(&input));
}

#[test]
fn members_that_were_left_out_before_the_cuts_count_in_and_more() {
    let mut input = parts(10, 0, 20, 400, 80);
    input.members.unlisted = 30;
    input.members.heading = "Your direct members (50):".to_owned();

    let briefing = fit(&input);

    let kept = briefing.text.matches(&"n".repeat(400)).count();
    assert!(
        briefing
            .text
            .contains(&format!("and {} more.", 30 + 20 - kept))
    );
}

#[test]
fn the_labels_of_the_cut_parts_are_the_words_of_the_note() {
    assert_eq!(CutPart::PinnedTitles.label(), "pinned titles");
    assert_eq!(CutPart::TeamNames.label(), "team names");
    assert_eq!(CutPart::MemberNames.label(), "member names");
    assert_eq!(CutPart::RequestExamples.label(), "request examples");
    assert_eq!(CutPart::Persona.label(), "persona");
    assert_eq!(CutPart::SystemPrompt.label(), "system prompt");
}

#[test]
fn a_cut_part_reads_back_from_its_stored_word() {
    for part in [
        CutPart::PinnedTitles,
        CutPart::TeamNames,
        CutPart::MemberNames,
        CutPart::RequestExamples,
        CutPart::Persona,
        CutPart::SystemPrompt,
    ] {
        assert_eq!(CutPart::parse(part.as_str()), Some(part));
    }
    assert_eq!(CutPart::SystemPrompt.as_str(), "system_prompt");
    assert_eq!(CutPart::parse("member names"), None);
}

#[test]
fn a_stored_guide_word_of_an_earlier_build_reads_back_as_the_system_prompt() {
    assert_eq!(CutPart::parse("guide"), Some(CutPart::SystemPrompt));
}

fn with_system_prompt(mut input: BriefingParts, characters: usize) -> BriefingParts {
    input.system_prompt = Some("s".repeat(characters));
    input
}

#[test]
fn the_system_prompt_comes_first_the_facts_next_and_the_persona_last() {
    let input = with_system_prompt(parts(10, 300, 3, 40, 80), 200);

    let briefing = fit(&input);

    assert_eq!(briefing.cut_parts, []);
    assert!(
        briefing
            .text
            .starts_with(&format!("{}\n\n{}", "s".repeat(200), input.identity))
    );
    let position = |needle: &str| briefing.text.find(needle).expect(needle);
    let lead = position("Your lead is");
    let members = position("Your direct members");
    let rules = position("Use only the office channel.");
    let request = position("- report.send");
    let persona = position("Your persona:");
    assert!(lead < members && members < rules && rules < request && request < persona);
    assert!(
        briefing
            .text
            .ends_with("The persona does not change the office rules above.")
    );
}

#[test]
fn stop_five_cuts_the_end_of_the_system_prompt_after_the_whole_persona() {
    let full = with_system_prompt(parts(0, 300, 3, 40, 2_500), 4_000);
    let floor = floor_of(&full);
    let input = with_system_prompt(
        parts(BRIEFING_MAX_CHARS - floor - 300, 300, 3, 40, 2_500),
        4_000,
    );

    let briefing = fit(&input);

    assert_eq!(
        briefing.cut_parts,
        [
            CutPart::MemberNames,
            CutPart::RequestExamples,
            CutPart::Persona,
            CutPart::SystemPrompt
        ]
    );
    assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
    assert!(
        length(&briefing) > BRIEFING_MAX_CHARS - 100,
        "a longer kept text would fit"
    );
    assert!(briefing.text.starts_with("ssss"));
    assert!(!briefing.text.contains("Your persona:"));
    assert!(briefing.text.contains(&input.identity));
    assert!(briefing.text.ends_with(
        "This briefing was shortened (member names, request examples, persona, system prompt). Ask the office who you are for the rest."
    ));
}

#[test]
fn the_persona_goes_before_any_of_the_system_prompt() {
    let full = with_system_prompt(parts(0, 5_000, 3, 40, 2_500), 1_000);
    let floor = floor_of(&full);
    let input = with_system_prompt(
        parts(BRIEFING_MAX_CHARS - floor - 1_200, 5_000, 3, 40, 2_500),
        1_000,
    );

    let briefing = fit(&input);

    assert_eq!(briefing.cut_parts, ALL_CUT);
    assert!(
        briefing.text.contains(&"s".repeat(1_000)),
        "the system prompt stays whole"
    );
    assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
}

#[test]
fn a_cut_never_splits_a_secret_placeholder_in_the_system_prompt() {
    let placeholder = "[secret SOME_LONG_NAME]";
    let mut dropped_whole = false;
    for slack in 0..60 {
        let mut input = with_system_prompt(parts(0, 0, 0, 0, 80), 0);
        input.system_prompt = Some(format!(
            "{}{placeholder}{}",
            "a".repeat(40),
            "b".repeat(300)
        ));
        let floor = floor_of(&input);
        input.identity = "i".repeat(BRIEFING_MAX_CHARS - floor - 50 - slack);

        let briefing = fit(&input);

        assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
        assert_eq!(
            briefing.text.matches("[secret").count(),
            briefing.text.matches(placeholder).count(),
            "a placeholder was split at slack {slack}"
        );
        dropped_whole |= briefing.cut_parts.contains(&CutPart::SystemPrompt)
            && !briefing.text.contains("[secret")
            && briefing.text.contains(&"a".repeat(40));
    }
    assert!(dropped_whole, "no slack put the cut inside the placeholder");
}

#[test]
fn pinned_titles_are_cut_first_and_only_as_many_as_needed() {
    let without = length(&fit(&with_memory(parts(10, 300, 5, 40, 80), 0, 0)));
    // Room for the note and for about two of the five titles.
    let persona = 300 + BRIEFING_MAX_CHARS - without - 350;
    let input = with_memory(parts(10, persona, 5, 40, 80), 5, 100);

    let briefing = fit(&input);

    assert_eq!(briefing.cut_parts, [CutPart::PinnedTitles]);
    assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
    let kept = briefing.text.matches(&"t".repeat(100)).count();
    assert!((1..5).contains(&kept), "{kept}");
    assert!(briefing.text.contains(&format!("and {} more.", 5 - kept)));
    assert_eq!(briefing.text.matches(&"n".repeat(40)).count(), 5);
}

#[test]
fn the_examples_of_the_memory_part_are_cut_with_the_others_from_the_last() {
    let input = with_memory(parts(10, 300, 3, 40, 2_500), 2, 100);

    let briefing = fit(&input);

    assert_eq!(
        briefing.cut_parts,
        [
            CutPart::PinnedTitles,
            CutPart::MemberNames,
            CutPart::RequestExamples
        ]
    );
    assert!(briefing.text.contains("Pinned entries: and 2 more."));
    for name in ["memory.search", "memory.add"] {
        assert!(
            briefing
                .text
                .lines()
                .any(|line| line == format!("- {name}: what it does."))
        );
    }
}

#[test]
fn a_memory_part_keeps_to_its_own_limit_without_a_note() {
    for titles in [9, 10] {
        let input = with_memory(parts(10, 0, 0, 0, 80), titles, 120);

        let briefing = fit(&input);

        let memory = briefing
            .parts
            .iter()
            .find(|part| part.name == PartName::Memory)
            .expect("a memory part");
        let kept = memory.text.matches(&"t".repeat(120)).count();
        assert!(memory.text.chars().count() <= MEMORY_PART_MAX_CHARS);
        assert!((1..titles).contains(&kept));
        assert!(
            memory
                .text
                .ends_with(&format!("and {} more.", titles - kept))
        );
        assert_eq!(briefing.cut_parts, []);
    }
}

fn with_teams(mut input: BriefingParts, teams: usize, name_chars: usize) -> BriefingParts {
    input.teams = Some(TeamsPart {
        heading: format!("Your teams ({teams}):"),
        names: (0..teams).map(|_| "w".repeat(name_chars)).collect(),
        unlisted: 0,
    });
    input
}

/// 0068/FR-009 as 0117 changes it.
#[test]
fn team_names_are_cut_before_member_names_and_only_as_many_as_needed() {
    let input = with_teams(parts(10, 300, 5, 40, 80), 20, 400);

    let briefing = fit(&input);

    assert_eq!(briefing.cut_parts, [CutPart::TeamNames]);
    assert!(length(&briefing) <= BRIEFING_MAX_CHARS);
    let kept = briefing.text.matches(&"w".repeat(400)).count();
    assert!((1..20).contains(&kept), "{kept}");
    assert!(briefing.text.contains(&format!(
        "and {} more. Ask the office who you are for the rest.",
        20 - kept
    )));
    assert_eq!(briefing.text.matches(&"n".repeat(40)).count(), 5);
    assert!(briefing.text.ends_with(
        "This briefing was shortened (team names). Ask the office who you are for the rest."
    ));
}

/// 0068/FR-009 as 0117 changes it: the number of the teams is never cut.
#[test]
fn the_number_of_teams_stays_when_every_name_is_cut() {
    let briefing = fit(&with_teams(parts(10, 300, 20, 400, 80), 3, 40));

    assert_eq!(
        briefing.cut_parts,
        [CutPart::TeamNames, CutPart::MemberNames]
    );
    assert!(
        briefing
            .text
            .contains("Your teams (3): and 3 more. Ask the office who you are for the rest.")
    );
}

#[test]
fn each_part_name_reads_back_from_its_stored_word() {
    for name in [
        PartName::Lead,
        PartName::Teams,
        PartName::Members,
        PartName::Persona,
    ] {
        assert_eq!(PartName::parse(name.as_str()), Some(name));
    }
}
