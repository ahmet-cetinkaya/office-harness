// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_new_session_is_running_until_it_has_an_end() {
    let mut session = Session::begin(
        SessionId::generate(),
        AgentId::generate(),
        None,
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(1),
    );
    assert!(session.is_running());
    session.end(ExitResult::Code(0), Timestamp::from_unix_millis(2));
    assert!(!session.is_running());
}

#[test]
fn a_new_session_has_no_origin_until_it_is_marked() {
    let session = Session::begin(
        SessionId::generate(),
        AgentId::generate(),
        None,
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(1),
    );
    assert_eq!(
        (session.program.clone(), session.folder.clone()),
        (None, None)
    );

    let marked = session.with_origin(Some("claude".to_owned()), Some(PathBuf::from("/work")));

    assert_eq!(marked.program.as_deref(), Some("claude"));
    assert_eq!(marked.folder, Some(PathBuf::from("/work")));
}
