// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn every_cause_comes_back_from_its_code_and_its_name() {
    for cause in ALL {
        assert_eq!(
            Cause::from_exit_code(i32::from(cause.exit_code())),
            Some(cause)
        );
        assert_eq!(Cause::from_name(cause.name()), Some(cause));
    }
}

#[test]
fn a_success_or_an_unknown_code_is_no_cause() {
    assert_eq!(Cause::from_exit_code(0), None);
    assert_eq!(Cause::from_exit_code(1), None);
    assert_eq!(Cause::from_name(STARTED), None);
}
