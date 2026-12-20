// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};

use agent_domain::services::{DEFAULT_CEO_GUIDE, DEFAULT_CEO_GUIDE_VERSION};
use agent_domain::value_objects::CeoGuideText;
use kernel::{Actor, TextRedactor, visible_lines, visible_text};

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
    redactor: Arc<dyn TextRedactor>,
    /// Held from the read to the record of a change, so that the old text of
    /// each record is the text that the change replaced.
    changing: Arc<Mutex<()>>,
}

impl CeoGuideService {
    #[must_use]
    pub fn new(
        store: Arc<dyn CeoGuideStore>,
        recorder: Arc<dyn OfficeActionRecorder>,
        clock: Arc<dyn Clock>,
        redactor: Arc<dyn TextRedactor>,
    ) -> Self {
        Self {
            store,
            recorder,
            clock,
            redactor,
            changing: Arc::new(Mutex::new(())),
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
        Ok(self.view_of(self.store.find()?.as_ref()))
    }

    /// Saves `text` as the guide of the office with the current version of
    /// the default. A save of the text that is already saved with the current
    /// version writes and records nothing.
    ///
    /// # Errors
    /// `Invalid` with the rule that the text breaks, so nothing is saved;
    /// `Storage` when the guide cannot be read, written, or recorded.
    pub fn save(&self, text: &str) -> Result<CeoGuideView, ApplicationError> {
        let text = CeoGuideText::parse(text)?;
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let before = self.store.find()?;
        let unchanged = before.as_ref().is_some_and(|saved| {
            saved.text == text.as_str() && saved.default_version == DEFAULT_CEO_GUIDE_VERSION
        });
        if unchanged {
            return Ok(self.view_of(before.as_ref()));
        }
        let saved = StoredCeoGuide {
            text: text.as_str().to_owned(),
            default_version: DEFAULT_CEO_GUIDE_VERSION,
            saved_at: self.clock.now(),
        };
        self.store.save(&saved)?;
        self.record_change(before.as_ref(), Some(&saved))?;
        Ok(self.view_of(Some(&saved)))
    }

    /// Removes the saved guide, so every CEO gets the default again. A reset
    /// of the default guide writes and records nothing.
    ///
    /// # Errors
    /// `Storage` when the guide cannot be read, written, or recorded.
    pub fn reset(&self) -> Result<CeoGuideView, ApplicationError> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(before) = self.store.find()? else {
            return Ok(self.view_of(None));
        };
        self.store.delete()?;
        self.record_change(Some(&before), None)?;
        Ok(self.view_of(None))
    }

    fn view_of(&self, saved: Option<&StoredCeoGuide>) -> CeoGuideView {
        let text = saved.map_or(DEFAULT_CEO_GUIDE, |guide| guide.text.as_str());
        CeoGuideView {
            source: saved.map_or(CeoGuideOrigin::Default, |_| CeoGuideOrigin::Custom),
            text: self.shown(text),
            length: text.chars().count(),
            saved_at: saved.map(|guide| guide.saved_at),
            has_newer_default: saved
                .is_some_and(|guide| guide.default_version < DEFAULT_CEO_GUIDE_VERSION),
            default_text: self.shown(DEFAULT_CEO_GUIDE),
        }
    }

    /// The text with each stored secret value replaced, in visible form.
    fn shown(&self, text: &str) -> String {
        visible_lines(&self.redactor.redact_text(text))
    }

    fn record_change(
        &self,
        before: Option<&StoredCeoGuide>,
        after: Option<&StoredCeoGuide>,
    ) -> Result<(), ApplicationError> {
        // A record detail is one line, so a line feed shows as its sign.
        let text_of = |guide: Option<&StoredCeoGuide>| {
            visible_text(
                &self
                    .redactor
                    .redact_text(guide.map_or(DEFAULT_CEO_GUIDE, |guide| guide.text.as_str())),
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

#[cfg(test)]
#[path = "ceo_guide_service.tests.rs"]
mod tests;
