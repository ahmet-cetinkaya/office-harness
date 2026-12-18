// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::SettingsStore;

use crate::bootstrap::ServerLog;

/// The office setting that decides whether an agent may change the office
/// structure, read at each request so a changed value applies to the next
/// one (0074 D2).
pub struct StructureAgentSettings {
    settings: Arc<dyn SettingsStore>,
    log: ServerLog,
}

impl StructureAgentSettings {
    #[must_use]
    pub fn new(settings: Arc<dyn SettingsStore>, log: ServerLog) -> Self {
        Self { settings, log }
    }

    /// Whether an agent may change the office structure. A failed read says
    /// no: the switch exists to keep agents out, so an unreadable one must
    /// not let them in.
    #[must_use]
    pub fn agents_change_structure(&self) -> bool {
        match self.settings.load() {
            Ok(settings) => settings.agents_change_structure,
            Err(error) => {
                self.log.error(&format!(
                    "the agent structure switch cannot be read, agents are kept out: {error}"
                ));
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "structure_agent_settings_source.tests.rs"]
mod tests;
