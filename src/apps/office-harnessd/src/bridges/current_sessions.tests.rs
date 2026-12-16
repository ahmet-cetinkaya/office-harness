// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use agent_domain::entities::Session;
use agent_domain::value_objects::{OfficeAdditions, SessionId};
use agent_infrastructure::persistence::{
    LEDGER_TABLE, PRE_MIGRATION_CHECKS, SCRIPTS, SessionRepository, SharedConnection,
};
use kernel::Timestamp;
use rusqlite::Connection;

use super::*;
use crate::bootstrap::run_migrations;

const FIRST: &str = "first";
const SECOND: &str = "second";

/// Each change a listener heard, with the agent's key read while it ran.
type Heard = Mutex<Vec<(SessionChanged, Option<String>)>>;

/// Every change the listener heard, read back by key while the listener
/// runs, which would deadlock if the map lock were still held.
fn heard_changes(current: &Arc<CurrentSessions>) -> Arc<Heard> {
    let heard = Arc::new(Heard::default());
    let reader = Arc::clone(current);
    let sink = Arc::clone(&heard);
    current.on_change(Arc::new(move |change: &SessionChanged| {
        let key_now = reader.key_of(change.agent_id);
        locked(&sink).push((change.clone(), key_now));
    }));
    heard
}

fn changes(heard: &Heard) -> Vec<SessionChanged> {
    locked(heard)
        .iter()
        .map(|(change, _)| change.clone())
        .collect()
}

#[test]
fn the_first_key_of_an_agent_and_a_continue_tell_nobody() {
    let current = Arc::new(CurrentSessions::default());
    let heard = heard_changes(&current);
    let agent_id = AgentId::generate();

    current.starting(agent_id, false);
    current.stored(agent_id, FIRST.to_owned());
    current.starting(agent_id, true);
    current.stored(agent_id, FIRST.to_owned());

    assert_eq!(current.key_of(agent_id).as_deref(), Some(FIRST));
    assert_eq!(changes(&heard), []);
}

#[test]
fn a_new_session_clears_the_key_at_starting_with_one_change_and_none_at_its_row() {
    let current = Arc::new(CurrentSessions::default());
    let heard = heard_changes(&current);
    let agent_id = AgentId::generate();
    current.stored(agent_id, FIRST.to_owned());

    current.starting(agent_id, false);
    let between = current.key_of(agent_id);
    current.stored(agent_id, SECOND.to_owned());

    assert_eq!(between, None);
    assert_eq!(current.key_of(agent_id).as_deref(), Some(SECOND));
    assert_eq!(
        changes(&heard),
        [SessionChanged {
            agent_id,
            from: FIRST.to_owned(),
            to: None,
        }]
    );
}

#[test]
fn a_continue_keeps_the_key_through_starting() {
    let current = Arc::new(CurrentSessions::default());
    let agent_id = AgentId::generate();
    current.stored(agent_id, FIRST.to_owned());

    current.starting(agent_id, true);

    assert_eq!(current.key_of(agent_id).as_deref(), Some(FIRST));
}

#[test]
fn a_key_replaced_by_another_tells_the_listeners_after_the_map_lock_is_released() {
    let current = Arc::new(CurrentSessions::default());
    let heard = heard_changes(&current);
    let agent_id = AgentId::generate();
    current.stored(agent_id, FIRST.to_owned());

    current.stored(agent_id, SECOND.to_owned());

    let heard = locked(&heard).clone();
    assert_eq!(
        heard,
        [(
            SessionChanged {
                agent_id,
                from: FIRST.to_owned(),
                to: Some(SECOND.to_owned()),
            },
            Some(SECOND.to_owned()),
        )]
    );
}

fn session_store() -> SessionRepository {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, PRE_MIGRATION_CHECKS)
        .expect("agent tables");
    // The sessions need no agent rows behind them for this read.
    connection
        .execute_batch("PRAGMA foreign_keys = OFF")
        .expect("pragma");
    SessionRepository::new(SharedConnection::new(connection))
}

fn stored_session(
    sessions: &SessionRepository,
    agent_id: AgentId,
    millis: i64,
    continued_from: Option<&Session>,
) -> Session {
    let session = Session::begin(
        SessionId::generate(),
        agent_id,
        None,
        continued_from.map(|earlier| earlier.id),
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(millis),
    );
    sessions.insert(&session).expect("insert");
    session
}

#[test]
fn the_keys_read_at_a_server_start_equal_the_keys_learned_before_it() {
    let sessions = session_store();
    let learned = CurrentSessions::default();
    let continued = AgentId::generate();
    let renewed = AgentId::generate();
    let never_started = AgentId::generate();
    let first = stored_session(&sessions, continued, 10, None);
    stored_session(&sessions, continued, 20, Some(&first));
    learned.stored(continued, first.id.to_string());
    let old = stored_session(&sessions, renewed, 10, None);
    learned.stored(renewed, old.id.to_string());
    let new = stored_session(&sessions, renewed, 20, None);
    learned.starting(renewed, false);
    learned.stored(renewed, new.id.to_string());

    let read =
        CurrentSessions::read_from([continued, renewed, never_started], &sessions).expect("read");

    for agent_id in [continued, renewed, never_started] {
        assert_eq!(read.key_of(agent_id), learned.key_of(agent_id));
    }
    assert_eq!(read.key_of(continued), Some(first.id.to_string()));
    assert_eq!(read.key_of(never_started), None);
}
