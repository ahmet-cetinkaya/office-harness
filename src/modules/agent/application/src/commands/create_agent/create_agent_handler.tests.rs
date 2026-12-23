// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::common::actor_scope::ActorScope;
use crate::common::errors::PortError;
use crate::common::interfaces::WorktreeError;
use crate::common::models::AgentActionEntry;
use crate::test_support::unreplaced_texts;
use crate::test_support::{FakeWorktrees, Office, absolute_folder, project_named};
use agent_domain::enums::AgentStatus;

struct FailingAdditions;

impl AdditionsStore for FailingAdditions {
    fn load(&self, _agent_id: AgentId) -> Result<Option<AdditionsRecord>, PortError> {
        Ok(None)
    }

    fn save(&self, _agent_id: AgentId, _record: &AdditionsRecord) -> Result<(), PortError> {
        Err(PortError::Storage {
            message: "disk full".to_owned(),
            is_disk_failure: true,
        })
    }
}

fn request(name: &str) -> CreateAgentRequest {
    CreateAgentRequest {
        name: name.to_owned(),
        command: "claude".to_owned(),
        working_folder: Some(absolute_folder("work")),
        project_id: None,
        additions: None,
        worktree: None,
        temp: None,
        persona: None,
    }
}

#[test]
fn a_new_agent_shows_stopped_and_adds_one_create_entry() {
    let office = Office::new();

    let agent = office
        .create_agent()
        .handle(request("Ana"))
        .expect("create");

    assert_eq!(agent.status, agent_domain::enums::AgentStatus::Stopped);
    assert_eq!(office.agents.all(), std::slice::from_ref(&agent));
    let entries: Vec<AgentActionEntry> = office.recorder.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, AgentAction::Create);
    assert_eq!(entries[0].agent_id, agent.id);
    assert_eq!(entries[0].actor, kernel::Actor::User);
    assert_eq!(entries[0].failure, None);
}

#[test]
fn a_name_that_differs_only_in_case_conflicts_and_adds_no_entry() {
    let office = Office::new();
    office.create_agent().handle(request("Ana")).expect("first");

    let error = office
        .create_agent()
        .handle(request("ANA"))
        .expect_err("duplicate");

    assert!(matches!(&error, ApplicationError::Conflict(text) if text.contains("agent name")));
    assert_eq!(office.recorder.entries().len(), 1);
}

#[test]
fn a_blank_command_is_invalid_and_names_the_field() {
    let office = Office::new();
    let mut blank = request("Ana");
    blank.command = " ".to_owned();

    let error = office.create_agent().handle(blank).expect_err("blank");

    assert!(matches!(&error, ApplicationError::Invalid(text) if text.contains("command")));
}

#[test]
fn an_agent_with_neither_folder_nor_project_is_invalid() {
    let office = Office::new();
    let mut bare = request("Ana");
    bare.working_folder = Some(PathBuf::new());

    let error = office.create_agent().handle(bare).expect_err("no folder");

    assert!(matches!(&error, ApplicationError::Invalid(text) if text.contains("working folder")));
}

#[test]
fn a_relative_working_folder_is_invalid_and_names_the_field() {
    let office = Office::new();
    let mut relative = request("Ana");
    relative.working_folder = Some(PathBuf::from("work"));

    let error = office
        .create_agent()
        .handle(relative)
        .expect_err("relative");

    assert!(matches!(&error, ApplicationError::Invalid(text) if text.contains("working folder")));
}

#[test]
fn an_unknown_project_is_not_found() {
    let office = Office::new();
    let mut orphan = request("Ana");
    orphan.project_id = Some(ProjectId::generate());

    let error = office.create_agent().handle(orphan).expect_err("unknown");

    assert!(matches!(error, ApplicationError::NotFound(_)));
}

#[test]
fn a_project_replaces_the_working_folder() {
    let office = Office::new();
    let project = project_named("Docs");
    office.projects.insert(&project).expect("project");
    let mut in_project = request("Ana");
    in_project.working_folder = None;
    in_project.project_id = Some(project.id);

    let agent = office.create_agent().handle(in_project).expect("create");

    assert_eq!(agent.project_id, Some(project.id));
    assert_eq!(agent.working_folder, None);
}

#[test]
fn a_command_with_a_quote_that_is_never_closed_is_invalid() {
    let office = Office::new();
    let mut open_quote = request("Ana");
    open_quote.command = r#"claude "oops"#.to_owned();

    let error = office
        .create_agent()
        .handle(open_quote)
        .expect_err("open quote");

    assert!(matches!(&error, ApplicationError::Invalid(text) if text.contains("command")));
    assert_eq!(office.agents.all().len(), 0);
}

#[test]
fn a_malformed_environment_name_is_refused_and_named_and_nothing_is_created() {
    let office = Office::new();
    let mut with_bad_entry = request("Ana");
    with_bad_entry.additions = Some(AdditionsInput {
        env: vec![("1BAD".to_owned(), Some("x".to_owned()))],
        ..AdditionsInput::default()
    });

    let error = office
        .create_agent()
        .handle(with_bad_entry)
        .expect_err("malformed");

    assert!(matches!(&error, ApplicationError::Invalid(text) if text.contains("\"1BAD\"")));
    assert_eq!(office.agents.all().len(), 0);
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn the_additions_given_at_creation_are_stored_with_the_agent() {
    let office = Office::new();
    let mut with_additions = request("Ana");
    with_additions.additions = Some(AdditionsInput {
        flags: vec!["--verbose".to_owned()],
        env: vec![("KEY".to_owned(), Some("value".to_owned()))],
        startup_prompt: Some("hello".to_owned()),
    });

    let agent = office
        .create_agent()
        .handle(with_additions)
        .expect("create");

    let view = office.get_additions().handle(agent.id).expect("additions");
    assert_eq!(view.record.additions.flags(), ["--verbose"]);
    assert_eq!(view.record.additions.env()[0].name(), "KEY");
    assert_eq!(view.record.additions.startup_prompt(), Some("hello"));
}

#[test]
fn an_agent_whose_additions_cannot_be_saved_is_not_left_behind() {
    let office = Office::new();
    let handler = CreateAgentHandler::new(
        office.agents.clone(),
        office.projects.clone(),
        Arc::new(FailingAdditions),
        Office::clock(),
        office.settings.clone(),
        ActionJournal::new(office.recorder.clone(), Office::clock()),
        office.machine_id,
        unreplaced_texts(),
    );

    let error = handler.handle(request("Ana")).expect_err("save fails");

    assert!(
        matches!(error, ApplicationError::Storage { .. }),
        "{error:?}"
    );
    assert_eq!(office.agents.all().len(), 0);
    assert_eq!(office.recorder.entries().len(), 0);
}

fn own_worktree_request(name: &str) -> CreateAgentRequest {
    CreateAgentRequest {
        worktree: Some(OwnWorktree::default()),
        ..request(name)
    }
}

#[test]
fn without_the_choice_no_worktree_is_made() {
    let office = Office::new();
    let worktrees = FakeWorktrees::new(&absolute_folder("wt"));

    let agent = office
        .create_agent_with(&worktrees)
        .handle(request("Ana"))
        .expect("create");

    assert_eq!(agent.worktree, None);
    assert_eq!(agent.working_folder, Some(absolute_folder("work")));
    assert_eq!(worktrees.calls().len(), 0);
}

#[test]
fn with_the_choice_the_agent_works_in_the_worktree_subfolder() {
    let office = Office::new();
    let worktrees = FakeWorktrees::new(&absolute_folder("wt"));

    let agent = office
        .create_agent_with(&worktrees)
        .handle(own_worktree_request("Ana"))
        .expect("create");

    assert_eq!(
        agent.working_folder,
        Some(absolute_folder("wt").join("sub"))
    );
    assert_eq!(agent.worktree, Some(worktrees.worktree()));
    assert_eq!(office.agents.all(), [agent]);
    assert_eq!(
        worktrees.calls(),
        [format!("create {}", absolute_folder("work").display())]
    );
}

#[test]
fn the_project_folder_is_the_chosen_folder_without_a_working_folder() {
    let office = Office::new();
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let worktrees = FakeWorktrees::new(&absolute_folder("wt"));

    office
        .create_agent_with(&worktrees)
        .handle(CreateAgentRequest {
            working_folder: None,
            project_id: Some(project.id),
            ..own_worktree_request("Ana")
        })
        .expect("create");

    assert_eq!(
        worktrees.calls(),
        [format!("create {}", project.folder.display())]
    );
}

#[test]
fn an_insert_failure_discards_the_worktree_and_the_branch() {
    let office = Office::new();
    office.create_agent().handle(request("Ana")).expect("first");
    let worktrees = FakeWorktrees::new(&absolute_folder("wt"));

    let error = office
        .create_agent_with(&worktrees)
        .handle(own_worktree_request("ANA"))
        .expect_err("duplicate");

    assert!(matches!(error, ApplicationError::Conflict(_)));
    assert_eq!(
        worktrees.calls().last().map(String::as_str),
        Some("discard")
    );
    assert_eq!(office.agents.all().len(), 1);
}

#[test]
fn a_failed_additions_save_discards_the_worktree() {
    let office = Office::new();
    let worktrees = FakeWorktrees::new(&absolute_folder("wt"));
    let handler = CreateAgentHandler::new(
        office.agents.clone(),
        office.projects.clone(),
        Arc::new(FailingAdditions),
        Office::clock(),
        office.settings.clone(),
        ActionJournal::new(office.recorder.clone(), Office::clock()),
        office.machine_id,
        unreplaced_texts(),
    )
    .with_worktrees(worktrees.clone());

    handler
        .handle(own_worktree_request("Ana"))
        .expect_err("disk full");

    assert_eq!(
        worktrees.calls().last().map(String::as_str),
        Some("discard")
    );
    assert_eq!(office.agents.all().len(), 0);
}

#[test]
fn a_create_the_record_refuses_discards_the_agent_and_the_worktree() {
    let office = Office::new();
    let worktrees = FakeWorktrees::new(&absolute_folder("wt"));
    office.recorder.fail_from_now();

    office
        .create_agent_with(&worktrees)
        .handle(own_worktree_request("Ana"))
        .expect_err("not recorded");

    assert_eq!(
        worktrees.calls().last().map(String::as_str),
        Some("discard")
    );
    assert_eq!(office.agents.all().len(), 0);
}

#[test]
fn a_worktree_that_cannot_be_made_creates_no_agent() {
    let office = Office::new();
    let worktrees = FakeWorktrees::new(&absolute_folder("wt"));
    *worktrees.create_error.lock().expect("lock") =
        Some(WorktreeError::Conflict("the branch x exists".to_owned()));

    let error = office
        .create_agent_with(&worktrees)
        .handle(own_worktree_request("Ana"))
        .expect_err("conflict");

    assert_eq!(
        error,
        ApplicationError::Conflict("the branch x exists".to_owned())
    );
    assert_eq!(office.agents.all().len(), 0);
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn without_a_worktree_service_the_choice_is_refused() {
    let office = Office::new();

    let error = office
        .create_agent()
        .handle(own_worktree_request("Ana"))
        .expect_err("refused");

    assert_eq!(
        error,
        ApplicationError::Invalid(NEEDS_REPOSITORY.to_owned())
    );
    assert_eq!(office.agents.all().len(), 0);
}

const OBJECTIVE: &str = "fix the failing build";

fn temp_request(name: &str) -> CreateAgentRequest {
    CreateAgentRequest {
        temp: Some(NewTemp {
            objective: OBJECTIVE.to_owned(),
            creator: kernel::Actor::User,
            creator_label: None,
            creator_maker: None,
            name_base: None,
        }),
        ..request(name)
    }
}

fn set_temp_cap(office: &Office, cap: &str) {
    let mut settings = office.settings.current();
    settings
        .set_from_text(agent_domain::value_objects::SettingKey::TempCap, cap)
        .expect("cap");
    office.settings.save(&settings).expect("save");
}

fn stored_temps(office: &Office) -> usize {
    office
        .agents
        .all()
        .iter()
        .filter(|agent| agent.temp.is_some())
        .count()
}

#[test]
fn a_temp_create_stores_the_objective_and_the_creator() {
    let office = Office::new();
    let creator = kernel::Actor::Agent(AgentId::generate());
    let request = CreateAgentRequest {
        temp: Some(NewTemp {
            objective: OBJECTIVE.to_owned(),
            creator,
            creator_label: None,
            creator_maker: None,
            name_base: None,
        }),
        ..request("Ana")
    };

    let agent = office.create_agent().handle(request).expect("create");

    let mark = agent.temp.as_ref().expect("a temp");
    assert_eq!(mark.objective.as_str(), OBJECTIVE);
    assert_eq!(mark.creator, creator);
    assert_eq!(office.agents.all(), vec![agent]);
}

#[test]
fn a_create_without_the_temp_choice_makes_no_temp() {
    let office = Office::new();

    let agent = office
        .create_agent()
        .handle(request("Ana"))
        .expect("create");

    assert_eq!(agent.temp, None);
}

#[test]
fn a_bad_objective_creates_nothing_and_records_nothing() {
    for objective in ["", "  ", "red \u{1b}[31m", &"x".repeat(8193)] {
        let office = Office::new();
        let request = CreateAgentRequest {
            temp: Some(NewTemp {
                objective: objective.to_owned(),
                creator: kernel::Actor::User,
                creator_label: None,
                creator_maker: None,
                name_base: None,
            }),
            ..request("Ana")
        };

        let error = office.create_agent().handle(request).expect_err("bad");

        assert!(matches!(error, ApplicationError::Invalid(_)), "{error:?}");
        assert_eq!(office.agents.all().len(), 0);
        assert_eq!(office.recorder.entries().len(), 0);
    }
}

#[test]
fn the_ninth_temp_is_refused_at_the_default_cap_and_names_the_cap() {
    let office = Office::new();
    for number in 0..8 {
        office
            .create_agent()
            .handle(temp_request(&format!("Temp {number}")))
            .expect("within the cap");
    }

    let error = office
        .create_agent()
        .handle(temp_request("Temp 8"))
        .expect_err("over the cap");

    assert_eq!(
        error,
        ApplicationError::Refused("the temp cap is 8; end a temp or raise the cap".to_owned())
    );
    assert_eq!(stored_temps(&office), 8);
    assert_eq!(office.recorder.entries().len(), 8);
}

#[test]
fn a_temp_past_the_cap_with_its_own_worktree_makes_no_worktree() {
    let office = Office::new();
    set_temp_cap(&office, "1");
    office
        .create_agent()
        .handle(temp_request("Temp 0"))
        .expect("within the cap");
    let worktrees = FakeWorktrees::new(&absolute_folder("wt"));

    let error = office
        .create_agent_with(&worktrees)
        .handle(CreateAgentRequest {
            worktree: Some(OwnWorktree::default()),
            ..temp_request("Temp 1")
        })
        .expect_err("over the cap");

    assert!(matches!(error, ApplicationError::Refused(_)), "{error:?}");
    assert_eq!(worktrees.calls().len(), 0);
    assert_eq!(stored_temps(&office), 1);
}

#[test]
fn the_cap_counts_temps_of_every_status_and_not_other_agents() {
    let office = Office::new();
    set_temp_cap(&office, "2");
    office
        .create_agent()
        .handle(request("Plain"))
        .expect("not a temp");
    let first = office
        .create_agent()
        .handle(temp_request("One"))
        .expect("first");
    office
        .create_agent()
        .handle(temp_request("Two"))
        .expect("second");
    office
        .agents
        .update_status(first.id, AgentStatus::Failed)
        .expect("status");

    let error = office
        .create_agent()
        .handle(temp_request("Three"))
        .expect_err("over");

    assert!(matches!(error, ApplicationError::Refused(_)), "{error:?}");
}

#[test]
fn a_raised_cap_applies_to_the_next_create() {
    let office = Office::new();
    set_temp_cap(&office, "1");
    office
        .create_agent()
        .handle(temp_request("One"))
        .expect("one");
    office
        .create_agent()
        .handle(temp_request("Two"))
        .expect_err("full");

    set_temp_cap(&office, "2");

    office
        .create_agent()
        .handle(temp_request("Two"))
        .expect("room");
}

#[test]
fn two_creates_at_once_with_one_place_left_make_one_temp() {
    for round in 0..20 {
        let office = Office::new();
        set_temp_cap(&office, "2");
        office
            .create_agent()
            .handle(temp_request("Seed"))
            .expect("seed");
        let handler = office.create_agent();

        let outcomes: Vec<_> = std::thread::scope(|scope| {
            let attempts: Vec<_> = ["Left", "Right"]
                .map(|name| {
                    let handler = handler.clone();
                    scope.spawn(move || handler.handle(temp_request(name)))
                })
                .into();
            attempts
                .into_iter()
                .map(|attempt| attempt.join().expect("thread"))
                .collect()
        });

        let made = outcomes.iter().filter(|outcome| outcome.is_ok()).count();
        assert_eq!(made, 1, "round {round}");
        assert_eq!(stored_temps(&office), 2, "round {round}");
    }
}

fn scheduled_request(base: &str, label: Option<&str>) -> CreateAgentRequest {
    CreateAgentRequest {
        name: String::new(),
        temp: Some(NewTemp {
            objective: OBJECTIVE.to_owned(),
            creator: kernel::Actor::Schedule(kernel::ScheduleId::from_u128(9)),
            creator_label: label.map(str::to_owned),
            creator_maker: None,
            name_base: Some(base.to_owned()),
        }),
        ..request("unused")
    }
}

#[test]
fn a_scheduled_temp_takes_the_lowest_free_number_and_keeps_the_label() {
    let office = Office::new();
    office
        .create_agent()
        .handle(request("Nightly 1"))
        .expect("one");
    office
        .create_agent()
        .handle(request("nightly 3"))
        .expect("three");

    let agent = office
        .create_agent()
        .handle(scheduled_request("Nightly", Some("Nightly")))
        .expect("create");

    assert_eq!(agent.name.as_str(), "Nightly 2");
    let mark = agent.temp.as_ref().expect("a temp");
    assert_eq!(mark.creator_label.as_deref(), Some("Nightly"));
    assert_eq!(office.agents.all().len(), 3);
}

#[test]
fn a_scheduled_temp_name_is_cut_to_64_characters() {
    let office = Office::new();

    let agent = office
        .create_agent()
        .handle(scheduled_request(&"n".repeat(90), None))
        .expect("create");

    assert_eq!(agent.name.as_str().chars().count(), 64);
}

/// Lists no agents the first time, as a create that raced another does.
struct StaleFirstList {
    agents: Arc<crate::test_support::MemoryAgents>,
    listed: Mutex<bool>,
}

impl AgentStore for StaleFirstList {
    fn insert(&self, agent: &Agent) -> Result<(), PortError> {
        self.agents.insert(agent)
    }

    fn find(&self, id: AgentId) -> Result<Option<Agent>, PortError> {
        self.agents.find(id)
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        let mut listed = self.listed.lock().expect("lock");
        if std::mem::replace(&mut *listed, true) {
            return self.agents.list();
        }
        Ok(Vec::new())
    }

    fn update_status(&self, id: AgentId, status: AgentStatus) -> Result<(), PortError> {
        self.agents.update_status(id, status)
    }

    fn update_task(
        &self,
        id: AgentId,
        task: Option<&agent_domain::value_objects::TaskText>,
    ) -> Result<(), PortError> {
        self.agents.update_task(id, task)
    }

    fn update_temp_objective(
        &self,
        id: AgentId,
        objective: &agent_domain::value_objects::Objective,
    ) -> Result<(), PortError> {
        self.agents.update_temp_objective(id, objective)
    }

    fn delete(&self, id: AgentId) -> Result<(), PortError> {
        self.agents.delete(id)
    }
}

#[test]
fn a_scheduled_temp_that_loses_a_name_race_takes_the_next_number() {
    let office = Office::new();
    office
        .create_agent()
        .handle(request("Nightly 1"))
        .expect("rival");
    let handler = CreateAgentHandler::new(
        Arc::new(StaleFirstList {
            agents: office.agents.clone(),
            listed: Mutex::new(false),
        }),
        office.projects.clone(),
        office.additions.clone(),
        Office::clock(),
        office.settings.clone(),
        office.journal(),
        office.machine_id,
        unreplaced_texts(),
    );

    let agent = handler
        .handle(scheduled_request("Nightly", None))
        .expect("create");

    assert_eq!(agent.name.as_str(), "Nightly 2");
}

#[test]
fn a_person_create_that_conflicts_still_fails_with_a_temp_choice() {
    let office = Office::new();
    office.create_agent().handle(request("Ana")).expect("first");

    let error = office
        .create_agent()
        .handle(temp_request("ana"))
        .expect_err("conflict");

    assert!(matches!(error, ApplicationError::Conflict(_)));
}

#[test]
fn a_create_by_the_person_with_the_approve_path_stores_the_approved_values() {
    let office = Office::new();

    let agent = office
        .create_agent()
        .handle_approved(request("Ana"))
        .expect("create");

    let settings = office
        .agents
        .approved_settings(agent.id)
        .expect("read")
        .expect("settings");
    assert_eq!(settings.command.as_deref(), Some("claude"));
    assert_eq!(
        settings.folder,
        Some(absolute_folder("work").to_string_lossy().into_owned())
    );
}

#[test]
fn a_create_under_an_agent_actor_leaves_the_approved_values_null() {
    let office = Office::new();
    let _scope = ActorScope::enter(Actor::Agent(AgentId::generate()));

    let by_default_path = office
        .create_agent()
        .handle(request("Ana"))
        .expect("create");
    let by_flag_path = office
        .create_agent()
        .handle_approved(request("Bob"))
        .expect("create");

    for agent in [by_default_path, by_flag_path] {
        let settings = office
            .agents
            .approved_settings(agent.id)
            .expect("read")
            .expect("settings");
        assert_eq!((settings.command, settings.folder), (None, None));
    }
}

#[test]
fn a_create_by_the_default_path_leaves_the_approved_values_null() {
    let office = Office::new();

    let agent = office
        .create_agent()
        .handle(request("Ana"))
        .expect("create");

    let settings = office
        .agents
        .approved_settings(agent.id)
        .expect("read")
        .expect("settings");
    assert_eq!((settings.command, settings.folder), (None, None));
}

/// A change of a secret can hold the gate, and most agents have no persona.
#[test]
fn an_agent_with_no_persona_is_created_while_the_briefing_texts_are_held() {
    let office = Office::new();
    let gate = unreplaced_texts();
    let handler = CreateAgentHandler::new(
        office.agents.clone(),
        office.projects.clone(),
        office.additions.clone(),
        Office::clock(),
        office.settings.clone(),
        office.journal(),
        office.machine_id,
        gate.clone(),
    );
    let held = gate.hold_for_values();
    let (sender, created) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(handler.handle(request("Ana")).is_ok());
    });

    let is_created = created
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the create waits for the gate");

    assert!(is_created);
    drop(held);
}
