// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::services::{FileReference, MESSAGE_MAX_CHARS, ReferenceSide, ReferenceSource};
use hierarchy_domain::DIRECTIVE_MAX_CHARS;

use super::*;

const FULL_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn reference(side: ReferenceSide, commit: Option<&str>) -> FileReference {
    FileReference {
        path: "src/a.rs".to_owned(),
        side,
        source: ReferenceSource::SinceLastCommit,
        first: 1,
        last: 2,
        note: None,
        commit: commit.map(str::to_owned),
    }
}

// The builder repeats the directive limit because the agent crates do not
// depend on the hierarchy domain (0091/D11); this pins the two together.
#[test]
fn the_builder_limit_is_the_directive_limit() {
    assert_eq!(MESSAGE_MAX_CHARS, DIRECTIVE_MAX_CHARS);
}

#[test]
fn an_old_side_reference_needs_the_full_id_of_a_commit() {
    for commit in [None, Some(""), Some("0123456"), Some("HEAD~1")] {
        let failure = check_commit(0, &reference(ReferenceSide::Old, commit)).expect_err("refused");
        assert_eq!(
            failure,
            ReferencesFailure::Invalid("Reference 1 needs the full id of a commit.".to_owned())
        );
    }
}

#[test]
fn a_new_side_reference_and_an_old_side_with_a_full_commit_pass() {
    assert_eq!(
        check_commit(0, &reference(ReferenceSide::New, None)),
        Ok(())
    );
    let old = reference(ReferenceSide::Old, Some(FULL_COMMIT));
    assert_eq!(check_commit(1, &old), Ok(()));
}

#[test]
fn an_old_side_against_the_base_needs_a_base_to_name() {
    let mut against_base = reference(ReferenceSide::Old, Some(FULL_COMMIT));
    against_base.source = ReferenceSource::AgainstBase;

    assert_eq!(
        check_diff_source(2, &against_base, ""),
        Err(ReferencesFailure::Invalid(
            "Reference 3 has no lines or no commit to name.".to_owned()
        ))
    );
    assert_eq!(check_diff_source(2, &against_base, "main"), Ok(()));
    let since_commit = reference(ReferenceSide::Old, Some(FULL_COMMIT));
    assert_eq!(check_diff_source(0, &since_commit, ""), Ok(()));
}

#[test]
fn a_path_failure_names_its_reference_and_keeps_its_kind() {
    let invalid = path_failure(1, ApplicationError::Invalid("bad".to_owned()));
    let refused = path_failure(2, ApplicationError::Refused("outside".to_owned()));
    let missing = path_failure(0, ApplicationError::NotFound("gone".to_owned()));

    assert_eq!(
        invalid,
        ReferencesFailure::Invalid("Reference 2: bad".to_owned())
    );
    assert_eq!(
        refused,
        ReferencesFailure::Refused("Reference 3: outside".to_owned())
    );
    assert_eq!(
        missing,
        ReferencesFailure::Refused("Reference 1: gone".to_owned())
    );
}
