// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::{
    ContentDraft, EntryKind, MemoryId, MemoryRule, Query, Scope, ScopeChoice, ScopeKind,
};
use serde_json::Value;

use super::field_reading::{FieldMap, check_names, optional_text, required_text};

const SCOPE_FORMS: &str =
    "scope must be \"team\", \"project\", {\"team_id\": \"<id>\"}, or {\"project_id\": \"<id>\"}";

pub(crate) struct SearchFields {
    pub query: Query,
    pub scope: Option<ScopeChoice>,
    pub kind: Option<EntryKind>,
}

/// `entry_id` is `None` for a text that is no id: the answer is then the one
/// for an unknown id.
pub(crate) struct GetFields {
    pub entry_id: Option<MemoryId>,
}

pub(crate) struct AddFields {
    pub scope: Option<ScopeChoice>,
    pub draft: ContentDraft,
}

pub(crate) struct ReplaceFields {
    pub entry_id: Option<MemoryId>,
    pub version: u32,
    pub draft: ContentDraft,
}

impl SearchFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["query", "scope", "kind"])?;
        let kind = optional_text(fields, "kind")?
            .map(|kind| {
                kind.parse()
                    .map_err(|_| MemoryRule::UnknownKind.to_string())
            })
            .transpose()?;
        Ok(Self {
            query: Query::parse(&required_text(fields, "query")?)
                .map_err(|rule| rule.to_string())?,
            scope: scope(fields)?,
            kind,
        })
    }
}

impl GetFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["entry_id"])?;
        Ok(Self {
            entry_id: entry_id(fields)?,
        })
    }
}

impl AddFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(fields, &["title", "text", "kind", "source", "scope"])?;
        Ok(Self {
            scope: scope(fields)?,
            draft: draft(fields)?,
        })
    }
}

impl ReplaceFields {
    pub fn read(fields: &FieldMap) -> Result<Self, String> {
        check_names(
            fields,
            &["entry_id", "version", "title", "text", "kind", "source"],
        )?;
        let version = fields
            .get("version")
            .and_then(Value::as_u64)
            .and_then(|version| u32::try_from(version).ok())
            .ok_or("version must be the number of the version that you read")?;
        Ok(Self {
            entry_id: entry_id(fields)?,
            version,
            draft: draft(fields)?,
        })
    }
}

fn draft(fields: &FieldMap) -> Result<ContentDraft, String> {
    Ok(ContentDraft {
        title: required_text(fields, "title")?,
        text: required_text(fields, "text")?,
        kind: required_text(fields, "kind")?,
        source: optional_text(fields, "source")?,
    })
}

fn entry_id(fields: &FieldMap) -> Result<Option<MemoryId>, String> {
    Ok(required_text(fields, "entry_id")?.parse().ok())
}

fn scope(fields: &FieldMap) -> Result<Option<ScopeChoice>, String> {
    match fields.get("scope") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(word)) => word
            .parse()
            .map(|kind| Some(ScopeChoice::Own(kind)))
            .map_err(|_| SCOPE_FORMS.to_owned()),
        Some(Value::Object(named)) => named_scope(named)
            .map(|scope| Some(ScopeChoice::Named(scope)))
            .ok_or_else(|| SCOPE_FORMS.to_owned()),
        Some(_) => Err(SCOPE_FORMS.to_owned()),
    }
}

fn named_scope(named: &FieldMap) -> Option<Scope> {
    let mut fields = named.iter();
    let (name, Value::String(id)) = fields.next()? else {
        return None;
    };
    let kind = match name.as_str() {
        "team_id" => ScopeKind::Team,
        "project_id" => ScopeKind::Project,
        _ => return None,
    };
    fields.next().is_none().then(|| Scope {
        kind,
        id: id.clone(),
    })
}
