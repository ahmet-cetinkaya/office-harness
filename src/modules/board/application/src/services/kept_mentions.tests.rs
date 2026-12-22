// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::test_support::MemoryDirectory;

fn text(text: &str) -> CommentText {
    CommentText::parse(text).expect("text")
}

#[test]
fn keeps_the_ids_of_the_agents_that_exist() {
    let directory = MemoryDirectory::shared();
    directory.add_agent("ada");
    directory.add_agent("bo");
    let both = text("[@Bo](mention:bo) [@Ada](mention:ada) [@Gone](mention:gone)");

    let kept = kept_mentions(&*directory, &both, &[]);

    assert_eq!(kept, Ok(vec!["bo".to_owned(), "ada".to_owned()]));
}

#[test]
fn an_edit_keeps_the_mention_of_an_agent_that_is_deleted_since_and_drops_a_removed_one() {
    let directory = MemoryDirectory::shared();
    let earlier = ["deleted".to_owned(), "removed-from-text".to_owned()];

    let kept = kept_mentions(&*directory, &text("[@Old](mention:deleted)"), &earlier);

    assert_eq!(kept, Ok(vec!["deleted".to_owned()]));
}

#[test]
fn a_text_with_no_mention_does_not_read_the_office() {
    let directory = MemoryDirectory::shared();
    directory.break_reads();

    assert_eq!(
        kept_mentions(&*directory, &text("plain"), &[]),
        Ok(Vec::new())
    );
    assert!(kept_mentions(&*directory, &text("[@A](mention:a)"), &[]).is_err());
}
