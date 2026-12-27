// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use memory_application::common::errors::MemoryApplicationError;
use memory_application::services::PersonView;
use memory_domain::Scope;
use serde_json::{Value, json};
use wire::{ErrorCode, Request, Response};

use super::StorageFailure;
use crate::contracts::{EntryFields, ListFields, SeenFields, check_scopes_fields};
use crate::mappings::{entry_json, list_json, scopes_json};

const SCOPES: &str = "memory.scopes";
const LIST: &str = "memory.list";
const ENTRY: &str = "memory.entry";
const SEEN: &str = "memory.seen";

/// The answer to a request of the person, and what it changed.
pub struct PersonHandled {
    pub response: Response,
    /// The scope whose news changed.
    pub changed: Option<Scope>,
    /// The store failed; the host reports it.
    pub storage_failure: Option<StorageFailure>,
}

/// Answers the memory requests of the person (0101). The host lets no agent
/// connection come here.
pub struct PersonMemoryHandlers {
    view: Arc<PersonView>,
}

type Answer = Result<(Value, Option<Scope>), Refusal>;

impl PersonMemoryHandlers {
    #[must_use]
    pub fn new(view: Arc<PersonView>) -> Self {
        Self { view }
    }

    #[must_use]
    pub fn handle(&self, request: &Request) -> PersonHandled {
        let answered = match request.kind.as_str() {
            SCOPES => self.scopes(request),
            LIST => self.list(request),
            ENTRY => self.entry(request),
            SEEN => self.seen(request),
            _ => Err(Refusal::Unknown),
        };
        match answered {
            Ok((answer, changed)) => PersonHandled {
                response: Response::success(request.id, answer),
                changed,
                storage_failure: None,
            },
            Err(refusal) => PersonHandled {
                response: Response::failure(request.id, refusal.code(), refusal.to_string()),
                changed: None,
                storage_failure: refusal.storage_failure(),
            },
        }
    }

    fn scopes(&self, request: &Request) -> Answer {
        check_scopes_fields(&request.fields)?;
        Ok((scopes_json(&self.view.scopes_with_news()?), None))
    }

    fn list(&self, request: &Request) -> Answer {
        let fields = ListFields::read(&request.fields)?;
        let view = self.view.scope(&fields.scope)?;
        Ok((list_json(&view, fields.after.as_deref()), None))
    }

    fn entry(&self, request: &Request) -> Answer {
        let fields = EntryFields::read(&request.fields)?;
        let id = fields.entry_id.ok_or(MemoryApplicationError::NotFound)?;
        let view = self.view.entry(id)?;
        Ok((entry_json(&view, fields.after.as_deref()), None))
    }

    fn seen(&self, request: &Request) -> Answer {
        let SeenFields {
            scope,
            newest_change,
        } = SeenFields::read(&request.fields)?;
        let is_changed = self.view.mark_seen(&scope, newest_change)?;
        Ok((json!({}), is_changed.then_some(scope)))
    }
}

/// Why a request was not done.
enum Refusal {
    Unknown,
    /// The fields of the request, by name.
    Request(String),
    Memory(MemoryApplicationError),
}

impl Refusal {
    const fn code(&self) -> ErrorCode {
        match self {
            Self::Unknown | Self::Memory(MemoryApplicationError::NotFound) => ErrorCode::NotFound,
            Self::Memory(MemoryApplicationError::VersionChanged { .. }) => ErrorCode::Conflict,
            Self::Memory(MemoryApplicationError::Storage { .. }) => ErrorCode::Internal,
            Self::Request(_) | Self::Memory(_) => ErrorCode::Invalid,
        }
    }

    fn storage_failure(self) -> Option<StorageFailure> {
        match self {
            Self::Memory(error) => StorageFailure::of(error),
            Self::Unknown | Self::Request(_) => None,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown => formatter.write_str("unknown memory request"),
            Self::Request(reason) => formatter.write_str(reason),
            Self::Memory(error) => write!(formatter, "{error}"),
        }
    }
}

impl From<String> for Refusal {
    fn from(reason: String) -> Self {
        Self::Request(reason)
    }
}

impl From<MemoryApplicationError> for Refusal {
    fn from(error: MemoryApplicationError) -> Self {
        Self::Memory(error)
    }
}
