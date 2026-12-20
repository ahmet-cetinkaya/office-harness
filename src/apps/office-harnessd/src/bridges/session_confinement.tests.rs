// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use super::*;

#[test]
fn only_a_started_status_is_hidden() {
    assert_eq!(protection_from(STARTED), Protection::Hidden);
    assert_eq!(
        protection_from("namespaces-off"),
        Protection::NotHidden(NotHiddenReason::SystemRefuses(Cause::NamespacesOff))
    );
}

#[test]
fn no_status_in_time_is_a_check_that_timed_out() {
    assert_eq!(
        protection_from(""),
        Protection::NotHidden(NotHiddenReason::CheckTimedOut)
    );
}

#[test]
fn an_unknown_status_is_an_unexpected_cause_not_a_hidden_session() {
    assert_eq!(
        protection_from("startedd"),
        Protection::NotHidden(NotHiddenReason::SystemRefuses(Cause::Unexpected))
    );
}

#[test]
fn every_reason_has_the_words_of_the_card_and_a_cause() {
    let reasons = [
        NotHiddenReason::SystemRefuses(Cause::MountRefused),
        NotHiddenReason::MoveNotFinished,
        NotHiddenReason::CheckTimedOut,
        NotHiddenReason::Windows,
        NotHiddenReason::SystemCannot,
    ];
    for reason in reasons {
        assert_ne!(reason.words(), "");
        assert_ne!(reason.cause(), "");
        assert!(!reason.words().contains("hidden"), "{}", reason.words());
    }
    assert_eq!(
        NotHiddenReason::MoveNotFinished.words(),
        "the move did not finish"
    );
}

#[test]
fn a_missing_status_file_is_read_as_empty_after_the_wait() {
    let folder = tempfile::tempdir().expect("folder");
    let started = Instant::now();

    let status = read_status(&folder.path().join("none.confine-status"));

    assert_eq!(status, "");
    assert!(started.elapsed() >= STATUS_WAIT);
}
