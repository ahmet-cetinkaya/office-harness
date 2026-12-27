// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::commands::send_directive::WaitingDirective;

/// Tells the host what became of a references message of the person
/// (0091/D12) or of a request to review a memory (0101/FR-009). The handler
/// calls each method once per entry, after the entry left the queue and
/// outside the queue lock; the host records the outcome and publishes the
/// event. Neither message reaches the directive journal.
pub trait PersonMessageOutcomes: Send + Sync {
    /// The text showed at the input line and the Enter followed.
    fn submitted(&self, entry: &WaitingDirective);

    /// The text was typed, but no Enter followed; `reason` says why.
    fn unsubmitted(&self, entry: &WaitingDirective, reason: &str);

    /// The message left the queue untyped, for `reason`.
    fn withdrawn(&self, entry: &WaitingDirective, reason: &str);

    /// The end of the server cut the typing off, so the text may have
    /// reached the agent.
    fn cut_off(&self, entry: &WaitingDirective);
}
