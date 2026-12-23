// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::{SettingKey, Settings};

use crate::common::errors::{ApplicationError, PortError};

pub trait SettingsStore: Send + Sync {
    /// # Errors
    /// `Storage`.
    fn load(&self) -> Result<Settings, PortError>;

    /// # Errors
    /// `Storage`.
    fn save(&self, settings: &Settings) -> Result<(), PortError>;

    /// Changes one setting and answers all of them. A store that more than one
    /// caller writes does it in one step, so no other write is undone.
    ///
    /// # Errors
    /// `Storage`, or the rule that `value` breaks; nothing changed then.
    fn change(&self, key: SettingKey, value: &str) -> Result<Settings, ApplicationError> {
        let mut settings = self.load()?;
        settings.set_from_text(key, value)?;
        self.save(&settings)?;
        Ok(settings)
    }
}
