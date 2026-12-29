// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use agent_domain::services::{
    BriefingFacts, BriefingLead, BriefingRole, CallHelperFacts, CutPart, PinnedTitle,
    SystemPromptFacts,
};
use agent_domain::value_objects::AgentCommand;
use kernel::{NoRedaction, StreamRedactor, Timestamp};

use super::*;
use crate::common::errors::PortError;
use crate::common::models::BriefingSource;

const GIVEN_AT_MILLIS: i64 = 1_700_000_000_000;
const KNOWN_COMMAND: &str = "claude";
const UNKNOWN_COMMAND: &str = "bash";

struct FixedFacts(Mutex<Option<BriefingFacts>>);

impl BriefingFactsSource for FixedFacts {
    fn facts(&self, _agent_id: AgentId) -> Result<Option<BriefingFacts>, PortError> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }
}

#[derive(Default)]
struct MemoryGiven(Mutex<Option<GivenBriefing>>);

impl GivenBriefingStore for MemoryGiven {
    fn find(&self, _agent_id: AgentId) -> Result<Option<GivenBriefing>, PortError> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }

    fn record(&self, given: &GivenBriefing) -> Result<(), PortError> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(given.clone());
        Ok(())
    }
}

struct Fixture {
    facts: Arc<FixedFacts>,
    service: BriefingService,
    agent_id: AgentId,
}

impl Fixture {
    fn new() -> Self {
        let facts = Arc::new(FixedFacts(Mutex::new(Some(facts_named("Ana")))));
        let service = BriefingService::new(
            facts.clone(),
            Arc::new(MemoryGiven::default()),
            Arc::new(NoRedaction),
        );
        Self {
            facts,
            service,
            agent_id: AgentId::from_u128(7),
        }
    }

    fn give_current(&self) -> GivenBriefing {
        let current = self.service.current(self.agent_id).expect("current");
        self.give(
            current.text,
            BriefingWay::StartInstructions,
            current.cut_parts,
        )
    }

    fn give(&self, text: String, way: BriefingWay, cut_parts: Vec<CutPart>) -> GivenBriefing {
        let given = GivenBriefing {
            agent_id: self.agent_id,
            compared_text: None,
            text,
            given_at: Timestamp::from_unix_millis(GIVEN_AT_MILLIS),
            way,
            source: BriefingSource::SessionStart,
            reason: None,
            cut_parts,
            parts: Vec::new(),
            note: None,
            has_typed_text: false,
        };
        self.service.record_given(&given).expect("record");
        given
    }

    fn rename(&self, name: &str) {
        *self.facts.0.lock().expect("facts") = Some(facts_named(name));
    }

    fn view(&self, is_running: bool) -> BriefingView {
        self.view_of_command(is_running, KNOWN_COMMAND)
    }

    fn view_of_command(&self, is_running: bool, command: &str) -> BriefingView {
        let command = AgentCommand::parse(command).expect("command");
        self.service
            .view(self.agent_id, is_running, &command)
            .expect("view")
    }
}

fn facts_named(name: &str) -> BriefingFacts {
    BriefingFacts {
        name: name.to_owned(),
        role: BriefingRole::Member,
        team: None,
        project: "Office".to_owned(),
        system_prompt: SystemPromptFacts::default(),
        persona: None,
        lead: BriefingLead::Person,
        teams: Vec::new(),
        members: Vec::new(),
        may_direct: false,
        helper: CallHelperFacts {
            command: "\"$CLI\"".to_owned(),
            agent_token: "TOKEN".to_owned(),
            server_file: "SERVER".to_owned(),
        },
        language: None,
        memory: None,
    }
}

#[test]
fn an_agent_with_no_given_briefing_shows_the_one_it_would_get() {
    let fixture = Fixture::new();

    let view = fixture.view(false);

    assert_eq!(view.state, BriefingState::NeverBriefed);
    assert_eq!(
        view.text,
        fixture
            .service
            .current(fixture.agent_id)
            .expect("current")
            .text
    );
    assert_eq!((view.way, view.given_at), (None, None));
}

#[test]
fn an_unchanged_briefing_shows_as_given_with_its_way_and_time() {
    let fixture = Fixture::new();
    let given = fixture.give_current();

    let view = fixture.view(true);

    assert_eq!(view.state, BriefingState::Briefed);
    assert_eq!(view.text, given.text);
    assert_eq!(view.way, Some(BriefingWay::StartInstructions));
    assert_eq!(view.given_at, Some(given.given_at));
    assert_eq!((view.current_text, view.delivery), (None, None));
}

#[test]
fn a_changed_briefing_reaches_a_running_agent_with_the_next_update() {
    let fixture = Fixture::new();
    let given = fixture.give_current();
    fixture.rename("Bea");

    let view = fixture.view(true);

    assert_eq!(view.state, BriefingState::Changed);
    assert_eq!(view.text, given.text);
    assert!(
        view.current_text
            .as_deref()
            .is_some_and(|text| text.contains("Bea"))
    );
    assert_eq!(view.delivery, Some(ChangeDelivery::NextUpdate));
}

#[test]
fn a_changed_briefing_reaches_a_stopped_agent_at_its_next_start() {
    let fixture = Fixture::new();
    fixture.give_current();
    fixture.rename("Bea");

    assert_eq!(
        fixture.view(false).delivery,
        Some(ChangeDelivery::NextStart)
    );
}

/// 0100/FR-009.
#[test]
fn a_changed_pin_comes_at_the_next_start_also_to_a_running_agent() {
    let fixture = Fixture::new();
    let with_pins = |titles: &[&str], name| BriefingFacts {
        memory: Some(
            titles
                .iter()
                .map(|title| PinnedTitle {
                    entry_id: "id".to_owned(),
                    title: (*title).to_owned(),
                })
                .collect(),
        ),
        ..facts_named(name)
    };
    let set = |facts| *fixture.facts.0.lock().expect("facts") = Some(facts);
    set(with_pins(&["Port"], "Ana"));
    let given = fixture.give_current();
    let current = fixture.service.current(fixture.agent_id).expect("current");
    let given = GivenBriefing {
        compared_text: Some(current.compared_text),
        ..given
    };
    fixture.service.record_given(&given).expect("record");

    set(with_pins(&["Port", "Branch"], "Ana"));
    let view = fixture.view(true);
    assert_eq!(view.state, BriefingState::Changed);
    assert_eq!(view.delivery, Some(ChangeDelivery::NextStart));

    set(with_pins(&["Port", "Branch"], "Bea"));
    assert_eq!(
        fixture.view(true).delivery,
        Some(ChangeDelivery::NextUpdate)
    );
}

#[test]
fn an_agent_of_an_unknown_kind_shows_no_briefing_with_the_reason() {
    let fixture = Fixture::new();
    let given = GivenBriefing {
        reason: Some("the program is not a known kind".to_owned()),
        ..fixture.give(String::new(), BriefingWay::None, Vec::new())
    };
    fixture.service.record_given(&given).expect("record");

    let view = fixture.view(true);

    assert_eq!(view.state, BriefingState::NoBriefing);
    assert_eq!(view.way, Some(BriefingWay::None));
    assert_eq!(
        view.reason.as_deref(),
        Some("the program is not a known kind")
    );
    assert_eq!(view.delivery, None);
}

#[test]
fn a_never_started_agent_of_an_unknown_kind_shows_no_briefing_with_the_start_reason() {
    let fixture = Fixture::new();

    let view = fixture.view_of_command(false, UNKNOWN_COMMAND);

    assert_eq!(view.state, BriefingState::NoBriefing);
    assert_eq!(view.way, Some(BriefingWay::None));
    assert_eq!(view.text, "");
    assert_eq!(view.given_at, None);
    assert_eq!(
        view.reason.as_deref(),
        Some("The program is not a CLI that the office knows")
    );
}

#[test]
fn a_never_started_agent_of_a_known_kind_shows_the_briefing_it_would_get() {
    let fixture = Fixture::new();

    assert_eq!(
        fixture.view_of_command(false, KNOWN_COMMAND).state,
        BriefingState::NeverBriefed
    );
}

#[test]
fn a_shortened_briefing_names_its_cut_parts() {
    let fixture = Fixture::new();
    let text = fixture
        .service
        .current(fixture.agent_id)
        .expect("current")
        .text;
    fixture.give(text, BriefingWay::FirstPrompt, vec![CutPart::MemberNames]);

    assert_eq!(fixture.view(true).cut_parts, vec![CutPart::MemberNames]);
}

#[test]
fn a_failed_build_shows_until_a_briefing_is_given() {
    let fixture = Fixture::new();
    let given = fixture.give_current();
    fixture
        .service
        .record_failure(fixture.agent_id, "the paste timed out".to_owned());

    let view = fixture.view(true);
    assert_eq!(view.state, BriefingState::CouldNotBeGiven);
    assert_eq!(view.reason.as_deref(), Some("the paste timed out"));
    assert_eq!(view.text, given.text);

    fixture.give_current();
    assert_eq!(fixture.view(true).state, BriefingState::Briefed);
}

#[test]
fn a_failed_first_build_shows_with_no_text() {
    let fixture = Fixture::new();
    fixture
        .service
        .record_failure(fixture.agent_id, "the paste timed out".to_owned());

    let view = fixture.view(false);

    assert_eq!(view.state, BriefingState::CouldNotBeGiven);
    assert_eq!(view.text, "");
}

#[test]
fn an_unknown_agent_is_not_found() {
    let fixture = Fixture::new();
    *fixture.facts.0.lock().expect("facts") = None;

    let command = AgentCommand::parse(KNOWN_COMMAND).expect("command");
    let error = fixture
        .service
        .view(fixture.agent_id, false, &command)
        .expect_err("no agent");

    assert!(matches!(error, ApplicationError::NotFound(_)));
}

#[test]
fn the_briefings_of_several_agents_are_built_as_one_builds_each() {
    let fixture = Fixture::new();
    let other = AgentId::from_u128(8);

    let many = fixture
        .service
        .current_many(&[fixture.agent_id, other])
        .expect("many");

    let alone = fixture.service.current(fixture.agent_id).expect("current");
    assert_eq!(many.len(), 2);
    for agent_id in [fixture.agent_id, other] {
        let built = many[&agent_id].as_ref().expect("built");
        assert_eq!(built.text, alone.text);
    }
}

#[test]
fn no_agent_listed_builds_nothing() {
    let fixture = Fixture::new();

    assert!(fixture.service.current_many(&[]).expect("many").is_empty());
}

const VALUE: &str = "hunter22";

/// Replaces `VALUE` while it knows it; a snapshot goes on knowing it.
struct KnownValue(Arc<Mutex<bool>>);

impl TextRedactor for KnownValue {
    fn redact_text(&self, text: &str) -> String {
        if *self.0.lock().expect("known") {
            text.replace(VALUE, "[secret API_KEY]")
        } else {
            text.to_owned()
        }
    }

    fn snapshot(&self) -> Option<Box<dyn TextRedactor>> {
        let is_known = *self.0.lock().expect("known");
        Some(Box::new(Self(Arc::new(Mutex::new(is_known)))))
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        NoRedaction.stream()
    }
}

/// Reads a persona with `VALUE`, and then the secret is deleted before the
/// briefing is built.
struct FactsBeforeADelete(Arc<Mutex<bool>>);

impl BriefingFactsSource for FactsBeforeADelete {
    fn facts(&self, _agent_id: AgentId) -> Result<Option<BriefingFacts>, PortError> {
        *self.0.lock().expect("known") = false;
        Ok(Some(BriefingFacts {
            persona: Some(format!("Use {VALUE}.")),
            ..facts_named("Ana")
        }))
    }
}

#[test]
fn a_secret_deleted_between_the_read_and_the_build_does_not_show_its_value() {
    let is_known = Arc::new(Mutex::new(true));
    let service = BriefingService::new(
        Arc::new(FactsBeforeADelete(is_known.clone())),
        Arc::new(MemoryGiven::default()),
        Arc::new(KnownValue(is_known.clone())),
    );
    let agent_id = AgentId::from_u128(7);

    let current = service.current(agent_id).expect("current");
    *is_known.lock().expect("known") = true;
    let who = service.who_am_i(agent_id).expect("who am I");

    assert!(current.text.contains("Use [secret API_KEY]."));
    assert!(!format!("{current:?}{who:?}").contains(VALUE));
}

struct SessionThatHolds(bool);

impl SessionBriefings for SessionThatHolds {
    fn holds_given(&self, _agent_id: AgentId) -> bool {
        self.0
    }
}

#[test]
fn a_briefing_that_only_an_earlier_session_got_does_not_show_as_given() {
    for (holds, state) in [
        (true, BriefingState::Briefed),
        (false, BriefingState::NeverBriefed),
    ] {
        let fixture = Fixture::new();
        fixture.give_current();
        fixture
            .service
            .clone()
            .connect_sessions(Arc::new(SessionThatHolds(holds)));

        let view = fixture.view(true);

        assert_eq!(view.state, state);
        assert_eq!(view.given_at.is_some(), holds);
    }
}

#[test]
fn a_program_without_a_briefing_keeps_its_reason_whatever_the_session_got() {
    let fixture = Fixture::new();
    fixture.give(String::new(), BriefingWay::None, Vec::new());
    fixture
        .service
        .connect_sessions(Arc::new(SessionThatHolds(false)));

    assert_eq!(fixture.view(true).state, BriefingState::NoBriefing);
}
