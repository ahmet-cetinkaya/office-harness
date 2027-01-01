// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A scratch office folder that a test seeds with kept entries and starts
//! again (0063), shared by the start-step tests and the restart tests.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{agent_named, config_in};
use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::{
    Origin, QueuedTask, Sender, WaitingDirective,
};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_application::common::ports::{ScheduledOutcome, ScheduledOutcomes};
use hierarchy_domain::{EntryId, Role};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::{AgentId, ScheduleId, Timestamp};
use office_harnessd::bootstrap::{self, Services, StorageAlert};
use office_harnessd::bridges::take_recorded_events;
use office_harnessd::config::Config;
use office_harnessd::server::{Server, ServerOptions};
use rusqlite::{Connection, params};
use schedule_application::common::models::{NewRun, RunId, RunOutcome, RunResult, RunVia};
use schedule_application::services::RunBook;
use schedule_domain::{
    Actor as ScheduleMaker, Changer, FIRST_VERSION, Repeat, Schedule, ScheduleCap, Target,
};
use tempfile::TempDir;
use tokio::sync::broadcast::{Receiver, error::TryRecvError};

pub const NOW_MILLIS: i64 = 1_700_000_000_000;
pub const FAR_FUTURE_MILLIS: i64 = 4_000_000_000_000;
pub const LOST_REASON: &str = "the entry could not be read at the server start";
pub const CUT_OFF_REASON: &str = "the background server ended during typing";
pub const CUT_OFF_TEXT: &str = "cut off: the background server ended during typing";
pub const DEAD_BODY: &str = "this is not json";
pub const SCHEDULE_CAP: i64 = 50;
pub const QUEUE_LIMIT: usize = 20;

/// Renames the body column, so the table cannot be read as a whole.
pub fn make_table_unreadable(connection: &Connection) {
    connection
        .execute_batch("ALTER TABLE hierarchy_kept_entries RENAME COLUMN body TO body_hidden")
        .expect("rename");
}

pub fn make_table_readable(connection: &Connection) {
    connection
        .execute_batch("ALTER TABLE hierarchy_kept_entries RENAME COLUMN body_hidden TO body")
        .expect("rename back");
}

/// The office folder of one test, seeded before a start and read after it.
pub struct Lab {
    _folder: TempDir,
    pub config: Config,
}

impl Lab {
    pub fn new() -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let config = config_in(&folder);
        Self {
            _folder: folder,
            config,
        }
    }

    /// Starts the services once, with a lead over a member whose status is
    /// `interrupted`, as the stop of a server leaves them.
    pub fn seed(&self) -> Seed {
        let log = bootstrap::open_log(&self.config).expect("log");
        let services = bootstrap::start(&self.config, &log).expect("start");
        let lead = agent_named(services.machine.id, "Lead");
        let member = agent_named(services.machine.id, "Member");
        let other = agent_named(services.machine.id, "Other");
        for agent in [&lead, &member, &other] {
            services.agents.insert(agent).expect("agent");
        }
        let seed = Seed {
            services,
            config: self.config.clone(),
            lead: lead.id,
            member: member.id,
            other: other.id,
        };
        seed.place(seed.lead, Role::Ceo, None);
        seed.place(seed.member, Role::Lead, Some(seed.lead));
        seed.place(seed.other, Role::Lead, Some(seed.lead));
        seed.interrupt(seed.member);
        seed
    }

    /// Starts the server again on the folder, as a restart of the process
    /// does, and keeps what the test listens to from before the bind.
    pub async fn restart(&self) -> Restarted {
        let log = bootstrap::open_log(&self.config).expect("log");
        let services = bootstrap::start(&self.config, &log).expect("restart");
        let events = services.events.subscribe();
        let alerts = services.storage_alerts.subscribe();
        drop(take_recorded_events());
        let server = Box::pin(Server::bind(
            &self.config,
            &services,
            &log,
            ServerOptions::default(),
        ))
        .await
        .expect("bind");
        Restarted {
            services,
            events,
            alerts,
            _server: server,
        }
    }

    pub fn database(&self) -> Connection {
        Connection::open(self.config.database_path()).expect("database")
    }

    pub fn records(&self, target: Option<AgentId>, action: &str) -> Vec<Record> {
        self.database()
            .prepare(
                "SELECT actor, result, detail FROM audit_actions \
                 WHERE target_agent_id IS ?1 AND action = ?2 ORDER BY id",
            )
            .expect("prepare")
            .query_map(
                params![target.map(|agent| agent.to_string()), action],
                |row| {
                    Ok(Record {
                        actor: row.get(0)?,
                        result: row.get(1)?,
                        detail: row.get(2)?,
                    })
                },
            )
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    pub fn run_result(&self, run: RunId) -> (String, Option<String>) {
        self.database()
            .query_row(
                "SELECT result, reason FROM schedule_runs WHERE id = ?1",
                [run.0],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("run row")
    }

    pub fn notifications(&self) -> Vec<(String, Option<String>, Option<String>)> {
        self.database()
            .prepare(
                "SELECT event, detail, agent_id FROM notification_notifications ORDER BY created_at",
            )
            .expect("prepare")
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    pub fn kept_row_count(&self) -> i64 {
        self.database()
            .query_row("SELECT COUNT(*) FROM hierarchy_kept_entries", [], |row| {
                row.get(0)
            })
            .expect("count")
    }

    /// The time that the 24 hours of each row count from, in queue order.
    pub fn accept_times(&self) -> Vec<i64> {
        self.database()
            .prepare(
                "SELECT json_extract(body, '$.accepted_wall') \
                 FROM hierarchy_kept_entries ORDER BY seq",
            )
            .expect("prepare")
            .query_map([], |row| row.get(0))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    pub fn delivery_end(&self, delivery_id: &str) -> Option<String> {
        self.database()
            .query_row(
                "SELECT end_reason FROM agent_task_deliveries WHERE id = ?1",
                [delivery_id],
                |row| row.get(0),
            )
            .expect("delivery row")
    }
}

#[derive(Debug)]
pub struct Record {
    pub actor: String,
    pub result: String,
    pub detail: Option<String>,
}

/// The services of the first start, which only seed the folder.
pub struct Seed {
    pub services: Services,
    pub config: Config,
    pub lead: AgentId,
    pub member: AgentId,
    pub other: AgentId,
}

impl Seed {
    pub fn place(&self, agent: AgentId, role: Role, parent: Option<AgentId>) {
        let connection = Connection::open(self.config.database_path()).expect("database");
        let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
            agent_infrastructure::persistence::SharedConnection::new(connection).handle(),
            AgentPlaces::new(),
        ));
        PlaceAgentHandler::new(store)
            .handle(PlaceAgentRequest {
                agent_id: agent,
                role,
                parent_agent_id: parent,
                team_id: None,
            })
            .expect("placement");
    }

    /// Another member of the lead, shown as `interrupted`.
    pub fn add_interrupted_member(&self, name: &str) -> AgentId {
        let member = agent_named(self.services.machine.id, name);
        self.services.agents.insert(&member).expect("agent");
        self.place(member.id, Role::Lead, Some(self.lead));
        self.interrupt(member.id);
        member.id
    }

    pub fn interrupt(&self, agent: AgentId) {
        self.services
            .agents
            .update_status(agent, AgentStatus::Interrupted)
            .expect("status");
    }

    /// A schedule whose next run is far away, so no run starts in a test.
    pub fn schedule(&self, name: &str, target: Target) -> Schedule {
        let schedule = Schedule {
            id: ScheduleId::generate(),
            name: name.to_owned(),
            text: "ship the report".to_owned(),
            target,
            repeat: Repeat::EveryHours { hours: 3 },
            switched_on: true,
            anchor: Timestamp::from_unix_millis(NOW_MILLIS),
            next_due: Some(Timestamp::from_unix_millis(FAR_FUTURE_MILLIS)),
            last_handled_due: None,
            last_missed: None,
            off_reason: None,
            notified_since_success: false,
            last_temp: None,
            reviewed_scope: None,
            maker: ScheduleMaker::Person,
            last_changer: Changer::Person,
            version: FIRST_VERSION,
        };
        self.services
            .schedule
            .store
            .save(&schedule, ScheduleCap::new(SCHEDULE_CAP).expect("cap"))
            .expect("schedule");
        schedule
    }

    pub fn run_of(&self, schedule: &Schedule, result: Option<RunResult>) -> RunId {
        self.services
            .schedule
            .store
            .record_run(&NewRun {
                schedule_id: schedule.id,
                due: Timestamp::from_unix_millis(NOW_MILLIS),
                started: Timestamp::from_unix_millis(NOW_MILLIS),
                via: RunVia::Due,
                outcome: result.map(|result| RunOutcome {
                    result,
                    reason: None,
                    queue_entry: None,
                }),
            })
            .expect("run")
    }

    pub fn waiting_run(&self, schedule: &Schedule) -> RunId {
        self.run_of(schedule, Some(RunResult::Waiting))
    }

    /// Keeps an entry as the queue does at its accept; with `typed`, as it
    /// stands once its typing began.
    pub fn keep(&self, entry: &WaitingDirective, typed: bool) {
        let store = &self.services.hierarchy.kept_store;
        store.insert(entry).expect("insert");
        if typed {
            store.mark_typing(entry.entry_id, true).expect("mark");
        }
    }

    pub fn keep_directive(&self, text: &str) -> WaitingDirective {
        let entry = entry(
            Sender::Agent(self.lead),
            self.member,
            text,
            Origin::Directive,
        );
        self.keep(&entry, false);
        entry
    }

    /// A task directive with its open delivery, as the accept leaves it.
    pub fn task_entry(&self, text: &str) -> (WaitingDirective, String) {
        let registry = &self.services.hierarchy.task_registry;
        let task = registry.register("T-1", "fix login").expect("task");
        let delivery_id = registry
            .accepted(&task.task_id, self.lead, self.member)
            .expect("delivery");
        let entry = entry(
            Sender::Agent(self.lead),
            self.member,
            text,
            Origin::TaskDirective(QueuedTask {
                task_id: task.task_id,
                name: task.name,
                delivery_id: delivery_id.clone(),
            }),
        );
        (entry, delivery_id)
    }

    /// Damages the body of a stored row, so it cannot be read but its
    /// columns still name its target, run, and delivery.
    pub fn damage(&self, entry: &WaitingDirective) {
        self.connection()
            .execute(
                "UPDATE hierarchy_kept_entries SET body = ?2 WHERE entry_id = ?1",
                params![entry.entry_id.as_uuid_text(), DEAD_BODY],
            )
            .expect("damage");
    }

    /// Moves the accept time of every entry of `target`, in the place of a
    /// wait of hours.
    pub fn accepted_at(&self, target: AgentId, millis: i64) {
        self.connection()
            .execute(
                "UPDATE hierarchy_kept_entries \
                 SET body = json_set(body, '$.accepted_wall', ?2) WHERE target_id = ?1",
                params![target.to_string(), millis],
            )
            .expect("accept time");
    }

    pub fn connection(&self) -> Connection {
        Connection::open(self.config.database_path()).expect("database")
    }
}

/// The services after the restart, with the listeners that were set before
/// the bind.
pub struct Restarted {
    pub services: Services,
    pub events: Receiver<Arc<str>>,
    pub alerts: Receiver<StorageAlert>,
    pub _server: Server,
}

impl Restarted {
    pub fn waiting_texts(&self, target: AgentId) -> Vec<String> {
        self.services
            .hierarchy
            .send_directive
            .waiting_list(target)
            .expect("list")
            .entries
            .into_iter()
            .map(|entry| entry.text)
            .collect()
    }

    pub fn waiting_count(&self, target: AgentId) -> usize {
        self.services.hierarchy.send_directive.waiting_count(target)
    }

    /// The `action.recorded` events that reached the hub during the bind.
    pub fn recorded_events(&mut self) -> usize {
        let mut count = 0;
        loop {
            match self.events.try_recv() {
                Ok(event) if event.contains("action.recorded") => count += 1,
                Ok(_) | Err(TryRecvError::Lagged(_)) => {}
                Err(TryRecvError::Empty | TryRecvError::Closed) => return count,
            }
        }
    }

    pub fn alert_messages(&mut self) -> Vec<String> {
        let mut messages = Vec::new();
        while let Ok(alert) = self.alerts.try_recv() {
            messages.push(alert.message);
        }
        messages
    }

    /// The queue's word to the schedule module, as the delivery thread
    /// sends it once the entry is typed.
    pub fn settled(&self, run: RunId, outcome: ScheduledOutcome) -> bool {
        self.services
            .hierarchy
            .scheduled_outcomes
            .settled(run.0, outcome)
    }

    pub fn skip_reason(&self, schedule: &Schedule) -> Option<&'static str> {
        RunBook::new(Arc::clone(&self.services.schedule.store))
            .skip_reason(schedule.id)
            .expect("skip reason")
    }
}

pub fn entry(sender: Sender, target: AgentId, text: &str, origin: Origin) -> WaitingDirective {
    WaitingDirective {
        entry_id: EntryId::generate(),
        version: 1,
        sender,
        sender_name: String::new(),
        target,
        text: text.to_owned(),
        accepted_wall: Timestamp::from_unix_millis(now_millis()),
        origin,
        from_temp: false,
        typing_begun: false,
    }
}

/// The time of this machine, which the 24 hours of an entry count by.
pub fn now_millis() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_millis(),
    )
    .expect("millis")
}

/// Whether any record of `records` has `needle` in its failure or detail.
pub fn any_says(records: &[Record], needle: &str) -> bool {
    records.iter().any(|record| {
        record.result.contains(needle)
            || record
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains(needle))
    })
}

/// Fails with what was found when `found` is not empty.
pub fn assert_nothing<T: std::fmt::Debug>(found: &[T]) {
    assert!(found.is_empty(), "{found:?}");
}
