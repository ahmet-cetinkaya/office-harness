// SPDX-License-Identifier: AGPL-3.0-or-later

//! Takes the file that an agent names as the document of a report or of a
//! confirmed request (0107/FR-001, FR-002). The file goes through the same
//! guarded step as an attachment; the reasons here are fixed texts that never
//! hold the path or say whether a file outside the folder exists.

use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use agent_application::common::briefing_text_gate::{BriefingTextGate, HeldBriefingTexts};
use agent_application::common::interfaces::Clock;
use agent_application::queries::file_view::FileViewHandler;
use agent_domain::services::is_binary;
use kernel::{AgentId, visible_text};
use notification_application::commands::documents::{KeepError, KeptDocuments, NewDocument};
use notification_domain::{DocumentFormat, ItemDocument};

use super::SystemClock;
use super::agent_attachment_files::{IN_DATA_FOLDER, open_agent_file};
use super::office_data_folder::DataFolderGuard;
use crate::bootstrap::{ServerLog, StorageAlerts};

/// The largest file that an agent may name, and the largest copy when it is
/// taken: 1 MiB.
const MAX_BYTES: u64 = 1_048_576;
/// An agent with this many refused documents in the window gets no other file
/// read until the oldest leaves it.
const MAX_REFUSALS: usize = 10;
const REFUSAL_WINDOW: Duration = Duration::from_secs(60);

pub const NOT_ONE_FILE: &str = "document is the path of one .md or .html file";
const NOT_IN_FOLDER: &str = "the document is not a file in your folder";
const EMPTY: &str = "the document is empty";
const TOO_LARGE: &str = "the document is larger than 1 MiB";
const NOT_TEXT: &str = "the document is not a UTF-8 text file";
const OFFICE_FULL: &str = "the documents of the office are at their limit of 100 MB";
const NOT_KEPT: &str = "the office could not keep the document";
const TOO_MANY_REFUSED: &str = "too many documents of yours were refused; try again in a minute";

/// Reads the named files and keeps the copies.
pub struct DocumentIntake {
    folders: FileViewHandler,
    data_folder: DataFolderGuard,
    texts: BriefingTextGate,
    documents: KeptDocuments,
    refusals: RecentRefusals,
    alerts: StorageAlerts,
    log: ServerLog,
}

/// What a file held when it was read.
struct ReadFile {
    name: String,
    format: DocumentFormat,
    content: String,
}

impl DocumentIntake {
    #[must_use]
    pub fn new(
        folders: FileViewHandler,
        data_folder: DataFolderGuard,
        texts: BriefingTextGate,
        documents: KeptDocuments,
        (alerts, log): (StorageAlerts, ServerLog),
    ) -> Self {
        Self {
            folders,
            data_folder,
            texts,
            documents,
            refusals: RecentRefusals::default(),
            alerts,
            log,
        }
    }

    /// Holds the gate of the stored texts, for choices without a document:
    /// what is replaced under it is stored before a secret changes.
    #[must_use]
    pub fn hold_texts(&self) -> HeldBriefingTexts<'_> {
        self.texts.hold()
    }

    /// Reads the file at `path` in the folder of `agent_id` and keeps a copy
    /// of it, with secret values replaced, for the item that `store_item`
    /// writes. The gate of the stored texts is held until the item is there.
    /// `replaces` is the id of the copy that this one takes the place of.
    ///
    /// # Errors
    /// The reason for the agent. Nothing is kept then, also when
    /// `store_item` gives `None`.
    pub fn keep_for<T>(
        &self,
        agent_id: AgentId,
        path: &str,
        replaces: Option<String>,
        store_item: impl FnOnce(&HeldBriefingTexts<'_>, &ItemDocument) -> Option<T>,
    ) -> Result<T, &'static str> {
        if self.refusals.are_too_many(agent_id, Instant::now()) {
            return Err(TOO_MANY_REFUSED);
        }
        self.read(agent_id, path)
            .and_then(|file| self.keep(&file, replaces, store_item))
            .inspect_err(|_| self.refusals.add(agent_id, Instant::now()))
    }

    fn read(&self, agent_id: AgentId, path: &str) -> Result<ReadFile, &'static str> {
        let format = DocumentFormat::of_file_name(path).ok_or(NOT_ONE_FILE)?;
        let folder = self.folders.root_of(agent_id).map_err(|_| NOT_IN_FOLDER)?;
        let file = open_agent_file(&folder, &self.data_folder, path, &str::to_owned).map_err(
            |reason| {
                if reason == IN_DATA_FOLDER {
                    IN_DATA_FOLDER
                } else {
                    NOT_IN_FOLDER
                }
            },
        )?;
        Ok(ReadFile {
            name: file.name,
            format,
            content: text_of(file.reader)?,
        })
    }

    fn keep<T>(
        &self,
        file: &ReadFile,
        replaces: Option<String>,
        store_item: impl FnOnce(&HeldBriefingTexts<'_>, &ItemDocument) -> Option<T>,
    ) -> Result<T, &'static str> {
        let copied_at = Clock::now(&SystemClock);
        let texts = self.texts.hold();
        let content = texts.replaced(&file.content);
        // The placeholder of a value can be longer than the value.
        if content.len() as u64 > MAX_BYTES {
            return Err(TOO_LARGE);
        }
        let copy = self
            .documents
            .keep(NewDocument {
                name: visible_text(&texts.replaced(&file.name)),
                format: file.format,
                content,
                copied_at,
                replaces,
            })
            .map_err(|error| self.reason_of(&error))?;
        store_item(&texts, copy.document()).ok_or(NOT_KEPT)
    }

    fn reason_of(&self, error: &KeepError) -> &'static str {
        let KeepError::Storage(error) = error else {
            return OFFICE_FULL;
        };
        let message = format!("a document was not kept: {error}");
        if error.is_disk_failure() {
            self.alerts.report_disk_failure(&message);
        } else {
            self.log.error(&message);
        }
        NOT_KEPT
    }
}

/// The whole text of a file that keeps the content rules. One byte over the
/// limit is read, which tells a file that is too large.
fn text_of(file: impl Read) -> Result<String, &'static str> {
    let mut content = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut content)
        .map_err(|_| NOT_KEPT)?;
    if content.is_empty() {
        return Err(EMPTY);
    }
    if content.len() as u64 > MAX_BYTES {
        return Err(TOO_LARGE);
    }
    if is_binary(&content) {
        return Err(NOT_TEXT);
    }
    String::from_utf8(content).map_err(|_| NOT_TEXT)
}

/// The refused documents of each agent in the last minute.
#[derive(Default)]
struct RecentRefusals(Mutex<HashMap<AgentId, VecDeque<Instant>>>);

impl RecentRefusals {
    fn are_too_many(&self, agent_id: AgentId, now: Instant) -> bool {
        let mut refusals = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        refusals.retain(|_, times| {
            times.retain(|at| now.duration_since(*at) < REFUSAL_WINDOW);
            !times.is_empty()
        });
        refusals
            .get(&agent_id)
            .is_some_and(|times| times.len() >= MAX_REFUSALS)
    }

    fn add(&self, agent_id: AgentId, now: Instant) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(agent_id)
            .or_default()
            .push_back(now);
    }
}

#[cfg(test)]
#[path = "document_intake.tests.rs"]
mod tests;
