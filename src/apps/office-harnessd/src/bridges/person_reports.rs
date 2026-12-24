// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::briefing_text_gate::HeldBriefingTexts;
use hierarchy_application::common::ports::{
    DeliveredReport, KeptDocument, PersonReport, PersonReports,
};
use kernel::visible_text;
use notification_domain::ItemDocument;

use super::{DocumentIntake, NeedsYouBridge, NewReport, NotificationBridge};

/// Hands a report for the person to the notification bridge, which
/// notifies the owner and puts the report on the sender's Needs you item
/// (0015/FR-007, FR-008), after its document was taken (0107).
pub struct PersonReportsBridge {
    notifications: NotificationBridge,
    needs_you: NeedsYouBridge,
    documents: Arc<DocumentIntake>,
}

impl PersonReportsBridge {
    #[must_use]
    pub fn new(
        notifications: NotificationBridge,
        needs_you: NeedsYouBridge,
        documents: Arc<DocumentIntake>,
    ) -> Self {
        Self {
            notifications,
            needs_you,
            documents,
        }
    }

    /// Puts the report on the item, and says whether the item is stored.
    fn record(
        &self,
        report: &PersonReport<'_>,
        choices: Vec<String>,
        document: Option<ItemDocument>,
    ) -> bool {
        self.notifications.record_report(
            report.sender,
            NewReport {
                kind: report.kind.as_str(),
                text: report.text.to_owned(),
                choices,
                document,
            },
        )
    }

    /// A failed write of a report without a document is told by the storage
    /// alert, as for every attention event.
    fn deliver_without_document(&self, report: &PersonReport<'_>) -> DeliveredReport {
        if report.choices.is_empty() {
            self.record(report, Vec::new(), None);
            return DeliveredReport::default();
        }
        let texts = self.documents.hold_texts();
        let choices = shown_choices(&texts, report.choices);
        self.record(report, choices.clone(), None);
        DeliveredReport {
            choices,
            document: None,
        }
    }
}

/// The choices as the office keeps them: secret values replaced, then in
/// visible form.
fn shown_choices(texts: &HeldBriefingTexts<'_>, choices: &[String]) -> Vec<String> {
    choices
        .iter()
        .map(|choice| visible_text(&texts.replaced(choice)))
        .collect()
}

impl PersonReports for PersonReportsBridge {
    fn deliver(&self, report: &PersonReport<'_>) -> Result<DeliveredReport, String> {
        let Some(path) = report.document else {
            return Ok(self.deliver_without_document(report));
        };
        let replaces = self.needs_you.document_of(report.sender);
        self.documents
            .keep_for(report.sender, path, replaces, |texts, document| {
                let choices = shown_choices(texts, report.choices);
                self.record(report, choices.clone(), Some(document.clone()))
                    .then(|| DeliveredReport {
                        choices,
                        document: Some(KeptDocument {
                            name: document.name.clone(),
                            size: document.size,
                            fingerprint: document.fingerprint.clone(),
                            copied_at: document.copied_at,
                        }),
                    })
            })
            .map_err(str::to_owned)
    }
}
