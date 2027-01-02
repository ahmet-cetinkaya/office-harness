// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_domain::{
    DocumentMark, ReportKind, ReportReceiver, TreeRow, person_report_record_text, report_line,
    report_receiver, report_record_text, validate_report_choices, validate_report_text,
    visible_text,
};
use kernel::{AgentId, visible_lines};

use crate::commands::hold::{HoldService, ReportSlot};
use crate::commands::send_directive::{
    DirectiveOutcome, INTERRUPTED, ParentReport, SendDirectiveHandler, SentReport, UNSUBMITTED,
    arrival_at,
};
use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::HierarchyStore;
use crate::common::ports::{
    DirectiveTarget, KeptDocument, PersonReport, PersonReports, ReportJournal,
};

/// Why a report to a parent names no document and no choice (0107).
pub const FOR_PERSON_ONLY: &str = "a document and choices go only with a report for the person";
/// Why the last report of a temp names no document (0107): its item goes with
/// the temp.
pub const NOT_WITH_THE_END: &str =
    "a done report ends a temp; send the document with an info report first";

const WINDOWS_LINE_BREAK: &str = "\r\n";

/// One report as the sender sent it: the text is the raw text, before its
/// visible form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub sender: AgentId,
    pub kind: ReportKind,
    pub text: String,
    pub for_person: bool,
    /// The answers that it offers, as the sender wrote them (0107).
    pub choices: Vec<String>,
    /// The path of its document, as the sender wrote it (0107).
    pub document: Option<String>,
}

/// Where an accepted report went (0015 contract, `report.send` result).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportDelivery {
    /// The report is on the sender's Needs you item, with the kept document
    /// when it named one.
    NeedsYou(Option<KeptDocument>),
    /// The report went to the parent's terminal, or waits in its queue, as
    /// a directive does (0012/FR-004).
    Parent(SentReport),
}

/// Sends one report upward (0015): to the sender's parent, or to the person
/// when the sender has no parent or asks for the person. The text must pass
/// the report rules, the parent must be running, and the holds and the
/// reports limit apply (FR-006). The office turns the text into its visible
/// form once, here, and passes only that form on (FR-003). Every refusal is
/// journaled, so the action record keeps every attempt (FR-009).
pub struct SendReportHandler {
    store: Arc<dyn HierarchyStore>,
    targets: Arc<dyn DirectiveTarget>,
    journal: Arc<dyn ReportJournal>,
    person: Arc<dyn PersonReports>,
    parent_delivery: Arc<SendDirectiveHandler>,
    hold_guard: Option<Arc<HoldService>>,
}

/// The ports a `SendReportHandler` talks to.
pub struct ReportPorts {
    pub store: Arc<dyn HierarchyStore>,
    pub targets: Arc<dyn DirectiveTarget>,
    pub journal: Arc<dyn ReportJournal>,
    pub person: Arc<dyn PersonReports>,
    /// The directive handler, whose queue a report to a parent shares
    /// (0015/FR-004, PB-2).
    pub parent_delivery: Arc<SendDirectiveHandler>,
}

impl SendReportHandler {
    #[must_use]
    pub fn new(ports: ReportPorts) -> Self {
        let ReportPorts {
            store,
            targets,
            journal,
            person,
            parent_delivery,
        } = ports;
        Self {
            store,
            targets,
            journal,
            person,
            parent_delivery,
            hold_guard: None,
        }
    }

    /// Puts the hold and rate-limit gate in front of a report for the
    /// person. The gate journals no refusal; this handler journals each one
    /// (0007). A report to a parent passes the gate of the directive handler
    /// that owns the parent's queue.
    #[must_use]
    pub fn with_hold_guard(mut self, hold_guard: Arc<HoldService>) -> Self {
        self.hold_guard = Some(hold_guard);
        self
    }

    /// # Errors
    /// `Storage` when the tree cannot be read or the parent's state cannot
    /// be read; `Invalid` naming the rule when the text breaks the report
    /// rules or the parent is not running; `Refused` with the reason when
    /// the parent's queue has no room, a hold or the reports limit stops it,
    /// or its document is refused; `Conflict` when the line cannot be typed.
    pub fn handle(&self, report: &Report) -> Result<ReportDelivery, HierarchyApplicationError> {
        let snapshot = self
            .store
            .snapshot()
            .map_err(|error| self.refused(report, None, error))?;
        let parent = match report_receiver(&snapshot.rows, report.sender, report.for_person) {
            ReportReceiver::Parent(parent) => Some(parent),
            ReportReceiver::Person => None,
        };
        if let Err(error) = validate_report_text(&report.text) {
            return Err(self.refused(report, parent, error.into()));
        }
        if let Err(error) = self.check_attached(report, parent) {
            return Err(self.refused(report, parent, error));
        }
        match parent {
            None => self.send_to_person(report, &snapshot.rows),
            Some(parent) => {
                let text = visible_text(&report.text);
                self.send_to_parent(report, parent, &text, &snapshot.rows)
            }
        }
    }

    /// The person reads the report in its lines; the record keeps it in one
    /// (0015/FR-003).
    fn send_to_person(
        &self,
        report: &Report,
        rows: &[TreeRow],
    ) -> Result<ReportDelivery, HierarchyApplicationError> {
        let slot = self.pass_holds(report, rows)?;
        let delivered = self
            .person
            .deliver(&PersonReport {
                sender: report.sender,
                kind: report.kind,
                text: &visible_lines(&report.text.replace(WINDOWS_LINE_BREAK, "\n")),
                choices: &report.choices,
                document: report.document.as_deref(),
            })
            .map_err(|reason| {
                // A refused document counts toward no limit (0107/FR-002).
                self.give_back(slot);
                self.refused(report, None, HierarchyApplicationError::Refused(reason))
            })?;
        let mark = delivered.document.as_ref().map(|document| DocumentMark {
            name: &document.name,
            size: document.size,
            fingerprint: &document.fingerprint,
        });
        self.journal.accepted(
            report.sender,
            report.sender,
            &person_report_record_text(
                report.kind,
                &visible_text(&report.text),
                &delivered.choices,
                mark.as_ref(),
            ),
        );
        Ok(ReportDelivery::NeedsYou(delivered.document))
    }

    /// The rules of the choices and of who may get a document, which need no
    /// look at the file (0107/FR-002, FR-007).
    fn check_attached(
        &self,
        report: &Report,
        parent: Option<AgentId>,
    ) -> Result<(), HierarchyApplicationError> {
        // The text is the protocol's, without the prefix of `Invalid` (0107).
        validate_report_choices(&report.choices)
            .map_err(|error| HierarchyApplicationError::InvalidInput(error.to_string()))?;
        let has_document = report.document.is_some();
        if parent.is_some() && (has_document || !report.choices.is_empty()) {
            return Err(HierarchyApplicationError::Refused(
                FOR_PERSON_ONLY.to_owned(),
            ));
        }
        if has_document && report.kind == ReportKind::Done && self.targets.is_temp(report.sender) {
            return Err(HierarchyApplicationError::Refused(
                NOT_WITH_THE_END.to_owned(),
            ));
        }
        Ok(())
    }

    /// Hands the report to the parent's queue as one line with the office's
    /// heading (0015/FR-004, A4), and records it under the parent; a typed
    /// report that got no Enter is recorded as unsubmitted too (0012/FR-003).
    fn send_to_parent(
        &self,
        report: &Report,
        parent: AgentId,
        text: &str,
        rows: &[TreeRow],
    ) -> Result<ReportDelivery, HierarchyApplicationError> {
        // A report goes to a parent that runs, or that is asleep and can
        // continue its session (FR-005, 0059/FR-001).
        let arrival = arrival_at(&*self.targets, parent)
            .map_err(|error| self.refused(report, Some(parent), error))?;
        let name = self
            .targets
            .name_of(report.sender)
            .unwrap_or_else(|| report.sender.to_string());
        let record_text = report_record_text(report.kind, text);
        let queued = ParentReport {
            sender: report.sender,
            parent,
            line: report_line(&visible_text(&name), report.sender, report.kind, text),
            record_text: record_text.clone(),
            kind: report.kind,
            arrival,
        };
        let sent = self
            .parent_delivery
            .send_report(&queued, rows)
            .map_err(|error| self.refused(report, Some(parent), error))?;
        self.journal.accepted(report.sender, parent, &record_text);
        let missing_enter = match sent.outcome {
            DirectiveOutcome::Unsubmitted => Some(UNSUBMITTED),
            DirectiveOutcome::Interrupted => Some(INTERRUPTED),
            _ => None,
        };
        if let Some(reason) = missing_enter {
            self.journal
                .refused(report.sender, Some(parent), &record_text, reason);
        }
        Ok(ReportDelivery::Parent(sent))
    }

    /// The holds and the reports limit for a report for the person, after
    /// every report rule, so a report the rules refuse never counts toward
    /// the limit (0007 A10). It has no target: a hold on the sender or one of
    /// its ancestors refuses it. The slot goes back when the document is
    /// refused.
    fn pass_holds(
        &self,
        report: &Report,
        rows: &[TreeRow],
    ) -> Result<Option<ReportSlot>, HierarchyApplicationError> {
        let Some(hold_guard) = &self.hold_guard else {
            return Ok(None);
        };
        hold_guard
            .reserve_report(report.sender, None, rows)
            .map(Some)
            .map_err(|refusal| {
                self.refused(
                    report,
                    None,
                    HierarchyApplicationError::Refused(refusal.reason),
                )
            })
    }

    fn give_back(&self, slot: Option<ReportSlot>) {
        if let (Some(slot), Some(hold_guard)) = (slot, &self.hold_guard) {
            hold_guard.release_report(slot);
        }
    }

    /// Journals a refusal with the text in visible form, so no control or
    /// bidirectional format character of a refused report reorders or acts
    /// on the record (0015/FR-003, final review L1).
    fn refused(
        &self,
        report: &Report,
        parent: Option<AgentId>,
        error: HierarchyApplicationError,
    ) -> HierarchyApplicationError {
        self.journal.refused(
            report.sender,
            parent,
            &visible_text(&report.text),
            &error.to_string(),
        );
        error
    }
}

#[cfg(test)]
#[path = "send_report_handler.tests.rs"]
mod tests;
