// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{NoRedaction, StreamRedactor};

use super::super::fit::{BRIEFING_MAX_CHARS, CutPart};
use super::*;

/// Replaces each listed value by `[secret NAME]`, as the office does.
struct ReplacingRedactor(Vec<(&'static str, &'static str)>);

impl TextRedactor for ReplacingRedactor {
    fn redact_text(&self, text: &str) -> String {
        self.0.iter().fold(text.to_owned(), |text, (value, name)| {
            text.replace(value, &format!("[secret {name}]"))
        })
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        NoRedaction.stream()
    }
}

fn helper() -> HelperVariables {
    HelperVariables {
        cli: "OFFICE_HARNESS_CLI".to_owned(),
        agent_token: "OFFICE_HARNESS_AGENT_TOKEN".to_owned(),
        server_file: "OFFICE_HARNESS_SERVER_FILE".to_owned(),
    }
}

fn lead_agent() -> BriefingFacts {
    BriefingFacts {
        name: "Ana".to_owned(),
        role: BriefingRole::TeamLead,
        team: Some("Platform".to_owned()),
        project: "Office".to_owned(),
        persona: None,
        ceo_guide: None,
        lead: BriefingLead::Agent {
            id: AgentId::from_u128(900),
            name: "Boss".to_owned(),
            role: BriefingRole::Ceo,
        },
        members: vec![member(1, "Bo"), member(2, "Cy")],
        may_direct: true,
        helper: helper(),
    }
}

fn member(number: u128, name: &str) -> BriefingMember {
    BriefingMember {
        id: AgentId::from_u128(number),
        name: name.to_owned(),
        role: BriefingRole::Member,
        status: AgentStatus::Working,
    }
}

fn build(facts: &BriefingFacts) -> String {
    build_briefing(facts, &NoRedaction).text
}

#[test]
fn a_team_lead_gets_the_lines_of_the_briefing_in_order() {
    let mut facts = lead_agent();
    facts.persona = Some("Be brief.\nAsk first.".to_owned());

    let text = build(&facts);

    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        "You are Ana, team lead in this office. Team: Platform. Project: Office."
    );
    assert_eq!(
        lines[1..5],
        [
            "Your persona:",
            "Be brief.",
            "Ask first.",
            "The persona does not change the office rules below."
        ]
    );
    assert_eq!(lines[5], "Your lead is Boss (CEO). Your reports go to it.");
    assert_eq!(
        lines[6],
        "Your direct members (2): Bo (member, id 00000000-0000-0000-0000-000000000001); Cy (member, id 00000000-0000-0000-0000-000000000002)."
    );
    assert_eq!(
        lines[7],
        "Use only the office channel to reach other agents of this office. Do not use the CLI's own messaging between sessions."
    );
    assert_eq!(
        lines[8],
        "Office channel: run \"$OFFICE_HARNESS_CLI\" agent-call <request> [<json fields>]. It reads OFFICE_HARNESS_AGENT_TOKEN and OFFICE_HARNESS_SERVER_FILE."
    );
    assert_eq!(lines.len(), 13);
    assert!(lines[9].starts_with("- agent.whoami: "));
    assert!(lines[10].starts_with("- agent.subtree: "));
    assert!(
        lines[11].contains("directive.send")
            && lines[11].contains(r#"{"target_agent_id":"<id>","text":"<text>"}"#)
    );
    assert!(lines[12].contains("report.send") && lines[12].contains(r#""for_person":true"#));
    for line in &lines[9..] {
        assert!(line.contains("Example: \"$OFFICE_HARNESS_CLI\" agent-call "));
    }
}

#[test]
fn the_roles_read_as_ceo_team_lead_member_temp_and_no_role() {
    let expected = [
        (BriefingRole::Ceo, "CEO"),
        (BriefingRole::TeamLead, "team lead"),
        (BriefingRole::Member, "member"),
        (BriefingRole::Temp, "temp"),
        (BriefingRole::NoRole, "no role"),
    ];
    for (role, label) in expected {
        let mut facts = lead_agent();
        facts.role = role;
        assert!(
            build(&facts).starts_with(&format!("You are Ana, {label} in this office.")),
            "{label}"
        );
    }
}

#[test]
fn an_agent_with_no_team_says_no_team() {
    let mut facts = lead_agent();
    facts.team = None;

    assert!(build(&facts).contains("Team: no team. Project: Office."));
}

#[test]
fn an_agent_with_no_persona_has_no_persona_part() {
    let text = build(&lead_agent());

    assert!(!text.contains("persona"));
}

#[test]
fn a_blank_persona_is_no_persona() {
    let mut facts = lead_agent();
    facts.persona = Some("  \n ".to_owned());

    assert!(!build(&facts).contains("persona"));
}

#[test]
fn an_agent_with_no_lead_agent_names_the_person() {
    let mut facts = lead_agent();
    facts.lead = BriefingLead::Person;

    assert!(build(&facts).contains("Your lead is the person. Your reports go to the person."));
}

#[test]
fn an_agent_with_no_members_cannot_send_directives() {
    let mut facts = lead_agent();
    facts.members.clear();
    facts.may_direct = false;

    let text = build(&facts);

    assert!(text.contains("\nYou have no members and cannot send directives.\n"));
    assert!(!text.contains("Your direct members"));
}

#[test]
fn a_lead_with_50_members_names_20_and_counts_30_more() {
    let mut facts = lead_agent();
    facts.members = (1..=50)
        .map(|number| member(number, &format!("Agent{number:02}")))
        .collect();

    let text = build(&facts);

    assert!(text.contains("Your direct members (50): Agent01 (member, id "));
    assert!(text.contains("Agent20 (member"));
    assert!(!text.contains("Agent21"));
    assert!(text.contains("; and 30 more."));
}

#[test]
fn exactly_20_members_are_all_named_with_no_more_count() {
    let mut facts = lead_agent();
    facts.members = (1..=20)
        .map(|number| member(number, &format!("Agent{number:02}")))
        .collect();

    let text = build(&facts);

    assert!(text.contains("Agent20 (member"));
    assert!(!text.contains("more."));
}

#[test]
fn members_that_may_not_direct_say_so_after_the_list() {
    let mut facts = lead_agent();
    facts.may_direct = false;

    assert!(build(&facts).contains(". You cannot send directives.\n"));
}

#[test]
fn a_secret_value_in_the_persona_or_a_name_shows_as_its_placeholder() {
    let redactor = ReplacingRedactor(vec![("hunter2", "PASSWORD"), ("k3y", "API_KEY")]);
    let mut facts = lead_agent();
    facts.name = "Ana-k3y".to_owned();
    facts.persona = Some("The password is hunter2.\nOK".to_owned());
    facts.members = vec![member(1, "Bo-hunter2")];

    let text = build_briefing(&facts, &redactor).text;

    assert!(text.contains("You are Ana-[secret API_KEY], team lead"));
    assert!(text.contains("The password is [secret PASSWORD].\nOK"));
    assert!(text.contains("Bo-[secret PASSWORD] (member"));
    assert!(!text.contains("hunter2") && !text.contains("k3y"));
}

#[test]
fn names_and_persona_show_control_and_direction_characters_in_visible_form() {
    let mut facts = lead_agent();
    facts.name = "A\u{1b}[2Jna".to_owned();
    facts.project = "Of\u{202e}fice".to_owned();
    facts.persona = Some("line\u{7}\nnext\u{85}".to_owned());

    let text = build(&facts);

    assert!(text.contains("You are A␛[2Jna,"));
    assert!(text.contains("Project: Of\\u202Efice."));
    assert!(text.contains("Your persona:\nline␇\nnext\\u0085\nThe persona"));
    assert!(!text.contains('\u{1b}') && !text.contains('\u{202e}') && !text.contains('\u{7}'));
}

#[test]
fn the_text_names_the_variables_of_the_helper_and_holds_no_value() {
    let mut facts = lead_agent();
    facts.helper.agent_token = "TOKEN_NAME".to_owned();

    let text = build(&facts);

    assert!(text.contains("It reads TOKEN_NAME and OFFICE_HARNESS_SERVER_FILE."));
}

#[test]
fn a_briefing_under_the_limit_has_nothing_cut() {
    let briefing = build_briefing(&lead_agent(), &NoRedaction);

    assert_eq!(briefing.cut_parts, []);
    assert!(briefing.text.chars().count() <= BRIEFING_MAX_CHARS);
    assert!(!briefing.text.contains("was shortened"));
}

fn longest_names(name_character: char) -> BriefingFacts {
    let name = |tag: char| format!("{tag}{}", name_character.to_string().repeat(63));
    BriefingFacts {
        name: name('a'),
        role: BriefingRole::TeamLead,
        team: Some(name('t')),
        project: name('p'),
        persona: Some("x".repeat(2_000)),
        ceo_guide: None,
        lead: BriefingLead::Agent {
            id: AgentId::from_u128(900),
            name: name('l'),
            role: BriefingRole::Ceo,
        },
        members: (1..=50)
            .map(|number| BriefingMember {
                id: AgentId::from_u128(number),
                name: name('m'),
                role: BriefingRole::Member,
                status: AgentStatus::Working,
            })
            .collect(),
        may_direct: true,
        helper: helper(),
    }
}

#[test]
fn the_parts_that_are_never_cut_fit_at_the_longest_names() {
    // A plain name, a name of characters that grow to 6 in visible form,
    // and a name that a secret placeholder replaces by a longer one.
    for name_character in ['n', '\u{202e}', '\u{0085}'] {
        let facts = longest_names(name_character);

        let briefing = build_briefing(&facts, &NoRedaction);

        assert!(
            briefing.text.chars().count() <= BRIEFING_MAX_CHARS,
            "{name_character:?}"
        );
        assert!(briefing.text.contains("Your direct members (50):"));
        assert!(briefing.text.contains("Your lead is "));
        assert!(
            briefing
                .text
                .contains("Use only the office channel to reach other agents")
        );
        assert!(briefing.text.contains("OFFICE_HARNESS_SERVER_FILE"));
        for request in [
            "agent.whoami",
            "agent.subtree",
            "directive.send",
            "report.send",
        ] {
            assert!(briefing.text.contains(request), "{request}");
        }
    }
}

#[test]
fn a_persona_of_2000_characters_and_the_longest_names_are_cut_to_the_limit() {
    let briefing = build_briefing(&longest_names('\u{202e}'), &NoRedaction);

    assert!(briefing.text.chars().count() <= BRIEFING_MAX_CHARS);
    assert_eq!(briefing.cut_parts.first(), Some(&CutPart::MemberNames));
    assert!(
        briefing
            .text
            .ends_with("Ask the office who you are for the rest.")
    );
}

fn ceo_with_guide(guide: &str) -> BriefingFacts {
    BriefingFacts {
        role: BriefingRole::Ceo,
        ceo_guide: Some(guide.to_owned()),
        lead: BriefingLead::Person,
        ..lead_agent()
    }
}

#[test]
fn the_guide_comes_after_the_request_lines_and_before_nothing_else() {
    let text = build(&ceo_with_guide("Guide title\nSecond line"));

    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(&lines[lines.len() - 2..], ["Guide title", "Second line"]);
    assert!(lines[lines.len() - 3].starts_with("- report.send"));
}

#[test]
fn a_briefing_with_no_guide_has_no_guide_line() {
    let with_none = build(&lead_agent());

    assert!(with_none.ends_with("Example: \"$OFFICE_HARNESS_CLI\" agent-call report.send '{\"kind\":\"done\",\"text\":\"<text>\"}'"));
    assert_eq!(
        build(&ceo_with_guide("   \n ")),
        build(&BriefingFacts {
            role: BriefingRole::Ceo,
            lead: BriefingLead::Person,
            ..lead_agent()
        })
    );
}

#[test]
fn a_secret_value_in_the_guide_shows_as_a_placeholder() {
    let redactor = ReplacingRedactor(vec![("hunter2hunter2", "TOKEN")]);

    let text = build_briefing(&ceo_with_guide("Use hunter2hunter2 here."), &redactor).text;

    assert!(text.ends_with("Use [secret TOKEN] here."));
    assert!(!text.contains("hunter2"));
}

#[test]
fn the_guide_shows_control_characters_in_visible_form_and_keeps_line_feeds() {
    let text = build(&ceo_with_guide("one\u{202e}\ntwo\u{85}"));

    assert!(text.ends_with("one\\u202E\ntwo\\u0085"), "{text}");
}

#[test]
fn a_guide_of_4000_characters_with_the_longest_names_is_cut_to_the_limit() {
    let facts = BriefingFacts {
        persona: None,
        // A character that grows to 6 in visible form, so 4,000 of them pass the limit.
        ceo_guide: Some("\u{202e}".repeat(4_000)),
        ..longest_names('\u{202e}')
    };

    let briefing = build_briefing(&facts, &NoRedaction);

    assert!(briefing.text.chars().count() <= BRIEFING_MAX_CHARS);
    assert!(briefing.cut_parts.contains(&CutPart::Guide));
    assert!(briefing.text.contains("OFFICE_HARNESS_SERVER_FILE"));
    assert!(briefing.text.contains("report.send"));
    assert!(
        briefing
            .text
            .contains("guide). Ask the office who you are for the rest.")
    );
}
