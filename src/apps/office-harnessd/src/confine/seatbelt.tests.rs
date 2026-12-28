// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const DATA_FOLDER: &str =
    "/Users/ana/Library/Application Support/dev.office-harness.office-harness";

fn line_starting(profile: &str, start: &str) -> String {
    profile
        .lines()
        .find(|line| line.starts_with(start))
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn the_private_folder_is_closed_to_reads_and_writes_under_both_path_forms() {
    let profile = profile(Path::new(DATA_FOLDER), None);

    let closed = line_starting(&profile, "(deny file-read* file-write*");
    assert!(closed.contains(&format!("(subpath \"{DATA_FOLDER}/private\")")));
    assert!(closed.contains(&format!(
        "(subpath \"/System/Volumes/Data{DATA_FOLDER}/private\")"
    )));
    assert!(profile.starts_with("(version 1)\n(allow default)\n"));
}

#[test]
fn any_letter_case_of_the_path_is_closed_too() {
    let profile = profile(Path::new("/Users/ana/office"), None);

    let closed = line_starting(&profile, "(deny file-read* file-write*");
    assert!(closed.contains("(regex #\"^(?i)/Users/ana/office/private(/|$)\")"));
}

#[test]
fn bin_call_hooks_and_the_server_file_cannot_change_and_the_parents_cannot_move() {
    let profile = profile(Path::new("/Users/ana/office"), None);

    let read_only = line_starting(&profile, "(deny file-write* (subpath");
    for folder in ["bin", "call", "hooks"] {
        assert!(read_only.contains(&format!("(subpath \"/Users/ana/office/{folder}\")")));
    }
    assert!(read_only.contains("(literal \"/Users/ana/office/server.json\")"));
    let parents = line_starting(
        &profile,
        "(deny file-write* (literal \"/Users/ana/office\")",
    );
    for parent in ["/Users/ana/office", "/Users/ana", "/Users", "/"] {
        assert!(
            parents.contains(&format!("(literal \"{parent}\")")),
            "{parent}"
        );
    }
}

#[test]
fn other_processes_stay_closed() {
    let profile = profile(Path::new("/Users/ana/office"), None);

    assert!(profile.contains("(deny mach-priv-task-port)"));
    assert!(profile.contains("(deny process-info* (target others))"));
}

#[test]
fn a_quote_or_a_special_character_in_the_path_cannot_break_the_profile() {
    let profile = profile(Path::new("/Users/a\"b (c)/office"), None);

    assert!(profile.contains("(subpath \"/Users/a\\\"b (c)/office/private\")"));
    assert!(profile.contains("^(?i)/Users/a\\x22b \\(c\\)/office/private(/|$)"));
}

#[test]
fn a_path_on_the_data_volume_has_one_form() {
    let profile = profile(Path::new("/System/Volumes/Data/Users/ana/office"), None);

    assert!(!profile.contains("/System/Volumes/Data/System/Volumes/Data"));
}

/// A hard link made before the session to a private file, outside the
/// private folder, is a path the profile does not name: the documentation
/// lists it (A7), and the move makes none.
#[test]
fn the_profile_names_paths_and_no_file_outside_them() {
    let profile = profile(Path::new("/Users/ana/office"), None);

    assert!(!profile.contains("token"));
}

/// The last rule that matches decides, so the file of the session comes after
/// the closed folder. Nothing allows a write.
#[test]
fn a_session_reads_its_own_instructions_file_and_no_other() {
    let folder = Path::new("/Users/ana/office");
    let own = Path::new("/Users/ana/office/instructions/own.md");

    let with_file = profile(folder, Some(own));
    let without = profile(folder, None);

    let closed = "(deny file-read* file-write* (subpath \"/Users/ana/office/instructions\")";
    let opened = "(allow file-read* (literal \"/Users/ana/office/instructions/own.md\")";
    assert!(without.contains(closed) && !without.contains("(allow file-read*"));
    let at = |text: &str| with_file.find(text).expect("a rule");
    assert!(at(closed) < at(opened));
    assert!(!with_file.contains("(allow file-write"));
}
