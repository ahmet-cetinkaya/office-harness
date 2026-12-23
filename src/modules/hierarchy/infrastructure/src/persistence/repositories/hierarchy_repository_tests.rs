// SPDX-License-Identifier: AGPL-3.0-or-later

//! Repository tests against an in-memory database. The fixture runs the
//! real migration SQL (this crate's own plus the agent module's, included
//! verbatim), so the schema the tests see is the schema the server runs.

use std::sync::{Arc, Mutex};

use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_application::common::interfaces::{
    ArchiveStore, HierarchyStore, HoldStore, PlaceChangeStore, PlaceChangeWrite, RestoreWrite,
    TeamNameStore,
};
use hierarchy_domain::entities::TeamId;
use hierarchy_domain::value_objects::{Role, TeamName};
use hierarchy_domain::{Hold, HoldScope, HoldSetter, RestoredPlace, Team, TreeRow};
use kernel::{AgentId, ArchiveSetId, Timestamp};
use rusqlite::{Connection, params};

use super::hierarchy_repository::HierarchyRepository;
use super::hold_repository::HoldRepository;
use crate::persistence::migrations::SCRIPTS;
use crate::services::agent_places::AgentPlaces;

/// The creation time the tests give a new team.
const CREATED_AT: i64 = 1_700_000_000_000;

/// The team table the migration owns, plus the agent module's own
/// `agent_agents` migrations run verbatim, so the fixture cannot drift
/// from the real schema: the SQL is included from the agent crate's files
/// at compile time, not copied by hand.
fn schema() -> String {
    schema_with(SCRIPTS)
}

/// The schema as `schema` builds it, with the hierarchy scripts given.
fn schema_with(hierarchy_scripts: &[&str]) -> String {
    let mut script = hierarchy_scripts.concat();
    for migration in [
        include_str!(
            "../../../../../agent/infrastructure/src/persistence/migrations/0001_machines_projects_agents.sql"
        ),
        include_str!(
            "../../../../../agent/infrastructure/src/persistence/migrations/0002_settings.sql"
        ),
        include_str!(
            "../../../../../agent/infrastructure/src/persistence/migrations/0003_additions_and_sessions.sql"
        ),
        include_str!(
            "../../../../../agent/infrastructure/src/persistence/migrations/0004_name_key_nocase.sql"
        ),
        include_str!(
            "../../../../../agent/infrastructure/src/persistence/migrations/0005_hierarchy_columns.sql"
        ),
        include_str!(
            "../../../../../agent/infrastructure/src/persistence/migrations/0015_agent_archive.sql"
        ),
    ] {
        script.push_str(migration);
    }
    script
}

/// The shared database behind the repository, so a test can read state
/// through the same lock the store uses.
fn database() -> Arc<Mutex<Connection>> {
    let connection = Connection::open_in_memory().expect("database");
    connection.execute_batch(&schema()).expect("schema");
    Arc::new(Mutex::new(connection))
}

fn agent(connection: &Connection, id: &AgentId, name: &str) {
    connection
        .execute(
            "INSERT OR IGNORE INTO agent_machines (id, name) VALUES ('machine', 'The Machine')",
            [],
        )
        .expect("machine row");
    connection
        .execute(
            "INSERT INTO agent_agents (id, name, name_key, command, machine_id, status, created_at) \
             VALUES (?1, ?2, ?3, 'cli', 'machine', 'stopped', 0)",
            params![id.as_uuid_text(), name, name.to_lowercase()],
        )
        .expect("agent row");
}

fn team(connection: &Connection, id: &TeamId, lead: &AgentId) {
    connection
        .execute(
            "INSERT INTO hierarchy_teams (id, name, name_key, lead_agent_id) \
             VALUES (?1, 'The Team', 'the team', ?2)",
            params![id.as_uuid_text(), lead.as_uuid_text()],
        )
        .expect("team row");
}

fn repository(shared: &Arc<Mutex<Connection>>) -> HierarchyRepository {
    HierarchyRepository::new(Arc::clone(shared), AgentPlaces::new())
}

/// The place columns, the membership row, and the team's seat together or
/// not at all: a failure between the writes leaves no partial placement.
#[test]
fn a_failed_lead_placement_writes_nothing() {
    let shared = database();
    let seated = AgentId::generate();
    let lead = AgentId::generate();
    let team_id = TeamId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &seated, "Sid");
        agent(&connection, &lead, "Bo");
        team(&connection, &team_id, &seated);
        // The failure lands on the lead-seat UPDATE, after the place
        // columns and the membership row are already written: a trigger
        // aborts exactly that statement.
        connection
            .execute_batch(
                "CREATE TEMP TRIGGER refuse_seat_change BEFORE UPDATE OF lead_agent_id \
                 ON hierarchy_teams BEGIN SELECT RAISE(ABORT, 'seat write refused'); END;",
            )
            .expect("trigger");
    }

    let placed = repository(&shared).place_agent(lead, Some(Role::Lead), None, Some(team_id));
    // The failure is the seat UPDATE's own refusal, not an earlier write:
    // the test proves a mid-transaction rollback, not just any error.
    let error = placed.expect_err("the seat UPDATE fails");
    let HierarchyApplicationError::Storage(message) = &error else {
        panic!("the seat refusal reaches the store as Storage: {error}");
    };
    assert!(message.contains("seat write refused"), "{message}");

    let connection = shared.lock().expect("database");
    // The place-column UPDATE and the membership INSERT ran before the
    // failing one; the transaction rolled both back, so no part of the
    // placement survived and the seated lead keeps the seat.
    let placed_row: Option<String> = connection
        .query_row(
            "SELECT role FROM agent_agents WHERE id = ?1",
            params![lead.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("the agent row");
    let member: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM hierarchy_team_members WHERE agent_id = ?1",
            params![lead.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("members");
    let seat: String = connection
        .query_row(
            "SELECT lead_agent_id FROM hierarchy_teams WHERE id = ?1",
            params![team_id.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("the team row");
    assert_eq!(placed_row, None);
    assert_eq!(member, 0);
    assert_eq!(seat, seated.as_uuid_text());
}

/// A failure on the lead's place write, the last of the three writes, rolls
/// back the team row and the membership row written before it.
#[test]
fn a_failed_team_save_leaves_no_team_and_no_membership() {
    let shared = database();
    let lead = AgentId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &lead, "Bo");
        connection
            .execute_batch(
                "CREATE TEMP TRIGGER refuse_place BEFORE UPDATE OF role ON agent_agents \
                 BEGIN SELECT RAISE(ABORT, 'place write refused'); END;",
            )
            .expect("trigger");
    }
    let store = repository(&shared);
    let team = hierarchy_domain::Team::new(
        hierarchy_domain::TeamName::parse("Core").expect("name"),
        None,
        lead,
        Timestamp::from_unix_millis(CREATED_AT),
    );

    let error = store
        .save_team_and_place_lead(&team, None)
        .expect_err("the place write fails");

    let HierarchyApplicationError::Storage(message) = &error else {
        panic!("the refusal reaches the store as Storage: {error}");
    };
    assert!(message.contains("place write refused"), "{message}");
    let connection = shared.lock().expect("database");
    let count = |table: &str| -> i64 {
        connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .expect("count")
    };
    assert_eq!(count("hierarchy_teams"), 0);
    assert_eq!(count("hierarchy_team_members"), 0);
}

/// The green path still seats the lead in the same transaction.
#[test]
fn a_lead_placement_seats_the_lead_in_the_same_write() {
    let shared = database();
    let seated = AgentId::generate();
    let lead = AgentId::generate();
    let team_id = TeamId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &seated, "Sid");
        agent(&connection, &lead, "Bo");
        team(&connection, &team_id, &seated);
    }

    repository(&shared)
        .place_agent(lead, Some(Role::Lead), None, Some(team_id))
        .expect("placement");

    let connection = shared.lock().expect("database");
    let seat: String = connection
        .query_row(
            "SELECT lead_agent_id FROM hierarchy_teams WHERE id = ?1",
            params![team_id.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("the team row");
    let member: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM hierarchy_team_members WHERE agent_id = ?1",
            params![lead.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("members");
    assert_eq!(seat, lead.as_uuid_text());
    assert_eq!(member, 1);
}

/// A caller that holds the tree exclusion writes the team through the held
/// variants; a second take of the same exclusion would never return, so the
/// finished test is the proof.
#[test]
fn the_held_variants_write_and_delete_a_team_under_the_callers_exclusion() {
    let shared = database();
    let lead = AgentId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &lead, "Bo");
    }
    let store = repository(&shared);
    let team = hierarchy_domain::Team::new(
        hierarchy_domain::TeamName::parse("Core").expect("name"),
        None,
        lead,
        Timestamp::from_unix_millis(CREATED_AT),
    );

    let held = store.tree_exclusion();
    store
        .save_team_and_place_lead_held(&held, &team, None)
        .expect("saved");
    let teams_after_save = store.snapshot().expect("snapshot").teams.len();
    store
        .delete_team_and_unplace_held(&held, team.id())
        .expect("deleted");
    drop(held);

    assert_eq!(teams_after_save, 1);
    let after = store.snapshot().expect("snapshot");
    assert_eq!(after.teams.len(), 0);
    assert_eq!(after.rows.len(), 0, "the lead left the hierarchy");
}

/// The existing methods still take the exclusion themselves, so their callers
/// do not change.
#[test]
fn the_plain_team_writes_take_the_exclusion_themselves() {
    let shared = database();
    let lead = AgentId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &lead, "Bo");
    }
    let store = repository(&shared);
    let team = hierarchy_domain::Team::new(
        hierarchy_domain::TeamName::parse("Core").expect("name"),
        None,
        lead,
        Timestamp::from_unix_millis(CREATED_AT),
    );

    store.save_team_and_place_lead(&team, None).expect("saved");
    store.delete_team_and_unplace(team.id()).expect("deleted");

    assert_eq!(store.snapshot().expect("snapshot").teams.len(), 0);
}

fn parent_of(connection: &Connection, id: &AgentId) -> Option<String> {
    connection
        .query_row(
            "SELECT parent_agent_id FROM agent_agents WHERE id = ?1",
            params![id.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("the agent row")
}

/// 0002 A5: teams can exist before the CEO; when the CEO is placed, the
/// leads that have no parent move under it, and a member keeps its lead.
#[test]
fn placing_a_ceo_moves_the_parentless_leads_under_it() {
    let shared = database();
    let (lead, member, ceo) = (
        AgentId::generate(),
        AgentId::generate(),
        AgentId::generate(),
    );
    let team_id = TeamId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &lead, "Lea");
        agent(&connection, &member, "Mo");
        agent(&connection, &ceo, "Cy");
        team(&connection, &team_id, &lead);
    }
    let store = repository(&shared);
    store
        .place_agent(lead, Some(Role::Lead), None, Some(team_id))
        .expect("the lead");
    store
        .place_agent(member, Some(Role::Member), Some(lead), Some(team_id))
        .expect("the member");

    store
        .place_agent(ceo, Some(Role::Ceo), None, None)
        .expect("the CEO");

    let connection = shared.lock().expect("database");
    assert_eq!(parent_of(&connection, &lead), Some(ceo.as_uuid_text()));
    assert_eq!(parent_of(&connection, &member), Some(lead.as_uuid_text()));
    assert_eq!(parent_of(&connection, &ceo), None);
}

/// The adoption is part of the CEO's placement: when the placement fails,
/// no lead moves.
#[test]
fn a_failed_ceo_placement_moves_no_lead() {
    let shared = database();
    let (lead, ceo) = (AgentId::generate(), AgentId::generate());
    let team_id = TeamId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &lead, "Lea");
        agent(&connection, &ceo, "Cy");
        team(&connection, &team_id, &lead);
    }
    let store = repository(&shared);
    store
        .place_agent(lead, Some(Role::Lead), None, Some(team_id))
        .expect("the lead");
    {
        let connection = shared.lock().expect("database");
        // The failure lands on the adoption UPDATE, after the CEO's own
        // place write in the same transaction.
        connection
            .execute_batch(
                "CREATE TEMP TRIGGER refuse_adoption BEFORE UPDATE OF parent_agent_id \
                 ON agent_agents WHEN OLD.role = 'lead' \
                 BEGIN SELECT RAISE(ABORT, 'adoption refused'); END;",
            )
            .expect("trigger");
    }

    let error = store
        .place_agent(ceo, Some(Role::Ceo), None, None)
        .expect_err("the adoption fails");

    assert!(error.to_string().contains("adoption refused"), "{error}");
    let connection = shared.lock().expect("database");
    assert_eq!(parent_of(&connection, &lead), None);
    let ceo_role: Option<String> = connection
        .query_row(
            "SELECT role FROM agent_agents WHERE id = ?1",
            params![ceo.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("the CEO row");
    assert_eq!(ceo_role, None);
}

/// D14: a stored team reads back the time it was saved with.
#[test]
fn a_saved_team_reads_back_its_creation_time() {
    let shared = database();
    let lead = AgentId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &lead, "Bo");
    }
    let store = repository(&shared);
    let team = hierarchy_domain::Team::new(
        hierarchy_domain::TeamName::parse("Core").expect("name"),
        None,
        lead,
        Timestamp::from_unix_millis(CREATED_AT),
    );

    store.save_team_and_place_lead(&team, None).expect("saved");

    let teams = store.snapshot().expect("snapshot").teams;
    assert_eq!(teams.len(), 1);
    assert_eq!(teams[0].created_at().as_unix_millis(), CREATED_AT);
}

/// D14: teams made before the column keep their order (their rowid becomes
/// their creation time) and a team made after it sorts last.
/// The index of `0003_team_created_at.sql` in `SCRIPTS`, which later scripts
/// follow.
const TEAM_CREATED_AT_SCRIPT: usize = 2;

#[test]
fn teams_made_before_the_column_keep_their_order_and_a_new_team_sorts_last() {
    let connection = Connection::open_in_memory().expect("database");
    let (before_column, column_and_later) = SCRIPTS.split_at(TEAM_CREATED_AT_SCRIPT);
    let column_script = &column_and_later[..1];
    connection
        .execute_batch(&schema_with(before_column))
        .expect("schema before the column");
    let leads = [
        AgentId::generate(),
        AgentId::generate(),
        AgentId::generate(),
    ];
    for (position, lead) in leads.iter().enumerate() {
        agent(&connection, lead, &format!("Lead {position}"));
        connection
            .execute(
                "INSERT INTO hierarchy_teams (id, name, name_key, lead_agent_id) \
                 VALUES (?1, ?2, ?2, ?3)",
                params![
                    TeamId::generate().as_uuid_text(),
                    format!("team {position}"),
                    lead.as_uuid_text()
                ],
            )
            .expect("team row");
    }
    connection
        .execute_batch(column_script[0])
        .expect("the migration");
    let new_lead = AgentId::generate();
    agent(&connection, &new_lead, "New Lead");
    let shared = Arc::new(Mutex::new(connection));
    let new_team = hierarchy_domain::Team::new(
        hierarchy_domain::TeamName::parse("team 3").expect("name"),
        None,
        new_lead,
        Timestamp::from_unix_millis(CREATED_AT),
    );

    repository(&shared)
        .save_team_and_place_lead(&new_team, None)
        .expect("saved");

    let mut teams = repository(&shared).snapshot().expect("snapshot").teams;
    assert_eq!(teams.len(), 4);
    let stored_order: Vec<String> = teams
        .iter()
        .map(|team| team.name().display().to_owned())
        .collect();
    teams.sort_by_key(hierarchy_domain::Team::created_at);
    let time_order: Vec<String> = teams
        .iter()
        .map(|team| team.name().display().to_owned())
        .collect();
    assert_eq!(time_order, stored_order);
    assert_eq!(time_order, ["team 0", "team 1", "team 2", "team 3"]);
    assert_eq!(teams[0].created_at().as_unix_millis(), 1);
    assert!(teams[2].created_at() < teams[3].created_at());
}

/// An agent move as the place-change service writes it: the member joins
/// the second team under its lead and keeps a hold of its own.
fn member_move(member: AgentId, lead: AgentId, team_id: TeamId) -> PlaceChangeWrite {
    PlaceChangeWrite {
        rows: vec![TreeRow {
            agent_id: member,
            name: "Mo".to_owned(),
            role: Some(Role::Member),
            parent_agent_id: Some(lead),
            team_id: Some(team_id),
        }],
        teams: Vec::new(),
        deleted_team: None,
        kept_holds: vec![Hold {
            scope: HoldScope::Agent(member),
            set_by: HoldSetter::User,
            since: Timestamp::from_unix_millis(CREATED_AT),
            reason: Some("kept on a change of place".to_owned()),
        }],
    }
}

/// Two teams, each with its lead, and a member placed in the first one.
fn two_teams(shared: &Arc<Mutex<Connection>>) -> (AgentId, AgentId, TeamId, TeamId) {
    let first_lead = AgentId::generate();
    let second_lead = AgentId::generate();
    let member = AgentId::generate();
    let first = TeamId::generate();
    let second = TeamId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &first_lead, "Fi");
        agent(&connection, &second_lead, "Se");
        agent(&connection, &member, "Mo");
        team(&connection, &first, &first_lead);
        connection
            .execute(
                "INSERT INTO hierarchy_teams (id, name, name_key, lead_agent_id) \
                 VALUES (?1, 'Second', 'second', ?2)",
                params![second.as_uuid_text(), second_lead.as_uuid_text()],
            )
            .expect("second team row");
    }
    repository(shared)
        .place_agent(member, Some(Role::Member), Some(first_lead), Some(first))
        .expect("the first placement");
    (member, second_lead, first, second)
}

fn member_teams(shared: &Arc<Mutex<Connection>>, member: AgentId) -> Vec<String> {
    let connection = shared.lock().expect("database");
    connection
        .prepare("SELECT team_id FROM hierarchy_team_members WHERE agent_id = ?1")
        .and_then(|mut statement| {
            statement
                .query_map(params![member.as_uuid_text()], |row| row.get(0))
                .and_then(|ids| ids.collect())
        })
        .expect("the ledger rows")
}

fn hold_count(shared: &Arc<Mutex<Connection>>) -> i64 {
    let connection = shared.lock().expect("database");
    connection
        .query_row("SELECT COUNT(*) FROM hierarchy_holds", [], |row| row.get(0))
        .expect("the hold count")
}

fn member_row(store: &HierarchyRepository, member: AgentId) -> TreeRow {
    store
        .snapshot()
        .expect("the snapshot")
        .rows
        .into_iter()
        .find(|row| row.agent_id == member)
        .expect("the member row")
}

#[test]
fn a_place_change_moves_the_ledger_row_and_saves_the_kept_hold() {
    let shared = database();
    let (member, second_lead, _first, second) = two_teams(&shared);
    let store = repository(&shared);

    store
        .write_place_change_held(
            &store.tree_exclusion(),
            &member_move(member, second_lead, second),
        )
        .expect("the place change");

    let moved = member_row(&store, member);
    assert_eq!(moved.parent_agent_id, Some(second_lead));
    assert_eq!(moved.team_id, Some(second));
    assert_eq!(member_teams(&shared, member), vec![second.as_uuid_text()]);
    assert_eq!(hold_count(&shared), 1);
}

#[test]
fn a_failed_kept_hold_write_leaves_the_places_as_they_were() {
    let shared = database();
    let (member, second_lead, first, second) = two_teams(&shared);
    shared
        .lock()
        .expect("database")
        .execute_batch(
            "CREATE TEMP TRIGGER refuse_hold BEFORE INSERT ON hierarchy_holds \
             BEGIN SELECT RAISE(ABORT, 'hold write refused'); END;",
        )
        .expect("trigger");
    let store = repository(&shared);

    let error = store
        .write_place_change_held(
            &store.tree_exclusion(),
            &member_move(member, second_lead, second),
        )
        .expect_err("the hold write fails");

    assert!(error.to_string().contains("hold write refused"), "{error}");
    assert_eq!(member_row(&store, member).team_id, Some(first));
    assert_eq!(member_teams(&shared, member), vec![first.as_uuid_text()]);
    assert_eq!(hold_count(&shared), 0);
}

#[test]
fn a_place_change_deletes_the_team_and_rewrites_a_moved_team() {
    let shared = database();
    let (member, _second_lead, first, second) = two_teams(&shared);
    let store = repository(&shared);
    let second_team = store
        .snapshot()
        .expect("the snapshot")
        .teams
        .into_iter()
        .find(|team| team.id() == second)
        .expect("the second team");
    let moved_team = hierarchy_domain::Team::stored(
        second,
        second_team.name().clone(),
        None,
        member,
        second_team.created_at(),
    );
    let write = PlaceChangeWrite {
        teams: vec![moved_team],
        deleted_team: Some(first),
        ..PlaceChangeWrite::default()
    };

    store
        .write_place_change_held(&store.tree_exclusion(), &write)
        .expect("the place change");

    let teams = store.snapshot().expect("the snapshot").teams;
    assert_eq!(teams.len(), 1);
    assert_eq!(teams[0].lead_agent_id(), Some(member));
    assert_eq!(member_teams(&shared, member), Vec::<String>::new());
}

#[test]
fn a_team_rename_writes_the_name_and_its_case_free_key() {
    let shared = database();
    let (_member, _second_lead, first, _second) = two_teams(&shared);
    let store = repository(&shared);
    let name = hierarchy_domain::value_objects::TeamName::parse("Frontend").expect("name");

    store
        .rename_team_held(&store.tree_exclusion(), first, &name)
        .expect("the rename");

    assert_eq!(store.team_name_of(first).expect("the name"), Some(name));
    assert!(store.team_name_taken("frontend").expect("the key"));
}

/// A lead with a member in a team, placed through the store, as the tree shows
/// them before any archive.
fn lead_with_member(shared: &Arc<Mutex<Connection>>) -> (AgentId, AgentId, TeamId) {
    let (lead, member) = (AgentId::generate(), AgentId::generate());
    let team_id = TeamId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &lead, "Lea");
        agent(&connection, &member, "Mo");
        team(&connection, &team_id, &lead);
    }
    let store = repository(shared);
    store
        .place_agent(lead, Some(Role::Lead), None, Some(team_id))
        .expect("the lead");
    store
        .place_agent(member, Some(Role::Member), Some(lead), Some(team_id))
        .expect("the member");
    (lead, member, team_id)
}

fn archive(shared: &Arc<Mutex<Connection>>, agents: &[AgentId], set_id: ArchiveSetId) {
    let connection = shared.lock().expect("database");
    for agent_id in agents {
        AgentPlaces::new()
            .write_archive_marks(
                &connection,
                *agent_id,
                Timestamp::from_unix_millis(CREATED_AT),
                set_id,
            )
            .expect("archive marks");
    }
}

#[test]
fn an_archived_lead_and_its_members_leave_the_tree_and_its_team_leaves_the_teams() {
    let shared = database();
    let (lead, member, _team) = lead_with_member(&shared);
    let store = repository(&shared);
    assert_eq!(store.snapshot().expect("snapshot").rows.len(), 2);

    archive(&shared, &[lead, member], ArchiveSetId::generate());

    let snapshot = store.snapshot().expect("snapshot");
    assert!(snapshot.rows.is_empty(), "no archived row in the tree");
    assert!(snapshot.teams.is_empty(), "no archived team in the teams");
}

#[test]
fn the_archived_read_returns_the_agents_with_their_last_place_and_the_archived_team() {
    let shared = database();
    let (lead, member, team_id) = lead_with_member(&shared);
    let set_id = ArchiveSetId::generate();
    archive(&shared, &[lead, member], set_id);

    let archived = repository(&shared).archived().expect("archived");

    assert_eq!(archived.agents.len(), 2);
    let member_row = archived
        .agents
        .iter()
        .find(|archived| archived.row.agent_id == member)
        .expect("the member");
    assert_eq!(member_row.row.role, Some(Role::Member));
    assert_eq!(member_row.row.parent_agent_id, Some(lead));
    assert_eq!(member_row.row.team_id, Some(team_id));
    assert_eq!(member_row.set_id, set_id);
    assert_eq!(archived.teams.len(), 1);
    assert_eq!(archived.teams[0].id(), team_id);
    assert_eq!(archived.teams[0].lead_agent_id(), Some(lead));
}

#[test]
fn an_archived_agent_without_a_role_is_in_the_archived_read_only() {
    let shared = database();
    let loner = AgentId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &loner, "Lo");
    }
    archive(&shared, &[loner], ArchiveSetId::generate());

    let archived = repository(&shared).archived().expect("archived");

    assert_eq!(archived.agents.len(), 1);
    assert_eq!(archived.agents[0].row.agent_id, loner);
    assert_eq!(archived.agents[0].row.role, None);
    assert_eq!(archived.teams.len(), 0);
}

#[test]
fn the_names_of_an_archived_agent_and_an_archived_team_stay_taken() {
    let shared = database();
    let (lead, member, _team) = lead_with_member(&shared);
    archive(&shared, &[lead, member], ArchiveSetId::generate());

    assert!(
        repository(&shared)
            .team_name_taken("the team")
            .expect("the key")
    );
    let connection = shared.lock().expect("database");
    let duplicate = connection.execute(
        "INSERT INTO agent_agents (id, name, name_key, command, machine_id, status, created_at) \
         VALUES ('another', 'Lea', 'lea', 'cli', 'machine', 'stopped', 0)",
        [],
    );
    let refusal = duplicate.expect_err("the archived agent keeps its name key");
    assert!(refusal.to_string().contains("UNIQUE"), "{refusal}");
}

#[test]
fn the_archive_marks_stop_the_status_and_clearing_them_brings_the_agent_back_stopped() {
    let shared = database();
    let (lead, member, _team) = lead_with_member(&shared);
    {
        let connection = shared.lock().expect("database");
        connection
            .execute("UPDATE agent_agents SET status = 'working'", [])
            .expect("running");
    }
    archive(&shared, &[lead, member], ArchiveSetId::generate());
    let status_of = |id: &AgentId| -> String {
        shared
            .lock()
            .expect("database")
            .query_row(
                "SELECT status FROM agent_agents WHERE id = ?1",
                params![id.as_uuid_text()],
                |row| row.get(0),
            )
            .expect("status")
    };
    assert_eq!(status_of(&lead), "stopped");

    {
        let connection = shared.lock().expect("database");
        for agent_id in [lead, member] {
            AgentPlaces::new()
                .clear_archive_marks(&connection, agent_id)
                .expect("clear");
        }
    }

    let store = repository(&shared);
    assert_eq!(store.snapshot().expect("snapshot").rows.len(), 2);
    assert_eq!(store.snapshot().expect("snapshot").teams.len(), 1);
    assert_eq!(store.archived().expect("archived").agents.len(), 0);
    assert_eq!(status_of(&member), "stopped");
}

fn restored_place(
    agent_id: AgentId,
    role: Option<Role>,
    parent: Option<AgentId>,
    team: Option<TeamId>,
) -> RestoredPlace {
    RestoredPlace {
        agent_id,
        role,
        parent_agent_id: parent,
        team_id: team,
        reason: None,
    }
}

#[test]
fn a_restore_clears_the_marks_and_writes_the_places_in_one_transaction() {
    let shared = database();
    let (lead, member, team_id) = lead_with_member(&shared);
    archive(&shared, &[lead, member], ArchiveSetId::generate());
    let store = repository(&shared);
    let exclusion = store.tree_exclusion();

    store
        .write_restore_held(
            &exclusion,
            &RestoreWrite {
                places: vec![
                    restored_place(lead, Some(Role::Lead), None, Some(team_id)),
                    restored_place(member, None, None, None),
                ],
            },
        )
        .expect("the restore");

    assert_eq!(store.archived().expect("archived").agents.len(), 0);
    let snapshot = store.snapshot().expect("snapshot");
    assert_eq!(snapshot.teams.len(), 1, "the team is active with its lead");
    assert_eq!(snapshot.rows.len(), 1, "the member has no role now");
    assert_eq!(snapshot.rows[0].agent_id, lead);
}

#[test]
fn a_restore_keeps_the_status_stopped_and_every_hold_of_the_agent() {
    let shared = database();
    let (lead, member, team_id) = lead_with_member(&shared);
    let store = repository(&shared);
    HoldRepository::new(Arc::clone(&shared))
        .save_hold(&Hold {
            scope: HoldScope::Agent(member),
            set_by: HoldSetter::User,
            since: Timestamp::from_unix_millis(CREATED_AT),
            reason: Some("check first".to_owned()),
        })
        .expect("the hold");
    archive(&shared, &[lead, member], ArchiveSetId::generate());
    let exclusion = store.tree_exclusion();

    store
        .write_restore_held(
            &exclusion,
            &RestoreWrite {
                places: vec![
                    restored_place(lead, Some(Role::Lead), None, Some(team_id)),
                    restored_place(member, Some(Role::Member), Some(lead), Some(team_id)),
                ],
            },
        )
        .expect("the restore");

    assert_eq!(hold_count(&shared), 1);
    let status: String = shared
        .lock()
        .expect("database")
        .query_row(
            "SELECT status FROM agent_agents WHERE id = ?1",
            params![member.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("status");
    assert_eq!(status, "stopped");
}

fn team_row_count(shared: &Arc<Mutex<Connection>>, table: &str) -> i64 {
    shared
        .lock()
        .expect("database")
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .expect("the row count")
}

#[test]
fn removing_the_teams_of_a_lead_removes_the_team_and_its_membership_rows_only() {
    let shared = database();
    let (lead, _member, _team) = lead_with_member(&shared);
    let other_lead = AgentId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &other_lead, "Zed");
        connection
            .execute(
                "INSERT INTO hierarchy_teams (id, name, name_key, lead_agent_id) \
                 VALUES ('other', 'Other', 'other', ?1)",
                params![other_lead.as_uuid_text()],
            )
            .expect("the other team");
        connection
            .execute(
                "INSERT INTO hierarchy_team_members (agent_id, team_id, joined_at) \
                 VALUES (?1, 'other', 0)",
                params![other_lead.as_uuid_text()],
            )
            .expect("the other membership");
    }
    let store = repository(&shared);
    let exclusion = store.tree_exclusion();

    store
        .delete_teams_led_by_held(&exclusion, &[lead])
        .expect("the removal");

    assert_eq!(team_row_count(&shared, "hierarchy_teams"), 1);
    let remaining: String = shared
        .lock()
        .expect("database")
        .query_row("SELECT lead_agent_id FROM hierarchy_teams", [], |row| {
            row.get(0)
        })
        .expect("the other team");
    assert_eq!(remaining, other_lead.as_uuid_text());
    assert_eq!(team_row_count(&shared, "hierarchy_team_members"), 1);
}

/// A CEO and a team lead made while the CEO is archived: the lead has no
/// parent, and the CEO is archived with its last place.
fn archived_ceo_and_a_parentless_lead(shared: &Arc<Mutex<Connection>>) -> (AgentId, AgentId) {
    let (ceo, lead) = (AgentId::generate(), AgentId::generate());
    let team_id = TeamId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &ceo, "Cy");
        agent(&connection, &lead, "Lea");
        team(&connection, &team_id, &lead);
    }
    let store = repository(shared);
    store
        .place_agent(ceo, Some(Role::Ceo), None, None)
        .expect("the CEO");
    archive(shared, &[ceo], ArchiveSetId::generate());
    store
        .place_agent(lead, Some(Role::Lead), None, Some(team_id))
        .expect("the lead");
    (ceo, lead)
}

#[test]
fn the_start_up_repair_leaves_a_parentless_lead_without_a_parent_while_the_only_ceo_is_archived() {
    let shared = database();
    let (_ceo, lead) = archived_ceo_and_a_parentless_lead(&shared);
    let store = repository(&shared);

    let moved = store.repair_parentless_places().expect("the repair");

    assert_eq!(moved, 0);
    assert_eq!(parent_of(&shared.lock().expect("database"), &lead), None);
}

#[test]
fn the_start_up_repair_counts_only_active_ceos_and_leaves_an_archived_lead_where_it_was() {
    let shared = database();
    let (_archived_ceo, lead) = archived_ceo_and_a_parentless_lead(&shared);
    let (active_ceo, archived_lead) = (AgentId::generate(), AgentId::generate());
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &active_ceo, "Cleo");
        agent(&connection, &archived_lead, "Ari");
        // Written as a store from before the repair left them: no placement
        // adopts the parentless leads here.
        connection
            .execute(
                "UPDATE agent_agents SET role = CASE id WHEN ?1 THEN 'ceo' ELSE 'lead' END \
                 WHERE id IN (?1, ?2)",
                params![active_ceo.as_uuid_text(), archived_lead.as_uuid_text()],
            )
            .expect("the roles");
    }
    archive(&shared, &[archived_lead], ArchiveSetId::generate());

    let moved = repository(&shared)
        .repair_parentless_places()
        .expect("the repair");

    let connection = shared.lock().expect("database");
    assert_eq!(moved, 1);
    assert_eq!(
        parent_of(&connection, &lead),
        Some(active_ceo.as_uuid_text())
    );
    assert_eq!(parent_of(&connection, &archived_lead), None);
}

#[test]
fn a_ceo_placed_after_a_lead_was_archived_leaves_that_lead_without_a_parent() {
    let shared = database();
    let (lead, _member, _team) = lead_with_member(&shared);
    archive(&shared, &[lead], ArchiveSetId::generate());
    let ceo = AgentId::generate();
    agent(&shared.lock().expect("database"), &ceo, "Cy");

    repository(&shared)
        .place_agent(ceo, Some(Role::Ceo), None, None)
        .expect("the CEO");

    assert_eq!(parent_of(&shared.lock().expect("database"), &lead), None);
}

#[test]
fn restoring_a_ceo_moves_the_parentless_active_leads_under_it_in_the_same_write() {
    let shared = database();
    let (ceo, lead) = archived_ceo_and_a_parentless_lead(&shared);
    let store = repository(&shared);
    let exclusion = store.tree_exclusion();

    store
        .write_restore_held(
            &exclusion,
            &RestoreWrite {
                places: vec![restored_place(ceo, Some(Role::Ceo), None, None)],
            },
        )
        .expect("the restore");

    assert_eq!(
        parent_of(&shared.lock().expect("database"), &lead),
        Some(ceo.as_uuid_text())
    );
}

#[test]
fn a_failed_adoption_after_a_ceo_restore_restores_nobody() {
    let shared = database();
    let (ceo, lead) = archived_ceo_and_a_parentless_lead(&shared);
    shared
        .lock()
        .expect("database")
        .execute_batch(
            "CREATE TEMP TRIGGER refuse_adoption BEFORE UPDATE OF parent_agent_id \
             ON agent_agents WHEN OLD.role = 'lead' \
             BEGIN SELECT RAISE(ABORT, 'adoption refused'); END;",
        )
        .expect("trigger");
    let store = repository(&shared);
    let exclusion = store.tree_exclusion();

    let error = store
        .write_restore_held(
            &exclusion,
            &RestoreWrite {
                places: vec![restored_place(ceo, Some(Role::Ceo), None, None)],
            },
        )
        .expect_err("the adoption fails");

    assert!(error.to_string().contains("adoption refused"), "{error}");
    assert_eq!(store.archived().expect("archived").agents.len(), 1);
    assert_eq!(parent_of(&shared.lock().expect("database"), &lead), None);
}

/// A team without a lead, saved as `team.create` without a lead saves it.
fn save_team_without_lead(store: &HierarchyRepository, name: &str) -> Team {
    let team = Team::new(
        TeamName::parse(name).expect("name"),
        None,
        None,
        Timestamp::from_unix_millis(CREATED_AT),
    );
    store
        .save_team_and_place_lead(&team, None)
        .expect("team without a lead");
    team
}

fn place_of(store: &HierarchyRepository, agent_id: AgentId) -> TreeRow {
    store
        .snapshot()
        .expect("snapshot")
        .rows
        .into_iter()
        .find(|row| row.agent_id == agent_id)
        .expect("a placed agent")
}

/// The table is built again with a lead that can be empty (0098 D2): every
/// team keeps its values and its place in the order.
#[test]
fn the_migration_keeps_every_team_and_its_order() {
    let connection = Connection::open_in_memory().expect("database");
    connection
        .execute_batch(&schema_with(&SCRIPTS[..4]))
        .expect("schema");
    for (id, name, created_at) in [("t2", "Beta", 20), ("t1", "Alpha", 10)] {
        connection
            .execute(
                "INSERT INTO hierarchy_teams \
                 (id, name, name_key, project_id, lead_agent_id, created_at) \
                 VALUES (?1, ?2, lower(?2), 'p', 'lead-' || ?1, ?3)",
                params![id, name, created_at],
            )
            .expect("team row");
    }

    connection.execute_batch(SCRIPTS[4]).expect("migration");

    let rows: Vec<(String, String, i64)> = connection
        .prepare("SELECT id, lead_agent_id, created_at FROM hierarchy_teams ORDER BY rowid")
        .and_then(|mut statement| {
            statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .and_then(Iterator::collect)
        })
        .expect("teams");
    assert_eq!(
        rows,
        [
            ("t2".to_owned(), "lead-t2".to_owned(), 20),
            ("t1".to_owned(), "lead-t1".to_owned(), 10)
        ]
    );
    connection
        .execute(
            "INSERT INTO hierarchy_teams (id, name, name_key, lead_agent_id) \
             VALUES ('t3', 'ALPHA', 'alpha', NULL)",
            [],
        )
        .expect_err("a team name stays unique");
}

#[test]
fn a_team_without_a_lead_is_in_the_active_list_and_not_in_the_archived_one() {
    let shared = database();
    let gone = AgentId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &gone, "Gus");
        connection
            .execute(
                "UPDATE agent_agents SET archived_at = 1, archive_set_id = ?1",
                params![ArchiveSetId::generate().as_uuid_text()],
            )
            .expect("archive");
    }
    let store = repository(&shared);
    let team = save_team_without_lead(&store, "Web");

    assert_eq!(store.snapshot().expect("snapshot").teams, [team]);
    assert_eq!(store.archived().expect("archived").teams, []);
    assert!(!store.team_name_is_archived("web").expect("read"));
    assert!(store.team_name_taken("web").expect("read"));
}

#[test]
fn a_team_without_a_lead_keeps_having_none_after_a_rename_and_a_delete_of_a_lead() {
    let shared = database();
    let lead = AgentId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &lead, "Bo");
    }
    let store = repository(&shared);
    let team = save_team_without_lead(&store, "Web");

    {
        let exclusion = store.tree_exclusion();
        store
            .rename_team_held(
                &exclusion,
                team.id(),
                &TeamName::parse("Docs").expect("name"),
            )
            .expect("rename");
        store
            .delete_teams_led_by_held(&exclusion, &[lead])
            .expect("delete");
    }

    let teams = store.snapshot().expect("snapshot").teams;
    assert_eq!(teams.len(), 1);
    assert_eq!(teams[0].name().display(), "Docs");
    assert_eq!(teams[0].lead_agent_id(), None);
}

#[test]
fn a_new_ceo_takes_the_members_that_have_no_parent() {
    let shared = database();
    let [ceo, member] = [AgentId::generate(), AgentId::generate()];
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &ceo, "Cy");
        agent(&connection, &member, "Mo");
    }
    let store = repository(&shared);
    let team = save_team_without_lead(&store, "Web");
    store
        .place_agent(member, Some(Role::Member), None, Some(team.id()))
        .expect("member");

    store
        .place_agent(ceo, Some(Role::Ceo), None, None)
        .expect("ceo");

    assert_eq!(place_of(&store, member).parent_agent_id, Some(ceo));
}

#[test]
fn a_lead_that_arrives_takes_every_active_member_of_its_team() {
    let shared = database();
    let [ceo, lead, member, temp, archived] = std::array::from_fn(|_| AgentId::generate());
    {
        let connection = shared.lock().expect("database");
        for (id, name) in [
            (&ceo, "Cy"),
            (&lead, "Bo"),
            (&member, "Mo"),
            (&temp, "Tu"),
            (&archived, "Al"),
        ] {
            agent(&connection, id, name);
        }
    }
    let store = repository(&shared);
    store
        .place_agent(ceo, Some(Role::Ceo), None, None)
        .expect("ceo");
    let team = save_team_without_lead(&store, "Web");
    for (id, parent) in [(member, ceo), (temp, member), (archived, ceo)] {
        store
            .place_agent(id, Some(Role::Member), Some(parent), Some(team.id()))
            .expect("member");
    }
    shared
        .lock()
        .expect("database")
        .execute(
            "UPDATE agent_agents SET archived_at = 1 WHERE id = ?1",
            params![archived.as_uuid_text()],
        )
        .expect("archive");

    store
        .place_agent(lead, Some(Role::Lead), Some(ceo), Some(team.id()))
        .expect("lead");

    assert_eq!(place_of(&store, member).parent_agent_id, Some(lead));
    assert_eq!(place_of(&store, temp).parent_agent_id, Some(member));
    let stored_parent: String = shared
        .lock()
        .expect("database")
        .query_row(
            "SELECT parent_agent_id FROM agent_agents WHERE id = ?1",
            params![archived.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("parent");
    assert_eq!(stored_parent, ceo.as_uuid_text());
    assert_eq!(
        store.snapshot().expect("snapshot").teams[0].lead_agent_id(),
        Some(lead)
    );
}

/// An office from before the archive can hold a team whose lead was deleted
/// (0044 O1). The start-up repair takes the gone lead off, so the team is one
/// without a lead and its member is under the CEO.
#[test]
fn the_start_up_repair_takes_a_deleted_lead_off_its_team() {
    let shared = database();
    let [ceo, member, gone] = std::array::from_fn(|_| AgentId::generate());
    let team_id = TeamId::generate();
    {
        let connection = shared.lock().expect("database");
        agent(&connection, &ceo, "Cy");
        agent(&connection, &member, "Mo");
        team(&connection, &team_id, &gone);
    }
    let store = repository(&shared);
    store
        .place_agent(ceo, Some(Role::Ceo), None, None)
        .expect("ceo");
    store
        .place_agent(member, Some(Role::Member), Some(gone), Some(team_id))
        .expect("member");

    store.repair_parentless_places().expect("the repair");

    assert_eq!(
        store.snapshot().expect("snapshot").teams[0].lead_agent_id(),
        None
    );
    assert_eq!(place_of(&store, member).parent_agent_id, Some(ceo));
}
