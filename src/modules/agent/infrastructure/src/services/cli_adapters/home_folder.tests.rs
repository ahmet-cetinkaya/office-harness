// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn environment(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn a_home_of_the_other_system_does_not_count_beside_the_own_one() {
    let both = environment(&[("HOME", "/unix"), ("USERPROFILE", "/windows")]);
    let own = if cfg!(windows) { "/windows" } else { "/unix" };

    assert_eq!(home_folder(&both), Some(PathBuf::from(own)));
}

#[test]
fn one_set_variable_is_enough_and_an_empty_one_is_not_set() {
    let only = environment(&[("HOME", ""), ("USERPROFILE", "/windows")]);
    assert_eq!(home_folder(&only), Some(PathBuf::from("/windows")));
    let only = environment(&[("HOME", "/unix"), ("USERPROFILE", "")]);
    assert_eq!(home_folder(&only), Some(PathBuf::from("/unix")));
    assert_eq!(home_folder(&[]), None);
}
