// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn environment(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

/// `fs::canonicalize` gives `\\?\C:\x` on Windows, and a plan key is the plain form.
fn canonical_plain(folder: &Path) -> PathBuf {
    let canonical = fs::canonicalize(folder).expect("canonical");
    PathBuf::from(strip_verbatim_prefix(canonical.to_str().expect("text")))
}

#[test]
fn the_config_variable_wins_over_any_home_folder() {
    let env = environment(&[
        ("HOME", "/h"),
        ("USERPROFILE", "/u"),
        ("CLAUDE_CONFIG_DIR", "/c"),
    ]);

    assert_eq!(
        claude_config_folder_for(&env, false),
        Some(PathBuf::from("/c"))
    );
    assert_eq!(
        claude_config_folder_for(&env, true),
        Some(PathBuf::from("/c"))
    );
}

#[test]
fn with_both_home_variables_windows_takes_userprofile_and_elsewhere_home() {
    let env = environment(&[("HOME", "/h"), ("USERPROFILE", "/u")]);

    assert_eq!(
        claude_config_folder_for(&env, true),
        Some(PathBuf::from("/u").join(".claude"))
    );
    assert_eq!(
        claude_config_folder_for(&env, false),
        Some(PathBuf::from("/h").join(".claude"))
    );
}

#[test]
fn one_home_variable_or_an_empty_value_still_gives_a_folder_or_none() {
    let only_profile = environment(&[("USERPROFILE", "/u")]);
    assert_eq!(
        claude_config_folder_for(&only_profile, false),
        Some(PathBuf::from("/u").join(".claude"))
    );
    let empty = environment(&[("CLAUDE_CONFIG_DIR", ""), ("HOME", "")]);
    assert_eq!(claude_config_folder_for(&empty, false), None);
    assert_eq!(claude_config_folder_for(&[], true), None);
}

#[test]
fn the_public_function_follows_the_system_order() {
    let env = environment(&[("HOME", "/h"), ("USERPROFILE", "/u")]);

    assert_eq!(
        claude_config_folder(&env),
        claude_config_folder_for(&env, cfg!(windows))
    );
}

#[test]
fn a_folder_that_exists_is_canonical() {
    let root = tempfile::tempdir().expect("scratch");
    let folder = root.path().join("config");
    fs::create_dir(&folder).expect("folder");

    assert_eq!(plan_key_folder(&folder), canonical_plain(&folder));
}

#[test]
fn a_folder_that_does_not_exist_yet_keeps_its_missing_rest_under_its_canonical_parent() {
    let root = tempfile::tempdir().expect("scratch");
    let missing = root.path().join("not").join("yet").join(".claude");

    let key = plan_key_folder(&missing);

    let expected = canonical_plain(root.path())
        .join("not")
        .join("yet")
        .join(".claude");
    assert_eq!(key, expected);
}

#[cfg(unix)]
#[test]
fn two_paths_to_one_folder_give_one_plan_key() {
    let root = tempfile::tempdir().expect("scratch");
    let real = root.path().join("real");
    fs::create_dir(&real).expect("folder");
    let link = root.path().join("link");
    std::os::unix::fs::symlink(&real, &link).expect("link");

    assert_eq!(plan_key_folder(&link), plan_key_folder(&real));
    assert_eq!(
        plan_key_folder(&link.join("later")),
        plan_key_folder(&real).join("later")
    );
}

#[test]
fn the_verbatim_prefix_is_dropped_from_a_drive_and_a_share_path() {
    assert_eq!(strip_verbatim_prefix(r"\\?\C:\x\.claude"), r"C:\x\.claude");
    assert_eq!(
        strip_verbatim_prefix(r"\\?\UNC\server\share\x"),
        r"\\server\share\x"
    );
    assert_eq!(strip_verbatim_prefix(r"C:\x"), r"C:\x");
    assert_eq!(
        strip_verbatim_prefix(r"\\?\Volume{1}\x"),
        r"\\?\Volume{1}\x"
    );
    assert_eq!(strip_verbatim_prefix("/home/x"), "/home/x");
}

#[test]
fn a_relative_config_folder_resolves_against_the_working_folder() {
    let work = tempfile::tempdir().expect("scratch");
    let relative = environment(&[("CLAUDE_CONFIG_DIR", "conf/claude")]);
    assert_eq!(
        claude_config_folder_in(&relative, work.path()),
        Some(work.path().join("conf").join("claude"))
    );

    let absolute_folder = work.path().join("elsewhere");
    let absolute = environment(&[("CLAUDE_CONFIG_DIR", absolute_folder.to_str().expect("text"))]);
    assert_eq!(
        claude_config_folder_in(&absolute, Path::new("unused")),
        Some(absolute_folder)
    );
    assert_eq!(claude_config_folder_in(&[], work.path()), None);
}

#[test]
fn a_missing_rest_with_parent_parts_is_normalized_under_its_canonical_parent() {
    let root = tempfile::tempdir().expect("scratch");
    let messy = root
        .path()
        .join("not")
        .join("yet")
        .join("..")
        .join(".")
        .join("later")
        .join(".claude");

    let expected = canonical_plain(root.path())
        .join("not")
        .join("later")
        .join(".claude");
    assert_eq!(plan_key_folder(&messy), expected);
}
