// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::sync::atomic::{AtomicUsize, Ordering};

use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{
    BriefingFactsSource, FactsByAgent, GivenBriefingStore,
};
use agent_domain::services::{BriefingFacts, BriefingRole, SystemPromptFacts};
use agent_domain::value_objects::{AgentCommand, DisplayName, MachineId};
use hierarchy_application::common::interfaces::TreeSnapshot;
use kernel::NoRedaction;

use super::*;
use crate::bridges::briefing_facts::facts_of;

const BUILD_FAILED_LINE: &str = "cannot build the briefing of agent";

/// Facts for every known agent; it counts the reads of one agent and the
/// reads for several, and the agent in `failing` fails its own read.
struct CountingFacts {
    agents: HashMap<AgentId, Agent>,
    failing: Option<AgentId>,
    reads_of_one: AtomicUsize,
    reads_of_several: AtomicUsize,
}

impl CountingFacts {
    fn new(agents: &[Agent], failing: Option<AgentId>) -> Self {
        Self {
            agents: agents
                .iter()
                .map(|agent| (agent.id, agent.clone()))
                .collect(),
            failing,
            reads_of_one: AtomicUsize::new(0),
            reads_of_several: AtomicUsize::new(0),
        }
    }

    fn facts_of(&self, agent: &Agent) -> Result<BriefingFacts, PortError> {
        if self.failing == Some(agent.id) {
            return Err(PortError::Storage {
                message: "the project cannot be read".to_owned(),
                is_disk_failure: false,
            });
        }
        let snapshot = TreeSnapshot {
            rows: Vec::new(),
            teams: Vec::new(),
        };
        Ok(facts_of(
            agent,
            &snapshot,
            &self.agents,
            "Office".to_owned(),
            None,
            None,
            None,
        ))
    }
}

impl BriefingFactsSource for CountingFacts {
    fn facts(&self, agent_id: AgentId) -> Result<Option<BriefingFacts>, PortError> {
        self.reads_of_one.fetch_add(1, Ordering::SeqCst);
        self.agents
            .get(&agent_id)
            .map(|agent| self.facts_of(agent))
            .transpose()
    }

    fn facts_many(&self, agent_ids: &[AgentId]) -> Result<FactsByAgent, PortError> {
        self.reads_of_several.fetch_add(1, Ordering::SeqCst);
        Ok(agent_ids
            .iter()
            .filter_map(|agent_id| self.agents.get(agent_id))
            .map(|agent| (agent.id, self.facts_of(agent)))
            .collect())
    }
}

struct NothingGiven;

impl GivenBriefingStore for NothingGiven {
    fn find(&self, _agent_id: AgentId) -> Result<Option<GivenBriefing>, PortError> {
        Ok(None)
    }

    fn record(&self, _given: &GivenBriefing) -> Result<(), PortError> {
        Ok(())
    }
}

struct Watch {
    facts: Arc<CountingFacts>,
    briefing: BriefingService,
    failures: BuildFailureLog,
    log_path: std::path::PathBuf,
    _folder: tempfile::TempDir,
}

impl Watch {
    fn new(agents: &[Agent], failing: Option<AgentId>) -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let config = crate::config::Config {
            data_folder: folder.path().join("office"),
            layout: crate::config::Layout::Private,
        };
        let log = crate::bootstrap::open_log(&config).expect("log");
        let facts = Arc::new(CountingFacts::new(agents, failing));
        let briefing = BriefingService::new(
            Arc::clone(&facts) as Arc<dyn BriefingFactsSource>,
            Arc::new(NothingGiven),
            Arc::new(NoRedaction),
        );
        Self {
            facts,
            briefing,
            failures: BuildFailureLog::new(log),
            log_path: config.log_path(),
            _folder: folder,
        }
    }

    fn build(&mut self, agent_ids: &[AgentId]) -> HashMap<AgentId, Briefing> {
        build_current(&self.briefing, agent_ids, &mut self.failures)
    }

    fn logged_failures(&self) -> usize {
        std::fs::read_to_string(&self.log_path)
            .expect("log")
            .lines()
            .filter(|line| line.contains(BUILD_FAILED_LINE))
            .count()
    }
}

#[test]
fn a_pass_reads_the_office_once_for_every_agent_it_builds() {
    let agents: Vec<Agent> = (0..3).map(|_| agent_running("claude")).collect();
    let agent_ids: Vec<AgentId> = agents.iter().map(|agent| agent.id).collect();
    let mut watch = Watch::new(&agents, None);

    let built = watch.build(&agent_ids);

    assert_eq!(built.len(), 3);
    assert_eq!(watch.facts.reads_of_several.load(Ordering::SeqCst), 1);
    assert_eq!(watch.facts.reads_of_one.load(Ordering::SeqCst), 0);
}

#[test]
fn an_agent_whose_read_fails_leaves_the_others_built_and_is_logged_once() {
    let agents: Vec<Agent> = (0..3).map(|_| agent_running("claude")).collect();
    let agent_ids: Vec<AgentId> = agents.iter().map(|agent| agent.id).collect();
    let mut watch = Watch::new(&agents, Some(agent_ids[1]));

    let first = watch.build(&agent_ids);
    let second = watch.build(&agent_ids);

    for built in [first, second] {
        assert_eq!(built.len(), 2);
        assert!(!built.contains_key(&agent_ids[1]));
    }
    assert_eq!(watch.logged_failures(), 1);
}

fn agent_running(command: &str) -> Agent {
    let mut agent = Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", "Ana").expect("name"),
        AgentCommand::parse(command).expect("command"),
        Some(std::env::temp_dir()),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(1),
    )
    .expect("agent");
    agent.status = AgentStatus::Working;
    agent
}

#[test]
fn an_agent_of_a_known_kind_takes_updates_while_it_works_or_waits() {
    let mut agent = agent_running("claude");

    assert!(takes_briefing_updates(&agent));
    agent.status = AgentStatus::WaitingForInput;
    assert!(takes_briefing_updates(&agent));
}

#[test]
fn a_starting_asleep_or_stopped_agent_takes_no_update() {
    let mut agent = agent_running("claude");

    for status in [
        AgentStatus::Starting,
        AgentStatus::Asleep,
        AgentStatus::Stopped,
        AgentStatus::Interrupted,
    ] {
        agent.status = status;
        assert!(!takes_briefing_updates(&agent), "{status:?}");
    }
}

#[test]
fn a_shell_or_a_script_never_takes_an_update() {
    assert!(!takes_briefing_updates(&agent_running("bash")));
    assert!(!takes_briefing_updates(&agent_running("build-script")));
}

/// Facts that a test changes between two builds, as a new default text of an
/// app version, or a new CEO guide, would.
struct ChangingFacts(std::sync::Mutex<HashMap<AgentId, BriefingFacts>>);

impl BriefingFactsSource for ChangingFacts {
    fn facts(&self, agent_id: AgentId) -> Result<Option<BriefingFacts>, PortError> {
        Ok(self.0.lock().expect("facts").get(&agent_id).cloned())
    }
}

fn facts_with_default(role: BriefingRole, default_text: &str) -> BriefingFacts {
    let agent = agent_running("claude");
    let snapshot = TreeSnapshot {
        rows: Vec::new(),
        teams: Vec::new(),
    };
    let mut facts = facts_of(
        &agent,
        &snapshot,
        &HashMap::from([(agent.id, agent.clone())]),
        "Office".to_owned(),
        None,
        None,
        None,
    );
    facts.role = role;
    facts.system_prompt = SystemPromptFacts {
        default_text: Some(default_text.to_owned()),
        custom_text: None,
    };
    facts
}

#[test]
fn a_new_default_text_changes_the_briefing_of_the_agents_that_use_it_and_of_no_other() {
    let members: Vec<AgentId> = (0..3).map(|_| AgentId::generate()).collect();
    let (custom_member, lead, same_as_default) = (
        AgentId::generate(),
        AgentId::generate(),
        AgentId::generate(),
    );
    let mut all = HashMap::new();
    for member in &members {
        all.insert(
            *member,
            facts_with_default(BriefingRole::Member, "Old member text."),
        );
    }
    let mut custom = facts_with_default(BriefingRole::Member, "Old member text.");
    custom.system_prompt.custom_text = Some("My own text.".to_owned());
    all.insert(custom_member, custom);
    all.insert(
        lead,
        facts_with_default(BriefingRole::TeamLead, "Lead text."),
    );
    let mut equal = facts_with_default(BriefingRole::Member, "Old member text.");
    equal.system_prompt.custom_text = Some("Old member text.".to_owned());
    all.insert(same_as_default, equal);
    let source = Arc::new(ChangingFacts(std::sync::Mutex::new(all)));
    let briefing = BriefingService::new(
        Arc::clone(&source) as Arc<dyn BriefingFactsSource>,
        Arc::new(NothingGiven),
        Arc::new(NoRedaction),
    );
    let ids: Vec<AgentId> = members
        .iter()
        .copied()
        .chain([custom_member, lead, same_as_default])
        .collect();
    let text_of = |built: &HashMap<AgentId, Briefing>, id: &AgentId| built[id].text.clone();
    let before: HashMap<AgentId, Briefing> = briefing
        .current_many(&ids)
        .expect("before")
        .into_iter()
        .map(|(id, built)| (id, built.expect("built")))
        .collect();

    for facts in source.0.lock().expect("facts").values_mut() {
        if facts.role == BriefingRole::Member {
            facts.system_prompt.default_text = Some("New member text.".to_owned());
        }
    }
    let after: HashMap<AgentId, Briefing> = briefing
        .current_many(&ids)
        .expect("after")
        .into_iter()
        .map(|(id, built)| (id, built.expect("built")))
        .collect();

    for member in &members {
        assert_ne!(
            text_of(&before, member),
            text_of(&after, member),
            "a member with the default"
        );
    }
    for unchanged in [custom_member, lead] {
        assert_eq!(text_of(&before, &unchanged), text_of(&after, &unchanged));
    }
    // A custom text equal to the old default is a custom text, so the new
    // default does not reach it.
    assert_eq!(
        text_of(&before, &same_as_default),
        text_of(&after, &same_as_default)
    );
    // Saving the text that is in use gives the same briefing.
    assert_eq!(
        text_of(&before, &members[0]),
        text_of(&before, &same_as_default)
    );
}
