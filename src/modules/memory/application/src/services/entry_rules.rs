// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rules of 0100/FR-006 that a write of anybody keeps.

use memory_domain::{ACTIVE_ENTRY_CAP, Author, Content, MemoryId, Scope, title_key};

use super::ClosedScopes;
use crate::common::errors::{MemoryApplicationError, MemoryCap};
use crate::common::interfaces::MemoryStore;

/// No other active entry of the scope has the title.
pub(super) fn check_title(
    store: &dyn MemoryStore,
    scope: &Scope,
    content: &Content,
    own_id: Option<MemoryId>,
) -> Result<(), MemoryApplicationError> {
    match store.active_titled(scope, &title_key(&content.title))? {
        Some(entry_id) if Some(entry_id) != own_id => {
            Err(MemoryApplicationError::TitleTaken { entry_id })
        }
        _ => Ok(()),
    }
}

pub(super) fn check_active_room(
    store: &dyn MemoryStore,
    scope: &Scope,
) -> Result<(), MemoryApplicationError> {
    let active = store.active_count(scope)?;
    check_room(active, ACTIVE_ENTRY_CAP, MemoryCap::ActiveEntries)
}

pub(super) fn check_room(
    count: usize,
    cap: usize,
    reached: MemoryCap,
) -> Result<(), MemoryApplicationError> {
    if count >= cap {
        return Err(reached.into());
    }
    Ok(())
}

pub(super) fn check_open(
    closed: &ClosedScopes,
    scope: &Scope,
    author: &Author,
) -> Result<(), MemoryApplicationError> {
    let is_asked_about = !author.is_person() && closed.is_asked_about(scope);
    if closed.is_deleting(scope) || is_asked_about {
        return Err(MemoryApplicationError::ScopeClosed(scope.kind));
    }
    Ok(())
}
