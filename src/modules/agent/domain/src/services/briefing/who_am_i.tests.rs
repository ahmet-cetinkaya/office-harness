// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{NoRedaction, StreamRedactor};
use serde_json::{Value, json};

use super::super::text::{BriefingMember, BriefingTeamLead, CallHelperFacts, SystemPromptFacts};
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

fn facts() -> BriefingFacts {
    BriefingFacts {
        name: "Ana".to_owned(),
        role: BriefingRole::TeamLead,
        team: Some("Platform".to_owned()),
        project: "Office".to_owned(),
        system_prompt: SystemPromptFacts::default(),
        persona: Some("Be brief.\nAsk first.".to_owned()),
        lead: BriefingLead::Agent {
            id: AgentId::from_u128(900),
            name: "Boss".to_owned(),
            role: BriefingRole::Ceo,
        },
        teams: Vec::new(),
        members: vec![BriefingMember {
            id: AgentId::from_u128(1),
            name: "Bo".to_owned(),
            role: BriefingRole::Member,
            status: AgentStatus::Working,
        }],
        may_direct: true,
        helper: CallHelperFacts {
            command: "\"$OFFICE_HARNESS_CLI\"".to_owned(),
            agent_token: "OFFICE_HARNESS_AGENT_TOKEN".to_owned(),
            server_file: "OFFICE_HARNESS_SERVER_FILE".to_owned(),
        },
        language: None,
        memory: None,
    }
}

fn answer(facts: &BriefingFacts, redactor: &dyn TextRedactor) -> Value {
    let who = who_am_i(AgentId::from_u128(7), facts, "the briefing", redactor);
    serde_json::to_value(who).expect("json")
}

#[test]
fn the_answer_holds_every_field_of_the_request() {
    let value = answer(&facts(), &NoRedaction);

    assert_eq!(
        value,
        json!({
            "agent_id": AgentId::from_u128(7).to_string(),
            "name": "Ana",
            "role": "lead",
            "team": "Platform",
            "project": "Office",
            "persona": "Be brief.\nAsk first.",
            "lead": {
                "agent_id": AgentId::from_u128(900).to_string(),
                "name": "Boss",
                "role": "ceo",
            },
            "members": [{
                "agent_id": AgentId::from_u128(1).to_string(),
                "name": "Bo",
                "role": "member",
                "status": "working",
            }],
            "may_direct": true,
            "briefing": "the briefing",
        })
    );
}

#[test]
fn an_agent_without_a_role_team_persona_or_lead_still_answers_every_field() {
    let mut facts = facts();
    facts.role = BriefingRole::NoRole;
    facts.team = None;
    facts.persona = None;
    facts.lead = BriefingLead::Person;
    facts.members = Vec::new();
    facts.may_direct = false;

    let value = answer(&facts, &NoRedaction);

    assert_eq!(value["role"], "none");
    assert_eq!(value["team"], Value::Null);
    assert_eq!(value["persona"], Value::Null);
    assert_eq!(value["lead"], "person");
    assert_eq!(value["members"], json!([]));
    assert_eq!(value["may_direct"], false);
}

#[test]
fn each_role_has_its_own_word() {
    let words: Vec<&str> = [
        BriefingRole::Ceo,
        BriefingRole::TeamLead,
        BriefingRole::Member,
        BriefingRole::Temp,
        BriefingRole::NoRole,
    ]
    .map(BriefingRole::wire_name)
    .to_vec();

    assert_eq!(words, vec!["ceo", "lead", "member", "temp", "none"]);
}

#[test]
fn a_secret_value_in_any_text_is_replaced_and_the_persona_keeps_its_lines() {
    let mut facts = facts();
    facts.name = "Ana hunter2".to_owned();
    facts.team = Some("Team hunter2".to_owned());
    facts.project = "Project hunter2".to_owned();
    facts.persona = Some("Line one hunter2\nLine two".to_owned());
    facts.lead = BriefingLead::Agent {
        id: AgentId::from_u128(900),
        name: "Boss hunter2".to_owned(),
        role: BriefingRole::Ceo,
    };
    facts.members[0].name = "Bo hunter2".to_owned();

    let value = answer(&facts, &ReplacingRedactor(vec![("hunter2", "KEY")]));

    let text = value.to_string();
    assert!(!text.contains("hunter2"), "{text}");
    assert_eq!(value["name"], "Ana [secret KEY]");
    assert_eq!(value["persona"], "Line one [secret KEY]\nLine two");
    assert_eq!(value["lead"]["name"], "Boss [secret KEY]");
    assert_eq!(value["members"][0]["name"], "Bo [secret KEY]");
}

#[test]
fn a_control_character_in_a_name_is_shown_and_not_sent() {
    let mut facts = facts();
    facts.name = "Ana\u{1b}[31m".to_owned();

    let value = answer(&facts, &NoRedaction);

    assert!(!value["name"].as_str().expect("name").contains('\u{1b}'));
}

/// 0068/FR-008 as 0117 changes it, 0117/SC-002.
#[test]
fn a_ceo_answers_all_of_its_teams_and_another_role_has_no_such_field() {
    let mut facts = facts();
    assert_eq!(answer(&facts, &NoRedaction).get("teams"), None);
    facts.role = BriefingRole::Ceo;
    assert_eq!(answer(&facts, &NoRedaction)["teams"], json!([]));

    facts.teams = vec![BriefingTeam {
        name: "Helpers".to_owned(),
        project: None,
        lead: None,
    }];
    facts.teams.resize(
        32,
        BriefingTeam {
            name: "Web hunter2".to_owned(),
            project: Some("Shop hunter2".to_owned()),
            lead: Some(BriefingTeamLead {
                id: AgentId::from_u128(1),
                name: "Bo hunter2".to_owned(),
            }),
        },
    );

    let teams = answer(&facts, &ReplacingRedactor(vec![("hunter2", "KEY")]))["teams"].clone();

    assert_eq!(teams.as_array().map(Vec::len), Some(32));
    assert_eq!(
        teams[0],
        json!({"name": "Helpers", "project": null, "lead": null})
    );
    assert_eq!(
        teams[31],
        json!({
            "name": "Web [secret KEY]",
            "project": "Shop [secret KEY]",
            "lead": {"agent_id": AgentId::from_u128(1).to_string(), "name": "Bo [secret KEY]"},
        })
    );
}
