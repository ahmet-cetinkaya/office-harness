// SPDX-License-Identifier: AGPL-3.0-or-later

//! How the office starts a session of a CLI that reports its own status in
//! its terminal output (0053 D7): whether the session gets the channel, and
//! why it does not.

/// The environment variable that turns on the status reports of `pi`.
pub const PROGRAM_STATUS_VARIABLE: &str = "PI_PROGRAM_STATUS";
/// The value that turns the reports on.
pub const REPORTS_ON: &str = "1";

/// R4: the person's own environment turns the reports off.
pub const REASON_TURNED_OFF: &str =
    "the command or the login environment turns pi's status reports off";
/// R5: pi has no terminal interface to report from.
pub const REASON_NO_INTERFACE: &str =
    "pi runs without its terminal interface, so it reports no status";

/// What a start of such a CLI gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgramStatusPlan {
    /// The terminal scans the output. `add_variable` is false when the
    /// environment already holds the value that turns the reports on.
    Reporting { add_variable: bool },
    /// The session is estimated, for this reason.
    Estimated(String),
}

/// What the plan reads of the start.
pub struct ProgramStatusInputs<'a> {
    /// `Some(reason)` when the hook status setting is off (or unreadable).
    pub switched_off: Option<String>,
    /// The complete environment of the child: login environment, additions.
    pub environment: &'a [(String, String)],
    pub without_terminal_interface: bool,
}

impl ProgramStatusPlan {
    /// The first rule that applies wins, in the order of 0053 D7. A value
    /// of the person's own environment is kept, never overridden.
    #[must_use]
    pub fn decide(inputs: &ProgramStatusInputs<'_>) -> Self {
        if let Some(reason) = &inputs.switched_off {
            return Self::Estimated(reason.clone());
        }
        let persons_value = value_of(inputs.environment, PROGRAM_STATUS_VARIABLE);
        if persons_value.is_some_and(|value| value != REPORTS_ON) {
            return Self::Estimated(REASON_TURNED_OFF.to_owned());
        }
        if inputs.without_terminal_interface {
            return Self::Estimated(REASON_NO_INTERFACE.to_owned());
        }
        Self::Reporting {
            add_variable: persons_value.is_none(),
        }
    }
}

/// The value of a variable; Windows names ignore case.
fn value_of<'a>(environment: &'a [(String, String)], name: &str) -> Option<&'a str> {
    environment
        .iter()
        .rev()
        .find(|(candidate, _)| {
            if cfg!(windows) {
                candidate.eq_ignore_ascii_case(name)
            } else {
                candidate == name
            }
        })
        .map(|(_, value)| value.as_str())
}

#[cfg(test)]
#[path = "program_status_plan.tests.rs"]
mod tests;
