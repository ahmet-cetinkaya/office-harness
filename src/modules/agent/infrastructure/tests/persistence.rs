// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier};
use std::thread;

use agent_application::commands::set_setting::SetSettingHandler;
use agent_application::common::interfaces::SystemPromptWrite;
use agent_application::common::models::{ProcessKind, SessionProcess, SweepOutcome, SweepSummary};
use agent_domain::entities::{
    AdditionsRecord, Agent, DefinitionField, DefinitionOutcome, FinishedReport, FinishedTemp,
    Machine, Project, Session,
};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{
    AgentChangeMark, AgentCommand, AgentLanguage, ApprovedField, ApprovedSettings, ArchiveMark,
    DefinitionApproval, DisplayName, EnvEntry, ExitResult, FinishedTempId, KeepAwakeRow, MachineId,
    Objective, OfficeAdditions, OwnChange, Persona, ProjectId, SessionId, SettingKey, Settings,
    SystemPrompt, TaskSource, TaskText, TempMark,
};
use agent_infrastructure::persistence::{
    AdditionsRepository, AgentRepository, FinishedTempRepository, MachineRepository,
    PersistenceError, ProjectRepository, SCRIPTS, SessionProcessRepository, SessionRepository,
    SettingsRepository, SharedConnection,
};
use kernel::{Actor, AgentId, ArchiveSetId, Timestamp};
use rusqlite::Connection;
use tempfile::TempDir;

struct Office {
    machine: Machine,
    agents: AgentRepository,
    projects: ProjectRepository,
    settings: SettingsRepository,
    sessions: SessionRepository,
    processes: SessionProcessRepository,
    additions: AdditionsRepository,
    finished_temps: FinishedTempRepository,
}

/// Opens the database file like a server start does, with every script applied
/// once.
fn open_office(database: &Path) -> Office {
    let connection = Connection::open(database).expect("open database");
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .expect("pragma");
    let is_new = connection
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'agent_agents'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .expect("count")
        == 0;
    if is_new {
        for script in SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
    }
    let connection = SharedConnection::new(connection);
    Office {
        machine: MachineRepository::new(connection.clone())
            .ensure_local("office-host")
            .expect("machine"),
        agents: AgentRepository::new(connection.clone()),
        projects: ProjectRepository::new(connection.clone()),
        settings: SettingsRepository::new(connection.clone()),
        sessions: SessionRepository::new(connection.clone()),
        processes: SessionProcessRepository::new(connection.clone()),
        additions: AdditionsRepository::new(connection.clone()),
        finished_temps: FinishedTempRepository::new(connection),
    }
}

fn database_in(folder: &TempDir) -> PathBuf {
    folder.path().join("office.db")
}

fn agent_named(office: &Office, name: &str, project_id: Option<ProjectId>) -> Agent {
    Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", name).expect("name"),
        AgentCommand::parse("claude --verbose").expect("command"),
        Some(std::env::temp_dir()),
        project_id,
        office.machine.id,
        Timestamp::from_unix_millis(1_700_000_000_000),
    )
    .expect("agent")
}

fn project_named(name: &str) -> Project {
    Project::new(
        ProjectId::generate(),
        DisplayName::parse("name", name).expect("name"),
        std::env::temp_dir(),
    )
    .expect("project")
}

#[test]
fn definitions_and_settings_survive_a_restart() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let project = project_named("Website");
    first.projects.insert(&project).expect("project");
    let agent = agent_named(&first, "Ana", Some(project.id));
    first.agents.insert(&agent).expect("agent");
    let mut settings = Settings::default();
    settings
        .set_from_text(SettingKey::QuietPeriodMs, "1234")
        .expect("setting");
    settings
        .set_from_text(SettingKey::CodeEditor, "zed")
        .expect("setting");
    first.settings.save(&settings).expect("save settings");
    let machine = first.machine.clone();
    drop(first);

    let second = open_office(&database);

    assert_eq!(second.machine, machine);
    assert_eq!(second.agents.list().expect("agents"), [agent]);
    assert_eq!(second.projects.list().expect("projects"), [project]);
    assert_eq!(second.settings.load().expect("settings"), settings);
}

#[test]
fn a_persona_survives_a_restart_and_leaves_the_definition_version() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let mut agent = agent_named(&first, "Ana", None);
    agent.persona = Persona::parse("Careful.\nAsk first.").expect("persona");
    first.agents.insert(&agent).expect("agent");
    let changed = Persona::parse("Calm.").expect("persona");
    first
        .agents
        .write_persona(agent.id, changed.as_ref())
        .expect("write");
    drop(first);

    let second = open_office(&database);
    let stored = second.agents.find(agent.id).expect("find").expect("agent");

    assert_eq!(stored.persona, changed);
    assert_eq!(stored.definition_version, agent.definition_version);
    second.agents.write_persona(agent.id, None).expect("clear");
    let cleared = second.agents.find(agent.id).expect("find").expect("agent");
    assert_eq!(cleared.persona, None);
    assert!(
        second
            .agents
            .write_persona(AgentId::generate(), None)
            .is_err(),
        "an unknown agent is refused"
    );
}

#[test]
fn the_keep_awake_switch_is_on_by_default_and_survives_a_restart() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let agent = agent_named(&first, "Ana", None);
    first.agents.insert(&agent).expect("agent");
    assert!(agent.keep_awake, "a new agent has the switch on");
    first
        .agents
        .write_keep_awake(agent.id, false)
        .expect("write");
    drop(first);

    let second = open_office(&database);
    let stored = second.agents.find(agent.id).expect("find").expect("agent");

    assert!(!stored.keep_awake);
    assert_eq!(stored.definition_version, agent.definition_version);
    second
        .agents
        .write_keep_awake(agent.id, true)
        .expect("on again");
    assert!(
        second
            .agents
            .find(agent.id)
            .expect("find")
            .expect("agent")
            .keep_awake
    );
    assert!(
        second
            .agents
            .write_keep_awake(AgentId::generate(), true)
            .is_err(),
        "an unknown agent is refused"
    );
}

#[test]
fn the_keep_awake_row_round_trips_and_goes_with_its_agent() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    assert_eq!(office.agents.keep_awake_row(agent.id).expect("read"), None);
    let row = KeepAwakeRow {
        short_runs: 2,
        last_start_at: Some(Timestamp::from_unix_millis(1_700_000_000_500)),
        gave_up: false,
        is_in_flight: true,
    };

    office
        .agents
        .save_keep_awake_row(agent.id, &row)
        .expect("save");
    assert_eq!(
        office.agents.keep_awake_row(agent.id).expect("read"),
        Some(row)
    );
    let replaced = KeepAwakeRow {
        short_runs: 3,
        last_start_at: None,
        gave_up: true,
        is_in_flight: false,
    };
    office
        .agents
        .save_keep_awake_row(agent.id, &replaced)
        .expect("replace");
    assert_eq!(
        office.agents.keep_awake_row(agent.id).expect("read"),
        Some(replaced)
    );
    assert!(
        office
            .agents
            .save_keep_awake_row(AgentId::generate(), &row)
            .is_err(),
        "a row needs its agent"
    );
    office.agents.delete(agent.id).expect("delete");
    assert_eq!(office.agents.keep_awake_row(agent.id).expect("read"), None);
}

#[test]
fn a_system_prompt_needs_expert_mode_and_survives_a_restart_and_an_archive() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let agent = agent_named(&first, "Ana", None);
    first.agents.insert(&agent).expect("agent");
    let text = SystemPrompt::parse("Be brief.\nAsk first.").expect("text");

    assert!(!agent.is_expert_mode);
    assert_eq!(
        first
            .agents
            .write_system_prompt(agent.id, Some(&text))
            .expect("write while off"),
        SystemPromptWrite::ExpertModeOff,
        "a text is refused while Expert mode is off"
    );
    first.agents.write_expert_mode(agent.id, true).expect("on");
    assert_eq!(
        first
            .agents
            .write_system_prompt(agent.id, Some(&text))
            .expect("write while on"),
        SystemPromptWrite::Written { previous: None }
    );
    first
        .agents
        .write_expert_mode(agent.id, false)
        .expect("off");
    archive_in_database(&database, agent.id, ArchiveSetId::generate());
    drop(first);

    let second = open_office(&database);
    let stored = second.agents.find(agent.id).expect("find").expect("agent");
    assert_eq!(stored.system_prompt.as_ref(), Some(&text));
    assert!(!stored.is_expert_mode);
    assert!(stored.is_archived());
    assert_eq!(stored.definition_version, agent.definition_version);
    assert_eq!(
        second
            .agents
            .write_system_prompt(agent.id, None)
            .expect("clear needs no Expert mode"),
        SystemPromptWrite::Written {
            previous: Some(text)
        }
    );
    assert_eq!(
        second
            .agents
            .write_system_prompt(agent.id, None)
            .expect("a second clear"),
        SystemPromptWrite::NothingToClear
    );
    let cleared = second.agents.find(agent.id).expect("find").expect("agent");
    assert_eq!(cleared.system_prompt, None);
}

#[test]
fn an_unknown_agent_is_not_found_by_the_system_prompt_writes() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let text = SystemPrompt::parse("Be brief.").expect("text");

    assert!(matches!(
        office
            .agents
            .write_system_prompt(AgentId::generate(), Some(&text)),
        Err(PersistenceError::NotFound { .. })
    ));
    assert!(matches!(
        office.agents.write_expert_mode(AgentId::generate(), true),
        Err(PersistenceError::NotFound { .. })
    ));
}

#[test]
fn a_definition_change_leaves_the_system_prompt_and_expert_mode() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office.agents.write_expert_mode(agent.id, true).expect("on");
    let text = SystemPrompt::parse("Be brief.").expect("text");
    office
        .agents
        .write_system_prompt(agent.id, Some(&text))
        .expect("write");
    let current = office.agents.find(agent.id).expect("find").expect("agent");
    let mut next = current.clone();
    next.name = DisplayName::parse("agent name", "Anita").expect("name");

    office
        .agents
        .update_definition(&current, &next)
        .expect("definition change");

    let stored = office.agents.find(agent.id).expect("find").expect("agent");
    assert_eq!(stored.name.as_str(), "Anita");
    assert_eq!(stored.system_prompt, Some(text));
    assert!(stored.is_expert_mode);
}

/// An import may bring folders of another system (0061): the office keeps
/// them as they are and still lists the agent and the project.
#[test]
fn a_stored_folder_of_another_system_loads() {
    let elsewhere = PathBuf::from(if cfg!(windows) { "/work" } else { "C:\\work" });
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let project = Project::stored(
        ProjectId::generate(),
        DisplayName::parse("name", "Website").expect("name"),
        elsewhere.clone(),
    );
    office.projects.insert(&project).expect("project");
    let mut agent = agent_named(&office, "Ana", Some(project.id));
    agent.working_folder = Some(elsewhere);
    office.agents.insert(&agent).expect("agent");

    assert_eq!(office.agents.list().expect("agents"), [agent]);
    assert_eq!(office.projects.list().expect("projects"), [project]);
}

#[test]
fn settings_default_until_saved() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));

    assert_eq!(
        office.settings.load().expect("settings"),
        Settings::default()
    );
}

/// A later list can lose a language; the office still starts (0099).
#[test]
fn a_stored_language_that_the_list_no_longer_has_reads_as_none() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let office = open_office(&database);
    Connection::open(&database)
        .expect("open")
        .execute_batch(
            "INSERT INTO agent_settings (key, value) \
             VALUES ('agent_language', 'xx'), ('system_language', 'tr');",
        )
        .expect("stored");

    let settings = office.settings.load().expect("settings");

    assert_eq!(settings.agent_language, "");
    assert_eq!(
        settings.language_in_use().map(AgentLanguage::tag),
        Some("tr")
    );
}

/// Two writers save one setting each, again and again and at the same time.
/// Only its own writer changes a setting, so a value that is not the last one
/// it saved was undone by the other writer.
#[test]
fn two_settings_saved_at_the_same_time_are_both_kept() {
    const SAVES: usize = 100;
    let folder = tempfile::tempdir().expect("folder");
    let store = Arc::new(open_office(&database_in(&folder)).settings);
    let handler = SetSettingHandler::new(store.clone());
    let start = Arc::new(Barrier::new(2));

    let writers = [
        (SettingKey::AgentLanguage, ["de", "fr"]),
        (SettingKey::OutputLineLimit, ["100", "200"]),
    ]
    .map(|(key, values)| {
        let (handler, store, start) = (handler.clone(), store.clone(), start.clone());
        thread::spawn(move || {
            start.wait();
            values
                .iter()
                .cycle()
                .take(SAVES)
                .filter(|value| {
                    handler.handle(key.as_str(), value).expect("saved");
                    store.load().expect("settings").value_of(key) != **value
                })
                .count()
        })
    });

    let undone = writers.map(|writer| writer.join().expect("writer"));
    assert_eq!(undone, [0, 0]);
}

#[test]
fn a_stored_focus_shortcut_that_became_reserved_falls_back_to_the_default() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    drop(open_office(&database));
    // Valid before 0007 reserved Ctrl+Shift+H for the office hold.
    Connection::open(&database)
        .expect("open database")
        .execute(
            "INSERT INTO agent_settings (key, value) VALUES ('focus_shortcut', 'Ctrl+Shift+H')",
            [],
        )
        .expect("store the old shortcut");

    let loaded = open_office(&database)
        .settings
        .load()
        .expect("settings load");

    assert_eq!(loaded.focus_shortcut, Settings::default().focus_shortcut);
}

#[test]
fn stored_shortcut_changes_this_version_cannot_read_fall_back_to_none() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    drop(open_office(&database));
    // A later version may know an action that this one does not.
    Connection::open(&database)
        .expect("open database")
        .execute(
            "INSERT INTO agent_settings (key, value) VALUES ('app_shortcuts', '{\"later\": \"F8\"}')",
            [],
        )
        .expect("store the changes");

    let loaded = open_office(&database)
        .settings
        .load()
        .expect("settings load");

    assert_eq!(loaded.app_shortcuts, "");
}

#[test]
fn stored_shortcut_changes_with_retired_agent_actions_drop_them_and_keep_others() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    drop(open_office(&database));
    Connection::open(&database)
        .expect("open database")
        .execute(
            "INSERT INTO agent_settings (key, value) VALUES ('app_shortcuts', '{\"agent_3\": \"Ctrl+Shift+F3\", \"switcher\": \"Ctrl+Shift+P\"}')",
            [],
        )
        .expect("store the changes");

    let loaded = open_office(&database)
        .settings
        .load()
        .expect("settings load");

    let map: serde_json::Value = serde_json::from_str(&loaded.app_shortcuts).unwrap();
    assert_eq!(map.get("switcher").unwrap(), "Ctrl+Shift+P");
    assert!(map.get("agent_3").is_none());
}

#[test]
fn a_stored_terminal_appearance_this_version_cannot_read_falls_back_to_the_defaults() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    drop(open_office(&database));
    // A later version may know a field that this one does not.
    Connection::open(&database)
        .expect("open database")
        .execute(
            "INSERT INTO agent_settings (key, value) VALUES ('terminal_appearance', '{\"later\": 1}')",
            [],
        )
        .expect("store the appearance");

    let loaded = open_office(&database)
        .settings
        .load()
        .expect("settings load");

    assert_eq!(loaded.terminal_appearance, "");
}

#[test]
fn a_stored_focus_shortcut_loads_kept_or_falls_back_by_the_reserved_table() {
    let jump_key_spellings = ["Ctrl+Shift+F11", "Shift+Ctrl+F11"];
    let reserved_keys = ["Ctrl+Shift+F1", "Ctrl+Shift+F10", "Ctrl+Shift+H"];
    let free_keys = ["Ctrl+Alt+F11", "Ctrl+Shift+F12"];
    let default = Settings::default().focus_shortcut;
    let cases = jump_key_spellings
        .iter()
        .chain(&free_keys)
        .map(|stored| (*stored, *stored))
        .chain(
            reserved_keys
                .iter()
                .map(|stored| (*stored, default.as_str())),
        );
    for (stored, expected) in cases {
        let folder = tempfile::tempdir().expect("folder");
        let database = database_in(&folder);
        drop(open_office(&database));
        Connection::open(&database)
            .expect("open database")
            .execute(
                "INSERT INTO agent_settings (key, value) VALUES ('focus_shortcut', ?1)",
                [stored],
            )
            .expect("store the shortcut");

        let loaded = open_office(&database)
            .settings
            .load()
            .expect("settings load");

        assert_eq!(loaded.focus_shortcut, expected, "{stored}");
    }
}

#[test]
fn only_running_agents_become_interrupted_and_none_starts() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let statuses = AgentStatus::ALL;
    let agents: Vec<Agent> = statuses
        .iter()
        .map(|status| agent_named(&office, &format!("agent {status}"), None))
        .collect();
    for (agent, status) in agents.iter().zip(statuses) {
        office.agents.insert(agent).expect("insert");
        office
            .agents
            .update_status(agent.id, status)
            .expect("status");
    }

    let changed = office.agents.mark_running_as_interrupted().expect("sweep");

    assert_eq!(changed, AgentStatus::RUNNING.len());
    for (agent, before) in agents.iter().zip(statuses) {
        let after = office
            .agents
            .find(agent.id)
            .expect("find")
            .expect("exists")
            .status;
        let expected = if before.is_running() {
            AgentStatus::Interrupted
        } else {
            before
        };
        assert_eq!(after, expected, "was {before}");
    }
    assert_eq!(
        office.agents.mark_running_as_interrupted().expect("again"),
        0
    );
}

#[test]
fn agent_and_project_names_are_unique_ignoring_case() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    office
        .agents
        .insert(&agent_named(&office, "Ünal", None))
        .expect("first");
    office
        .projects
        .insert(&project_named("Site"))
        .expect("first");

    let agent_error = office
        .agents
        .insert(&agent_named(&office, "ünal", None))
        .expect_err("duplicate");
    let project_error = office
        .projects
        .insert(&project_named("SITE"))
        .expect_err("duplicate");

    assert!(
        matches!(agent_error, PersistenceError::Duplicate { .. }),
        "{agent_error}"
    );
    assert!(
        matches!(project_error, PersistenceError::Duplicate { .. }),
        "{project_error}"
    );
}

/// Marks the agent archived as the hierarchy module writes it, through a
/// second connection to the same file.
fn archive_in_database(database: &Path, agent_id: AgentId, set_id: ArchiveSetId) {
    Connection::open(database)
        .expect("open database")
        .execute(
            "UPDATE agent_agents SET archived_at = 42, archived_by = 'user', \
             archive_set_id = ?2 WHERE id = ?1",
            rusqlite::params![agent_id.to_string(), set_id.to_string()],
        )
        .expect("archive marks");
}

#[test]
fn an_archived_agent_reads_back_with_its_mark_and_an_active_one_without() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let office = open_office(&database);
    let archived = agent_named(&office, "Ana", None);
    let active = agent_named(&office, "Bo", None);
    office.agents.insert(&archived).expect("archived agent");
    office.agents.insert(&active).expect("active agent");
    let set_id = ArchiveSetId::generate();

    archive_in_database(&database, archived.id, set_id);

    let found = office
        .agents
        .find(archived.id)
        .expect("find")
        .expect("agent");
    assert_eq!(
        found.archive,
        Some(ArchiveMark {
            at: Timestamp::from_unix_millis(42),
            by: Actor::User,
            set_id,
        })
    );
    assert!(found.is_archived());
    let listed = office.agents.list().expect("list");
    assert_eq!(listed.len(), 2, "the list keeps every row with its mark");
    assert!(
        listed
            .iter()
            .any(|agent| agent.id == active.id && !agent.is_archived())
    );
}

#[test]
fn an_archived_agent_keeps_its_name_taken() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let office = open_office(&database);
    let archived = agent_named(&office, "Ana", None);
    office.agents.insert(&archived).expect("agent");
    archive_in_database(&database, archived.id, ArchiveSetId::generate());

    let error = office
        .agents
        .insert(&agent_named(&office, "ANA", None))
        .expect_err("the name is taken");

    assert!(
        matches!(error, PersistenceError::Duplicate { .. }),
        "{error}"
    );
}

#[test]
fn deleting_a_project_in_use_is_refused_and_names_the_agents() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let project = project_named("Website");
    office.projects.insert(&project).expect("project");
    let agent = agent_named(&office, "Ana", Some(project.id));
    office.agents.insert(&agent).expect("agent");

    let error = office.projects.delete(project.id, &[]).expect_err("in use");

    assert_eq!(
        error.to_string(),
        "project Website is still used by the agents Ana"
    );
    office.agents.delete(agent.id).expect("delete agent");
    office
        .projects
        .delete(project.id, &[])
        .expect("delete project");
    assert!(office.projects.find(project.id).expect("find").is_none());
}

#[test]
fn the_first_start_creates_the_one_machine_and_later_starts_reuse_it() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database).machine;

    let second = open_office(&database).machine;

    assert_eq!(first, second);
    assert_eq!(first.name, "office-host");
}

fn additions_of(flag: &str, prompt: &str) -> OfficeAdditions {
    OfficeAdditions::new(
        vec![flag.to_owned()],
        vec![EnvEntry::parse("KEY", Some("value")).expect("entry")],
        Some(prompt.to_owned()),
    )
    .expect("additions")
}

fn session_of(agent: &Agent, millis: i64, additions: OfficeAdditions) -> Session {
    Session::begin(
        SessionId::generate(),
        agent.id,
        Some("cli-1".to_owned()),
        None,
        additions,
        Timestamp::from_unix_millis(millis),
    )
}

#[test]
fn an_agents_additions_are_replaced_and_survive_a_reopen() {
    let folder = TempDir::new().expect("folder");
    let first = open_office(&database_in(&folder));
    let agent = agent_named(&first, "Ana", None);
    first.agents.insert(&agent).expect("agent");
    let record = |flag, millis| AdditionsRecord {
        additions: additions_of(flag, "hello"),
        updated_at: Timestamp::from_unix_millis(millis),
    };
    assert_eq!(first.additions.load(agent.id).expect("load"), None);

    first
        .additions
        .save(agent.id, &record("--one", 1))
        .expect("save");
    first
        .additions
        .save(agent.id, &record("--two", 2))
        .expect("replace");
    drop(first);

    let reopened = open_office(&database_in(&folder));
    assert_eq!(
        reopened.additions.load(agent.id).expect("load"),
        Some(record("--two", 2))
    );
}

#[test]
fn sessions_keep_their_additions_snapshot_and_list_newest_first() {
    let folder = TempDir::new().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let older = session_of(&agent, 10, additions_of("--old", "p1"));
    let newer = session_of(&agent, 20, additions_of("--new", "p2"));
    office.sessions.insert(&older).expect("older");
    office.sessions.insert(&newer).expect("newer");

    let listed = office.sessions.list_for_agent(agent.id).expect("list");

    assert_eq!(listed, [newer.clone(), older.clone()]);
    assert_eq!(listed[1].additions_snapshot.flags(), ["--old"]);
    assert_eq!(
        office.sessions.latest_for_agent(agent.id).expect("latest"),
        Some(newer)
    );
    assert_eq!(office.sessions.find(older.id).expect("find"), Some(older));
}

#[test]
fn the_first_session_of_a_chain_of_continues_is_found_in_one_query_and_an_unknown_one_is_not_found()
{
    let folder = TempDir::new().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let first = session_of(&agent, 10, OfficeAdditions::default());
    let mut second = session_of(&agent, 20, OfficeAdditions::default());
    second.continued_from = Some(first.id);
    let mut third = session_of(&agent, 30, OfficeAdditions::default());
    third.continued_from = Some(second.id);
    for session in [&first, &second, &third] {
        office.sessions.insert(session).expect("session");
    }

    assert_eq!(office.sessions.root_of(third.id).expect("root"), first.id);
    assert_eq!(office.sessions.root_of(first.id).expect("root"), first.id);
    assert!(matches!(
        office.sessions.root_of(SessionId::generate()),
        Err(PersistenceError::NotFound { .. })
    ));
}

#[test]
fn ending_the_running_session_happens_once_and_keeps_the_first_result() {
    let folder = TempDir::new().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let session = session_of(&agent, 10, OfficeAdditions::default());
    office.sessions.insert(&session).expect("session");
    let at = Timestamp::from_unix_millis(50);

    let first = office
        .sessions
        .end_running(agent.id, &ExitResult::Code(2), at)
        .expect("end");
    let second = office
        .sessions
        .end_running(agent.id, &ExitResult::Signal, at)
        .expect("again");

    assert!(first);
    assert!(!second);
    let stored = office
        .sessions
        .find(session.id)
        .expect("find")
        .expect("stored");
    assert_eq!(stored.exit_result, Some(ExitResult::Code(2)));
    assert_eq!(stored.ended_at, Some(at));
}

#[test]
fn a_cli_session_id_is_set_later_and_an_unknown_session_is_not_found() {
    let folder = TempDir::new().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let mut session = session_of(&agent, 10, OfficeAdditions::default());
    session.cli_session_id = None;
    office.sessions.insert(&session).expect("session");

    office
        .sessions
        .set_cli_session_id(session.id, "found")
        .expect("set");

    let stored = office
        .sessions
        .find(session.id)
        .expect("find")
        .expect("stored");
    assert_eq!(stored.cli_session_id.as_deref(), Some("found"));
    assert!(matches!(
        office
            .sessions
            .set_cli_session_id(SessionId::generate(), "x"),
        Err(PersistenceError::NotFound { .. })
    ));
}

#[test]
fn sessions_still_open_at_the_next_start_become_lost() {
    let folder = TempDir::new().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let session = session_of(&agent, 10, OfficeAdditions::default());
    office.sessions.insert(&session).expect("session");

    let changed = office
        .sessions
        .mark_running_as_interrupted(Timestamp::from_unix_millis(99))
        .expect("interrupt");

    assert_eq!(changed, 1);
    let stored = office
        .sessions
        .find(session.id)
        .expect("find")
        .expect("stored");
    assert_eq!(stored.exit_result, Some(ExitResult::Lost));
}

#[test]
fn a_clean_stop_ends_the_session_as_interrupted_and_leaves_nothing_for_the_next_start() {
    let folder = TempDir::new().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let session = session_of(&agent, 10, OfficeAdditions::default());
    office.sessions.insert(&session).expect("session");
    office
        .sessions
        .end_running(
            agent.id,
            &ExitResult::Interrupted,
            Timestamp::from_unix_millis(50),
        )
        .expect("clean stop");

    let changed = office
        .sessions
        .mark_running_as_interrupted(Timestamp::from_unix_millis(99))
        .expect("start-up mark");

    assert_eq!(changed, 0);
    let stored = office
        .sessions
        .find(session.id)
        .expect("find")
        .expect("stored");
    assert_eq!(stored.exit_result, Some(ExitResult::Interrupted));
}

#[test]
fn deleting_an_agent_deletes_its_additions_and_sessions() {
    let folder = TempDir::new().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let session = session_of(&agent, 10, OfficeAdditions::default());
    office.sessions.insert(&session).expect("session");
    office
        .additions
        .save(
            agent.id,
            &AdditionsRecord {
                additions: additions_of("--x", "p"),
                updated_at: Timestamp::from_unix_millis(1),
            },
        )
        .expect("additions");

    office.agents.delete(agent.id).expect("delete");

    assert_eq!(office.sessions.find(session.id).expect("find"), None);
    assert_eq!(office.additions.load(agent.id).expect("load"), None);
}

#[test]
fn a_task_text_survives_a_reopen_and_a_clear_removes_it() {
    let folder = TempDir::new().expect("folder");
    let first = open_office(&database_in(&folder));
    let agent = agent_named(&first, "Ana", None);
    first.agents.insert(&agent).expect("agent");
    let control_text = "Fix \u{1b}[31mit\nthen report";
    let task = TaskText::from_input(
        control_text,
        Timestamp::from_unix_millis(42),
        TaskSource::Directive,
    )
    .expect("valid")
    .expect("some");
    first
        .agents
        .update_task(agent.id, Some(&task))
        .expect("set");
    drop(first);

    let reopened = open_office(&database_in(&folder));
    let stored = reopened
        .agents
        .find(agent.id)
        .expect("find")
        .expect("agent");
    assert_eq!(stored.task, Some(task));
    reopened.agents.update_task(agent.id, None).expect("clear");
    let cleared = reopened
        .agents
        .find(agent.id)
        .expect("find")
        .expect("agent");
    assert_eq!(cleared.task, None);
}

#[test]
fn a_task_text_of_an_unknown_agent_is_not_found() {
    let folder = TempDir::new().expect("folder");
    let office = open_office(&database_in(&folder));

    let error = office
        .agents
        .update_task(AgentId::generate(), None)
        .expect_err("unknown");

    assert!(
        matches!(error, PersistenceError::NotFound { .. }),
        "{error}"
    );
}

#[test]
fn a_stored_task_the_domain_rejects_reads_as_no_task_and_keeps_the_agent_readable() {
    let folder = TempDir::new().expect("folder");
    let database = database_in(&folder);
    let office = open_office(&database);
    let broken = agent_named(&office, "Ana", None);
    let healthy = agent_named(&office, "Bo", None);
    office.agents.insert(&broken).expect("agent");
    office.agents.insert(&healthy).expect("agent");
    Connection::open(&database)
        .expect("open database")
        .execute(
            "UPDATE agent_agents SET task_text = 'x', task_set_at = 1, \
             task_source = 'from a later version' WHERE id = ?1",
            [broken.id.to_string()],
        )
        .expect("hand edit");

    let listed = office.agents.list().expect("the list is still readable");

    assert_eq!(listed.len(), 2);
    assert!(listed.iter().all(|agent| agent.task.is_none()));
}

#[test]
fn a_worktree_survives_a_reopen() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let mut agent = agent_named(&first, "Ana", None);
    agent.worktree = Some(agent_domain::value_objects::AgentWorktree {
        repository: PathBuf::from("/work/repo"),
        base: "main".to_owned(),
        branch: "office-harness/ana".to_owned(),
        folder: PathBuf::from("/data/worktrees/repo-1234abcd/0a1b2c3d"),
    });
    first.agents.insert(&agent).expect("agent");
    let plain = agent_named(&first, "Ben", None);
    first.agents.insert(&plain).expect("agent");
    drop(first);

    let second = open_office(&database);

    assert_eq!(second.agents.list().expect("agents"), [agent, plain]);
}

fn temp_mark(creator: Actor) -> TempMark {
    TempMark {
        objective: Objective::new("fix the failing build").expect("objective"),
        creator,
        creator_label: None,
        creator_maker: None,
    }
}

#[test]
fn a_temp_mark_survives_a_reopen_for_each_kind_of_creator() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let mut by_user = agent_named(&first, "Ana", None);
    by_user.temp = Some(temp_mark(Actor::User));
    let mut by_agent = agent_named(&first, "Ben", None);
    by_agent.temp = Some(temp_mark(Actor::Agent(AgentId::generate())));
    let plain = agent_named(&first, "Cem", None);
    for agent in [&by_user, &by_agent, &plain] {
        first.agents.insert(agent).expect("agent");
    }
    drop(first);

    let second = open_office(&database);

    assert_eq!(
        second.agents.list().expect("agents"),
        [by_user, by_agent, plain]
    );
}

#[test]
fn a_temp_objective_replaced_survives_a_reopen_and_a_plain_agent_is_not_found() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let mut temp = agent_named(&first, "Ana", None);
    temp.temp = Some(temp_mark(Actor::User));
    let plain = agent_named(&first, "Ben", None);
    first.agents.insert(&temp).expect("agent");
    first.agents.insert(&plain).expect("agent");
    let newer = Objective::new("fix the flaky test instead").expect("objective");

    first
        .agents
        .update_temp_objective(temp.id, &newer)
        .expect("replace");
    let refused = first.agents.update_temp_objective(plain.id, &newer);
    let unknown = first
        .agents
        .update_temp_objective(AgentId::generate(), &newer);
    drop(first);

    let second = open_office(&database);
    let stored = second.agents.find(temp.id).expect("find").expect("agent");
    assert_eq!(stored.temp.expect("temp").objective, newer);
    assert!(matches!(refused, Err(PersistenceError::NotFound { .. })));
    assert!(matches!(unknown, Err(PersistenceError::NotFound { .. })));
    let untouched = second.agents.find(plain.id).expect("find").expect("agent");
    assert_eq!(untouched.temp, None);
}

#[test]
fn a_schedule_label_survives_a_reopen_on_the_temp_mark() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let mut agent = agent_named(&first, "Nightly 1", None);
    let mut mark = temp_mark(Actor::Schedule(kernel::ScheduleId::from_u128(9)));
    mark.creator_label = Some("Nightly".to_owned());
    mark.creator_maker = Some("Lead".to_owned());
    agent.temp = Some(mark);
    first.agents.insert(&agent).expect("agent");
    drop(first);

    let second = open_office(&database);

    assert_eq!(second.agents.list().expect("agents"), [agent]);
}

#[test]
fn rows_from_before_the_label_column_read_with_no_label() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let connection = Connection::open(&database).expect("open");
    for script in &SCRIPTS[..10] {
        connection.execute_batch(script).expect("migrate");
    }
    connection
        .execute(
            "INSERT INTO agent_finished_temps (id, agent_id, name, objective, creator, \
             started_at, ended_at, reason) \
             VALUES (?1, ?2, 'Old', 'job', 'user', 1, 2, 'done')",
            [
                FinishedTempId::generate().to_string(),
                AgentId::generate().to_string(),
            ],
        )
        .expect("old entry");
    connection
        .execute_batch(SCRIPTS[10])
        .expect("label migration");
    connection
        .execute_batch(SCRIPTS[11])
        .expect("maker migration");
    drop(connection);

    let office = open_office(&database);

    let entries = office.finished_temps.list().expect("list");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "Old");
    assert_eq!(entries[0].creator_label, None);
    assert_eq!(entries[0].creator_maker, None);
}

#[test]
fn a_row_with_only_one_temp_column_reads_as_no_temp() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let agent = agent_named(&first, "Ana", None);
    first.agents.insert(&agent).expect("agent");
    drop(first);
    Connection::open(&database)
        .expect("open")
        .execute("UPDATE agent_agents SET temp_objective = 'half'", [])
        .expect("update");

    let second = open_office(&database);

    assert_eq!(second.agents.list().expect("agents"), [agent]);
}

fn finished_temp(name: &str, ended_at: i64) -> FinishedTemp {
    FinishedTemp {
        id: FinishedTempId::generate(),
        agent_id: AgentId::generate(),
        name: name.to_owned(),
        objective: "fix the failing build".to_owned(),
        creator: Actor::User,
        creator_label: None,
        creator_maker: None,
        parent_name: None,
        started_at: Timestamp::from_unix_millis(1),
        ended_at: Timestamp::from_unix_millis(ended_at),
        reason: "the temp was quiet for 30 minutes".to_owned(),
        report: None,
        kept_folder: None,
        kept_branch: None,
        removal_failure: None,
    }
}

#[test]
fn finished_temps_list_newest_first_and_survive_a_reopen() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let oldest = finished_temp("Old", 10);
    let mut newest = finished_temp("New", 30);
    newest.creator = Actor::Agent(AgentId::generate());
    let mut scheduled = finished_temp("Sched", 40);
    scheduled.creator = Actor::Schedule(kernel::ScheduleId::from_u128(9));
    scheduled.creator_label = Some("Nightly".to_owned());
    scheduled.creator_maker = Some("Lead".to_owned());
    newest.parent_name = Some("Lead".to_owned());
    newest.report = Some(FinishedReport {
        kind: "done".to_owned(),
        text: "all green".to_owned(),
    });
    newest.kept_folder = Some(PathBuf::from("/data/worktrees/repo/0a1b"));
    newest.kept_branch = Some("office-harness/new".to_owned());
    newest.removal_failure = Some("git refused".to_owned());
    let middle = finished_temp("Mid", 20);
    for entry in [&oldest, &newest, &middle, &scheduled] {
        first.finished_temps.insert(entry).expect("insert");
    }
    drop(first);

    let second = open_office(&database);

    assert_eq!(
        second.finished_temps.list().expect("list"),
        [scheduled, newest, middle, oldest]
    );
}

fn process_of(pid: u32, started_at: u64, command: &str) -> SessionProcess {
    SessionProcess {
        pid,
        started_at,
        command_hash: [u8::try_from(pid).expect("small pid"); 32],
        command_display: command.to_owned(),
        boot: "boot-1".to_owned(),
    }
}

/// An office with one agent whose session runs.
fn office_with_running_session(folder: &TempDir) -> (Office, Agent, Session) {
    let office = open_office(&database_in(folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let session = session_of(&agent, 10, OfficeAdditions::default());
    office.sessions.insert(&session).expect("session");
    (office, agent, session)
}

#[test]
fn a_process_is_stored_open_and_a_second_row_for_the_same_run_is_not_stored() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    let process = process_of(7, 100, "claude");

    let first = office
        .processes
        .insert_open(session.id, ProcessKind::Cli, &process)
        .expect("insert");
    let second = office
        .processes
        .insert_open(session.id, ProcessKind::Helper, &process)
        .expect("same key");

    assert!(first);
    assert!(!second);
    let rows = office.processes.open_for_session(session.id).expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, ProcessKind::Cli);
    assert_eq!(rows[0].process, process);
}

#[test]
fn a_session_that_ended_takes_no_new_row() {
    let folder = TempDir::new().expect("folder");
    let (office, agent, session) = office_with_running_session(&folder);
    office
        .sessions
        .end_running(
            agent.id,
            &ExitResult::Signal,
            Timestamp::from_unix_millis(20),
        )
        .expect("end");

    let stored = office
        .processes
        .insert_open(session.id, ProcessKind::Helper, &process_of(7, 100, "node"))
        .expect("insert");

    assert!(!stored);
}

#[test]
fn a_replaced_command_line_updates_the_row_in_place_and_keeps_it_open() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    office
        .processes
        .insert_open(
            session.id,
            ProcessKind::Helper,
            &process_of(7, 100, "sh -c"),
        )
        .expect("insert");
    let row = office.processes.open_for_session(session.id).expect("rows")[0].clone();

    let exec = process_of(7, 100, "node server.js");
    office
        .processes
        .update_command(row.id, &exec)
        .expect("update");

    let rows = office.processes.open_for_session(session.id).expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, row.id);
    assert_eq!(rows[0].process.command_display, "node server.js");
    assert_eq!(rows[0].process.command_hash, exec.command_hash);
}

#[test]
fn replacing_points_a_cli_row_at_another_process_and_never_a_helper_row() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    for (pid, kind) in [(7, ProcessKind::Cli), (8, ProcessKind::Helper)] {
        office
            .processes
            .insert_open(session.id, kind, &process_of(pid, 100, "shim"))
            .expect("insert");
    }
    let rows = office.processes.open_for_session(session.id).expect("rows");
    let program = process_of(9, 200, "claude");

    for row in &rows {
        office
            .processes
            .replace_cli(row.id, &program)
            .expect("replace");
    }

    let rows = office.processes.open_for_session(session.id).expect("rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].kind, ProcessKind::Cli);
    assert_eq!(rows[0].process, program);
    assert_eq!(rows[1].kind, ProcessKind::Helper);
    assert_eq!(rows[1].process.pid, 8);
}

#[test]
fn dropping_removes_a_helper_row_and_never_a_cli_row() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    for (pid, kind) in [(7, ProcessKind::Cli), (8, ProcessKind::Helper)] {
        office
            .processes
            .insert_open(session.id, kind, &process_of(pid, 100, "x"))
            .expect("insert");
    }

    for row in office.processes.open_for_session(session.id).expect("rows") {
        office.processes.drop_helper(row.id).expect("drop");
    }

    let rows = office.processes.open_for_session(session.id).expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, ProcessKind::Cli);
}

#[test]
fn ending_one_row_leaves_the_others_open() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    for pid in [7, 8] {
        office
            .processes
            .insert_open(session.id, ProcessKind::Helper, &process_of(pid, 100, "x"))
            .expect("insert");
    }
    let first = office.processes.open_for_session(session.id).expect("rows")[0].id;

    office
        .processes
        .end_one(first, SweepOutcome::Left)
        .expect("end one");

    let rows = office.processes.open_for_session(session.id).expect("rows");
    assert_eq!(rows.len(), 1);
    assert_ne!(rows[0].id, first);
}

#[test]
fn a_dismiss_removes_one_entry_and_nothing_else() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let kept = finished_temp("Kept", 10);
    let dismissed = finished_temp("Gone", 20);
    office.finished_temps.insert(&kept).expect("insert");
    office.finished_temps.insert(&dismissed).expect("insert");

    assert!(
        office
            .finished_temps
            .dismiss(dismissed.id)
            .expect("dismiss")
    );
    assert!(!office.finished_temps.dismiss(dismissed.id).expect("again"));

    assert_eq!(office.finished_temps.list().expect("list"), [kept]);
}

fn stored_rows_of(folder: &TempDir, session_id: SessionId) -> i64 {
    Connection::open(database_in(folder))
        .expect("open database")
        .query_row(
            "SELECT count(*) FROM agent_session_processes WHERE session_id = ?1",
            [session_id.to_string()],
            |row| row.get(0),
        )
        .expect("count")
}

#[test]
fn every_normal_end_of_a_running_session_deletes_its_rows_in_the_same_step() {
    let normal_ends = [
        ExitResult::Signal,
        ExitResult::Code(1),
        ExitResult::SpawnError("no such file".to_owned()),
        ExitResult::NotSignedIn("sign in".to_owned()),
        ExitResult::Interrupted,
    ];
    for result in normal_ends {
        let folder = TempDir::new().expect("folder");
        let (office, agent, session) = office_with_running_session(&folder);
        for (pid, kind) in [(7, ProcessKind::Cli), (8, ProcessKind::Helper)] {
            office
                .processes
                .insert_open(session.id, kind, &process_of(pid, 100, "x"))
                .expect("insert");
        }

        office
            .sessions
            .end_running(agent.id, &result, Timestamp::from_unix_millis(20))
            .expect("end");

        assert_eq!(stored_rows_of(&folder, session.id), 0, "{result}");
        assert_eq!(
            office.processes.open_for_lost_sessions().expect("lost"),
            Vec::new()
        );
    }
}

#[test]
fn a_session_end_deletes_the_rows_of_its_own_session_only() {
    let folder = TempDir::new().expect("folder");
    let (office, agent, session) = office_with_running_session(&folder);
    let other_agent = agent_named(&office, "Ben", None);
    office.agents.insert(&other_agent).expect("agent");
    let other = session_of(&other_agent, 11, OfficeAdditions::default());
    office.sessions.insert(&other).expect("session");
    for id in [session.id, other.id] {
        office
            .processes
            .insert_open(id, ProcessKind::Cli, &process_of(7, 100, "x"))
            .expect("insert");
    }

    office
        .sessions
        .end_running(
            agent.id,
            &ExitResult::Signal,
            Timestamp::from_unix_millis(20),
        )
        .expect("end");

    assert_eq!(stored_rows_of(&folder, session.id), 0);
    assert_eq!(stored_rows_of(&folder, other.id), 1);
}

#[test]
fn a_new_session_deletes_the_ended_rows_of_earlier_lost_sessions_and_keeps_open_ones() {
    let folder = TempDir::new().expect("folder");
    let (office, agent, lost) = office_with_running_session(&folder);
    for pid in [7, 8] {
        office
            .processes
            .insert_open(lost.id, ProcessKind::Helper, &process_of(pid, 100, "x"))
            .expect("insert");
    }
    let swept = office.processes.open_for_session(lost.id).expect("rows")[0].id;
    office
        .processes
        .end_one(swept, SweepOutcome::Ended)
        .expect("end one");
    office
        .sessions
        .mark_running_as_interrupted(Timestamp::from_unix_millis(20))
        .expect("lose");

    office
        .sessions
        .insert(&session_of(&agent, 30, OfficeAdditions::default()))
        .expect("new session");

    let kept = office.processes.open_for_lost_sessions().expect("lost");
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].process.pid, 8);
    assert_eq!(stored_rows_of(&folder, lost.id), 1);
}

#[test]
fn a_new_session_leaves_the_ended_rows_of_another_agents_lost_session() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, lost) = office_with_running_session(&folder);
    office
        .processes
        .insert_open(lost.id, ProcessKind::Cli, &process_of(7, 100, "x"))
        .expect("insert");
    let row = office.processes.open_for_session(lost.id).expect("rows")[0].id;
    office
        .processes
        .end_one(row, SweepOutcome::Ended)
        .expect("end one");
    office
        .sessions
        .mark_running_as_interrupted(Timestamp::from_unix_millis(20))
        .expect("lose");
    let other_agent = agent_named(&office, "Ben", None);
    office.agents.insert(&other_agent).expect("agent");

    office
        .sessions
        .insert(&session_of(&other_agent, 30, OfficeAdditions::default()))
        .expect("new session");

    assert_eq!(stored_rows_of(&folder, lost.id), 1);
}

#[test]
fn open_rows_of_lost_sessions_are_listed_and_no_others() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, lost) = office_with_running_session(&folder);
    let other_agent = agent_named(&office, "Ben", None);
    office.agents.insert(&other_agent).expect("agent");
    let still_running = session_of(&other_agent, 11, OfficeAdditions::default());
    office.sessions.insert(&still_running).expect("session");
    for id in [lost.id, still_running.id] {
        office
            .processes
            .insert_open(id, ProcessKind::Cli, &process_of(7, 100, "x"))
            .expect("insert");
    }
    office
        .processes
        .insert_open(lost.id, ProcessKind::Helper, &process_of(8, 100, "y"))
        .expect("insert");
    let helper = office.processes.open_for_session(lost.id).expect("rows")[1].id;
    office
        .processes
        .end_one(helper, SweepOutcome::Left)
        .expect("end one");
    // Only the first session is marked lost by the next start.
    Connection::open(database_in(&folder))
        .expect("open database")
        .execute(
            "UPDATE agent_sessions SET ended_at = 30, exit_result = 'lost' WHERE id = ?1",
            [lost.id.to_string()],
        )
        .expect("lose the session");

    let rows = office.processes.open_for_lost_sessions().expect("lost");

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].session_id, lost.id);
    assert_eq!(rows[0].process.pid, 7);
}

#[test]
fn a_command_display_over_the_cap_is_refused_by_the_table() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    let within = "x".repeat(1_000);
    let beyond = "x".repeat(1_001);

    let stored = office
        .processes
        .insert_open(session.id, ProcessKind::Cli, &process_of(7, 100, &within))
        .expect("at the cap");
    let refused =
        office
            .processes
            .insert_open(session.id, ProcessKind::Cli, &process_of(8, 100, &beyond));

    assert!(stored);
    assert!(matches!(refused, Err(PersistenceError::Storage(_))));
}

#[test]
fn a_windows_file_time_round_trips_through_the_database_integer() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    let file_time = 133_500_000_123_456_789_u64;

    office
        .processes
        .insert_open(session.id, ProcessKind::Cli, &process_of(7, file_time, "x"))
        .expect("insert");

    let rows = office.processes.open_for_session(session.id).expect("rows");
    assert_eq!(rows[0].process.started_at, file_time);
}

#[test]
fn a_start_time_beyond_the_database_integer_is_an_error_not_a_wrapped_value() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);

    let stored =
        office
            .processes
            .insert_open(session.id, ProcessKind::Cli, &process_of(7, u64::MAX, "x"));

    assert!(matches!(stored, Err(PersistenceError::Storage(_))));
}

#[test]
fn the_helper_limit_mark_is_kept_on_the_session() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);

    office
        .processes
        .mark_helper_limit(session.id)
        .expect("mark");

    let marked: i64 = Connection::open(database_in(&folder))
        .expect("open database")
        .query_row(
            "SELECT helpers_capped FROM agent_sessions WHERE id = ?1",
            [session.id.to_string()],
            |row| row.get(0),
        )
        .expect("column");
    assert_eq!(marked, 1);
}

#[test]
fn the_sweep_summary_counts_each_outcome_and_the_rows_left_open() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    let outcomes = [
        SweepOutcome::Ended,
        SweepOutcome::Ended,
        SweepOutcome::CouldNotEnd,
        SweepOutcome::NotReadable,
        SweepOutcome::BootTimeChanged,
        SweepOutcome::Left,
    ];
    for pid in 1..=7 {
        office
            .processes
            .insert_open(session.id, ProcessKind::Helper, &process_of(pid, 100, "x"))
            .expect("insert");
    }
    let rows = office.processes.open_for_session(session.id).expect("rows");
    for (row, outcome) in rows.iter().zip(outcomes) {
        office.processes.end_one(row.id, outcome).expect("end one");
    }
    office
        .processes
        .mark_helper_limit(session.id)
        .expect("mark");

    let summary = office.processes.sweep_summary(session.id).expect("summary");

    assert_eq!(
        summary,
        SweepSummary {
            ended: 2,
            could_not_end: 1,
            not_readable: 1,
            boot_time_changed: 1,
            still_open: 1,
            cli_rows: 0,
            helpers_capped: true,
        }
    );
}

#[test]
fn the_sweep_summary_counts_the_cli_row_and_not_the_helpers() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);
    office
        .processes
        .insert_open(session.id, ProcessKind::Helper, &process_of(8, 100, "x"))
        .expect("helper");
    let helpers_only = office.processes.sweep_summary(session.id).expect("summary");

    office
        .processes
        .insert_open(session.id, ProcessKind::Cli, &process_of(7, 100, "y"))
        .expect("cli");
    let with_cli = office.processes.sweep_summary(session.id).expect("summary");

    assert_eq!((helpers_only.cli_rows, with_cli.cli_rows), (0, 1));
}

#[test]
fn the_sweep_summary_of_a_session_without_rows_is_empty() {
    let folder = TempDir::new().expect("folder");
    let (office, _agent, session) = office_with_running_session(&folder);

    let summary = office.processes.sweep_summary(session.id).expect("summary");

    assert_eq!(summary, SweepSummary::default());
}

#[test]
fn a_project_rename_keeps_its_own_name_in_another_case_and_refuses_a_taken_one() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let docs = project_named("Docs");
    office.projects.insert(&docs).expect("project");
    office
        .projects
        .insert(&project_named("Site"))
        .expect("project");
    let name = |text: &str| DisplayName::parse("project name", text).expect("name");

    office
        .projects
        .rename(docs.id, &name("DOCS"))
        .expect("own name in another case");
    let taken = office
        .projects
        .rename(docs.id, &name("site"))
        .expect_err("taken");
    let gone = office
        .projects
        .rename(ProjectId::generate(), &name("Gone"))
        .expect_err("gone");

    assert!(
        matches!(taken, PersistenceError::Duplicate { .. }),
        "{taken}"
    );
    assert!(matches!(gone, PersistenceError::NotFound { .. }), "{gone}");
    let stored = office.projects.find(docs.id).expect("find").expect("docs");
    assert_eq!(stored.name.as_str(), "DOCS");
}

fn renamed(agent: &Agent, name: &str) -> Agent {
    let mut next = agent.clone();
    next.name = DisplayName::parse("name", name).expect("name");
    next
}

fn with_command(agent: &Agent, command: &str) -> Agent {
    let mut next = agent.clone();
    next.command = AgentCommand::parse(command).expect("command");
    next
}

fn stored(office: &Office, agent: &Agent) -> Agent {
    office
        .agents
        .find(agent.id)
        .expect("find")
        .expect("stored agent")
}

#[test]
fn a_definition_change_is_kept_and_the_version_rises() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");

    let outcome = office
        .agents
        .update_definition(&agent, &with_command(&agent, "codex"))
        .expect("update");

    let DefinitionOutcome::Kept(kept) = outcome else {
        panic!("expected a kept change, got {outcome:?}");
    };
    assert_eq!(kept.command.as_str(), "codex");
    assert_eq!(kept.definition_version, agent.definition_version + 1);
    assert_eq!(stored(&office, &agent), *kept);
}

#[test]
fn a_save_with_a_stale_version_changes_nothing() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office
        .agents
        .update_definition(&agent, &with_command(&agent, "codex"))
        .expect("first");

    let outcome = office
        .agents
        .update_definition(&agent, &with_command(&agent, "gemini"))
        .expect("second");

    assert_eq!(outcome, DefinitionOutcome::VersionMoved);
    assert_eq!(stored(&office, &agent).command.as_str(), "codex");
}

#[test]
fn a_locked_status_refuses_command_folder_and_project_and_keeps_the_row() {
    for status in AgentStatus::ALL
        .into_iter()
        .filter(|status| status.locks_definition())
    {
        let folder = tempfile::tempdir().expect("folder");
        let office = open_office(&database_in(&folder));
        let project = project_named("Site");
        office.projects.insert(&project).expect("project");
        let agent = agent_named(&office, "Ana", None);
        office.agents.insert(&agent).expect("agent");
        office
            .agents
            .update_status(agent.id, status)
            .expect("status");
        let mut moved = with_command(&agent, "codex");
        moved.working_folder = Some(folder.path().to_path_buf());
        moved.project_id = Some(project.id);

        let outcome = office
            .agents
            .update_definition(&agent, &moved)
            .expect("update");

        assert_eq!(
            outcome,
            DefinitionOutcome::Locked(vec![
                DefinitionField::Command,
                DefinitionField::WorkingFolder,
                DefinitionField::Project,
            ]),
            "{status}"
        );
        let after = stored(&office, &agent);
        assert_eq!(after.command, agent.command, "{status}");
        assert_eq!(
            after.definition_version, agent.definition_version,
            "{status}"
        );
    }
}

#[test]
fn a_rename_is_kept_in_a_locked_status() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office
        .agents
        .update_status(agent.id, AgentStatus::Working)
        .expect("status");

    let outcome = office
        .agents
        .update_definition(&agent, &renamed(&agent, "Grace"))
        .expect("update");

    assert!(matches!(outcome, DefinitionOutcome::Kept(_)), "{outcome:?}");
    let after = stored(&office, &agent);
    assert_eq!(after.name.as_str(), "Grace");
    assert_eq!(after.status, AgentStatus::Working);
}

#[test]
fn an_unlocked_status_takes_command_folder_and_project() {
    for status in [
        AgentStatus::Stopped,
        AgentStatus::Exited,
        AgentStatus::Failed,
        AgentStatus::Interrupted,
    ] {
        let folder = tempfile::tempdir().expect("folder");
        let office = open_office(&database_in(&folder));
        let project = project_named("Site");
        office.projects.insert(&project).expect("project");
        let agent = agent_named(&office, "Ana", None);
        office.agents.insert(&agent).expect("agent");
        office
            .agents
            .update_status(agent.id, status)
            .expect("status");
        let mut moved = with_command(&agent, "codex");
        moved.working_folder = None;
        moved.project_id = Some(project.id);

        let outcome = office
            .agents
            .update_definition(&agent, &moved)
            .expect("update");

        assert!(matches!(outcome, DefinitionOutcome::Kept(_)), "{status}");
        let after = stored(&office, &agent);
        assert_eq!(after.working_folder, None, "{status}");
        assert_eq!(after.project_id, Some(project.id), "{status}");
    }
}

#[test]
fn a_definition_of_a_missing_agent_is_not_found() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);

    let outcome = office
        .agents
        .update_definition(&agent, &renamed(&agent, "Grace"))
        .expect("update");

    assert_eq!(outcome, DefinitionOutcome::NotFound);
}

#[test]
fn a_name_that_another_agent_has_in_any_case_is_taken_and_changes_nothing() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office
        .agents
        .insert(&agent_named(&office, "Grace", None))
        .expect("other");

    let outcome = office
        .agents
        .update_definition(&agent, &renamed(&agent, "GRACE"))
        .expect("update");

    assert_eq!(outcome, DefinitionOutcome::Taken);
    assert_eq!(stored(&office, &agent), agent);
}

#[test]
fn a_case_only_rename_of_the_same_agent_is_kept() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");

    let outcome = office
        .agents
        .update_definition(&agent, &renamed(&agent, "ANA"))
        .expect("update");

    assert!(matches!(outcome, DefinitionOutcome::Kept(_)), "{outcome:?}");
    assert_eq!(stored(&office, &agent).name.as_str(), "ANA");
}

fn session_without_origin(office: &Office, agent: &Agent, millis: i64) -> Session {
    let session = session_of(agent, millis, OfficeAdditions::default());
    office.sessions.insert(&session).expect("session");
    session
}

#[test]
fn a_change_of_command_fills_the_sessions_without_origin_with_the_old_definition() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let old = session_without_origin(&office, &agent, 10);
    let marked = session_of(&agent, 20, OfficeAdditions::default())
        .with_origin(Some("gemini".to_owned()), Some(PathBuf::from("/kept")));
    office.sessions.insert(&marked).expect("marked");

    office
        .agents
        .update_definition(&agent, &with_command(&agent, "codex"))
        .expect("update");

    let filled = office.sessions.find(old.id).expect("find").expect("old");
    assert_eq!(filled.program.as_deref(), Some("claude"));
    assert_eq!(filled.folder, agent.working_folder);
    assert_eq!(
        office.sessions.find(marked.id).expect("find"),
        Some(marked),
        "a session that has an origin keeps it"
    );
}

#[test]
fn the_fill_uses_the_project_folder_of_an_agent_without_a_working_folder() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let mut agent = agent_named(&office, "Ana", Some(project.id));
    agent.working_folder = None;
    office.agents.insert(&agent).expect("agent");
    let old = session_without_origin(&office, &agent, 10);

    office
        .agents
        .update_definition(&agent, &with_command(&agent, "codex"))
        .expect("update");

    let filled = office.sessions.find(old.id).expect("find").expect("old");
    assert_eq!(filled.folder, Some(project.folder));
}

#[test]
fn a_new_project_folder_first_fills_the_sessions_that_started_in_the_old_one() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let mut folder_agent = agent_named(&office, "Ana", Some(project.id));
    folder_agent.working_folder = None;
    office.agents.insert(&folder_agent).expect("agent");
    let own_folder_agent = agent_named(&office, "Bo", Some(project.id));
    office.agents.insert(&own_folder_agent).expect("agent");
    let old = session_without_origin(&office, &folder_agent, 10);
    let other = session_without_origin(&office, &own_folder_agent, 10);
    let new_folder = PathBuf::from("/work/new-site");

    let is_kept = office
        .projects
        .set_folder(project.id, &project.folder, &new_folder)
        .expect("set");

    assert!(is_kept);
    let stored_project = office.projects.find(project.id).expect("find");
    assert_eq!(stored_project.map(|it| it.folder), Some(new_folder));
    let filled = office.sessions.find(old.id).expect("find").expect("old");
    assert_eq!(filled.folder, Some(project.folder));
    assert_eq!(office.sessions.find(other.id).expect("find"), Some(other));
}

#[test]
fn a_project_folder_that_moved_meanwhile_keeps_the_newer_one_and_fills_nothing() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let mut agent = agent_named(&office, "Ana", Some(project.id));
    agent.working_folder = None;
    office.agents.insert(&agent).expect("agent");
    let old = session_without_origin(&office, &agent, 10);

    let is_kept = office
        .projects
        .set_folder(
            project.id,
            std::path::Path::new("/work/older"),
            std::path::Path::new("/work/new-site"),
        )
        .expect("set");

    assert!(!is_kept);
    assert_eq!(
        office.projects.find(project.id).expect("find"),
        Some(project)
    );
    assert_eq!(office.sessions.find(old.id).expect("find"), Some(old));
}

#[test]
fn a_rename_leaves_the_sessions_without_origin_as_they_are() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let old = session_without_origin(&office, &agent, 10);

    office
        .agents
        .update_definition(&agent, &renamed(&agent, "Grace"))
        .expect("update");

    assert_eq!(office.sessions.find(old.id).expect("find"), Some(old));
}

#[test]
fn a_refused_change_does_not_fill_the_sessions() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office
        .agents
        .update_status(agent.id, AgentStatus::Working)
        .expect("status");
    let old = session_without_origin(&office, &agent, 10);

    office
        .agents
        .update_definition(&agent, &with_command(&agent, "codex"))
        .expect("update");

    assert_eq!(office.sessions.find(old.id).expect("find"), Some(old));
}

#[test]
fn a_session_origin_survives_a_reopen() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let first = open_office(&database);
    let agent = agent_named(&first, "Ana", None);
    first.agents.insert(&agent).expect("agent");
    let session = session_of(&agent, 10, OfficeAdditions::default())
        .with_origin(Some("claude".to_owned()), Some(PathBuf::from("/work/ana")));
    first.sessions.insert(&session).expect("session");
    drop(first);

    let second = open_office(&database);

    assert_eq!(
        second.sessions.find(session.id).expect("find"),
        Some(session)
    );
}

/// The definition columns script and every script after it, so the open that
/// follows finds the database at the current version.
fn run_scripts_from_definition_columns(connection: &Connection) {
    for script in &SCRIPTS[12..] {
        connection
            .execute_batch(script)
            .expect("definition migration");
    }
}

#[test]
fn rows_of_every_kind_from_before_the_definition_columns_keep_their_values() {
    let folder = tempfile::tempdir().expect("folder");
    let database = database_in(&folder);
    let connection = Connection::open(&database).expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .expect("pragma");
    for script in &SCRIPTS[..12] {
        connection.execute_batch(script).expect("migrate");
    }
    let machine = MachineId::generate();
    let project = ProjectId::generate();
    let plain = AgentId::generate();
    let with_task = AgentId::generate();
    let with_worktree = AgentId::generate();
    let temp = AgentId::generate();
    let session = SessionId::generate();
    connection
        .execute(
            "INSERT INTO agent_machines (id, name) VALUES (?1, 'host')",
            [machine.to_string()],
        )
        .expect("machine");
    connection
        .execute(
            "INSERT INTO agent_projects (id, name, name_key, folder) VALUES (?1, 'Site', 'site', ?2)",
            [project.to_string(), std::env::temp_dir().to_string_lossy().into_owned()],
        )
        .expect("project");
    for (id, name, task, worktree, temp_objective) in [
        (plain, "Plain", false, false, false),
        (with_task, "Tasked", true, false, false),
        (with_worktree, "Branched", false, true, false),
        (temp, "Temporary", false, false, true),
    ] {
        connection
            .execute(
                "INSERT INTO agent_agents (id, name, name_key, command, working_folder, \
                 project_id, machine_id, status, created_at, task_text, task_set_at, \
                 task_source, worktree_repository, worktree_base, worktree_branch, \
                 worktree_folder, temp_objective, temp_creator) \
                 VALUES (?1, ?2, ?3, 'claude', ?4, ?5, ?6, 'stopped', 1, ?7, ?8, ?9, ?10, ?11, \
                 ?12, ?13, ?14, ?15)",
                rusqlite::params![
                    id.to_string(),
                    name,
                    name.to_lowercase(),
                    std::env::temp_dir().to_string_lossy(),
                    project.to_string(),
                    machine.to_string(),
                    task.then_some("fix it"),
                    task.then_some(5_i64),
                    task.then_some("user"),
                    worktree.then_some("/repo"),
                    worktree.then_some("main"),
                    worktree.then_some("office-harness/branched"),
                    worktree.then_some("/data/worktrees/branched"),
                    temp_objective.then_some("one job"),
                    temp_objective.then_some("user"),
                ],
            )
            .expect("agent");
    }
    connection
        .execute(
            "INSERT INTO agent_sessions (id, agent_id, cli_session_id, additions_snapshot, \
             started_at) VALUES (?1, ?2, 'cli-1', '{\"flags\":[],\"env\":[],\"startup_prompt\":null}', 7)",
            [session.to_string(), plain.to_string()],
        )
        .expect("session");
    run_scripts_from_definition_columns(&connection);
    drop(connection);

    let office = open_office(&database);

    let agents = office.agents.list().expect("agents");
    assert_eq!(agents.len(), 4);
    assert!(agents.iter().all(|agent| agent.definition_version == 1));
    let tasked = agents
        .iter()
        .find(|agent| agent.id == with_task)
        .expect("tasked");
    assert_eq!(tasked.task.as_ref().map(TaskText::text), Some("fix it"));
    let branched = agents
        .iter()
        .find(|agent| agent.id == with_worktree)
        .expect("branched");
    assert!(branched.worktree.is_some());
    let temporary = agents
        .iter()
        .find(|agent| agent.id == temp)
        .expect("temporary");
    assert!(temporary.temp.is_some());
    let old = office
        .sessions
        .find(session)
        .expect("find")
        .expect("session");
    assert_eq!((old.program, old.folder), (None, None));
    assert_eq!(old.cli_session_id.as_deref(), Some("cli-1"));
}

fn set_status(office: &Office, agent: &Agent, status: AgentStatus) {
    office
        .agents
        .update_status(agent.id, status)
        .expect("status");
}

#[test]
fn a_rename_with_a_command_change_in_a_locked_status_is_refused_whole() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    set_status(&office, &agent, AgentStatus::Working);
    let mut both = with_command(&agent, "codex");
    both.name = DisplayName::parse("name", "Grace").expect("name");

    let outcome = office
        .agents
        .update_definition(&agent, &both)
        .expect("update");

    assert_eq!(
        outcome,
        DefinitionOutcome::Locked(vec![DefinitionField::Command])
    );
    assert_eq!(stored(&office, &agent).name.as_str(), "Ana");
}

#[test]
fn a_folder_only_and_a_project_only_change_are_each_refused_in_a_locked_status() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    set_status(&office, &agent, AgentStatus::WaitingForInput);
    let mut moved_folder = agent.clone();
    moved_folder.working_folder = Some(folder.path().to_path_buf());
    let mut moved_project = agent.clone();
    moved_project.project_id = Some(project.id);

    assert_eq!(
        office
            .agents
            .update_definition(&agent, &moved_folder)
            .expect("folder"),
        DefinitionOutcome::Locked(vec![DefinitionField::WorkingFolder])
    );
    assert_eq!(
        office
            .agents
            .update_definition(&agent, &moved_project)
            .expect("project"),
        DefinitionOutcome::Locked(vec![DefinitionField::Project])
    );
}

#[test]
fn a_rename_while_asleep_is_kept() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    set_status(&office, &agent, AgentStatus::Asleep);

    let outcome = office
        .agents
        .update_definition(&agent, &renamed(&agent, "Grace"))
        .expect("update");

    assert!(matches!(outcome, DefinitionOutcome::Kept(_)), "{outcome:?}");
    assert_eq!(stored(&office, &agent).status, AgentStatus::Asleep);
}

#[test]
fn a_project_deleted_before_the_write_is_an_unknown_project() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let project = project_named("Site");
    office.projects.insert(&project).expect("project");
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office.projects.delete(project.id, &[]).expect("delete");
    let mut moved = agent.clone();
    moved.project_id = Some(project.id);

    let outcome = office
        .agents
        .update_definition(&agent, &moved)
        .expect("update");

    assert_eq!(outcome, DefinitionOutcome::UnknownProject);
    assert_eq!(stored(&office, &agent), agent);
}

#[test]
fn a_status_write_at_the_current_version_is_kept_and_at_a_stale_one_is_not() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office
        .agents
        .update_definition(&agent, &with_command(&agent, "codex"))
        .expect("save");

    let stale = office
        .agents
        .update_status_at_version(agent.id, AgentStatus::Starting, agent.definition_version)
        .expect("stale");
    let current = office
        .agents
        .update_status_at_version(
            agent.id,
            AgentStatus::Starting,
            agent.definition_version + 1,
        )
        .expect("current");

    assert!(!stale);
    assert!(current);
    assert_eq!(stored(&office, &agent).status, AgentStatus::Starting);
}

#[test]
fn a_stale_status_write_leaves_the_status() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");

    let written = office
        .agents
        .update_status_at_version(agent.id, AgentStatus::Starting, 99)
        .expect("write");

    assert!(!written);
    assert_eq!(stored(&office, &agent).status, AgentStatus::Stopped);
}

fn command_change(command: &str) -> OwnChange<'_> {
    OwnChange {
        command: Some(command),
        folder: None,
    }
}

fn folder_change(folder: &str) -> OwnChange<'_> {
    OwnChange {
        command: None,
        folder: Some(folder),
    }
}

fn approved_of(office: &Office, agent: &Agent) -> ApprovedSettings {
    office
        .agents
        .approved_settings(agent.id)
        .expect("read")
        .expect("settings of the stored agent")
}

fn with_folder(agent: &Agent, folder: &Path) -> Agent {
    let mut next = agent.clone();
    next.working_folder = Some(folder.to_path_buf());
    next
}

fn mark_of(agent_id: AgentId) -> AgentChangeMark {
    AgentChangeMark {
        agent_id,
        at: Timestamp::from_unix_millis(42),
    }
}

const PERSON: DefinitionApproval = DefinitionApproval {
    is_person_approved: true,
    agent_change: None,
};

#[test]
fn a_new_agent_has_no_approved_value_mark_or_pending_value() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");

    assert_eq!(approved_of(&office, &agent), ApprovedSettings::default());
    assert_eq!(
        office
            .agents
            .approved_settings(AgentId::generate())
            .expect("read"),
        None
    );
}

#[test]
fn a_flagged_save_writes_the_approved_value_of_the_changed_field_only() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");

    office
        .agents
        .update_definition_approved(&agent, &with_command(&agent, "codex"), &PERSON)
        .expect("save");

    let settings = approved_of(&office, &agent);
    assert_eq!(settings.command.as_deref(), Some("codex"));
    assert_eq!(settings.folder, None);
}

#[test]
fn a_flagged_folder_clear_stores_an_empty_approved_folder() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let project = project_named("Web");
    office.projects.insert(&project).expect("project");
    let mut agent = agent_named(&office, "Ana", Some(project.id));
    agent.working_folder = Some(folder.path().to_path_buf());
    office.agents.insert(&agent).expect("agent");
    let mut cleared = agent.clone();
    cleared.working_folder = None;

    office
        .agents
        .update_definition_approved(&agent, &cleared, &PERSON)
        .expect("save");

    assert_eq!(approved_of(&office, &agent).folder.as_deref(), Some(""));
}

#[test]
fn a_save_without_approval_writes_no_approved_value() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");

    office
        .agents
        .update_definition(&agent, &with_command(&agent, "codex"))
        .expect("save");

    assert_eq!(approved_of(&office, &agent), ApprovedSettings::default());
}

#[test]
fn an_agent_change_sets_the_mark_of_the_changed_field_and_a_flagged_save_clears_it() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let asker = AgentId::generate();
    let by_agent = DefinitionApproval {
        is_person_approved: false,
        agent_change: Some(mark_of(asker)),
    };

    let first = office
        .agents
        .update_definition_approved(&agent, &with_command(&agent, "codex"), &by_agent)
        .expect("agent save");

    let settings = approved_of(&office, &agent);
    assert_eq!(settings.command_changed_by_agent, Some(mark_of(asker)));
    assert_eq!(settings.folder_changed_by_agent, None);
    assert_eq!(settings.command, None);
    let DefinitionOutcome::Kept(kept) = first.outcome else {
        panic!("expected a kept change");
    };
    office
        .agents
        .update_definition_approved(&kept, &with_command(&kept, "gemini"), &PERSON)
        .expect("person save");
    let settings = approved_of(&office, &agent);
    assert_eq!(settings.command_changed_by_agent, None);
    assert_eq!(settings.command.as_deref(), Some("gemini"));
}

#[test]
fn a_rename_writes_no_mark_and_no_approved_value() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let by_agent = DefinitionApproval {
        is_person_approved: false,
        agent_change: Some(mark_of(AgentId::generate())),
    };

    office
        .agents
        .update_definition_approved(&agent, &renamed(&agent, "Grace"), &by_agent)
        .expect("save");

    assert_eq!(approved_of(&office, &agent), ApprovedSettings::default());
}

#[test]
fn a_refused_save_writes_no_approved_value() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let mut agent = agent_named(&office, "Ana", None);
    agent.status = AgentStatus::Working;
    office.agents.insert(&agent).expect("agent");

    let write = office
        .agents
        .update_definition_approved(&agent, &with_command(&agent, "codex"), &PERSON)
        .expect("save");

    assert!(matches!(write.outcome, DefinitionOutcome::Locked(_)));
    assert_eq!(approved_of(&office, &agent), ApprovedSettings::default());
}

#[test]
fn a_pending_value_is_stored_replaced_taken_and_cleared() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");

    office
        .agents
        .set_pending(agent.id, command_change("codex"), "item-1")
        .expect("write");
    office
        .agents
        .set_pending(agent.id, command_change("gemini"), "item-2")
        .expect("replace");
    office
        .agents
        .set_pending(agent.id, folder_change("/other"), "item-2")
        .expect("folder");

    let settings = approved_of(&office, &agent);
    let command = settings.pending_command.expect("pending command");
    assert_eq!(
        (command.value.as_str(), command.item_id.as_deref()),
        ("gemini", Some("item-2"))
    );
    let taken = office
        .agents
        .take_pending(agent.id, ApprovedField::Command)
        .expect("take")
        .expect("a value");
    assert_eq!(taken.value, "gemini");
    assert_eq!(
        office
            .agents
            .take_pending(agent.id, ApprovedField::Command)
            .expect("again"),
        None
    );
    let settings = approved_of(&office, &agent);
    assert_eq!(settings.pending_command, None);
    assert_eq!(
        settings
            .pending_folder
            .expect("folder kept")
            .item_id
            .as_deref(),
        Some("item-2")
    );
    assert!(
        office
            .agents
            .clear_pending(agent.id, ApprovedField::WorkingFolder)
            .expect("clear")
    );
    assert!(
        !office
            .agents
            .clear_pending(agent.id, ApprovedField::WorkingFolder)
            .expect("clear again")
    );
    assert_eq!(approved_of(&office, &agent), ApprovedSettings::default());
}

#[test]
fn a_pending_change_that_fails_keeps_the_older_one_whole() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office
        .agents
        .set_pending(agent.id, command_change("codex"), "item-1")
        .expect("older change");
    let before = approved_of(&office, &agent);
    Connection::open(database_in(&folder))
        .expect("second connection")
        .execute_batch(
            "CREATE TRIGGER inject_folder_failure BEFORE UPDATE OF pending_folder \
             ON agent_agents WHEN NEW.pending_folder IS NOT NULL \
             BEGIN SELECT RAISE(ABORT, 'injected folder failure'); END;",
        )
        .expect("trigger");

    let result = office.agents.set_pending(
        agent.id,
        OwnChange {
            command: Some("gemini"),
            folder: Some("/other"),
        },
        "item-2",
    );

    assert!(result.is_err(), "{result:?}");
    assert_eq!(approved_of(&office, &agent), before);
}

#[test]
fn a_pending_value_of_an_unknown_agent_is_not_found() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));

    let result = office
        .agents
        .set_pending(AgentId::generate(), command_change("codex"), "item-1");

    assert!(matches!(result, Err(PersistenceError::NotFound { .. })));
}

#[test]
fn a_flagged_save_drops_the_pending_value_of_its_field_and_reports_it() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office
        .agents
        .set_pending(agent.id, command_change("codex"), "item-1")
        .expect("command");
    office
        .agents
        .set_pending(agent.id, folder_change("/other"), "item-1")
        .expect("folder");

    let write = office
        .agents
        .update_definition_approved(&agent, &with_command(&agent, "gemini"), &PERSON)
        .expect("save");

    assert_eq!(write.dropped_pending, [ApprovedField::Command]);
    let settings = approved_of(&office, &agent);
    assert_eq!(settings.pending_command, None);
    assert!(settings.pending_folder.is_some());
}

#[test]
fn an_unflagged_save_keeps_a_pending_value() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    office
        .agents
        .set_pending(agent.id, command_change("codex"), "item-1")
        .expect("command");

    let write = office
        .agents
        .update_definition(&agent, &with_command(&agent, "gemini"))
        .expect("save");

    assert!(matches!(write, DefinitionOutcome::Kept(_)));
    assert!(approved_of(&office, &agent).pending_command.is_some());
}

#[test]
fn approving_the_current_values_copies_them_and_clears_the_marks() {
    let folder = tempfile::tempdir().expect("folder");
    let office = open_office(&database_in(&folder));
    let agent = agent_named(&office, "Ana", None);
    office.agents.insert(&agent).expect("agent");
    let by_agent = DefinitionApproval {
        is_person_approved: false,
        agent_change: Some(mark_of(AgentId::generate())),
    };
    let moved = with_folder(&agent, folder.path());
    office
        .agents
        .update_definition_approved(&agent, &moved, &by_agent)
        .expect("agent save");

    office.agents.approve_current(agent.id).expect("approve");

    let settings = approved_of(&office, &agent);
    assert_eq!(settings.command.as_deref(), Some(agent.command.as_str()));
    assert_eq!(
        settings.folder,
        Some(folder.path().to_string_lossy().into_owned())
    );
    assert_eq!(settings.folder_changed_by_agent, None);
    assert!(matches!(
        office.agents.approve_current(AgentId::generate()),
        Err(PersistenceError::NotFound { .. })
    ));
}
