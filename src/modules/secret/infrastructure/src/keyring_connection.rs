// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use keyring_core::{CredentialStore, Error, Result};

type Connect = Box<dyn Fn() -> Result<Arc<CredentialStore>> + Send + Sync>;

/// The connection to the keyring of the OS. It is made at the first request
/// that reaches the keyring, and kept.
pub(crate) struct KeyringConnection {
    connect: Connect,
    /// Whether the keyring can forget this process, as the Secret Service does
    /// when its program restarts. Keychain and Credential Manager keep no
    /// session, and a second request there could ask the person twice.
    has_session: bool,
    kept: Mutex<Option<Arc<CredentialStore>>>,
}

impl fmt::Debug for KeyringConnection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("KeyringConnection")
            .finish_non_exhaustive()
    }
}

impl KeyringConnection {
    pub(crate) fn to_os_keyring() -> Self {
        Self::new(
            Box::new(connect_to_os_keyring),
            cfg!(all(unix, not(target_os = "macos"))),
        )
    }

    fn new(connect: Connect, has_session: bool) -> Self {
        Self {
            connect,
            has_session,
            kept: Mutex::new(None),
        }
    }

    /// Asks over the kept connection. When the keyring forgot it, asks once
    /// more over a new one, so no request needs a restart of the office server
    /// (0026/FR-019). `request` can run twice and must stand that.
    ///
    /// # Errors
    /// The error of the last request, or why the keyring cannot be reached.
    pub(crate) fn ask<Answer>(
        &self,
        request: impl Fn(&CredentialStore) -> Result<Answer>,
    ) -> Result<Answer> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(store) = kept.as_deref() {
            let answer = request(store);
            if !(self.has_session && is_connection_lost(&answer)) {
                return answer;
            }
            *kept = None;
        }
        let store = (self.connect)()?;
        let answer = request(&*store);
        *kept = Some(store);
        answer
    }
}

/// The Secret Service gives no more exact error for a session that it does not
/// know. A keyring that is only locked answers `NoStorageAccess`.
fn is_connection_lost<Answer>(answer: &Result<Answer>) -> bool {
    matches!(answer, Err(Error::PlatformFailure(_)))
}

fn connect_to_os_keyring() -> Result<Arc<CredentialStore>> {
    #[cfg(target_os = "macos")]
    let store = apple_native_keyring_store::keychain::Store::new()?;
    #[cfg(windows)]
    let store = windows_native_keyring_store::Store::new()?;
    #[cfg(all(unix, not(target_os = "macos")))]
    let store = zbus_secret_service_keyring_store::Store::new()?;
    Ok(store)
}

#[cfg(test)]
#[path = "keyring_connection.tests.rs"]
mod tests;
