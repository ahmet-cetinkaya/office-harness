// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use memory_application::common::errors::MemoryApplicationError;
use memory_application::services::{CheckScopes, OfficeScope, OfficeView, PersonView};
use memory_domain::Scope;
use serde_json::{Value, json};
use wire::{Request, Response};

use super::StorageFailure;
use super::person_refusal::PersonRefusal;
use crate::contracts::{
    CheckFields, EntryFields, ListFields, OfficeFields, OfficeSearchFields, SeenFields,
    check_scopes_fields,
};
use crate::mappings::{
    ExportFacts, entry_json, export_json, list_json, matches_json, office_json, scopes_json,
};

const SCOPES: &str = "memory.scopes";
const LIST: &str = "memory.list";
const ENTRY: &str = "memory.entry";
const OFFICE: &str = "memory.graph";
const OFFICE_SEARCH: &str = "memory.graph.search";
const SEEN: &str = "memory.seen";
const CHECKS_SET: &str = "memory.checks.set";
const EXPORT: &str = "memory.export";

/// True for the request that the host answers with `export`.
#[must_use]
pub fn is_export(kind: &str) -> bool {
    kind == EXPORT
}

/// What only the host knows about a project or a team.
pub trait PersonHost {
    fn has_scope(&self, scope: &Scope) -> bool;

    /// Every project and every team, the archived ones too.
    ///
    /// # Errors
    /// `Storage` when the office cannot be read.
    fn office(&self) -> Result<Vec<OfficeScope>, MemoryApplicationError>;

    /// The setting of the weekly review, or null (0101 contract).
    fn weekly_review(&self, scope: &Scope) -> Value;
}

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
    office_view: OfficeView,
    checks: Arc<CheckScopes>,
}

type Answer = Result<(Value, Option<Scope>), PersonRefusal>;

impl PersonMemoryHandlers {
    #[must_use]
    pub fn new(view: Arc<PersonView>, office_view: OfficeView, checks: Arc<CheckScopes>) -> Self {
        Self {
            view,
            office_view,
            checks,
        }
    }

    #[must_use]
    pub fn handle(&self, request: &Request, host: &dyn PersonHost) -> PersonHandled {
        let answered = match request.kind.as_str() {
            SCOPES => self.scopes(request),
            LIST => self.list(request, host),
            ENTRY => self.entry(request, host),
            OFFICE => self.office(request, host),
            OFFICE_SEARCH => self.search_office(request, host),
            SEEN => self.seen(request),
            CHECKS_SET => self.set_checks(request, host),
            _ => Err(PersonRefusal::Unknown),
        };
        handled(request, answered)
    }

    /// The files of an export. It changes nothing.
    #[must_use]
    pub fn export(
        &self,
        request: &Request,
        scope_name: impl FnOnce(&Scope) -> Option<String>,
        facts: &ExportFacts<'_>,
    ) -> PersonHandled {
        let answered = ListFields::read(&request.fields)
            .map_err(PersonRefusal::from)
            .and_then(|fields| {
                let name = scope_name(&fields.scope).ok_or(MemoryApplicationError::NotFound)?;
                let view = self.view.scope(&fields.scope)?;
                let after = fields.after.as_deref();
                Ok((
                    export_json((&fields.scope, &name), &view, facts, after),
                    None,
                ))
            });
        handled(request, answered)
    }

    fn scopes(&self, request: &Request) -> Answer {
        check_scopes_fields(&request.fields)?;
        Ok((scopes_json(&self.view.scopes_with_news()?), None))
    }

    fn list(&self, request: &Request, host: &dyn PersonHost) -> Answer {
        let fields = ListFields::read(&request.fields)?;
        let view = self.view.scope(&fields.scope)?;
        let weekly_review = host.weekly_review(&fields.scope);
        let after = fields.after.as_deref();
        Ok((list_json(&view, &weekly_review, after), None))
    }

    fn entry(&self, request: &Request, host: &dyn PersonHost) -> Answer {
        let fields = EntryFields::read(&request.fields)?;
        let id = fields.entry_id.ok_or(MemoryApplicationError::NotFound)?;
        let view = self.view.entry(id)?;
        let links = match fields.after {
            None => Some(self.office_view.links_of(&view.entry, &host.office()?)?),
            Some(_) => None,
        };
        let after = fields.after.as_deref();
        Ok((entry_json(&view, links.as_ref(), after), None))
    }

    fn office(&self, request: &Request, host: &dyn PersonHost) -> Answer {
        let fields = OfficeFields::read(&request.fields)?;
        let entries = self.office_view.entries(&host.office()?)?;
        Ok((office_json(&entries, fields.after.as_deref()), None))
    }

    fn search_office(&self, request: &Request, host: &dyn PersonHost) -> Answer {
        let fields = OfficeSearchFields::read(&request.fields)?;
        let found = self.office_view.search(&host.office()?, &fields.query)?;
        Ok((matches_json(&found), None))
    }

    fn set_checks(&self, request: &Request, host: &dyn PersonHost) -> Answer {
        let CheckFields { scope, is_on } = CheckFields::read(&request.fields)?;
        if !host.has_scope(&scope) {
            return Err(MemoryApplicationError::NotFound.into());
        }
        self.checks.switch(&scope, is_on)?;
        Ok((json!({}), Some(scope)))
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

fn handled(request: &Request, answered: Answer) -> PersonHandled {
    match answered {
        Ok((answer, changed)) => PersonHandled {
            response: Response::success(request.id, answer),
            changed,
            storage_failure: None,
        },
        Err(refusal) => PersonHandled {
            response: refusal.answer_to(request.id),
            changed: None,
            storage_failure: refusal.storage_failure(),
        },
    }
}
