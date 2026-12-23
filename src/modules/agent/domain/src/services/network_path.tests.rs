// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_share_is_a_network_path_and_a_folder_of_this_machine_is_not() {
    for share in [r"\\host\share", "//host/share", r"\\?\C:\work"] {
        assert!(is_network_path(Path::new(share)), "{share}");
    }
    for folder in ["/work/site", r"C:\work", "work"] {
        assert!(!is_network_path(Path::new(folder)), "{folder}");
    }
}
