// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Instant;

/// What a terminal reports about its child. The agent bridge turns these into
/// status changes; the terminal module knows nothing about agents' meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalEvent {
    /// The child wrote its first output after the start.
    FirstOutput,
    /// The child changed the screen, and then nothing for the quiet period.
    /// Output that changes no cell of the screen does not count (0050/FR-001).
    QuietPeriod,
    /// The child changed the screen again after a `QuietPeriod`, in a run of
    /// separate changes (0050/FR-002). It is sent once for each change from
    /// quiet to active, not for each chunk of output.
    OutputResumed,
    /// A question has stood on the screen for the quiet period, whatever else
    /// moved (0093 Terms). It is sent before the `QuietPeriod` that ends at
    /// the same moment.
    QuestionShown,
    /// The question of the last `QuestionShown` left the screen.
    QuestionGone,
    /// The child rang the terminal bell: a `0x07` outside an OSC string. The
    /// notification bridge turns it into the "needs the user" notification.
    Bell,
    /// The child ended with this exit code.
    Exited { exit_code: u32 },
    /// The output file could not be written. The child keeps running.
    OutputStorageFailed,
    /// The child reported its own status on the program status channel
    /// (`ESC ] 7501`). `at` is the monotonic instant at which the terminal read
    /// the bytes of the report. Only runs that asked for the scan send it.
    ProgramStatus { state: ProgramState, at: Instant },
    /// A `blocked` report of the program status channel was dropped by the
    /// rate limit of 50 reports per second, so the host must treat the run as
    /// blocked (open the question hold) instead of losing the report. `at` is
    /// as for `ProgramStatus`. At most one of these is sent per window of the limit.
    ProgramStatusDropped { at: Instant },
}

/// The state of a program status report. The message, kind, and app of a
/// report are never read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramState {
    Working,
    Blocked,
    Done,
    Error,
    Idle,
}
