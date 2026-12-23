// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use crate::common::interfaces::{PresenceQuery, TitleQuery};

/// Where and how the CLI of a run runs, kept for its name (0052 D11, A2; 0053
/// D10; 0102 D6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitlePlace {
    pub program: String,
    pub fixed_arguments: Vec<String>,
    /// The flags of the office additions.
    pub flags: Vec<String>,
    pub working_folder: PathBuf,
    pub environment: Vec<(String, String)>,
}

impl TitlePlace {
    /// The question that asks the CLI whether it stores `cli_session_id`.
    #[must_use]
    pub fn presence_query<'a>(&'a self, cli_session_id: &'a str) -> PresenceQuery<'a> {
        PresenceQuery {
            program: &self.program,
            fixed_arguments: &self.fixed_arguments,
            flags: &self.flags,
            cli_session_id,
            working_folder: &self.working_folder,
            environment: &self.environment,
        }
    }

    #[must_use]
    pub fn query<'a>(&'a self, cli_session_id: &'a str, title: &'a str) -> TitleQuery<'a> {
        TitleQuery {
            program: &self.program,
            fixed_arguments: &self.fixed_arguments,
            flags: &self.flags,
            cli_session_id,
            title,
            working_folder: &self.working_folder,
            environment: &self.environment,
        }
    }
}
