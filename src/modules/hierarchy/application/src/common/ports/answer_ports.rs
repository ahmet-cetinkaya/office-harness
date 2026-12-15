// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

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

/// The conversation each agent is in, as the plain string that an answer
/// carries (0055/D2). The host implements it; the hierarchy never learns what
/// a session is.
pub trait AnswerSessions: Send + Sync {
    /// The key of the agent's current conversation, or `None` while a new
    /// session starts and no key exists yet.
    fn current_key(&self, agent_id: AgentId) -> Option<String>;
}
