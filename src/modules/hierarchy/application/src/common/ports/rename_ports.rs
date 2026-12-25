// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::commands::send_directive::WaitingDirective;

/// What the terminal did with a name command (0102 D5a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameTyping {
    /// The line showed the command and the Enter followed.
    Submitted,
    /// The line did not show the command in time and the office removed it, so
    /// nothing of it is left.
    Removed,
    /// Nothing was typed, because the person types or has unsent text at the
    /// line: the command waits again and keeps its tries.
    LineInUse,
    /// Nothing more to type, for this reason: the name stays in the office.
    OfficeOnly(String),
}

/// How a name command left the queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameCommandEnd {
    Submitted,
    /// The CLI did not take the name from this command, for this reason.
    NotGiven(String),
    /// The command was withdrawn or dropped before its typing, for this
    /// reason.
    Withdrawn(String),
}

/// The host's side of a name command (0102 D4): it knows the sessions, their
/// stored names, and the switch of the person.
pub trait NameCommands: Send + Sync {
    /// Why `entry` may not be typed any more, or `None`: the renamed session
    /// is not the running one, or the asking agent lost its right.
    fn refusal(&self, entry: &WaitingDirective) -> Option<String>;

    /// Builds the line from the stored name and types it. It returns only
    /// when no key of it is on its way.
    ///
    /// # Errors
    /// The host's message when the line could not be written.
    fn type_command(&self, entry: &WaitingDirective) -> Result<NameTyping, String>;

    /// The entry left the queue. Called once per entry, outside every lock.
    fn ended(&self, entry: &WaitingDirective, end: NameCommandEnd);
}
