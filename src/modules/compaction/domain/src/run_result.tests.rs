// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn only_done_and_sent_need_no_reason() {
    assert!(!RunResult::Done.requires_reason());
    assert!(!RunResult::Sent.requires_reason());
    for result in [
        RunResult::Failed,
        RunResult::Unsubmitted,
        RunResult::Withdrawn,
        RunResult::Skipped,
    ] {
        assert!(result.requires_reason(), "{result:?}");
    }
}

#[test]
fn a_stored_result_reads_back() {
    for result in [
        RunResult::Done,
        RunResult::Sent,
        RunResult::Failed,
        RunResult::Unsubmitted,
        RunResult::Withdrawn,
        RunResult::Skipped,
    ] {
        assert_eq!(RunResult::from_stored(result.as_stored()), Some(result));
    }
    assert_eq!(RunResult::from_stored("other"), None);
}
