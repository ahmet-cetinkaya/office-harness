// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_first_three_numbers_of_the_output_are_the_version() {
    assert_eq!(
        CliVersion::first_in("1.9.1\n"),
        Some(CliVersion::new(1, 9, 1))
    );
    assert_eq!(
        CliVersion::first_in("pi v1.6.1-beta (build 7.8.9)"),
        Some(CliVersion::new(1, 6, 1))
    );
}

#[test]
fn output_without_three_numbers_gives_no_version() {
    for output in ["", "pi", "1.9", "version one.two.three", "1..2"] {
        assert_eq!(CliVersion::first_in(output), None, "{output:?}");
    }
}

#[test]
fn a_suffix_after_the_version_is_kept_as_printed() {
    assert_eq!(
        CliVersion::pre_release_suffix_in("codex-cli 0.166.0-alpha.2\n").as_deref(),
        Some("-alpha.2")
    );
    assert_eq!(
        CliVersion::pre_release_suffix_in("1.6.1-beta (x)").as_deref(),
        Some("-beta")
    );
    for output in ["codex-cli 0.166.0\n", "1.6.1 (build 2-3)", "1.6.1-", "none"] {
        assert_eq!(
            CliVersion::pre_release_suffix_in(output),
            None,
            "{output:?}"
        );
    }
}

#[test]
fn versions_order_by_major_then_minor_then_patch() {
    assert!(CliVersion::new(1, 6, 0) < CliVersion::new(1, 6, 1));
    assert!(CliVersion::new(1, 10, 0) > CliVersion::new(1, 9, 9));
    assert_eq!(CliVersion::new(1, 6, 1).to_string(), "1.6.1");
}
