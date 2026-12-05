// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::SettingsStore;
use agent_domain::value_objects::Settings;
use schedule_application::common::interfaces::AgentCapSource;

use crate::bootstrap::ServerLog;

/// The office settings that decide what an agent may do with schedules,
/// read at each request so a changed value applies to the next one
/// (0035 D5).
pub struct ScheduleAgentSettings {
    settings: Arc<dyn SettingsStore>,
    log: ServerLog,
}

impl ScheduleAgentSettings {
    #[must_use]
    pub fn new(settings: Arc<dyn SettingsStore>, log: ServerLog) -> Self {
        Self { settings, log }
    }

    /// Whether an agent may read and change schedules. A failed read says no:
    /// the switch exists to keep agents out, so an unreadable one must not
    /// let them in.
    #[must_use]
    pub fn agents_manage_schedules(&self) -> bool {
        self.read_agents_manage_schedules().unwrap_or_else(|error| {
            self.log.error(&format!(
                "the agent schedule switch cannot be read, agents are kept out: {error}"
            ));
            false
        })
    }

    /// The switch as the setting holds it, or the failure of the read, for a
    /// caller that must not read a failure as a choice of the person.
    ///
    /// # Errors
    ///
    /// The text of the failed read of the settings.
    pub fn read_agents_manage_schedules(&self) -> Result<bool, String> {
        self.settings
            .load()
            .map(|settings| settings.agents_manage_schedules)
            .map_err(|error| error.to_string())
    }

    /// The most schedules one agent may hold. A failed read gives the
    /// default, as the office schedule cap does.
    #[must_use]
    pub fn schedules_per_agent(&self) -> u32 {
        match self.settings.load() {
            Ok(settings) => settings.limit_schedules_per_agent,
            Err(error) => {
                self.log.error(&format!(
                    "the schedules per agent cannot be read, the default applies: {error}"
                ));
                Settings::default().limit_schedules_per_agent
            }
        }
    }
}

impl AgentCapSource for ScheduleAgentSettings {
    fn per_agent_cap(&self) -> u32 {
        self.schedules_per_agent()
    }
}

#[cfg(test)]
#[path = "schedule_agent_settings_source.tests.rs"]
mod tests;
