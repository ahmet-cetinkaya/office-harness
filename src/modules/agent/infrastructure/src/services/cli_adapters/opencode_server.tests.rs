// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn the_office_adds_an_own_server_once_and_says_when_the_work_can_leave_the_session() {
    for (typed, flags, adds, is_outside) in [
        ("", "", true, false),
        ("--x", "", true, false),
        ("some/folder", "", true, false),
        ("--model p/m", "", true, false),
        ("run", "", true, false),
        ("--x mini", "", true, false),
        ("--standalone", "", false, false),
        ("--x", "--standalone", false, false),
        ("--standalone=true", "", false, false),
        ("--server http://x", "", false, true),
        ("--x", "--server=http://x", false, true),
        ("--no-standalone", "", false, true),
        ("--x", "--standalone=false", false, true),
        ("--standalone false", "", false, true),
        ("--standalone=0", "", false, true),
        ("--x", "--standalone off", false, true),
        ("--standalone true", "", false, false),
        ("--standalone=FALSE", "", false, true),
        ("--standalone=banana", "", false, true),
        ("--standalone=ON", "", false, false),
        ("--standalone Off", "", false, true),
        ("--standalone no-such-folder", "", false, false),
        ("-- some/folder", "", true, true),
        ("-- --standalone", "", true, true),
        ("", "-- --standalone", true, false),
        ("", "-- --server=http://x", true, false),
        ("attach http://x", "", false, true),
        ("serve", "", false, true),
        ("--model p/m serve", "", false, true),
        ("-m p/m run", "", true, false),
        ("--prompt serve", "", true, false),
    ] {
        let label = format!("{typed} | {flags}");
        let (typed, flags) = (words(typed), words(flags));

        assert_eq!(needs_own_server(&typed, &flags), adds, "{label}");
        assert_eq!(works_outside_session(&typed, &flags), is_outside, "{label}");
    }
}
