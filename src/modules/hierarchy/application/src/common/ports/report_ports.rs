// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::ReportKind;
use kernel::{AgentId, Timestamp};

/// Keeps reports in the action record (0015/FR-009). The bridge owns a
/// failed record write, so a report is never refused for a record failure.
pub trait ReportJournal: Send + Sync {
    /// Records an accepted report under `receiver`: the parent, or the
    /// sender itself for a report for the person. The sender is the actor.
    fn accepted(&self, sender: AgentId, receiver: AgentId, record_text: &str);

    /// Records a refused report, with the text as it was sent, in the
    /// sender's record and, when the report had one, in the parent's.
    fn refused(&self, sender: AgentId, parent: Option<AgentId>, text: &str, reason: &str);
}

/// An accepted report on its way to the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersonReport<'a> {
    pub sender: AgentId,
    pub kind: ReportKind,
    /// Already in visible form.
    pub text: &'a str,
    /// As the sender wrote them. The bridge replaces secret values and shows
    /// them in visible form.
    pub choices: &'a [String],
    /// The path of the document as the sender wrote it.
    pub document: Option<&'a str>,
}

/// The document that the office kept (0107).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptDocument {
    pub name: String,
    pub size: u64,
    pub fingerprint: String,
    pub copied_at: Timestamp,
}

/// What the report became.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeliveredReport {
    /// The choices as the office kept them.
    pub choices: Vec<String>,
    pub document: Option<KeptDocument>,
}

/// Hands a report for the person to the owner: a notification and the
/// report on the sender's Needs you item (0015/FR-007). The bridge owns a
/// failed write and raises the office's storage alert, as for every
/// attention event.
pub trait PersonReports: Send + Sync {
    /// Takes the document first, when the report names one.
    ///
    /// # Errors
    /// The reason for the sender when the document is refused. Nothing of the
    /// report is kept then.
    fn deliver(&self, report: &PersonReport<'_>) -> Result<DeliveredReport, String>;
}
