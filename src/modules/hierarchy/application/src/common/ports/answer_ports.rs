// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::commands::send_directive::WaitingDirective;

/// Tells the host what became of an answer from Needs you (0055/D6). The
/// handler calls each method once per entry, after the entry left the queue
/// and outside the queue lock; the host writes the record of the person's
/// answer and changes the item. An answer never reaches the directive
/// journal.
pub trait AnswerOutcomes: Send + Sync {
    /// The text showed at the input line and the Enter followed.
    fn submitted(&self, entry: &WaitingDirective);

    /// The text was typed, but no Enter followed; `reason` says why.
    fn unsubmitted(&self, entry: &WaitingDirective, reason: &str);

    /// The answer left the queue untyped, for `reason`.
    fn withdrawn(&self, entry: &WaitingDirective, reason: &str);

    /// The end of the server cut the typing off, so the text may have
    /// reached the agent.
    fn cut_off(&self, entry: &WaitingDirective);
}
