// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;
use memory_application::services::{Decision, EntryAtVersion, UndoTarget};
use memory_domain::{ContentDraft, MemoryId, Query, Scope, ScopeKind};
use serde_json::Value;

use super::field_reading::{FieldMap, check_names, draft, optional_text, required_text, version};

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

/// The memory of the whole office.
pub(crate) struct OfficeFields {
    pub after: Option<String>,
}

pub(crate) struct OfficeSearchFields {
    pub query: Query,
}

pub(crate) struct SeenFields {
    pub scope: Scope,
    pub newest_change: i64,
}

/// Where a save goes.
pub(crate) enum SaveFields {
    New {
        scope: Scope,
        draft: ContentDraft,
    },
    /// As `EntryFields::entry_id`.
    Version {
        shown: Option<EntryAtVersion>,
        draft: ContentDraft,
    },
}

/// `target` is `None` when only the writers are asked for.
pub(crate) struct UndoPreviewFields {
    pub scope: Scope,
    pub target: Option<UndoTarget>,
}

pub(crate) struct UndoRunFields {
    pub target: UndoTarget,
    pub plan_id: String,
}

pub(crate) struct CheckFields {
    pub scope: Scope,
    pub is_on: bool,
}

pub(crate) struct ReviewAgentsFields {
    pub scope: Scope,
}

pub(crate) struct ReviewStartFields {
    pub scope: Scope,
    pub agent_id: String,
}

/// `review_id` is `None` for a text that is no id.
pub(crate) struct ReviewEndFields {
    pub review_id: Option<MemoryId>,
}

pub(crate) struct PinFields {
    pub shown: Option<EntryAtVersion>,
    pub is_pinned: bool,
}

pub(crate) struct DecideFields {
    pub item_id: Option<MemoryId>,
    pub version: u32,
    pub decision: Decision,
}

/// The scope that a request of the person names, for a request that another
/// module reads.
///
/// # Errors
/// The form that a scope has.
pub fn scope_in(fields: &FieldMap) -> Result<Scope, String> {
    scope(fields)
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

impl OfficeFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["after"])?;
        Ok(Self {
            after: optional_text(fields, "after")?,
        })
    }
}

impl OfficeSearchFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["query"])?;
        Ok(Self {
            query: Query::parse(&required_text(fields, "query")?)
                .map_err(|rule| rule.to_string())?,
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

impl SaveFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        if fields.contains_key("scope") {
            check_names(fields, &["scope", "title", "text", "kind", "source"])?;
            return Ok(Self::New {
                scope: scope(fields)?,
                draft: draft(fields)?,
            });
        }
        check_names(
            fields,
            &["entry_id", "version", "title", "text", "kind", "source"],
        )?;
        Ok(Self::Version {
            shown: shown_entry(fields)?,
            draft: draft(fields)?,
        })
    }
}

impl UndoPreviewFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["scope", "agent_id", "since"])?;
        let scope = scope(fields)?;
        let has_target = fields.contains_key("agent_id") || fields.contains_key("since");
        let target = has_target
            .then(|| undo_target(fields, scope.clone()))
            .transpose()?;
        Ok(Self { scope, target })
    }
}

impl UndoRunFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["scope", "agent_id", "since", "plan_id"])?;
        Ok(Self {
            target: undo_target(fields, scope(fields)?)?,
            plan_id: required_text(fields, "plan_id")?,
        })
    }
}

fn undo_target(fields: &FieldMap, scope: Scope) -> Result<UndoTarget, String> {
    let since = fields
        .get("since")
        .and_then(Value::as_i64)
        .ok_or("since must be Unix time in milliseconds")?;
    Ok(UndoTarget {
        scope,
        agent_id: required_text(fields, "agent_id")?,
        since: Timestamp::from_unix_millis(since),
    })
}

impl CheckFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["scope", "daily_check"])?;
        Ok(Self {
            scope: scope(fields)?,
            is_on: fields
                .get("daily_check")
                .and_then(Value::as_bool)
                .ok_or("daily_check must be true or false")?,
        })
    }
}

impl ReviewAgentsFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["scope"])?;
        Ok(Self {
            scope: scope(fields)?,
        })
    }
}

impl ReviewStartFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["scope", "agent_id"])?;
        Ok(Self {
            scope: scope(fields)?,
            agent_id: required_text(fields, "agent_id")?,
        })
    }
}

impl ReviewEndFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["review_id"])?;
        Ok(Self {
            review_id: required_text(fields, "review_id")?.parse().ok(),
        })
    }
}

impl PinFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["entry_id", "version", "is_pinned"])?;
        Ok(Self {
            shown: shown_entry(fields)?,
            is_pinned: fields
                .get("is_pinned")
                .and_then(Value::as_bool)
                .ok_or("is_pinned must be true or false")?,
        })
    }
}

impl DecideFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        let decision = match required_text(fields, "decision")?.as_str() {
            "approve" => Decision::Approve,
            "reject" => Decision::Reject,
            "approve_edited" => Decision::ApproveEdited(draft(fields)?),
            _ => return Err("decision must be approve, approve_edited, or reject".to_owned()),
        };
        let edited: &[&str] = match decision {
            Decision::ApproveEdited(_) => &["title", "text", "kind", "source"],
            Decision::Approve | Decision::Reject => &[],
        };
        check_names(
            fields,
            &[&["item_id", "version", "decision"], edited].concat(),
        )?;
        Ok(Self {
            item_id: required_text(fields, "item_id")?.parse().ok(),
            version: version(fields)?,
            decision,
        })
    }
}

/// The fields of a request that names an entry and nothing more.
pub(crate) fn read_shown_entry(fields: &FieldMap) -> Result<Option<EntryAtVersion>, String> {
    check_names(fields, &["entry_id", "version"])?;
    shown_entry(fields)
}

/// `None` for a text that is no id.
fn shown_entry(fields: &FieldMap) -> Result<Option<EntryAtVersion>, String> {
    let version = version(fields)?;
    let id = required_text(fields, "entry_id")?.parse().ok();
    Ok(id.map(|id| EntryAtVersion { id, version }))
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
