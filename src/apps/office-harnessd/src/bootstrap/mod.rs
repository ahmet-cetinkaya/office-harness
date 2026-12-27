// SPDX-License-Identifier: AGPL-3.0-or-later

mod access_services;
mod agent_services;
mod backup_services;
mod board_services;
mod database;
mod directive_delivery;
mod hierarchy_services;
mod instance_lock;
mod interrupt_agents;
mod kept_answers;
mod kept_entries;
mod layout_migration;
mod memory_services;
mod migrations;
mod notification_services;
mod private_folder;
mod process_hardening;
mod schedule_services;
mod secret_services;
mod server_log;
mod services;
mod shutdown_signal;
mod start_maintenance;
mod startup_error;
mod storage_alerts;
mod template_services;
mod terminal_services;

pub use access_services::{AccessServices, build_access_services};
pub use agent_services::{AgentServices, build_agent_services};
pub use backup_services::{BackupServices, build_backup_services};
pub use board_services::{BoardServices, build_board_services};
pub use database::open_database;
pub use hierarchy_services::{HierarchyServices, build_hierarchy_services};
pub use instance_lock::{InstanceLock, acquire_single_instance};
pub use interrupt_agents::interrupt_running_agents;
pub use kept_entries::restore_kept_entries;
pub use layout_migration::{MOVE_NOTE_FILE, MoveOutcome, move_private_files};
pub use memory_services::{MemoryServices, build_memory_services};
pub use migrations::run_migrations;
pub use notification_services::{NotificationServices, build_notification_services};
pub use private_folder::prepare_folders;
pub use process_hardening::refuse_memory_dumps;
pub use schedule_services::{
    AgentCommandCheck, ScheduleServices, TreeParentCheck, build_schedule_services,
};
pub use secret_services::{SecretServices, build_secret_services, enable_os_keyring};
pub use server_log::{ServerLog, open_log};
pub use services::{Services, migrate_all, start, start_with};
pub use shutdown_signal::wait_for_shutdown_signal;
pub use startup_error::{ALREADY_RUNNING_EXIT_CODE, StartupError};
pub use storage_alerts::{STORAGE_ERROR_EVENT, StorageAlert, StorageAlerts};
pub use template_services::{TemplateServices, build_template_services};
pub use terminal_services::{LoginSetup, TerminalServices, build_terminal_services};
