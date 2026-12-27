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
        NotHiddenReason::WorksOutsideSession,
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
fn a_move_that_did_not_finish_is_the_reason_on_every_system() {
    // SC-004: Windows and a system that cannot hide name the move first.
    for (is_windows, hides_sessions) in [(true, false), (false, false), (false, true)] {
        assert_eq!(
            reason_before_probe(false, is_windows, hides_sessions),
            Some(NotHiddenReason::MoveNotFinished)
        );
    }
}

#[test]
fn after_the_move_the_system_gives_the_reason() {
    assert_eq!(
        reason_before_probe(true, true, false),
        Some(NotHiddenReason::Windows)
    );
    assert_eq!(
        reason_before_probe(true, false, false),
        Some(NotHiddenReason::SystemCannot)
    );
    assert_eq!(reason_before_probe(true, false, true), None);
}

#[test]
fn only_a_probe_that_timed_out_or_failed_unexpectedly_runs_again() {
    assert!(ShimCheck::Unusable(NotHiddenReason::CheckTimedOut).may_pass_later());
    assert!(
        ShimCheck::Unusable(NotHiddenReason::SystemRefuses(Cause::Unexpected)).may_pass_later()
    );
    assert!(
        !ShimCheck::Unusable(NotHiddenReason::SystemRefuses(Cause::NamespacesOff)).may_pass_later()
    );
    // A limit that is reached now can be free a moment later.
    assert!(
        ShimCheck::Unusable(NotHiddenReason::SystemRefuses(Cause::NamespaceLimit)).may_pass_later()
    );
    assert!(!ShimCheck::Unusable(NotHiddenReason::MoveNotFinished).may_pass_later());
    assert!(!ShimCheck::Works.may_pass_later());
}

#[test]
fn a_start_without_the_shim_keeps_its_reason() {
    let (protection, late_status) =
        protection_of(LaunchOutcome::NotHidden(NotHiddenReason::Windows), Some(1));
    assert_eq!(protection, Protection::NotHidden(NotHiddenReason::Windows));
    assert!(late_status.is_none());
}

#[test]
fn the_pid_file_of_a_shim_that_did_not_report_is_kept_for_the_end_of_the_session() {
    let folder = tempfile::tempdir().expect("folder");
    let reported = folder.path().join("reported.confine-pid");
    let silent = folder.path().join("silent.confine-pid");
    fs::write(&reported, "1").expect("file");
    fs::write(&silent, "2").expect("file");

    assert_eq!(
        remove_unless_status_missing(STARTED, reported.clone()),
        None
    );
    assert_eq!(
        remove_unless_status_missing("", silent.clone()),
        Some(silent.clone())
    );

    assert!(!reported.exists());
    assert!(silent.exists());
}
