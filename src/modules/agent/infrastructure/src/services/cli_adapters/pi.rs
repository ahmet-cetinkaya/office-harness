// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::interfaces::{CliAdapter, InstructionsStart};
use agent_application::common::models::{
    CliVersion, RenameWay, SessionCommand, SessionNaming, SessionPlan,
};

use super::command_builder::{continue_command, new_session_command};
use super::pi_sessions::own_instructions_file;

/// The oldest `pi` whose session options the office relies on.
const MINIMUM_VERSION: CliVersion = CliVersion::new(1, 6, 1);

/// The oldest `pi` whose option for added instructions the office relies on.
const INSTRUCTIONS_VERSION: CliVersion = CliVersion::new(1, 10, 0);

/// Why a start gets no added instructions (0106/FR-003).
const INSTRUCTIONS_VERSION_TOO_OLD: &str = "pi did not answer version 1.10.0 or later";
const NO_OFFICE_OPTION: &str =
    "The command chooses its own session or holds --, so the office adds no option";
const OWN_INSTRUCTIONS_FILE: &str =
    "The start option would keep pi from reading its own APPEND_SYSTEM.md";
const UNKNOWN_INSTRUCTIONS_FILE: &str =
    "The office cannot tell whether pi has an APPEND_SYSTEM.md of its own";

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
fn person_arguments<'a>(plan: &'a SessionPlan<'_>) -> impl Iterator<Item = &'a str> + Clone {
    plan.fixed_arguments
        .iter()
        .chain(plan.flags)
        .map(String::as_str)
}

/// The arguments before a `--`, which are the ones `pi` reads as options.
fn before_end_of_options<'a>(
    arguments: impl Iterator<Item = &'a str>,
) -> impl Iterator<Item = &'a str> {
    arguments.take_while(|argument| *argument != END_OF_OPTIONS)
}

fn is_own_session_option(argument: &str) -> bool {
    OWN_SESSION_OPTIONS.iter().any(|option| {
        argument == *option
            || argument
                .strip_prefix(option)
                .is_some_and(|rest| rest.starts_with('='))
    })
}

fn refusal_of<'a>(mut arguments: impl Iterator<Item = &'a str> + Clone) -> Option<Refusal> {
    if before_end_of_options(arguments.clone()).any(is_own_session_option) {
        return Some(Refusal::OwnSession);
    }
    arguments
        .any(|argument| argument == END_OF_OPTIONS)
        .then_some(Refusal::EndOfOptions)
}

/// Whether the person's options run `pi` without its terminal interface.
fn runs_without_interface(plan: &SessionPlan<'_>) -> bool {
    let mut options = before_end_of_options(person_arguments(plan));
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
        let mut command = if let Some(refusal) = refusal_of(person_arguments(plan)) {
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
        if refusal_of(person_arguments(plan)).is_some() {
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
        refusal_of(person_arguments(plan)).map(|refusal| refusal.note().to_owned())
    }

    fn start_instructions_refusal(&self, start: &InstructionsStart<'_>) -> Option<&'static str> {
        if start
            .version
            .is_none_or(|version| version < INSTRUCTIONS_VERSION)
        {
            return Some(INSTRUCTIONS_VERSION_TOO_OLD);
        }
        if refusal_of(start.arguments.iter().map(String::as_str)).is_some() {
            return Some(NO_OFFICE_OPTION);
        }
        match own_instructions_file(start) {
            Ok(false) => None,
            Ok(true) => Some(OWN_INSTRUCTIONS_FILE),
            Err(_) => Some(UNKNOWN_INSTRUCTIONS_FILE),
        }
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
