// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex};

use hierarchy_application::HoldService;
use hierarchy_application::common::interfaces::HoldStore;
use hierarchy_application::common::ports::{HoldClock, HoldJournal, HoldNotifier, RateLimitSource};
use hierarchy_domain::{
    AgentAction, Hold, HoldScope, HoldSetter, LimitRefusal, RateLimits, Role, TreeRow,
};
use kernel::{AgentId, Timestamp};
use rusqlite::Connection;

use super::*;
use crate::persistence::migrations::SCRIPTS;
use crate::persistence::repositories::hold_repository::HoldRepository;

const FIRST_AGENT: u128 = 1;
const SECOND_AGENT: u128 = 2;
const FIRST_TEAM: &str = "00000000-0000-0000-0000-0000000000a1";
const SECOND_TEAM: &str = "00000000-0000-0000-0000-0000000000a2";
const PROJECT: &str = "00000000-0000-0000-0000-0000000000b1";
const PERSON_SINCE: i64 = 1_700_000_000_500;
const OFFICE_SINCE: i64 = 1_700_000_000_900;

fn new_connection() -> Connection {
    let connection = Connection::open_in_memory().expect("database");
    connection.execute_batch(&SCRIPTS.concat()).expect("schema");
    connection
}

fn agent_text(agent: u128) -> String {
    AgentId::from_u128(agent).as_uuid_text()
}

fn team_row(id: &str, name: &str, lead: u128, created_at: i64) -> TeamBackupRow {
    TeamBackupRow {
        id: id.to_owned(),
        name: name.to_owned(),
        project_id: (id == FIRST_TEAM).then(|| PROJECT.to_owned()),
        lead_agent_id: Some(agent_text(lead)),
        created_at,
    }
}

fn agent_hold(agent: u128, set_by: HoldSetter, reason: Option<&str>, since: i64) -> Hold {
    Hold {
        scope: HoldScope::Agent(AgentId::from_u128(agent)),
        set_by,
        since: Timestamp::from_unix_millis(since),
        reason: reason.map(str::to_owned),
    }
}

fn sample_rows() -> HierarchyBackupRows {
    HierarchyBackupRows {
        teams: vec![
            team_row(SECOND_TEAM, "Zeta", SECOND_AGENT, 20),
            team_row(FIRST_TEAM, "Alpha", FIRST_AGENT, 10),
        ],
        members: vec![
            MemberBackupRow {
                agent_id: agent_text(SECOND_AGENT),
                team_id: SECOND_TEAM.to_owned(),
                joined_at: 21,
            },
            MemberBackupRow {
                agent_id: agent_text(FIRST_AGENT),
                team_id: FIRST_TEAM.to_owned(),
                joined_at: 11,
            },
        ],
        agent_holds: vec![
            agent_hold(FIRST_AGENT, HoldSetter::User, None, PERSON_SINCE),
            agent_hold(
                SECOND_AGENT,
                HoldSetter::Office,
                Some("limit reached"),
                OFFICE_SINCE,
            ),
        ],
    }
}

fn write_in_transaction(
    connection: &mut Connection,
    rows: &HierarchyBackupRows,
) -> Result<(), HierarchyApplicationError> {
    let transaction = connection.transaction().expect("transaction");
    write(&transaction, rows)?;
    transaction.commit().expect("commit");
    Ok(())
}

#[test]
fn teams_and_members_round_trip_in_rowid_order() {
    let mut source = new_connection();
    let rows = sample_rows();
    write_in_transaction(&mut source, &rows).expect("write");

    assert_eq!(read(&source).expect("read"), rows);
}

#[test]
fn rows_read_from_one_database_write_into_another_unchanged() {
    let mut first = new_connection();
    write_in_transaction(&mut first, &sample_rows()).expect("write");
    let mut second = new_connection();

    write_in_transaction(&mut second, &read(&first).expect("read")).expect("copy");

    assert_eq!(read(&second).expect("read"), sample_rows());
}

#[test]
fn the_office_hold_is_not_read() {
    let connection = new_connection();
    connection
        .execute(
            "INSERT INTO hierarchy_holds (scope, set_by, reason, since) \
             VALUES ('office', 'user', 'maintenance', 5)",
            [],
        )
        .expect("office hold");

    assert_eq!(read(&connection).expect("read").agent_holds, Vec::new());
}

#[test]
fn a_hold_of_the_office_is_refused_on_write() {
    let mut connection = new_connection();
    let rows = HierarchyBackupRows {
        agent_holds: vec![Hold {
            scope: HoldScope::Office,
            set_by: HoldSetter::User,
            since: Timestamp::from_unix_millis(1),
            reason: None,
        }],
        ..HierarchyBackupRows::default()
    };

    assert!(write_in_transaction(&mut connection, &rows).is_err());
}

#[test]
fn holds_of_the_person_and_the_office_keep_reason_and_since() {
    let mut connection = new_connection();
    write_in_transaction(&mut connection, &sample_rows()).expect("write");

    let holds = read(&connection).expect("read").agent_holds;

    assert_eq!(holds[0].set_by, HoldSetter::User);
    assert_eq!(holds[0].reason, None);
    assert_eq!(holds[0].since, Timestamp::from_unix_millis(PERSON_SINCE));
    assert_eq!(holds[1].set_by, HoldSetter::Office);
    assert_eq!(holds[1].reason.as_deref(), Some("limit reached"));
    assert_eq!(holds[1].since, Timestamp::from_unix_millis(OFFICE_SINCE));
}

#[test]
fn kinds_present_names_teams_only_when_a_team_exists() {
    let mut connection = new_connection();
    assert_eq!(
        kinds_present(&connection).expect("kinds"),
        Vec::<&str>::new()
    );

    write_in_transaction(&mut connection, &sample_rows()).expect("write");

    assert_eq!(kinds_present(&connection).expect("kinds"), ["teams"]);
}

#[test]
fn holds_alone_do_not_make_the_office_non_empty() {
    let mut connection = new_connection();
    let rows = HierarchyBackupRows {
        agent_holds: sample_rows().agent_holds,
        ..HierarchyBackupRows::default()
    };
    write_in_transaction(&mut connection, &rows).expect("write");

    assert_eq!(
        kinds_present(&connection).expect("kinds"),
        Vec::<&str>::new()
    );
}

#[test]
fn a_failing_statement_leaves_the_database_as_it_was() {
    let mut connection = new_connection();
    let mut rows = sample_rows();
    // Same name key as the first team, so the second insert fails after the
    // first one succeeded.
    rows.teams[1].name = "ZETA".to_owned();

    assert!(write_in_transaction(&mut connection, &rows).is_err());

    assert_eq!(
        read(&connection).expect("read"),
        HierarchyBackupRows::default()
    );
}

struct FixedClock;

impl HoldClock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(PERSON_SINCE)
    }

    fn steady_now(&self) -> Timestamp {
        Timestamp::from_unix_millis(PERSON_SINCE)
    }
}

struct DefaultLimits;

impl RateLimitSource for DefaultLimits {
    fn limits(&self) -> RateLimits {
        RateLimits::default()
    }
}

struct SilentPorts;

impl HoldJournal for SilentPorts {
    fn held(&self, _hold: &Hold) {}
    fn released(&self, _scope: HoldScope) {}
    fn storage_failed(&self, _message: &str) {}
}

impl HoldNotifier for SilentPorts {
    fn auto_held(&self, _agent: AgentId, _limit: &LimitRefusal) {}
    fn resume_held(&self, _agent: AgentId, _reason: &str) {}
}

fn hold_service(connection: &Arc<Mutex<Connection>>) -> HoldService {
    HoldService::new(
        Arc::new(HoldRepository::new(Arc::clone(connection))) as Arc<dyn HoldStore>,
        Arc::new(DefaultLimits),
        Arc::new(SilentPorts),
        Arc::new(SilentPorts),
        Arc::new(FixedClock),
    )
    .expect("service")
}

fn member_row(agent: u128) -> TreeRow {
    TreeRow {
        agent_id: AgentId::from_u128(agent),
        name: agent.to_string(),
        role: Some(Role::Member),
        parent_agent_id: None,
        team_id: None,
    }
}

#[test]
fn reload_makes_a_written_hold_refuse_the_agent_and_show_in_the_list() {
    let shared = Arc::new(Mutex::new(new_connection()));
    let service = hold_service(&shared);
    let rows = [member_row(FIRST_AGENT)];
    let action = || {
        service.guard(
            AgentId::from_u128(FIRST_AGENT),
            AgentAction::Lifecycle,
            None,
            &rows,
        )
    };
    assert!(action().is_ok(), "not held yet");

    {
        let mut connection = shared.lock().expect("connection");
        let transaction = connection.transaction().expect("transaction");
        write(&transaction, &sample_rows()).expect("write");
        transaction.commit().expect("commit");
    }
    service
        .reload()
        .expect("reload after the connection guard is dropped");

    assert!(action().is_err(), "the written hold refuses the agent");
    let listed = service.list().agents;
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1].reason.as_deref(), Some("limit reached"));
}
