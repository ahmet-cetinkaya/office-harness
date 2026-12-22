// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_comment_id_reads_back_from_its_text() {
    let id = CommentId::generate();
    assert_eq!(id.to_string().parse::<CommentId>(), Ok(id));
    assert!("not-an-id".parse::<CommentId>().is_err());
}

#[test]
fn an_author_reads_back_from_its_stored_parts() {
    let agent = CommentAuthor::Agent {
        agent_id: "agent-1".to_owned(),
        name: "Ada".to_owned(),
    };
    assert_eq!(
        CommentAuthor::from_stored(agent.kind_text(), Some("agent-1"), Some("Ada")),
        Ok(agent)
    );
    assert_eq!(
        CommentAuthor::from_stored("person", None, None),
        Ok(CommentAuthor::Person)
    );
}

#[test]
fn an_agent_author_needs_its_id_and_name_and_no_other_kind_exists() {
    assert!(CommentAuthor::from_stored("agent", None, Some("Ada")).is_err());
    assert!(CommentAuthor::from_stored("agent", Some("agent-1"), None).is_err());
    assert!(CommentAuthor::from_stored("office", None, None).is_err());
}
