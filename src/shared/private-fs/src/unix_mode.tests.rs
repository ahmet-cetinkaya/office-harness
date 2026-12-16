// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn an_owner_only_mode_passes() {
    assert!(refuse_shared_mode(0o100_600).is_ok());
}

#[test]
fn a_mode_with_a_group_or_other_bit_is_refused_as_not_private() {
    for mode in [0o644, 0o640, 0o604, 0o777] {
        let error = refuse_shared_mode(mode).expect_err("a wider mode is refused");
        assert_eq!(error.to_string(), NOT_PRIVATE);
    }
}
