// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn each_cli_event_name_maps_to_one_kind_and_others_to_none() {
    let pairs = [
        ("UserPromptSubmit", HookEventKind::TurnStarted),
        ("Stop", HookEventKind::TurnStopped),
        ("StopFailure", HookEventKind::TurnFailed),
        ("PermissionRequest", HookEventKind::PermissionAsked),
        ("PreCompact", HookEventKind::CompactionStarted),
        ("PostCompact", HookEventKind::CompactionEnded),
    ];
    for (name, kind) in pairs {
        assert_eq!(HookEventKind::from_cli_event(name), Some(kind));
    }
    assert_eq!(HookEventKind::from_cli_event("PreToolUse"), None);
    assert_eq!(HookEventKind::from_cli_event(""), None);
}

const ID: &str = "0a1b2c3d-0000-4000-8000-000000000001";

fn facts(kind: HookEventKind, from_helper: bool, id: Option<&str>) -> ReportFacts {
    ReportFacts {
        kind,
        from_helper,
        cli_session_id: id.map(str::to_owned),
    }
}

#[test]
fn a_body_keeps_only_its_kind_the_helper_flag_and_a_main_session_id() {
    let body =
        br#"{"hook_event_name":"Stop","prompt":"secret words","last_assistant_message":"x"}"#;
    assert_eq!(
        read_report_body(body),
        Some(facts(HookEventKind::TurnStopped, false, None))
    );
    let helper = br#"{"hook_event_name":"PermissionRequest","agent_id":"a1"}"#;
    assert_eq!(
        read_report_body(helper),
        Some(facts(HookEventKind::PermissionAsked, true, None))
    );
    let null_agent = br#"{"hook_event_name":"Stop","agent_id":null}"#;
    assert_eq!(
        read_report_body(null_agent),
        Some(facts(HookEventKind::TurnStopped, false, None))
    );
}

#[test]
fn a_main_report_keeps_its_session_id_in_the_uuid_form_only() {
    let main = format!(
        r#"{{"hook_event_name":"Stop","session_id":"{ID}","transcript_path":"/x/{ID}.jsonl"}}"#
    );
    let kept = read_report_body(main.as_bytes()).expect("report");
    assert_eq!(kept.cli_session_id.as_deref(), Some(ID));
    assert!(!format!("{kept:?}").contains("transcript"));

    let null_agent = format!(r#"{{"hook_event_name":"Stop","agent_id":null,"session_id":"{ID}"}}"#);
    assert_eq!(
        read_report_body(null_agent.as_bytes()),
        Some(facts(HookEventKind::TurnStopped, false, Some(ID)))
    );
    let helper = format!(r#"{{"hook_event_name":"Stop","agent_id":"a1","session_id":"{ID}"}}"#);
    assert_eq!(
        read_report_body(helper.as_bytes()),
        Some(facts(HookEventKind::TurnStopped, true, None))
    );
    for forged in [
        "../../etc/passwd",
        "a/b",
        "0A1B2C3D-0000-4000-8000-000000000001",
        "0a1b2c3d-0000-4000-8000-0000000000..",
        "",
    ] {
        let body = format!(r#"{{"hook_event_name":"Stop","session_id":"{forged}"}}"#);
        assert_eq!(
            read_report_body(body.as_bytes()),
            Some(facts(HookEventKind::TurnStopped, false, None)),
            "{forged:?}"
        );
    }
    let number = br#"{"hook_event_name":"Stop","session_id":7}"#;
    assert_eq!(
        read_report_body(number),
        Some(facts(HookEventKind::TurnStopped, false, None))
    );
}

#[test]
fn a_body_that_is_not_a_known_report_is_no_report() {
    assert_eq!(read_report_body(b"not json"), None);
    assert_eq!(read_report_body(b"{}"), None);
    assert_eq!(read_report_body(br#"{"hook_event_name":"Other"}"#), None);
    assert_eq!(read_report_body(br#"{"hook_event_name":7}"#), None);
    assert_eq!(read_report_body(b""), None);
}

#[test]
fn the_limiter_admits_fifty_a_second_per_session_and_starts_again() {
    let mut limiter = RateLimiter::default();
    let start = Instant::now();
    for _ in 0..REPORTS_PER_SECOND {
        assert!(limiter.admit("s1", start));
    }
    assert!(!limiter.admit("s1", start));
    assert!(
        limiter.admit("s2", start),
        "another session has its own window"
    );
    assert!(limiter.admit("s1", start + RATE_WINDOW));
}

#[test]
fn the_limiter_forgets_a_session_that_has_been_quiet() {
    let mut limiter = RateLimiter::default();
    let start = Instant::now();
    assert!(limiter.admit("s1", start));
    assert!(limiter.admit("s2", start + IDLE_WINDOW_LIFETIME));
    assert_eq!(limiter.windows.len(), 1);
}

mod status_line_rate {
    use super::*;

    #[test]
    fn a_status_line_burst_takes_five_of_the_fifty_and_hook_reports_keep_forty_five() {
        let mut limiter = RateLimiter::default();
        let now = Instant::now();

        let status_taken = (0..100)
            .filter(|_| limiter.admit_status_line("s", now))
            .count();
        let hooks_taken = (0..100).filter(|_| limiter.admit("s", now)).count();

        assert_eq!(status_taken, STATUS_LINES_PER_SECOND as usize);
        assert_eq!(
            hooks_taken,
            (REPORTS_PER_SECOND - STATUS_LINES_PER_SECOND) as usize
        );
    }

    #[test]
    fn the_session_never_passes_fifty_bodies_of_both_kinds_in_one_second() {
        let mut limiter = RateLimiter::default();
        let now = Instant::now();
        for _ in 0..45 {
            assert!(limiter.admit("s", now));
        }
        for _ in 0..5 {
            assert!(limiter.admit_status_line("s", now));
        }

        assert!(!limiter.admit("s", now));
        assert!(!limiter.admit_status_line("s", now));
    }

    #[test]
    fn a_refused_status_line_body_does_not_use_the_shared_window() {
        let mut limiter = RateLimiter::default();
        let now = Instant::now();
        for _ in 0..STATUS_LINES_PER_SECOND {
            assert!(limiter.admit_status_line("s", now));
        }
        for _ in 0..20 {
            assert!(!limiter.admit_status_line("s", now));
        }

        let hooks_taken = (0..100).filter(|_| limiter.admit("s", now)).count();

        assert_eq!(hooks_taken, 45);
    }

    #[test]
    fn a_new_second_starts_both_counts_again() {
        let mut limiter = RateLimiter::default();
        let now = Instant::now();
        for _ in 0..10 {
            let _ = limiter.admit_status_line("s", now);
        }

        assert!(limiter.admit_status_line("s", now + RATE_WINDOW));
    }
}
