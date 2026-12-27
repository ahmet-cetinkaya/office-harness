// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{TextRedactor, Timestamp};
use memory_application::common::errors::MemoryApplicationError;
use memory_application::services::{
    AddRequest, ChangedEntry, Decision, EntryAtVersion, PersonChanges, ReplaceRequest, SaveEntry,
};
use memory_domain::{Author, EntryState, Scope, WriteWay};
use serde_json::{Value, json};
use wire::{Request, Response};

use super::StorageFailure;
use super::agent_memory_handlers::replaced;
use super::person_refusal::PersonRefusal;
use crate::contracts::{DecideFields, PinFields, SaveFields, read_shown_entry};

const SAVE: &str = "memory.save";
const PIN: &str = "memory.pin";
const CONFIRM: &str = "memory.confirm";
const ARCHIVE: &str = "memory.archive";
const RESTORE: &str = "memory.restore";
const DELETE: &str = "memory.delete";
const DECIDE: &str = "memory.decide";

/// True for a request of the person that changes an entry.
#[must_use]
pub fn is_person_change(kind: &str) -> bool {
    matches!(
        kind,
        SAVE | PIN | CONFIRM | ARCHIVE | RESTORE | DELETE | DECIDE
    )
}

/// What a change of the person did, for the action record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonAction {
    Added,
    Replaced,
    Pinned,
    Unpinned,
    Confirmed,
    Archived,
    Restored,
    Deleted,
    Approved,
    ApprovedEdited,
    Rejected,
    /// The title is the name of the agent with the numbers of what changed.
    Undone,
}

/// A change that the office kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptChange {
    pub action: PersonAction,
    pub scope: Scope,
    pub title: String,
}

/// The answer to a change of the person, and what it kept.
pub struct ChangeHandled {
    pub response: Response,
    pub kept: Option<KeptChange>,
    /// The store failed; the host reports it.
    pub storage_failure: Option<StorageFailure>,
}

/// Answers the changes and decisions of the person (0101/FR-002, FR-003).
pub struct PersonChangeHandlers {
    changes: PersonChanges,
    save: SaveEntry,
}

type Answer = Result<(Value, Option<KeptChange>), PersonRefusal>;

impl PersonChangeHandlers {
    #[must_use]
    pub fn new(changes: PersonChanges, save: SaveEntry) -> Self {
        Self { changes, save }
    }

    /// The host holds the values of the secrets while it runs, and `redactor`
    /// replaces them before a text is checked or kept. `scope_exists` says
    /// whether a new entry has a project or a team to go to.
    #[must_use]
    pub fn handle(
        &self,
        request: &Request,
        redactor: &dyn TextRedactor,
        scope_exists: &dyn Fn(&Scope) -> bool,
        at: Timestamp,
    ) -> ChangeHandled {
        let answered = if request.kind == SAVE {
            self.save(request, redactor, scope_exists, at)
        } else {
            self.change(request, redactor, at)
                .map(|(action, entry)| answer_of(action, entry))
        };
        match answered {
            Ok((answer, kept)) => ChangeHandled {
                response: Response::success(request.id, answer),
                kept,
                storage_failure: None,
            },
            Err(refusal) => ChangeHandled {
                response: refusal.answer_to(request.id),
                kept: None,
                storage_failure: refusal.storage_failure(),
            },
        }
    }

    /// Adds an entry or a version. The same words again change nothing.
    fn save(
        &self,
        request: &Request,
        redactor: &dyn TextRedactor,
        scope_exists: &dyn Fn(&Scope) -> bool,
        at: Timestamp,
    ) -> Answer {
        let author = Author::person();
        let way = WriteWay::AtOnce;
        let (action, title, saved) = match SaveFields::read(&request.fields)? {
            SaveFields::New { scope, draft } => {
                if !scope_exists(&scope) {
                    return Err(MemoryApplicationError::NotFound.into());
                }
                let draft = replaced(&draft, redactor);
                let title = draft.title.trim().to_owned();
                let saved = self.save.add(AddRequest {
                    scope,
                    draft,
                    author,
                    way,
                    at,
                })?;
                (PersonAction::Added, title, saved)
            }
            SaveFields::Version { shown, draft } => {
                let shown = known(shown)?;
                let draft = replaced(&draft, redactor);
                let title = draft.title.trim().to_owned();
                let saved = self.save.replace(ReplaceRequest {
                    entry_id: shown.id,
                    version: shown.version,
                    draft,
                    author,
                    way,
                    at,
                })?;
                (PersonAction::Replaced, title, saved)
            }
        };
        let is_changed = saved.is_changed;
        let (answer, kept) = answer_of(
            action,
            ChangedEntry {
                id: saved.entry_id,
                scope: saved.scope,
                title,
                version: saved.version,
                state: EntryState::Active,
                is_edited: false,
            },
        );
        Ok((answer, kept.filter(|_| is_changed)))
    }

    fn change(
        &self,
        request: &Request,
        redactor: &dyn TextRedactor,
        at: Timestamp,
    ) -> Result<(PersonAction, ChangedEntry), PersonRefusal> {
        let fields = &request.fields;
        match request.kind.as_str() {
            PIN => {
                let PinFields { shown, is_pinned } = PinFields::read(fields)?;
                let shown = known(shown)?;
                Ok(if is_pinned {
                    (PersonAction::Pinned, self.changes.pin(shown, at)?)
                } else {
                    (PersonAction::Unpinned, self.changes.unpin(shown)?)
                })
            }
            DECIDE => self.decide(DecideFields::read(fields)?, redactor, at),
            kind => {
                let shown = known(read_shown_entry(fields)?)?;
                let changes = &self.changes;
                match kind {
                    CONFIRM => Ok((PersonAction::Confirmed, changes.confirm(shown, at)?)),
                    ARCHIVE => Ok((PersonAction::Archived, changes.archive(shown, at)?)),
                    RESTORE => Ok((PersonAction::Restored, changes.restore(shown, at)?)),
                    DELETE => Ok((PersonAction::Deleted, changes.delete(shown)?)),
                    _ => Err(PersonRefusal::Unknown),
                }
            }
        }
    }

    fn decide(
        &self,
        fields: DecideFields,
        redactor: &dyn TextRedactor,
        at: Timestamp,
    ) -> Result<(PersonAction, ChangedEntry), PersonRefusal> {
        let item_id = fields.item_id.ok_or(MemoryApplicationError::NotFound)?;
        let (action, decision) = match fields.decision {
            Decision::Approve => (PersonAction::Approved, Decision::Approve),
            Decision::Reject => (PersonAction::Rejected, Decision::Reject),
            Decision::ApproveEdited(draft) => (
                PersonAction::Approved,
                Decision::ApproveEdited(replaced(&draft, redactor)),
            ),
        };
        let decided = self
            .changes
            .decide(item_id, fields.version, &decision, at)?;
        let action = if decided.is_edited {
            PersonAction::ApprovedEdited
        } else {
            action
        };
        Ok((action, decided))
    }
}

/// A text that is no id names no entry.
fn known(shown: Option<EntryAtVersion>) -> Result<EntryAtVersion, PersonRefusal> {
    shown.ok_or_else(|| MemoryApplicationError::NotFound.into())
}

fn answer_of(action: PersonAction, entry: ChangedEntry) -> (Value, Option<KeptChange>) {
    let mut answer = json!({"entry_id": entry.id.to_string()});
    if action != PersonAction::Deleted {
        answer["version"] = json!(entry.version);
        answer["state"] = json!(entry.state.as_str());
    }
    let kept = KeptChange {
        action,
        scope: entry.scope,
        title: entry.title,
    };
    (answer, Some(kept))
}
