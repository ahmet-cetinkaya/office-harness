// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::errors::AgentError;
use agent_domain::value_objects::{SettingKey, Settings};
use rusqlite::{Connection, TransactionBehavior, params};

use crate::persistence::{PersistenceError, SharedConnection};

pub struct SettingsRepository {
    connection: SharedConnection,
}

impl SettingsRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// The stored settings over the defaults, so a missing row means its default.
    ///
    /// # Errors
    /// A storage failure, or a stored row with an unknown key or a bad value.
    pub fn load(&self) -> Result<Settings, PersistenceError> {
        self.connection.with(|connection| read_settings(connection))
    }

    /// Stores all settings in one transaction.
    ///
    /// # Errors
    /// A storage failure.
    pub fn save(&self, settings: &Settings) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            write_settings(&transaction, settings)?;
            Ok(transaction.commit()?)
        })
    }

    /// Changes one setting in one transaction with the read of the others, so
    /// a save or an import at the same time is not undone. The inner error is
    /// the rule that `value` breaks.
    ///
    /// # Errors
    /// As [`Self::load`] and [`Self::save`].
    pub fn change(
        &self,
        key: SettingKey,
        value: &str,
    ) -> Result<Result<Settings, AgentError>, PersistenceError> {
        self.connection.with(|connection| {
            let transaction =
                connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let mut settings = read_settings(&transaction)?;
            if let Err(broken_rule) = settings.set_from_text(key, value) {
                return Ok(Err(broken_rule));
            }
            write_settings(&transaction, &settings)?;
            transaction.commit()?;
            Ok(Ok(settings))
        })
    }
}

fn read_settings(connection: &Connection) -> Result<Settings, PersistenceError> {
    let mut statement = connection.prepare("SELECT key, value FROM agent_settings")?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut settings = Settings::default();
    for (name, value) in rows {
        let key = SettingKey::parse(&name)?;
        match settings.set_from_stored_text(key, &value) {
            // A focus shortcut stored before a later change reserved
            // its keys (0007 took Ctrl+Shift+H for the office hold)
            // falls back to the default instead of stopping the
            // server from starting. The jump key is the exception
            // and is kept (0008 D6).
            Err(AgentError::ReservedShortcut { .. }) if key == SettingKey::FocusShortcut => {}
            // Shortcut changes that this version cannot read (an
            // action it does not know) fall back to the defaults.
            Err(AgentError::InvalidShortcuts { .. } | AgentError::TooLarge { .. })
                if key == SettingKey::AppShortcuts => {}
            // A terminal look that this version cannot read (a field
            // it does not know) falls back to the defaults (0038).
            Err(AgentError::InvalidTerminalAppearance { .. } | AgentError::TooLarge { .. })
                if key == SettingKey::TerminalAppearance => {}
            // A setup record that this version cannot read reads as
            // not started (0078).
            Err(AgentError::InvalidSetupState { .. } | AgentError::TooLarge { .. })
                if key == SettingKey::SetupState => {}
            // A language that the list no longer has reads as none, so the
            // office starts and uses the system language (0099).
            Err(AgentError::UnknownLanguage { .. }) => {}
            stored => stored?,
        }
    }
    Ok(settings)
}

fn write_settings(connection: &Connection, settings: &Settings) -> Result<(), PersistenceError> {
    for key in SettingKey::ALL {
        connection.execute(
            "INSERT INTO agent_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key.as_str(), settings.value_of(key)],
        )?;
    }
    Ok(())
}
