// SPDX-License-Identifier: AGPL-3.0-or-later

use std::any::Any;
use std::collections::HashMap;

use keyring_core::Entry;
use keyring_core::api::CredentialStoreApi;

use super::*;

/// A keyring program that forgets every session when it restarts.
#[derive(Debug, Default)]
struct KeyringProgram {
    is_running: bool,
    is_locked: bool,
    starts: usize,
    sessions: usize,
    requests: usize,
}

type SharedProgram = Arc<Mutex<KeyringProgram>>;

/// A session with the program, which knows it until the next start.
#[derive(Debug)]
struct Session {
    program: SharedProgram,
    start: usize,
}

impl CredentialStoreApi for Session {
    fn vendor(&self) -> String {
        "test".to_owned()
    }

    fn id(&self) -> String {
        self.start.to_string()
    }

    fn build(&self, _: &str, _: &str, _: Option<&HashMap<&str, &str>>) -> Result<Entry> {
        unreachable!("the tests ask the store itself")
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn platform_failure() -> Error {
    Error::PlatformFailure("no such session".into())
}

/// Asks the program over this session, as a request for the store key does.
fn answer(store: &CredentialStore) -> Result<&'static str> {
    let session: &Session = store.as_any().downcast_ref().expect("a session");
    let mut program = session.program.lock().expect("lock");
    program.requests += 1;
    if !program.is_running || program.starts != session.start {
        return Err(platform_failure());
    }
    if program.is_locked {
        return Err(Error::NoStorageAccess("locked".into()));
    }
    Ok("the key")
}

fn start(program: &SharedProgram) {
    let mut program = program.lock().expect("lock");
    program.is_running = true;
    program.starts += 1;
}

fn connection_to(program: &SharedProgram, has_session: bool) -> KeyringConnection {
    let program = Arc::clone(program);
    let connect = move || -> Result<Arc<CredentialStore>> {
        let mut state = program.lock().expect("lock");
        if !state.is_running {
            return Err(platform_failure());
        }
        state.sessions += 1;
        Ok(Arc::new(Session {
            program: Arc::clone(&program),
            start: state.starts,
        }))
    };
    KeyringConnection::new(Box::new(connect), has_session)
}

#[test]
fn a_restarted_keyring_answers_the_next_request() {
    let program = SharedProgram::default();
    start(&program);
    let connection = connection_to(&program, true);
    assert_eq!(connection.ask(answer).expect("before"), "the key");

    start(&program);

    assert_eq!(connection.ask(answer).expect("after"), "the key");
    assert_eq!(connection.ask(answer).expect("again"), "the key");
    assert_eq!(program.lock().expect("lock").sessions, 2);
}

#[test]
fn a_keyring_that_starts_after_the_first_request_answers_the_next_one() {
    let program = SharedProgram::default();
    let connection = connection_to(&program, true);
    assert!(connection.ask(answer).is_err());

    start(&program);

    assert_eq!(connection.ask(answer).expect("after"), "the key");
}

#[test]
fn a_keyring_that_stops_is_an_error_until_it_runs_again() {
    let program = SharedProgram::default();
    start(&program);
    let connection = connection_to(&program, true);
    connection.ask(answer).expect("before");

    program.lock().expect("lock").is_running = false;
    assert!(matches!(
        connection.ask(answer),
        Err(Error::PlatformFailure(_))
    ));

    start(&program);
    assert_eq!(connection.ask(answer).expect("after"), "the key");
}

#[test]
fn a_locked_keyring_is_asked_once_and_keeps_its_session() {
    let program = SharedProgram::default();
    start(&program);
    program.lock().expect("lock").is_locked = true;
    let connection = connection_to(&program, true);

    assert!(matches!(
        connection.ask(answer),
        Err(Error::NoStorageAccess(_))
    ));

    let mut state = program.lock().expect("lock");
    assert_eq!((state.sessions, state.requests), (1, 1));
    state.is_locked = false;
    drop(state);
    assert_eq!(connection.ask(answer).expect("unlocked"), "the key");
}

#[test]
fn a_keyring_without_sessions_is_never_asked_twice_for_one_request() {
    let program = SharedProgram::default();
    start(&program);
    let connection = connection_to(&program, false);
    connection.ask(answer).expect("before");
    start(&program);

    assert!(connection.ask(answer).is_err());

    assert_eq!(program.lock().expect("lock").requests, 2);
}
