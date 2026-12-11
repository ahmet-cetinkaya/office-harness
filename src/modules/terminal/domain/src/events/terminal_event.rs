// SPDX-License-Identifier: AGPL-3.0-or-later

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
    /// The child rang the terminal bell: a `0x07` outside an OSC string. The
    /// notification bridge turns it into the "needs the user" notification.
    Bell,
    /// The child ended with this exit code.
    Exited { exit_code: u32 },
    /// The output file could not be written. The child keeps running.
    OutputStorageFailed,
}
