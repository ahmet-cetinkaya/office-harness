// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::interfaces::CliAdapter;
use agent_application::common::models::{CliVersion, SessionCommand, SessionNaming, SessionPlan};

use super::command_builder::new_session_command;

/// The oldest `pi` whose session options the office relies on.
const MINIMUM_VERSION: CliVersion = CliVersion::new(1, 6, 1);

/// The longest session name that `pi` shows.
const NAME_MAX_CHARS: usize = 100;

/// `pi`. For now a session starts as a general command; the session id and
/// the continue arrive with the session arguments of 0053 D4. An installed
/// `pi` older than the minimum version, or one that gives no version, runs
/// as a general command (0053 D3).
pub struct PiAdapter;

impl CliAdapter for PiAdapter {
    fn supports_continue(&self) -> bool {
        true
    }

    fn new_session(&self, plan: &SessionPlan<'_>) -> SessionCommand {
        new_session_command(plan, &[], None)
    }

    fn continue_session(
        &self,
        _plan: &SessionPlan<'_>,
        _cli_session_id: &str,
    ) -> Option<SessionCommand> {
        None
    }

    fn session_naming(&self) -> SessionNaming {
        SessionNaming::StartOption {
            max_chars: NAME_MAX_CHARS,
        }
    }

    fn minimum_version(&self) -> Option<CliVersion> {
        Some(MINIMUM_VERSION)
    }

    fn reports_program_status(&self) -> bool {
        true
    }

    fn checks_presence_before_continue(&self) -> bool {
        true
    }
}
