// SPDX-License-Identifier: AGPL-3.0-or-later

mod bounded_child;
mod cli_adapters;
mod dependency_links;
#[cfg(all(test, unix))]
mod executable_fixture;
#[cfg(test)]
mod file_view_fixture;
mod folder_reader;
mod git_compare;
mod git_parsing;
mod git_reader;
mod git_runner;
mod git_worktrees;
mod helper_launch;
mod local_file_view;
mod local_folder_check;
mod login_environment;
#[cfg(unix)]
mod login_shell;
mod model_list_command;
mod model_list_output;
mod program_lookup;
#[cfg(any(windows, test))]
mod registry_environment;
mod status_command;

pub use cli_adapters::{
    AttributionTiming, CliAdapterRegistry, CliSessionPresence, CliSessionTitler,
};
pub use folder_reader::{FilePresence, file_presence};
pub use git_runner::{GitRunner, LazyGitRunner};
pub use git_worktrees::GitWorktrees;
pub use helper_launch::{HelperLaunch, NOT_STARTED_UNHIDDEN};
pub use local_file_view::LocalFileView;
pub use local_folder_check::LocalFolderCheck;
pub use login_environment::{Environment, LoginEnvironment, ResolvedEnvironment};
pub use model_list_command::{ListCommand, run_model_list_command};
pub use program_lookup::find_program;
pub use status_command::run_status_command;
