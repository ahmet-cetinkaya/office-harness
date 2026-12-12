// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};

use agent_application::common::errors::PortError;
use agent_domain::value_objects::{SettingKey, Settings};

use super::*;

/// Settings in memory that can start failing, like a broken disk.
#[derive(Default)]
struct SwitchableSettings {
    settings: Mutex<Settings>,
    failing: Mutex<bool>,
}

impl SettingsStore for SwitchableSettings {
    fn load(&self) -> Result<Settings, PortError> {
        if *self.failing.lock().unwrap_or_else(PoisonError::into_inner) {
            return Err(PortError::Storage {
                message: "the settings cannot be read".to_owned(),
                is_disk_failure: true,
            });
        }
        Ok(self
            .settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }

    fn save(&self, settings: &Settings) -> Result<(), PortError> {
        self.settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone_from(settings);
        Ok(())
    }
}

fn source_over(store: &Arc<SwitchableSettings>) -> DefinitionAgentSettings {
    let folder = tempfile::tempdir().expect("folder");
    let config = crate::config::Config {
        data_folder: folder.path().join("office"),
    };
    let log = crate::bootstrap::open_log(&config).expect("log");
    DefinitionAgentSettings::new(Arc::clone(store) as Arc<dyn SettingsStore>, log)
}

#[test]
fn the_default_lets_agents_in() {
    let store = Arc::new(SwitchableSettings::default());

    assert!(source_over(&store).agents_edit_definitions());
}

#[test]
fn a_changed_setting_applies_to_the_next_call() {
    let store = Arc::new(SwitchableSettings::default());
    let source = source_over(&store);
    let mut settings = Settings::default();
    settings
        .set_from_text(SettingKey::AgentsEditDefinitions, "off")
        .expect("valid");
    store.save(&settings).expect("saved");

    assert!(!source.agents_edit_definitions());

    settings
        .set_from_text(SettingKey::AgentsEditDefinitions, "on")
        .expect("valid");
    store.save(&settings).expect("saved");

    assert!(source.agents_edit_definitions());
}

#[test]
fn an_unreadable_setting_keeps_agents_out() {
    let store = Arc::new(SwitchableSettings::default());
    let source = source_over(&store);
    *store.failing.lock().unwrap_or_else(PoisonError::into_inner) = true;

    assert!(!source.agents_edit_definitions());
}
