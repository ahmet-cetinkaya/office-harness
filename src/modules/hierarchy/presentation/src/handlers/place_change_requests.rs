// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wire side of the place-change requests (0040 contract): reading
//! `agent.move`, `team.move`, `team.change_lead`, and `team.delete`, and the
//! answer every one of them gives.

use hierarchy_application::{PlaceChangeOutcome, PlaceChangeRequest, PlaceMove};
use hierarchy_domain::{HoldSetter, KeptHold, Role, TeamId, TreeRow};
use kernel::{AgentId, ProjectId};
use serde_json::{Map, Value, json};

pub const AGENT_MOVE: &str = "agent.move";
pub const TEAM_MOVE: &str = "team.move";
pub const TEAM_CHANGE_LEAD: &str = "team.change_lead";
pub const TEAM_DELETE: &str = "team.delete";

type Fields = Map<String, Value>;

/// Reads one place-change request of the given kind.
///
/// # Errors
/// The text names the field that is missing or not valid.
pub fn read_place_change(kind: &str, fields: &Fields) -> Result<PlaceChangeRequest, String> {
    match kind {
        AGENT_MOVE => Ok(PlaceChangeRequest::AgentMove {
            agent_id: required(fields, "agent_id", AgentId::from_uuid_text)?,
            team_id: nullable(fields, "team_id", TeamId::from_uuid_text)?,
            expected_team_id: nullable(fields, "expected_team_id", TeamId::from_uuid_text)?,
            expected_role: nullable(fields, "expected_role", Role::from_wire)?,
        }),
        TEAM_MOVE => Ok(PlaceChangeRequest::TeamMove {
            team_id: required(fields, "team_id", TeamId::from_uuid_text)?,
            project_id: nullable(fields, "project_id", ProjectId::from_uuid_text)?,
            expected_project_id: nullable(
                fields,
                "expected_project_id",
                ProjectId::from_uuid_text,
            )?,
        }),
        TEAM_CHANGE_LEAD => read_lead_change(fields),
        TEAM_DELETE => Ok(PlaceChangeRequest::TeamDelete {
            team_id: required(fields, "team_id", TeamId::from_uuid_text)?,
            confirm: fields
                .get("confirm")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            expected_agent_ids: optional_agent_ids(fields, "expected_agent_ids")?,
        }),
        other => Err(format!("no place change of the type {other}")),
    }
}

/// A list of agent ids that may be left out; when present every entry must
/// be a valid id.
fn optional_agent_ids(fields: &Fields, key: &str) -> Result<Option<Vec<AgentId>>, String> {
    let Some(value) = fields.get(key) else {
        return Ok(None);
    };
    value
        .as_array()
        .and_then(|ids| {
            ids.iter()
                .map(|id| id.as_str().and_then(AgentId::from_uuid_text))
                .collect::<Option<Vec<_>>>()
        })
        .map(Some)
        .ok_or_else(|| format!("{key} is not valid"))
}

/// A field that must hold a valid value.
fn required<T>(fields: &Fields, key: &str, parse: impl Fn(&str) -> Option<T>) -> Result<T, String> {
    nullable(fields, key, parse)?.ok_or_else(|| format!("{key} is missing"))
}

/// A field that must be present and is `null` for "none", so a request that
/// leaves it out never moves an agent to no team by accident.
fn nullable<T>(
    fields: &Fields,
    key: &str,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<Option<T>, String> {
    match fields.get(key) {
        None => Err(format!("{key} is missing")),
        Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_str()
            .and_then(&parse)
            .map(Some)
            .ok_or_else(|| format!("{key} is not valid")),
    }
}

/// A team that showed no lead has no old one to keep or to let go, so the
/// request may leave `old_lead_stays` out (0098).
fn read_lead_change(fields: &Fields) -> Result<PlaceChangeRequest, String> {
    let team_id = required(fields, "team_id", TeamId::from_uuid_text)?;
    let new_lead_id = required(fields, "new_lead_id", AgentId::from_uuid_text)?;
    let expected_lead_id = nullable(fields, "expected_lead_id", AgentId::from_uuid_text)?;
    let old_lead_stays = match fields.get("old_lead_stays").and_then(Value::as_bool) {
        Some(stays) => stays,
        None if expected_lead_id.is_none() => true,
        None => return Err("old_lead_stays must be true or false".to_owned()),
    };
    Ok(PlaceChangeRequest::LeadChange {
        team_id,
        new_lead_id,
        old_lead_stays,
        expected_lead_id,
    })
}

/// `{ changed, kept_holds, covered_by }` (0040 contract).
#[must_use]
pub fn outcome_json(outcome: &PlaceChangeOutcome) -> Value {
    json!({
        "changed": outcome.changed.iter().map(moved_json).collect::<Vec<_>>(),
        "kept_holds": outcome.kept_holds.iter().map(kept_json).collect::<Vec<_>>(),
        "covered_by": outcome
            .covered_by
            .iter()
            .map(|(agent_id, holder_id)| json!({
                "agent_id": agent_id.as_uuid_text(),
                "holder_id": holder_id.as_uuid_text(),
            }))
            .collect::<Vec<_>>(),
    })
}

fn moved_json(moved: &PlaceMove) -> Value {
    let team = |row: &TreeRow| row.team_id.map(|id| id.as_uuid_text());
    let role = |row: &TreeRow| row.role.map(Role::as_str);
    let parent = |row: &TreeRow| row.parent_agent_id.map(|id| id.as_uuid_text());
    let (old, new) = (&moved.before, &moved.after);
    json!({
        "agent_id": new.agent_id.as_uuid_text(),
        "old_team_id": team(old),
        "new_team_id": team(new),
        "old_role": role(old),
        "new_role": role(new),
        "old_parent_id": parent(old),
        "new_parent_id": parent(new),
    })
}

pub(super) fn kept_json(kept: &KeptHold) -> Value {
    let set_by = match kept.set_by {
        HoldSetter::User => "user",
        HoldSetter::Office => "office",
    };
    json!({
        "agent_id": kept.agent_id.as_uuid_text(),
        "set_by": set_by,
        "reason": kept.reason,
    })
}
