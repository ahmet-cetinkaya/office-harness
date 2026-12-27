// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::{MemoryId, Scope, ScopeKind};
use serde_json::Value;

use super::field_reading::{FieldMap, check_names, optional_text, required_text};

const SCOPE_FORM: &str = "scope must be {\"kind\": \"team\" or \"project\", \"id\": \"<id>\"}";

pub(crate) struct ListFields {
    pub scope: Scope,
    pub after: Option<String>,
}

/// `entry_id` is `None` for a text that is no id: the answer is then the one
/// for an unknown id.
pub(crate) struct EntryFields {
    pub entry_id: Option<MemoryId>,
    pub after: Option<String>,
}

pub(crate) struct SeenFields {
    pub scope: Scope,
    pub newest_change: i64,
}

pub(crate) fn check_scopes_fields(fields: &FieldMap) -> Result<(), String> {
    check_names(fields, &[])
}

impl ListFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["scope", "after"])?;
        Ok(Self {
            scope: scope(fields)?,
            after: optional_text(fields, "after")?,
        })
    }
}

impl EntryFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["entry_id", "after"])?;
        Ok(Self {
            entry_id: required_text(fields, "entry_id")?.parse().ok(),
            after: optional_text(fields, "after")?,
        })
    }
}

impl SeenFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["scope", "newest_change"])?;
        Ok(Self {
            scope: scope(fields)?,
            newest_change: fields
                .get("newest_change")
                .and_then(Value::as_i64)
                .ok_or("newest_change must be the number that the list named")?,
        })
    }
}

fn scope(fields: &FieldMap) -> Result<Scope, String> {
    fields
        .get("scope")
        .and_then(Value::as_object)
        .and_then(named_scope)
        .ok_or_else(|| SCOPE_FORM.to_owned())
}

fn named_scope(named: &FieldMap) -> Option<Scope> {
    check_names(named, &["kind", "id"]).ok()?;
    let kind: ScopeKind = named.get("kind")?.as_str()?.parse().ok()?;
    let id = named.get("id")?.as_str()?.to_owned();
    Some(Scope { kind, id })
}
