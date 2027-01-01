// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use agent_application::common::interfaces::AgentStore;
use agent_infrastructure::persistence::SharedConnection;
use secret_application::{SecretPorts, SecretRedactor, SecretService, SecretTexts, StoreKeyVault};
use secret_infrastructure::persistence::SecretRepository;
use secret_infrastructure::{
    ChaChaRecordSealer, KeyFileVault, KeyringVault, OsStoreKeyGenerator, UnavailableKeyring,
};
use wire::APP_IDENTITY;

use crate::bridges::{AgentDirectoryBridge, SystemClock};
use crate::config::Config;

/// Off until the server binary turns it on, so that a test office, which never
/// does, never writes to the developer's own OS keyring.
static OS_KEYRING_ENABLED: AtomicBool = AtomicBool::new(false);

/// Lets every office that starts after this call keep its store key in the OS
/// keyring. The server binary calls it at its start; without it the store key
/// goes to the key file only.
pub fn enable_os_keyring() {
    OS_KEYRING_ENABLED.store(true, Ordering::SeqCst);
}

/// The secret services of the host (0026): the one service the gateway and
/// the agent connection call.
pub struct SecretServices {
    pub service: Arc<SecretService>,
    /// Knows the secret values for the redaction (FR-012); the service
    /// keeps it current at each change.
    pub redactor: Arc<SecretRedactor>,
}

/// Builds the secret service over the one database connection. The store key
/// goes to the OS keyring when it takes it, and otherwise to the owner-only
/// key file in the office's data folder (FR-003).
#[must_use]
pub fn build_secret_services(
    connection: &SharedConnection,
    config: &Config,
    agents: Arc<dyn AgentStore>,
    redactor: Arc<SecretRedactor>,
    texts: Arc<dyn SecretTexts>,
) -> SecretServices {
    let service = SecretService::new(SecretPorts {
        store: Arc::new(SecretRepository::new(connection.handle())),
        keyring: keyring(config),
        key_file: Arc::new(KeyFileVault::new(config.secret_key_path())),
        generator: Arc::new(OsStoreKeyGenerator),
        sealer: Arc::new(ChaChaRecordSealer),
        agents: Arc::new(AgentDirectoryBridge::new(agents)),
        clock: Arc::new(SystemClock),
        texts,
        redactor: Arc::clone(&redactor),
    });
    SecretServices {
        service: Arc::new(service),
        redactor,
    }
}

/// The office's own keyring account. Where the account cannot be named, the
/// keyring counts as not there and the store key goes to the key file.
fn keyring(config: &Config) -> Arc<dyn StoreKeyVault> {
    if !OS_KEYRING_ENABLED.load(Ordering::SeqCst) {
        return Arc::new(UnavailableKeyring);
    }
    match KeyringVault::for_office(
        APP_IDENTITY.keyring_service,
        &config.secret_office_id_path(),
    ) {
        Ok(vault) => Arc::new(vault),
        Err(_) => Arc::new(UnavailableKeyring),
    }
}
