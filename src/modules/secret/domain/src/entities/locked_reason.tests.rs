// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

/// The keyring can run while the office lost its connection to it.
#[test]
fn a_keyring_that_does_not_answer_is_not_called_stopped() {
    assert_eq!(
        LockedReason::KeyringNotRunning.to_string(),
        "the office cannot reach the keyring"
    );
}
