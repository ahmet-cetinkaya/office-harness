// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::interfaces::CliAdapter;
use agent_application::common::models::{
    CliVersion, RenameWay, SessionCommand, SessionNaming, SessionPlan,
};

use super::command_builder::{continue_command, new_session_command};

/// The oldest `pi` whose session options the office relies on.
const MINIMUM_VERSION: CliVersion = CliVersion::new(1, 6, 1);

/// The longest session name that `pi` shows.
const NAME_MAX_CHARS: usize = 100;

const NAME_COMMAND: &str = "/name ";

/// The note when the command chooses its own `pi` session (0053 D12 N1).
pub const OWN_SESSION_NOTE: &str =
    "the command chooses its own pi session, so the office cannot continue it";

/// The note when the command holds `--` (0053 D12 N2).
pub const END_OF_OPTIONS_NOTE: &str =
    "the command holds --, so the office adds no pi option and cannot continue it";

/// The options with which `pi` picks, forks, or turns off its session. Each
/// also counts as `--option=value`.
const OWN_SESSION_OPTIONS: [&str; 8] = [
    "--session",
    "--session-id",
    "--fork",
    "--continue",
    "-c",
    "--resume",
    "-r",
    "--no-session",
];

/// The argument after which `pi` reads every word as prompt text.
const END_OF_OPTIONS: &str = "--";

/// The options that run `pi` without its terminal interface.
const PRINT_OPTIONS: [&str; 2] = ["-p", "--print"];

/// The option whose next argument is the mode, and the modes that run
/// without the terminal interface. `pi` does not read `--mode=rpc`.
const MODE_OPTION: &str = "--mode";
const MODES_WITHOUT_INTERFACE: [&str; 2] = ["json", "rpc"];

/// `pi`: a new session fixes its id with `--session-id`, and a continue
/// repeats it; a task session also passes its name with `--name` (0053 D4).
/// A command that chooses its own session, or that holds `--`, gets no
/// option from the office and a note. An installed `pi` older than the
/// minimum version, or one that gives no version, runs as a general command
/// (0053 D3).
pub struct PiAdapter;

/// Why the office adds nothing to the command line of a `pi` start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    OwnSession,
    EndOfOptions,
}

impl Refusal {
    fn note(self) -> &'static str {
        match self {
            Self::OwnSession => OWN_SESSION_NOTE,
            Self::EndOfOptions => END_OF_OPTIONS_NOTE,
        }
    }
}

/// The arguments of the person's command and the additions' flags, in
/// command order.
fn person_arguments<'a>(plan: &'a SessionPlan<'_>) -> impl Iterator<Item = &'a str> {
    plan.fixed_arguments
        .iter()
        .chain(plan.flags)
        .map(String::as_str)
}

/// The arguments before a `--`, which are the ones `pi` reads as options.
fn option_arguments<'a>(plan: &'a SessionPlan<'_>) -> impl Iterator<Item = &'a str> {
    person_arguments(plan).take_while(|argument| *argument != END_OF_OPTIONS)
}

fn is_own_session_option(argument: &str) -> bool {
    OWN_SESSION_OPTIONS.iter().any(|option| {
        argument == *option
            || argument
                .strip_prefix(option)
                .is_some_and(|rest| rest.starts_with('='))
    })
}

fn refusal_of(plan: &SessionPlan<'_>) -> Option<Refusal> {
    if option_arguments(plan).any(is_own_session_option) {
        return Some(Refusal::OwnSession);
    }
    person_arguments(plan)
        .any(|argument| argument == END_OF_OPTIONS)
        .then_some(Refusal::EndOfOptions)
}

/// Whether the person's options run `pi` without its terminal interface.
fn runs_without_interface(plan: &SessionPlan<'_>) -> bool {
    let mut options = option_arguments(plan);
    while let Some(argument) = options.next() {
        if PRINT_OPTIONS.contains(&argument) {
            return true;
        }
        if argument == MODE_OPTION
            && options
                .next()
                .is_some_and(|mode| MODES_WITHOUT_INTERFACE.contains(&mode))
        {
            return true;
        }
    }
    false
}

impl CliAdapter for PiAdapter {
    fn supports_continue(&self) -> bool {
        true
    }

    fn new_session(&self, plan: &SessionPlan<'_>) -> SessionCommand {
        let mut command = if let Some(refusal) = refusal_of(plan) {
            let unnamed = SessionPlan {
                session_name: None,
                briefing_arguments: &[],
                ..*plan
            };
            let mut command = new_session_command(&unnamed, &[], None);
            command.note = Some(refusal.note().to_owned());
            command
        } else {
            let id = plan.proposed_cli_session_id;
            let mut own_arguments = vec!["--session-id", id];
            if let Some(name) = plan.session_name {
                own_arguments.extend(["--name", name]);
            }
            new_session_command(plan, &own_arguments, Some(id.to_owned()))
        };
        command.without_terminal_interface = runs_without_interface(plan);
        command
    }

    fn continue_session(
        &self,
        plan: &SessionPlan<'_>,
        cli_session_id: &str,
    ) -> Option<SessionCommand> {
        if refusal_of(plan).is_some() {
            return None;
        }
        let mut own_arguments = vec!["--session-id", cli_session_id];
        if let Some(name) = plan.session_name {
            own_arguments.extend(["--name", name]);
        }
        let mut command = continue_command(plan, &own_arguments);
        command.without_terminal_interface = runs_without_interface(plan);
        Some(command)
    }

    fn continue_refusal(&self, plan: &SessionPlan<'_>) -> Option<String> {
        refusal_of(plan).map(|refusal| refusal.note().to_owned())
    }

    fn session_naming(&self) -> SessionNaming {
        SessionNaming::StartOptionChecked {
            max_chars: NAME_MAX_CHARS,
        }
    }

    fn rename_way(&self) -> RenameWay {
        RenameWay::Typed {
            command: NAME_COMMAND,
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

#[cfg(test)]
#[path = "pi.tests.rs"]
mod tests;
