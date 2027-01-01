// SPDX-License-Identifier: AGPL-3.0-or-later

//! Shared test support of the office backup bridges: a migrated scratch
//! database, the bridge over it with recording fakes, and the office of the
//! first user story as a file.

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use agent_application::common::briefing_text_gate::BriefingTextGate;
use backup_application::{ImportService, SlotClock};
use backup_domain::{
    Agent, AgentRole, Card, CardColumn, Hold, HoldSetter, Link, Maker, NewTemp, OfficeDocument,
    Project, Repeat, RepeatKind, Schedule, Settings, Target, Task, TaskSession, Team, Template,
};
use hierarchy_application::HoldService;
use hierarchy_application::common::interfaces::HoldStore;
use hierarchy_application::common::ports::{HoldClock, HoldJournal, HoldNotifier, RateLimitSource};
use hierarchy_domain::{Hold as StoredHold, HoldScope, LimitRefusal, RateLimits};
use hierarchy_infrastructure::persistence::HoldRepository;
use kernel::{AgentId, NoRedaction, TextRedactor, Timestamp};
use rusqlite::Connection;

use super::office_backup_bridge::{
    IdleTimeSink, OfficeBackupBridge, OfficeChange, OfficeChangePublisher,
};
use super::office_backup_rules_bridge::OfficeRulesBridge;
use crate::bootstrap::{LEDGERS, migrate_all};

pub const IMPORTED_AT: i64 = 1_800_000_000_000;
pub const FIRST_CREATED_AT: i64 = 1_700_000_000_000;
pub const AGENT_COUNT: usize = 12;
pub const CARD_COUNT: usize = 30;

const MACHINE_ID: &str = "machine-1";
const GOLDEN_FIXTURE: &str =
    include_str!("../../../../modules/backup/domain/tests/fixtures/office-v1.json");

const MEMORY_FIXTURE: &str =
    include_str!("../../../../modules/backup/domain/tests/fixtures/office-v3.json");

/// A file with an entry of each state, a pin, and changes that wait.
pub fn memory_document() -> OfficeDocument {
    backup_domain::read(MEMORY_FIXTURE.as_bytes()).expect("the memory fixture reads")
}

/// Tables that the test itself adds; they are not part of the office.
const SCAFFOLDING_TABLES: [&str; 2] = ["write_count", "fail_at"];

#[derive(Default)]
pub struct RecordingPublisher(Mutex<Vec<OfficeChange>>);

impl RecordingPublisher {
    pub fn changes(&self) -> Vec<OfficeChange> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn count_of(&self, wanted: &OfficeChange) -> usize {
        self.changes()
            .iter()
            .filter(|change| *change == wanted)
            .count()
    }

    pub fn action_recorded_count(&self) -> usize {
        self.changes()
            .iter()
            .filter(|change| matches!(change, OfficeChange::ActionRecorded(_)))
            .count()
    }
}

impl OfficeChangePublisher for RecordingPublisher {
    fn publish(&self, change: &OfficeChange) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(change.clone());
    }
}

#[derive(Default)]
pub struct RecordingIdleTime(Mutex<Vec<u32>>);

impl RecordingIdleTime {
    pub fn applied(&self) -> Vec<u32> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl IdleTimeSink for RecordingIdleTime {
    fn apply(&self, minutes: u32) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(minutes);
    }
}

struct NoLimits;

impl RateLimitSource for NoLimits {
    fn limits(&self) -> RateLimits {
        RateLimits::default()
    }
}

struct NoJournal;

impl HoldJournal for NoJournal {
    fn held(&self, _hold: &StoredHold) {}

    fn released(&self, _scope: HoldScope) {}

    fn storage_failed(&self, _message: &str) {}
}

struct NoNotifier;

impl HoldNotifier for NoNotifier {
    fn auto_held(&self, _agent: AgentId, _limit: &LimitRefusal) {}

    fn resume_held(&self, _agent: AgentId, _reason: &str) {}
}

struct FixedClock;

impl HoldClock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(IMPORTED_AT)
    }

    fn steady_now(&self) -> Timestamp {
        Timestamp::from_unix_millis(IMPORTED_AT)
    }
}

/// A clock that only moves when a test moves it.
#[derive(Default)]
pub struct ManualClock(Mutex<Duration>);

impl ManualClock {
    pub fn advance(&self, by: Duration) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) += by;
    }
}

impl SlotClock for ManualClock {
    fn elapsed(&self) -> Duration {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A scratch office over one migrated in-memory database, with the bridge
/// and the services that an import refreshes.
pub struct Harness {
    pub connection: Arc<Mutex<Connection>>,
    pub bridge: Arc<OfficeBackupBridge>,
    pub holds: Arc<HoldService>,
    pub publisher: Arc<RecordingPublisher>,
    pub idle_time: Arc<RecordingIdleTime>,
}

impl Harness {
    pub fn new() -> Self {
        Self::with_redactor(Arc::new(NoRedaction))
    }

    pub fn with_redactor(redactor: Arc<dyn TextRedactor>) -> Self {
        let connection = Arc::new(Mutex::new(migrated_connection()));
        let store: Arc<dyn HoldStore> = Arc::new(HoldRepository::new(Arc::clone(&connection)));
        let holds = Arc::new(
            HoldService::new(
                store,
                Arc::new(NoLimits),
                Arc::new(NoJournal),
                Arc::new(NoNotifier),
                Arc::new(FixedClock),
            )
            .expect("the hold service loads"),
        );
        let publisher = Arc::new(RecordingPublisher::default());
        let idle_time = Arc::new(RecordingIdleTime::default());
        let bridge = Arc::new(OfficeBackupBridge::new(
            Arc::clone(&connection),
            Arc::clone(&holds),
            BriefingTextGate::new(redactor),
            idle_time.clone(),
            publisher.clone(),
        ));
        Self {
            connection,
            bridge,
            holds,
            publisher,
            idle_time,
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The import service over the real rules and the real bridge.
    pub fn import_service(&self, clock: Arc<ManualClock>) -> ImportService {
        ImportService::new(
            Arc::new(OfficeRulesBridge::new(Arc::clone(&self.connection))),
            self.bridge.clone(),
            clock,
        )
    }

    /// The number of rows of every table of the office, to show that a call
    /// changed nothing.
    pub fn row_counts(&self) -> BTreeMap<String, i64> {
        row_counts(&self.lock())
    }

    pub fn count_where(&self, table: &str, condition: &str) -> i64 {
        self.lock()
            .query_row(
                &format!("SELECT COUNT(*) FROM {table} WHERE {condition}"),
                [],
                |row| row.get(0),
            )
            .expect("count")
    }
}

pub fn migrated_connection() -> Connection {
    let mut connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .expect("pragma");
    migrate_all(&mut connection, &LEDGERS).expect("migrate");
    connection
        .execute(
            "INSERT INTO agent_machines (id, name) VALUES (?1, 'host')",
            [MACHINE_ID],
        )
        .expect("machine");
    connection
}

pub fn row_counts(connection: &Connection) -> BTreeMap<String, i64> {
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .expect("tables");
    let names: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .expect("names")
        .collect::<rusqlite::Result<_>>()
        .expect("names read");
    names
        .into_iter()
        .filter(|name| !SCAFFOLDING_TABLES.contains(&name.as_str()))
        .map(|name| {
            let count = connection
                .query_row(&format!("SELECT COUNT(*) FROM {name}"), [], |row| {
                    row.get(0)
                })
                .expect("count");
            (name, count)
        })
        .collect()
}

fn reference(prefix: &str, number: usize) -> String {
    format!("{prefix}{number}")
}

fn link(prefix: &str, number: usize) -> Link {
    Link::Ref(reference(prefix, number))
}

/// A folder under an absolute root of this system, so a fixture is a folder
/// that the office of this system would make.
pub fn work_folder(name: &str) -> String {
    let root = if cfg!(windows) { "C:\\work" } else { "/work" };
    Path::new(root).join(name).to_string_lossy().into_owned()
}

fn plain_agent(number: usize, role: AgentRole, parent: Link, team: Option<&str>) -> Agent {
    Agent {
        reference: reference("a", number),
        name: format!("Agent {number}"),
        command: "claude".to_owned(),
        working_folder: Some(work_folder(&format!("project-{}", number % 3 + 1))),
        project: Some(reference("p", number % 3 + 1)),
        role: Some(role),
        parent,
        team: team.map(str::to_owned),
        created_at: FIRST_CREATED_AT + i64::try_from(number).expect("small") * 1000,
        flags: Vec::new(),
        startup_prompt: None,
        env_names: Vec::new(),
        holds: Vec::new(),
        archive: None,
        worktree_branch: None,
    }
}

/// Twelve agents: one CEO, two leads with their teams, nine members.
fn us1_agents() -> Vec<Agent> {
    let mut agents = vec![
        plain_agent(1, AgentRole::Ceo, Link::None, None),
        plain_agent(2, AgentRole::Lead, link("a", 1), Some("t1")),
        plain_agent(3, AgentRole::Member, link("a", 2), Some("t1")),
        plain_agent(4, AgentRole::Member, link("a", 2), Some("t1")),
        plain_agent(5, AgentRole::Lead, link("a", 1), Some("t2")),
        plain_agent(6, AgentRole::Member, link("a", 5), Some("t2")),
        plain_agent(7, AgentRole::Member, link("a", 5), Some("t2")),
    ];
    agents.extend([
        plain_agent(8, AgentRole::Member, link("a", 2), Some("t1")),
        plain_agent(9, AgentRole::Member, link("a", 2), Some("t1")),
        plain_agent(10, AgentRole::Member, link("a", 5), Some("t2")),
        plain_agent(11, AgentRole::Member, link("a", 5), Some("t2")),
        plain_agent(12, AgentRole::Member, link("a", 5), Some("t2")),
    ]);
    agents[0].holds = vec![Hold {
        set_by: HoldSetter::Person,
        reason: Some("Waiting for review".to_owned()),
        since: 1_700_000_100_000,
    }];
    agents[5].holds = vec![Hold {
        set_by: HoldSetter::Office,
        reason: Some("The plan limit was reached".to_owned()),
        since: 1_700_000_200_000,
    }];
    agents[7].flags = vec!["--model".to_owned(), "opus".to_owned()];
    agents[7].env_names = vec!["API_KEY".to_owned(), "REGION".to_owned()];
    agents[7].startup_prompt = Some("Read the plan first.\nThen start.".to_owned());
    agents[8].worktree_branch = Some("office/own".to_owned());
    agents
}

fn us1_teams() -> Vec<Team> {
    vec![
        Team {
            reference: "t1".to_owned(),
            name: "Core".to_owned(),
            project: Some("p1".to_owned()),
            lead: Some("a2".to_owned()),
            members: ["a2", "a3", "a4", "a8", "a9"].map(str::to_owned).to_vec(),
            created_at: FIRST_CREATED_AT + 2000,
        },
        Team {
            reference: "t2".to_owned(),
            name: "Side".to_owned(),
            project: None,
            lead: Some("a5".to_owned()),
            members: ["a5", "a6", "a7", "a10", "a11", "a12"]
                .map(str::to_owned)
                .to_vec(),
            created_at: FIRST_CREATED_AT + 5000,
        },
    ]
}

fn us1_templates() -> Vec<Template> {
    let golden = golden_document();
    let mut templates = golden.templates.clone();
    templates.extend(golden.templates.into_iter().map(|template| Template {
        name: format!("{} copy", template.name),
        ..template
    }));
    templates
}

pub fn schedule(name: &str, target: Target, maker: Maker) -> Schedule {
    Schedule {
        name: name.to_owned(),
        text: format!("Do {name}."),
        target,
        repeat: Repeat {
            kind: RepeatKind::Daily,
            date: None,
            time: Some("09:00".to_owned()),
            days: None,
            hours: None,
        },
        maker,
        reviewed_scope: None,
    }
}

fn us1_schedules() -> Vec<Schedule> {
    vec![
        schedule("Morning", Target::Agent(link("a", 2)), Maker::Person(true)),
        schedule(
            "Sweep",
            Target::NewTemp(NewTemp {
                parent: link("a", 2),
                command: "claude".to_owned(),
                working_folder: Some(work_folder("project-1")),
                own_worktree: true,
            }),
            Maker::Agent(link("a", 2)),
        ),
        schedule("Review", Target::Agent(link("a", 3)), Maker::Person(true)),
        schedule(
            "Queue",
            Target::Agent(link("a", 4)),
            Maker::Agent(link("a", 1)),
        ),
        schedule("Close", Target::Agent(link("a", 5)), Maker::Person(true)),
    ]
}

/// Thirty cards in board order: by column, then by place in the column.
fn us1_cards() -> Vec<Card> {
    let columns = [
        CardColumn::Todo,
        CardColumn::Doing,
        CardColumn::Blocked,
        CardColumn::Done,
    ];
    let mut places = [0_i64; 4];
    let mut cards: Vec<(usize, Card)> = (0..CARD_COUNT)
        .map(|number| {
            let column_index = number % columns.len();
            let order = places[column_index];
            places[column_index] += 1;
            let card = Card {
                title: format!("Card {number}"),
                note: format!("Note of card {number}"),
                column: columns[column_index],
                order,
                project: Some(reference("p", number % 3 + 1)),
                assignee: link("a", number % AGENT_COUNT + 1),
            };
            (column_index, card)
        })
        .collect();
    cards.sort_by_key(|(column_index, card)| (*column_index, card.order));
    cards.into_iter().map(|(_, card)| card).collect()
}

fn us1_settings() -> Settings {
    Settings {
        idle_sleep_minutes: Some("15".to_owned()),
        temp_cap: Some("7".to_owned()),
        schedule_cap: Some("60".to_owned()),
        agents_manage_schedules: Some("off".to_owned()),
        ..Settings::default()
    }
}

pub fn golden_document() -> OfficeDocument {
    backup_domain::read(GOLDEN_FIXTURE.as_bytes()).expect("the golden fixture reads")
}

/// The office of the first user story as a file: 12 agents (the first a CEO,
/// two leads, nine members, one with an own worktree), 3 projects, 2 teams,
/// 4 templates, 5 schedules, 30 cards, 2 tasks with 3 sessions, 4 settings,
/// and a hold of the person and one of the office. Every link comes with it.
pub fn us1_document() -> OfficeDocument {
    let mut document = OfficeDocument::empty();
    document.projects = (1..=3)
        .map(|number| Project {
            reference: reference("p", number),
            name: format!("Project {number}"),
            folder: work_folder(&format!("project-{number}")),
        })
        .collect();
    document.agents = us1_agents();
    document.teams = us1_teams();
    document.templates = us1_templates();
    document.schedules = us1_schedules();
    document.cards = us1_cards();
    document.tasks = (1..=2)
        .map(|number| Task {
            task_id: format!("T-{number}"),
            name: format!("Task {number}"),
            first_sent_at: FIRST_CREATED_AT + 100_000 * number,
        })
        .collect();
    document.task_sessions = (3..=5)
        .map(|number| TaskSession {
            agent: link("a", number),
            task_id: format!("T-{}", number % 2 + 1),
            session_name: format!("session {number}"),
            name_in_cli: number % 2 == 0,
            started_at: FIRST_CREATED_AT + 200_000,
            last_used_at: FIRST_CREATED_AT + 300_000,
            last_text: Some("Working.".to_owned()),
        })
        .collect();
    document.settings = us1_settings();
    document.refresh_counts();
    document
}

/// What an export of the imported office must equal: the file itself, except
/// that an import makes no worktree and carries no archive.
pub fn expected_after_import(document: &OfficeDocument) -> OfficeDocument {
    let mut expected = document.clone();
    for agent in &mut expected.agents {
        agent.worktree_branch = None;
        agent.archive = None;
    }
    expected.refresh_counts();
    expected
}
