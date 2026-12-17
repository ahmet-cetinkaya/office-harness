// SPDX-License-Identifier: AGPL-3.0-or-later

//! The subcommands that run instead of the server and exit: the login-start
//! commands `register`, `unregister`, and `status` (plan D13), the
//! `agent-call` helper of an agent session, and the `hook-report` sender of a
//! status hook.

pub mod agent_call;
mod cli_error;
mod command;
pub mod hook_report;
mod login_item;
mod login_start;
mod run;
mod system_login_item;

pub use cli_error::CliError;
pub use command::{Command, split_command};
pub use login_item::{LoginItem, LoginItemError};
pub use login_start::{AppStartOutcome, LoginStart};
pub use run::run;
pub use system_login_item::SystemLoginItem;
