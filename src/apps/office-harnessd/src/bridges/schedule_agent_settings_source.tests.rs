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

fn source_over(store: &Arc<SwitchableSettings>) -> ScheduleAgentSettings {
    let folder = tempfile::tempdir().expect("folder");
    let config = crate::config::Config {
        data_folder: folder.path().join("office"),
    };
    let log = crate::bootstrap::open_log(&config).expect("log");
    ScheduleAgentSettings::new(Arc::clone(store) as Arc<dyn SettingsStore>, log)
}

#[test]
fn the_defaults_let_agents_in_with_ten_schedules_each() {
    let store = Arc::new(SwitchableSettings::default());
    let source = source_over(&store);

    assert!(source.agents_manage_schedules());
    assert_eq!(source.schedules_per_agent(), 10);
}

#[test]
fn a_changed_setting_applies_to_the_next_call() {
    let store = Arc::new(SwitchableSettings::default());
    let source = source_over(&store);
    let mut changed = Settings::default();
    changed
        .set_from_text(SettingKey::AgentsManageSchedules, "off")
        .expect("valid");
    changed
        .set_from_text(SettingKey::LimitSchedulesPerAgent, "4")
        .expect("valid");
    store.save(&changed).expect("saved");

    assert!(!source.agents_manage_schedules());
    assert_eq!(source.schedules_per_agent(), 4);
}

#[test]
fn a_failed_read_keeps_agents_out_and_gives_the_default_count() {
    let store = Arc::new(SwitchableSettings::default());
    let source = source_over(&store);
    *store.failing.lock().expect("lock") = true;

    assert!(!source.agents_manage_schedules());
    assert_eq!(source.schedules_per_agent(), 10);
}

#[test]
fn a_failed_read_is_an_error_for_the_caller_that_must_not_take_it_as_a_choice() {
    let store = Arc::new(SwitchableSettings::default());
    let source = source_over(&store);
    assert_eq!(source.read_agents_manage_schedules(), Ok(true));
    *store.failing.lock().expect("lock") = true;

    assert!(source.read_agents_manage_schedules().is_err());
}
