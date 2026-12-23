// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::services::{DEFAULT_CEO_GUIDE, DEFAULT_CEO_GUIDE_VERSION};
use agent_domain::value_objects::CeoGuideText;
use kernel::{Actor, TextRedactor, redactor_of_now, visible_lines, visible_text};

use crate::common::briefing_text_gate::{BriefingTextGate, HeldBriefingTexts};
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{CeoGuideStore, Clock, OfficeActionRecorder};
use crate::common::models::{
    AgentAction, CeoGuideOrigin, CeoGuideView, OfficeActionEntry, StoredCeoGuide,
};

/// The CEO guide of the office (0073): the default that comes with the app,
/// or the text that the person saved. Only the person changes it; the
/// requests that reach this service are refused on the agent connection.
#[derive(Clone)]
pub struct CeoGuideService {
    store: Arc<dyn CeoGuideStore>,
    recorder: Arc<dyn OfficeActionRecorder>,
    clock: Arc<dyn Clock>,
    /// Held from the read to the record of a change, so that the old text of
    /// each record is the text that the change replaced.
    gate: BriefingTextGate,
}

impl CeoGuideService {
    #[must_use]
    pub fn new(
        store: Arc<dyn CeoGuideStore>,
        recorder: Arc<dyn OfficeActionRecorder>,
        clock: Arc<dyn Clock>,
        gate: BriefingTextGate,
    ) -> Self {
        Self {
            store,
            recorder,
            clock,
            gate,
        }
    }

    /// The guide text in force, as stored: the briefing builder replaces the
    /// secret values and shows the text in visible form itself.
    ///
    /// # Errors
    /// `Storage` when the saved guide cannot be read.
    pub fn applied_text(&self) -> Result<String, ApplicationError> {
        Ok(self
            .store
            .find()?
            .map_or_else(|| DEFAULT_CEO_GUIDE.to_owned(), |guide| guide.text))
    }

    /// The card of the Settings view.
    ///
    /// # Errors
    /// `Storage` when the saved guide cannot be read.
    pub fn view(&self) -> Result<CeoGuideView, ApplicationError> {
        // Taken before the read, so a secret that is deleted in between does
        // not show its old value (0096 D10).
        let redactor = redactor_of_now(self.gate.redactor());
        Ok(view_of(self.store.find()?.as_ref(), &*redactor))
    }

    /// Saves `text` as the guide of the office with the current version of
    /// the default, each stored secret value in it replaced (0096/FR-001). A
    /// save of the text that is already saved with the current version writes
    /// and records nothing.
    ///
    /// # Errors
    /// `Invalid` with the rule that the text breaks, so nothing is saved;
    /// `Storage` when the guide cannot be read, written, or recorded.
    pub fn save(&self, text: &str) -> Result<CeoGuideView, ApplicationError> {
        let typed = CeoGuideText::parse(text)?;
        let held = self.gate.hold();
        let text = CeoGuideText::parse(&held.replaced(typed.as_str()))?;
        let before = self.store.find()?;
        let unchanged = before.as_ref().is_some_and(|saved| {
            saved.text == text.as_str() && saved.default_version == DEFAULT_CEO_GUIDE_VERSION
        });
        if unchanged {
            return Ok(view_of(before.as_ref(), held.redactor()));
        }
        let saved = StoredCeoGuide {
            text: text.as_str().to_owned(),
            default_version: DEFAULT_CEO_GUIDE_VERSION,
            saved_at: self.clock.now(),
        };
        self.store.save(&saved)?;
        self.record_change(&held, before.as_ref(), Some(&saved))?;
        Ok(view_of(Some(&saved), held.redactor()))
    }

    /// Removes the saved guide, so every CEO gets the default again. A reset
    /// of the default guide writes and records nothing.
    ///
    /// # Errors
    /// `Storage` when the guide cannot be read, written, or recorded.
    pub fn reset(&self) -> Result<CeoGuideView, ApplicationError> {
        let held = self.gate.hold();
        let Some(before) = self.store.find()? else {
            return Ok(view_of(None, held.redactor()));
        };
        self.store.delete()?;
        self.record_change(&held, Some(&before), None)?;
        Ok(view_of(None, held.redactor()))
    }

    fn record_change(
        &self,
        held: &HeldBriefingTexts<'_>,
        before: Option<&StoredCeoGuide>,
        after: Option<&StoredCeoGuide>,
    ) -> Result<(), ApplicationError> {
        // A record detail is one line, so a line feed shows as its sign.
        let text_of = |guide: Option<&StoredCeoGuide>| {
            visible_text(
                &held.replaced(guide.map_or(DEFAULT_CEO_GUIDE, |guide| guide.text.as_str())),
            )
        };
        let detail = format!("from \"{}\" to \"{}\"", text_of(before), text_of(after));
        self.recorder.record(&OfficeActionEntry {
            actor: Actor::User,
            action: AgentAction::GuideChange,
            detail: Some(detail),
            at: self.clock.now(),
        })?;
        Ok(())
    }
}

fn view_of(saved: Option<&StoredCeoGuide>, redactor: &dyn TextRedactor) -> CeoGuideView {
    // Each stored secret value replaced, in visible form.
    let shown = |text: &str| visible_lines(&redactor.redact_text(text));
    let text = saved.map_or(DEFAULT_CEO_GUIDE, |guide| guide.text.as_str());
    CeoGuideView {
        source: saved.map_or(CeoGuideOrigin::Default, |_| CeoGuideOrigin::Custom),
        text: shown(text),
        length: text.chars().count(),
        saved_at: saved.map(|guide| guide.saved_at),
        has_newer_default: saved
            .is_some_and(|guide| guide.default_version < DEFAULT_CEO_GUIDE_VERSION),
        default_text: shown(DEFAULT_CEO_GUIDE),
    }
}

#[cfg(test)]
#[path = "ceo_guide_service.tests.rs"]
mod tests;
