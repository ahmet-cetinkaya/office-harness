// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::Session;
use agent_domain::value_objects::{OfficeAdditions, SessionId};
use kernel::{AgentId, Timestamp};

use super::session_key_of;
use crate::common::interfaces::SessionStore;
use crate::test_support::MemorySessions;

fn stored_session(
    sessions: &MemorySessions,
    agent_id: AgentId,
    continued_from: Option<&Session>,
) -> Session {
    let session = Session::begin(
        SessionId::generate(),
        agent_id,
        None,
        continued_from.map(|earlier| earlier.id),
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(0),
    );
    sessions.insert(&session).expect("insert");
    session
}

#[test]
fn a_session_that_continues_nothing_is_the_key_of_its_conversation() {
    let sessions = MemorySessions::default();
    let session = stored_session(&sessions, AgentId::generate(), None);

    let key = session_key_of(&session, &sessions).expect("key");

    assert_eq!(key, session.id.to_string());
}

#[test]
fn a_chain_of_continues_has_the_key_of_its_first_session() {
    let sessions = MemorySessions::default();
    let agent_id = AgentId::generate();
    let first = stored_session(&sessions, agent_id, None);
    let second = stored_session(&sessions, agent_id, Some(&first));
    let third = stored_session(&sessions, agent_id, Some(&second));

    let key = session_key_of(&third, &sessions).expect("key");

    assert_eq!(key, first.id.to_string());
}

#[test]
fn a_chain_whose_first_row_is_gone_starts_at_its_earliest_stored_row() {
    let sessions = MemorySessions::default();
    let agent_id = AgentId::generate();
    let gone = Session::begin(
        SessionId::generate(),
        agent_id,
        None,
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(0),
    );
    let second = stored_session(&sessions, agent_id, Some(&gone));
    let third = stored_session(&sessions, agent_id, Some(&second));

    let key = session_key_of(&third, &sessions).expect("key");

    assert_eq!(key, second.id.to_string());
}

#[test]
fn a_cli_session_id_learned_later_keeps_the_key() {
    let sessions = MemorySessions::default();
    let session = stored_session(&sessions, AgentId::generate(), None);
    let before = session_key_of(&session, &sessions).expect("key");

    sessions
        .set_cli_session_id(session.id, "learned-late")
        .expect("cli id");
    let learned = sessions.find(session.id).expect("find").expect("session");

    assert_eq!(session_key_of(&learned, &sessions).expect("key"), before);
}
