// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_unix_or_a_windows_absolute_folder_is_absolute_on_some_system() {
    for folder in ["/work", "C:\\work", "c:/work", "\\\\host\\share"] {
        assert!(is_absolute_on_some_system(folder), "{folder}");
    }
}

#[test]
fn a_relative_folder_is_absolute_on_no_system() {
    for folder in ["work", "relative/folder", "C:work", "", ".\\work"] {
        assert!(!is_absolute_on_some_system(folder), "{folder}");
    }
}

#[test]
fn the_folder_of_the_other_system_is_not_absolute_here() {
    let (here, elsewhere) = if cfg!(windows) {
        ("C:\\work", "/work")
    } else {
        ("/work", "C:\\work")
    };

    assert!(is_absolute_here(here));
    assert!(!is_absolute_here(elsewhere));
}
