// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::{
    AgentCommand, ArchiveMark, DisplayName, MachineId, Objective, Persona, TempMark,
};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use agent_domain::services::{MEMBER_TEXT, TEAM_LEAD_TEXT};
use agent_domain::value_objects::SystemPrompt;
use hierarchy_domain::Team;
use hierarchy_domain::value_objects::TeamName;
use kernel::{Actor, ArchiveSetId, Timestamp};
use secret_application::SecretRedactor;

use super::*;
use crate::bridges::memory_scopes::{project_scope, team_scope};

const PROJECT: &str = "Office";

struct Office {
    rows: Vec<TreeRow>,
    teams: Vec<Team>,
    agents: HashMap<AgentId, Agent>,
    guide: Option<String>,
    projects: Vec<ProjectId>,
    pinned: Vec<MemoryEntry>,
}

impl Office {
    fn new() -> Self {
        Self {
            rows: Vec::new(),
            teams: Vec::new(),
            agents: HashMap::new(),
            guide: None,
            projects: Vec::new(),
            pinned: Vec::new(),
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
        let pinned = PinnedNow {
            entries: self.pinned.clone(),
            projects: self.projects.clone(),
        };
        facts_of(
            &self.agents[&agent_id],
            &snapshot,
            &self.agents,
            PROJECT.to_owned(),
            self.guide.as_deref(),
            None,
            pinned.titles_for(&self.agents[&agent_id], &snapshot),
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

/// The whole briefing of an agent that runs `program`.
fn briefing_of(role: Role, program: &str, has_call_folder: bool) -> String {
    let mut office = Office::new();
    office.guide = Some(format!("Ask with {}.", command_by_variable()));
    let agent = office.place("Ana", role, None);
    office.agent(agent).command = AgentCommand::parse(program).expect("command");
    let facts = with_call_command(&office.agents[&agent], office.facts(agent), has_call_folder);
    agent_domain::services::build_briefing(&facts, &SecretRedactor::new()).text
}

#[test]
fn only_claude_with_a_call_folder_calls_the_office_by_its_plain_name() {
    for role in [Role::Ceo, Role::Lead, Role::Member] {
        let by_name = briefing_of(role, "claude --model opus", true);
        let by_variable = briefing_of(role, "claude --model opus", false);

        assert!(!by_name.contains('$'), "{role:?}: {by_name}");
        assert!(by_name.contains("run office-harnessd agent-call <request>"));
        assert!(by_name.contains("Example: office-harnessd agent-call report.send '"));
        assert!(by_variable.contains("run \"$OFFICE_HARNESS_CLI\" agent-call <request>"));
        assert_eq!(
            by_variable.replace(&command_by_variable(), HELPER_NAME),
            by_name,
            "{role:?}: nothing else differs"
        );
        for program in ["codex", "gemini", "opencode", "agy", "pi"] {
            assert_eq!(briefing_of(role, program, true), by_variable, "{program}");
        }
    }
}

#[test]
fn a_custom_text_keeps_the_words_of_the_person() {
    let mut office = Office::new();
    let agent = office.place("Ana", Role::Member, None);
    let words = format!("Run {} agent-call.", command_by_variable());
    office.agent(agent).system_prompt = Some(SystemPrompt::parse(&words).expect("text"));

    let facts = with_call_command(&office.agents[&agent], office.facts(agent), true);

    assert_eq!(facts.system_prompt.custom_text, Some(words));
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

fn counting_guide(
    guide: Option<&str>,
    is_failing: bool,
) -> (
    GuideReader,
    Arc<GuideCalls>,
    std::path::PathBuf,
    tempfile::TempDir,
) {
    let folder = tempfile::tempdir().expect("folder");
    let config = crate::config::Config {
        data_folder: folder.path().join("office"),
        layout: crate::config::Layout::Private,
    };
    let log = crate::bootstrap::open_log(&config).expect("log");
    let calls = Arc::new(GuideCalls {
        guide: guide.map(str::to_owned),
        is_failing: AtomicBool::new(is_failing),
        count: AtomicUsize::new(0),
    });
    let reader = GuideReader {
        source: Arc::clone(&calls) as Arc<dyn CeoGuideSource>,
        log,
        is_failure_logged: AtomicBool::new(false),
    };
    (reader, calls, config.log_path(), folder)
}

struct GuideCalls {
    guide: Option<String>,
    is_failing: AtomicBool,
    count: AtomicUsize,
}

impl CeoGuideSource for GuideCalls {
    fn guide(&self) -> Result<Option<String>, PortError> {
        self.count.fetch_add(1, Ordering::Relaxed);
        if self.is_failing.load(Ordering::Relaxed) {
            return Err(PortError::Storage {
                message: "no guide".to_owned(),
                is_disk_failure: false,
            });
        }
        Ok(self.guide.clone())
    }
}

fn snapshot_of(office: &Office) -> TreeSnapshot {
    TreeSnapshot {
        rows: office.rows.clone(),
        teams: office.teams.clone(),
    }
}

const GUIDE: &str = "The CEO guide.";

#[test]
fn each_role_carries_the_default_text_of_that_role() {
    let mut office = Office::new();
    office.guide = Some(GUIDE.to_owned());
    let ceo = office.place("Boss", Role::Ceo, None);
    let lead = office.place("Ana", Role::Lead, Some(ceo));
    let member = office.place("Bo", Role::Member, Some(lead));
    let temp = office.place("Cy", Role::Member, Some(lead));
    office.agent(temp).temp = Some(TempMark {
        objective: Objective::new("Fix the build").expect("objective"),
        creator: Actor::Agent(lead),
        creator_label: None,
        creator_maker: None,
    });
    let outside = agent_named("Di");
    let outside_id = outside.id;
    office.agents.insert(outside_id, outside);

    let default_of = |agent_id| office.facts(agent_id).system_prompt.default_text;

    assert_eq!(default_of(ceo).as_deref(), Some(GUIDE));
    assert_eq!(default_of(lead).as_deref(), Some(TEAM_LEAD_TEXT));
    for agent_id in [member, temp, outside_id] {
        assert_eq!(default_of(agent_id).as_deref(), Some(MEMBER_TEXT));
    }
    assert_eq!(office.facts(member).system_prompt.custom_text, None);
}

#[test]
fn a_ceo_with_no_guide_has_no_default_text() {
    let mut office = Office::new();
    let ceo = office.place("Boss", Role::Ceo, None);

    assert_eq!(office.facts(ceo).system_prompt.in_use(), None);
}

#[test]
fn a_custom_text_is_in_use_over_the_default() {
    let mut office = Office::new();
    let lead = office.place("Ana", Role::Lead, None);
    office.agent(lead).system_prompt = Some(SystemPrompt::parse("Be brief.").expect("text"));

    let facts = office.facts(lead);

    assert_eq!(
        facts.system_prompt.custom_text.as_deref(),
        Some("Be brief.")
    );
    assert_eq!(
        facts.system_prompt.default_text.as_deref(),
        Some(TEAM_LEAD_TEXT)
    );
    assert_eq!(facts.system_prompt.in_use(), Some("Be brief."));
}

#[test]
fn a_move_that_makes_a_member_a_lead_gives_the_new_default_and_changes_nothing_else() {
    let mut office = Office::new();
    let ceo = office.place("Boss", Role::Ceo, None);
    let agent = office.place("Ana", Role::Member, Some(ceo));
    let before = office.facts(agent);

    office
        .rows
        .iter_mut()
        .find(|row| row.agent_id == agent)
        .expect("row")
        .role = Some(Role::Lead);
    let after = office.facts(agent);

    assert_eq!(before.system_prompt.in_use(), Some(MEMBER_TEXT));
    assert_eq!(after.system_prompt.in_use(), Some(TEAM_LEAD_TEXT));
    let mut after_with_old_texts = after;
    after_with_old_texts.system_prompt = before.system_prompt.clone();
    after_with_old_texts.role = before.role;
    assert_eq!(after_with_old_texts, before);
}

#[test]
fn the_guide_is_read_once_for_all_agents_and_only_for_a_ceo_without_a_custom_text() {
    let mut office = Office::new();
    let ceo = office.place("Boss", Role::Ceo, None);
    let member = office.place("Bo", Role::Member, Some(ceo));
    let (reader, calls, _log, _folder) = counting_guide(Some(GUIDE), false);
    let snapshot = snapshot_of(&office);

    let both = [&office.agents[&ceo], &office.agents[&member]];
    assert_eq!(
        guide_for(&reader, both.into_iter(), &snapshot).as_deref(),
        Some(GUIDE)
    );
    assert_eq!(calls.count.load(Ordering::Relaxed), 1);

    let only_member = [&office.agents[&member]];
    assert_eq!(guide_for(&reader, only_member.into_iter(), &snapshot), None);
    office.agent(ceo).system_prompt = Some(SystemPrompt::parse("Mine.").expect("text"));
    let custom_ceo = [&office.agents[&ceo]];
    assert_eq!(guide_for(&reader, custom_ceo.into_iter(), &snapshot), None);
    assert_eq!(calls.count.load(Ordering::Relaxed), 1, "no read was needed");
}

#[test]
fn a_guide_that_cannot_be_read_gives_none_and_is_logged_once_until_it_works_again() {
    let mut office = Office::new();
    let ceo = office.place("Boss", Role::Ceo, None);
    let (reader, calls, log_path, _folder) = counting_guide(Some(GUIDE), true);
    let snapshot = snapshot_of(&office);
    let ask = || guide_for(&reader, std::iter::once(&office.agents[&ceo]), &snapshot);
    let logged = || {
        std::fs::read_to_string(&log_path)
            .expect("log")
            .matches("cannot read the CEO guide")
            .count()
    };

    assert_eq!((ask(), ask(), ask()), (None, None, None));
    assert_eq!(logged(), 1);

    calls.is_failing.store(false, Ordering::Relaxed);
    assert_eq!(ask().as_deref(), Some(GUIDE));
    calls.is_failing.store(true, Ordering::Relaxed);
    assert_eq!(ask(), None);
    assert_eq!(logged(), 2);
}

fn pinned_entry(scope: memory_domain::Scope, title: &str) -> MemoryEntry {
    MemoryEntry {
        id: memory_domain::MemoryId::generate(),
        scope,
        state: memory_domain::EntryState::Active,
        version: 1,
        content: memory_domain::Content {
            title: title.to_owned(),
            text: "text".to_owned(),
            kind: memory_domain::EntryKind::Fact,
            source: None,
        },
        author: memory_domain::Author {
            kind: memory_domain::AuthorKind::Person,
            agent_id: None,
            name: "You".to_owned(),
        },
        has_person_word: true,
        changed_at: Timestamp::from_unix_millis(1),
        last_read_at: None,
        pinned_at: Some(Timestamp::from_unix_millis(1)),
    }
}

/// 0100/FR-009: the entries come with the newest pin first.
#[test]
fn an_agent_gets_the_pinned_titles_of_its_reach_with_those_of_its_team_first() {
    let mut office = Office::new();
    let ceo = office.place("Boss", Role::Ceo, None);
    let lead = office.place("Ana", Role::Lead, Some(ceo));
    let loner = office.place("Lo", Role::Member, Some(ceo));
    let (project, other) = (ProjectId::generate(), ProjectId::generate());
    let team = Team::new(
        TeamName::parse("Platform").expect("team"),
        Some(project),
        lead,
        Timestamp::from_unix_millis(1),
    );
    office.projects = vec![project, other];
    office.pinned = vec![
        pinned_entry(project_scope(other), "Other"),
        pinned_entry(project_scope(project), "Of the project"),
        pinned_entry(team_scope(team.id()), "Newer of the team"),
        pinned_entry(team_scope(team.id()), "Older of the team"),
    ];
    office.teams.push(team);
    let titles = |agent_id| {
        office.facts(agent_id).memory.map(|pinned| {
            let titles = pinned.into_iter().map(|entry| entry.title);
            titles.collect::<Vec<String>>()
        })
    };

    assert_eq!(
        titles(lead).expect("a memory part"),
        ["Newer of the team", "Older of the team", "Of the project"]
    );
    assert_eq!(
        titles(ceo).expect("a memory part"),
        [
            "Other",
            "Of the project",
            "Newer of the team",
            "Older of the team"
        ]
    );
    assert_eq!(titles(loner), None);
}

/// 0117/FR-001: with the names of today, whatever they were at the start.
#[test]
fn a_ceo_gets_every_team_with_its_project_and_lead_and_a_lead_gets_none() {
    let mut office = Office::new();
    let ceo = office.place("Boss", Role::Ceo, None);
    let lead = office.place("Ana", Role::Lead, Some(ceo));
    let project = Project::stored(
        ProjectId::generate(),
        DisplayName::parse("name", "Storefront").expect("name"),
        std::env::temp_dir(),
    );
    let team_named = |name, project_id, lead_id: Option<AgentId>| {
        Team::stored(
            hierarchy_domain::TeamId::generate(),
            TeamName::parse(name).expect("team"),
            project_id,
            lead_id,
            Timestamp::from_unix_millis(1),
        )
    };
    let teams = [
        team_named("Web", Some(project.id), Some(lead)),
        team_named("Helpers", None, None),
    ];
    let projects = [project];

    let below = teams_below(BriefingRole::Ceo, &teams, &office.agents, &projects);

    assert_eq!(
        below,
        [
            BriefingTeam {
                name: "Web".to_owned(),
                project: Some("Storefront".to_owned()),
                lead: Some(BriefingTeamLead {
                    id: lead,
                    name: "Ana".to_owned(),
                }),
            },
            BriefingTeam {
                name: "Helpers".to_owned(),
                project: None,
                lead: None,
            },
        ]
    );
    for role in [
        BriefingRole::TeamLead,
        BriefingRole::Member,
        BriefingRole::Temp,
        BriefingRole::NoRole,
    ] {
        assert_eq!(teams_below(role, &teams, &office.agents, &projects), []);
    }
}
