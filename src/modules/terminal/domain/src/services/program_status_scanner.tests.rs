// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn report(body: &str) -> Vec<u8> {
    format!("\x1b]7501;{body}\x1b\\").into_bytes()
}

fn states(bytes: &[u8]) -> Vec<ProgramState> {
    ProgramStatusScanner::default().scan(bytes)
}

#[test]
fn each_known_state_maps_to_its_event() {
    for (text, expected) in [
        ("working", ProgramState::Working),
        ("done", ProgramState::Done),
        ("idle", ProgramState::Idle),
        ("error", ProgramState::Error),
        ("blocked", ProgramState::Blocked),
    ] {
        assert_eq!(states(&report(&format!("state={text}:app=pi"))), [expected]);
    }
}

#[test]
fn a_bell_ends_a_report() {
    assert_eq!(
        states(b"\x1b]7501;state=working\x07"),
        [ProgramState::Working]
    );
}

#[test]
fn clear_and_unknown_states_give_none() {
    for text in ["clear", "sleeping", "", "Working"] {
        assert_eq!(states(&report(&format!("state={text}"))), []);
    }
}

#[test]
fn a_report_without_a_state_pair_gives_none() {
    assert_eq!(states(&report("app=pi:kind=permission")), []);
    assert_eq!(states(&report("")), []);
}

#[test]
fn a_pair_without_an_equal_sign_gives_none() {
    assert_eq!(states(&report("state=working:stray")), []);
    assert_eq!(states(&report("stray:state=working")), []);
}

#[test]
fn a_body_that_is_not_utf8_gives_none() {
    assert_eq!(states(b"\x1b]7501;state=working:msg=\xff\xfe\x1b\\"), []);
}

#[test]
fn a_query_gives_none() {
    assert_eq!(states(&report("?")), []);
    assert_eq!(states(&report("?:state=working")), []);
}

#[test]
fn the_state_pair_may_come_after_other_pairs_and_the_message_is_ignored() {
    let found = states(&report("app=pi:msg=ZG9uZT0x:kind=permission:state=blocked"));
    assert_eq!(found, [ProgramState::Blocked]);
}

#[test]
fn other_oscs_give_none() {
    assert_eq!(states(b"\x1b]7502;state=working\x07"), []);
    assert_eq!(states(b"\x1b]0;state=working\x07"), []);
    assert_eq!(states(b"\x1b]7501state=working\x07"), []);
}

#[test]
fn a_report_cut_by_an_escape_that_is_not_a_backslash_gives_none() {
    assert_eq!(states(b"\x1b]7501;state=working\x1b[0m"), []);
}

#[test]
fn a_report_cut_by_cancel_or_substitute_gives_none() {
    assert_eq!(states(b"\x1b]7501;state=wor\x18king\x1b\\"), []);
    assert_eq!(states(b"\x1b]7501;state=wor\x1aking\x07"), []);
}

#[test]
fn a_report_after_a_cut_report_still_counts() {
    let mut bytes = b"\x1b]7501;state=wor\x18king\x1b\\".to_vec();
    bytes.extend(report("state=done"));
    assert_eq!(states(&bytes), [ProgramState::Done]);
}

#[test]
fn a_report_inside_a_cut_report_counts() {
    let mut bytes = b"\x1b]7501;state=wor".to_vec();
    bytes.extend(report("state=idle"));
    assert_eq!(states(&bytes), [ProgramState::Idle]);
}

#[test]
fn a_report_split_at_every_byte_counts_once() {
    let bytes = report("state=blocked:app=pi:kind=permission");
    for cut in 0..=bytes.len() {
        let mut scanner = ProgramStatusScanner::default();
        let mut found = scanner.scan(&bytes[..cut]);
        found.extend(scanner.scan(&bytes[cut..]));
        assert_eq!(found, [ProgramState::Blocked], "cut at {cut}");
    }
}

#[test]
fn a_report_fed_one_byte_at_a_time_counts_once() {
    let mut scanner = ProgramStatusScanner::default();
    let found: Vec<_> = report("state=error")
        .iter()
        .flat_map(|byte| scanner.scan(&[*byte]))
        .collect();
    assert_eq!(found, [ProgramState::Error]);
}

fn body_of_length(length: usize) -> String {
    let prefix = "state=working:msg=";
    format!("{prefix}{}", "a".repeat(length - prefix.len()))
}

#[test]
fn a_body_of_64_kib_counts() {
    assert_eq!(
        states(&report(&body_of_length(MAX_BODY_BYTES))),
        [ProgramState::Working]
    );
}

#[test]
fn a_body_of_64_kib_plus_one_gives_none_and_the_next_report_counts() {
    let mut bytes = report(&body_of_length(MAX_BODY_BYTES + 1));
    bytes.extend(report("state=done"));
    assert_eq!(states(&bytes), [ProgramState::Done]);
}

#[test]
fn a_too_long_body_ended_by_a_bell_gives_none_and_the_next_report_counts() {
    let mut bytes = format!("\x1b]7501;{}\x07", body_of_length(MAX_BODY_BYTES + 1)).into_bytes();
    bytes.extend(report("state=idle"));
    assert_eq!(states(&bytes), [ProgramState::Idle]);
}

#[test]
fn a_too_long_body_dropped_by_the_next_osc_start_lets_that_report_count() {
    let mut bytes = format!("\x1b]7501;{}", body_of_length(MAX_BODY_BYTES + 1)).into_bytes();
    bytes.extend(report("state=blocked"));
    assert_eq!(states(&bytes), [ProgramState::Blocked]);
}

#[test]
fn a_too_long_body_split_over_reads_gives_none_and_the_next_report_counts() {
    let mut scanner = ProgramStatusScanner::default();
    let mut bytes = report(&body_of_length(MAX_BODY_BYTES + 100));
    bytes.extend(report("state=working"));
    let found: Vec<_> = bytes
        .chunks(8 * 1024)
        .flat_map(|chunk| scanner.scan(chunk))
        .collect();
    assert_eq!(found, [ProgramState::Working]);
}

#[test]
fn reports_among_other_output_are_found_in_order() {
    let mut bytes = b"hello\x1b[1m".to_vec();
    bytes.extend(report("state=working"));
    bytes.extend(b"text\x1b]0;title\x07");
    bytes.extend(report("state=done"));
    assert_eq!(states(&bytes), [ProgramState::Working, ProgramState::Done]);
}
