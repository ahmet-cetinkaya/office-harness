// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a start checks before it takes its turn in the status order: the
//! sign-in check (0019), the version check, and the presence check of a
//! continue (0053), each kept on this
//! thread for that start until the request ends.

use crate::common::cli_version_gate::VersionScope;
use crate::common::presence_scope::PresenceScope;
use crate::common::sign_in_scope::SignInScope;

/// The answers of the checks that ran ahead of one start. Dropping it drops
/// every answer.
#[must_use = "the answers are gone when the scope drops"]
pub struct StartChecksScope {
    _sign_in: Option<SignInScope>,
    _version: Option<VersionScope>,
    _presence: Option<PresenceScope>,
}

impl StartChecksScope {
    /// `None` when no check ran.
    pub(crate) fn of(
        sign_in: Option<SignInScope>,
        version: Option<VersionScope>,
        presence: Option<PresenceScope>,
    ) -> Option<Self> {
        if sign_in.is_none() && version.is_none() && presence.is_none() {
            return None;
        }
        Some(Self {
            _sign_in: sign_in,
            _version: version,
            _presence: presence,
        })
    }
}
