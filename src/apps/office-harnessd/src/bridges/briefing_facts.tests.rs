// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::{
    AgentCommand, ArchiveMark, DisplayName, MachineId, Objective, Persona, TempMark,
};
use hierarchy_domain::Team;
use hierarchy_domain::value_objects::TeamName;
use kernel::{Actor, ArchiveSetId, Timestamp};

use super::*;

const PROJECT: &str = "Office";

struct Office {
    rows: Vec<TreeRow>,
    teams: Vec<Team>,
    agents: HashMap<AgentId, Agent>,
}

impl Office {
    fn new() -> Self {
        Self {
            rows: Vec::new(),
            teams: Vec::new(),
            agents: HashMap::new(),
        }
    }

    fn place(&mut self, name: &str, role: Role, parent: Option<AgentId>) -> AgentId {
        let agent = agent_named(name);
        let agent_id = agent.id;
        self.rows.push(TreeRow {
            agent_id,
            name: name.to_owned(),
            role: Some(role),
            parent_agent_id: parent,
            team_id: None,
        });
        self.agents.insert(agent_id, agent);
        agent_id
    }

    fn agent(&mut self, agent_id: AgentId) -> &mut Agent {
        self.agents.get_mut(&agent_id).expect("agent")
    }

    fn facts(&self, agent_id: AgentId) -> BriefingFacts {
        let snapshot = TreeSnapshot {
            rows: self.rows.clone(),
            teams: self.teams.clone(),
        };
        facts_of(
            &self.agents[&agent_id],
            &snapshot,
            &self.agents,
            PROJECT.to_owned(),
        )
    }
}

fn agent_named(name: &str) -> Agent {
    Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", name).expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(std::env::temp_dir()),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(1),
    )
    .expect("agent")
}

fn member_names(facts: &BriefingFacts) -> Vec<&str> {
    facts
        .members
        .iter()
        .map(|member| member.name.as_str())
        .collect()
}

#[test]
fn a_lead_gets_its_team_its_lead_and_its_members_in_tree_order() {
    let mut office = Office::new();
    let ceo = office.place("Boss", Role::Ceo, None);
    let lead = office.place("Ana", Role::Lead, Some(ceo));
    office.place("Cy", Role::Member, Some(lead));
    office.place("Bo", Role::Member, Some(lead));
    let team = Team::new(
        TeamName::parse("Platform").expect("team"),
        None,
        lead,
        Timestamp::from_unix_millis(1),
    );
    let team_id = team.id();
    office.teams.push(team);
    for row in office.rows.iter_mut().skip(1) {
        row.team_id = Some(team_id);
    }

    let facts = office.facts(lead);

    assert_eq!(facts.role, BriefingRole::TeamLead);
    assert_eq!(facts.team.as_deref(), Some("Platform"));
    assert_eq!(facts.project, PROJECT);
    assert_eq!(
        facts.lead,
        BriefingLead::Agent {
            id: ceo,
            name: "Boss".to_owned(),
            role: BriefingRole::Ceo
        }
    );
    assert_eq!(member_names(&facts), vec!["Cy", "Bo"]);
    assert!(
        facts
            .members
            .iter()
            .all(|member| member.status == office.agents[&member.id].status)
    );
    assert!(facts.may_direct);
    assert_eq!(facts.helper.agent_token, AGENT_TOKEN_VARIABLE);
}

#[test]
fn an_archived_member_is_left_out() {
    let mut office = Office::new();
    let lead = office.place("Ana", Role::Ceo, None);
    let archived = office.place("Bo", Role::Member, Some(lead));
    office.place("Cy", Role::Member, Some(lead));
    office.agent(archived).archive = Some(ArchiveMark {
        at: Timestamp::from_unix_millis(2),
        by: Actor::User,
        set_id: ArchiveSetId::generate(),
    });

    assert_eq!(member_names(&office.facts(lead)), vec!["Cy"]);
}

#[test]
fn an_agent_outside_the_tree_has_no_role_the_person_as_lead_and_no_members() {
    let mut office = Office::new();
    let agent = agent_named("Ana");
    let agent_id = agent.id;
    office.agents.insert(agent_id, agent);

    let facts = office.facts(agent_id);

    assert_eq!(facts.role, BriefingRole::NoRole);
    assert_eq!((facts.team, facts.lead), (None, BriefingLead::Person));
    assert_eq!(facts.members, Vec::new());
    assert!(!facts.may_direct);
}

#[test]
fn a_temp_is_a_temp_and_its_persona_comes_through() {
    let mut office = Office::new();
    let lead = office.place("Ana", Role::Ceo, None);
    let temp = office.place("Bo", Role::Member, Some(lead));
    office.agent(temp).temp = Some(TempMark {
        objective: Objective::new("Fix the build").expect("objective"),
        creator: Actor::Agent(lead),
        creator_label: None,
        creator_maker: None,
    });
    office.agent(temp).persona = Persona::parse("Careful").expect("persona");

    let facts = office.facts(temp);

    assert_eq!(facts.role, BriefingRole::Temp);
    assert_eq!(facts.persona.as_deref(), Some("Careful"));
    assert_eq!(member_names(&office.facts(lead)), vec!["Bo"]);
}
