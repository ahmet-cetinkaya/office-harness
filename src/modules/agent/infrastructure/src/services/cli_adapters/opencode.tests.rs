// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use super::*;

const SESSION_UUID: &str = "c54938eb-c04e-4ff7-bd9c-06f1c9375f91";
/// 2026-11-27 11:12:12.369 UTC. A real id from that millisecond, starting
/// `ses_de34b53a`, was made by the CLI itself.
const NOW_MILLIS: u64 = 1_795_777_932_369;

#[test]
fn an_id_has_the_prefix_twelve_counter_digits_and_fourteen_alphanumerics() {
    let id = opencode_session_id(SESSION_UUID, NOW_MILLIS);

    let rest = id.strip_prefix("ses_").expect("starts with ses_");
    assert_eq!(rest.len(), 26);
    assert!(rest.chars().all(|digit| digit.is_ascii_alphanumeric()));
    assert!(rest[..12].chars().all(|digit| digit.is_ascii_hexdigit()));
}

#[test]
fn the_counter_digits_match_the_ones_the_cli_made_in_the_same_millisecond() {
    let id = opencode_session_id(SESSION_UUID, NOW_MILLIS);

    // The CLI's own id of that millisecond began `de34b53a`; the slot number
    // only changes the digits after it.
    assert!(id.starts_with("ses_de34b53a"), "{id}");
}

#[test]
fn the_same_session_id_and_clock_reading_give_the_same_id() {
    assert_eq!(
        opencode_session_id(SESSION_UUID, NOW_MILLIS),
        opencode_session_id(SESSION_UUID, NOW_MILLIS)
    );
}

#[test]
fn two_sessions_started_in_the_same_millisecond_get_different_ids() {
    let other = "0a7d9c21-1b3e-4f60-8a52-3d94e7c0b6f8";

    assert_ne!(
        opencode_session_id(SESSION_UUID, NOW_MILLIS),
        opencode_session_id(other, NOW_MILLIS)
    );
}

#[test]
fn a_later_start_gives_a_smaller_counter() {
    let first = opencode_session_id(SESSION_UUID, NOW_MILLIS);
    let later = opencode_session_id(SESSION_UUID, NOW_MILLIS + 5_000);

    assert!(later[4..16] < first[4..16], "{first} {later}");
}

#[test]
fn a_short_or_odd_proposed_id_still_gives_an_id_of_the_same_shape() {
    for proposed in ["", "x", "abc"] {
        let id = opencode_session_id(proposed, NOW_MILLIS);
        assert_eq!(id.len(), 4 + 26, "{proposed:?}");
    }
}

#[test]
fn a_continue_passes_a_stored_id_of_the_older_shape_unchanged() {
    let plan = SessionPlan {
        fixed_arguments: &[],
        flags: &[],
        startup_prompt: None,
        proposed_cli_session_id: SESSION_UUID,
        session_name: None,
        briefing_arguments: &[],
    };
    let older_id = "ses_c54938ebc04e4ff7bd9c06f1c9375f91";

    let command = OpencodeAdapter
        .continue_session(&plan, older_id)
        .expect("opencode continues");

    assert_eq!(command.arguments, ["--session", older_id, "--standalone"]);
}

#[test]
fn a_continue_after_a_restart_reuses_the_id_recorded_at_the_first_start() {
    let first_start = SessionPlan {
        fixed_arguments: &[],
        flags: &[],
        startup_prompt: None,
        proposed_cli_session_id: SESSION_UUID,
        session_name: None,
        briefing_arguments: &[],
    };
    let recorded = OpencodeAdapter
        .new_session(&first_start)
        .cli_session_id
        .expect("an id is recorded");

    // The later start brings a new proposed id and a later clock reading.
    let later_start = SessionPlan {
        proposed_cli_session_id: "0a7d9c21-1b3e-4f60-8a52-3d94e7c0b6f8",
        session_name: None,
        briefing_arguments: &[],
        ..first_start
    };
    let command = OpencodeAdapter
        .continue_session(&later_start, &recorded)
        .expect("opencode continues");

    assert_eq!(
        command.arguments,
        ["--session", recorded.as_str(), "--standalone"]
    );
}

fn instructions_refusal(
    command: &str,
    version: Option<CliVersion>,
    configuration: &str,
) -> Option<&'static str> {
    let arguments: Vec<String> = command.split_whitespace().map(str::to_owned).collect();
    OpencodeAdapter.start_instructions_refusal(&InstructionsStart {
        arguments: &arguments,
        working_folder: Path::new("/work"),
        environment: &[(INLINE_CONFIGURATION.to_owned(), configuration.to_owned())],
        instructions_file: Path::new("/office/instructions/s.md"),
        version,
    })
}

#[test]
fn a_run_gets_a_file_only_from_2_5_1_on_with_a_server_of_its_own_and_a_readable_configuration() {
    let refusal = |command| instructions_refusal(command, Some(INSTRUCTIONS_VERSION), "{}");

    for command in ["", "--model p/m ./folder", "--standalone", "--prompt hi"] {
        assert_eq!(refusal(command), None, "{command}");
    }
    for version in [None, Some(CliVersion::new(2, 5, 0))] {
        assert_eq!(
            instructions_refusal("", version, "{}"),
            Some(INSTRUCTIONS_VERSION_TOO_OLD)
        );
    }
    for command in [
        "--server http://127.0.0.1:1",
        "--no-standalone",
        "--standalone=false",
        "--standalone off",
        "attach http://127.0.0.1:1",
        "run hi",
        "mini",
        "-- hi",
    ] {
        assert_eq!(refusal(command), Some(NO_OWN_SERVER), "{command}");
    }
    for configuration in ["no object", r#"{"instructions":{}}"#] {
        assert_eq!(
            instructions_refusal("", Some(INSTRUCTIONS_VERSION), configuration),
            Some(UNREADABLE_CONFIGURATION)
        );
    }
}
