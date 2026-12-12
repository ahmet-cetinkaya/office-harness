// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::SettingsStore;

use crate::bootstrap::ServerLog;

/// The office setting that decides whether an agent may change the
/// definition of an agent of its subtree, read at each request so a changed
/// value applies to the next one (0037 D15).
pub struct DefinitionAgentSettings {
    settings: Arc<dyn SettingsStore>,
    log: ServerLog,
}

impl DefinitionAgentSettings {
    #[must_use]
    pub fn new(settings: Arc<dyn SettingsStore>, log: ServerLog) -> Self {
        Self { settings, log }
    }

    /// Whether an agent may edit definitions. A failed read says no: the
    /// switch exists to keep agents out, so an unreadable one must not let
    /// them in.
    #[must_use]
    pub fn agents_edit_definitions(&self) -> bool {
        match self.settings.load() {
            Ok(settings) => settings.agents_edit_definitions,
            Err(error) => {
                self.log.error(&format!(
                    "the agent definition switch cannot be read, agents are kept out: {error}"
                ));
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "definition_agent_settings_source.tests.rs"]
mod tests;
