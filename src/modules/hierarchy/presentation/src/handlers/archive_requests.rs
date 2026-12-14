// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wire side of `agent.archive` (0044 contract): reading the request,
//! and the answer of an archive that worked.

use hierarchy_application::queries::tree::LastPlace;
use hierarchy_application::{ArchiveOutcome, ArchiveRequest, RestoreOutcome, RestoreRequest};
use hierarchy_domain::{ArchiveSet, RestoredPlace, TeamId};
use kernel::AgentId;
use serde_json::{Map, Value, json};

use super::place_change_requests::kept_json;

pub const AGENT_ARCHIVE: &str = "agent.archive";
pub const AGENT_RESTORE: &str = "agent.restore";

type Fields = Map<String, Value>;

/// Reads one `agent.archive` request.
///
/// # Errors
/// The text names the field that is missing or not valid.
pub fn read_archive(fields: &Fields) -> Result<ArchiveRequest, String> {
    Ok(ArchiveRequest {
        agent_id: id_field(fields, "agent_id", AgentId::from_uuid_text)?,
        expected: ArchiveSet {
            agent_ids: id_list(fields, "expected_agent_ids", AgentId::from_uuid_text)?,
            temp_ids: id_list(fields, "expected_temp_ids", AgentId::from_uuid_text)?,
            team_ids: id_list(fields, "expected_team_ids", TeamId::from_uuid_text)?,
        },
    })
}

/// Reads one `agent.restore` request. `expected_team_id` is `null` when no
/// team comes back, and must still be there.
///
/// # Errors
/// The text names the field that is missing or not valid.
pub fn read_restore(fields: &Fields) -> Result<RestoreRequest, String> {
    let expected_team = match fields.get("expected_team_id") {
        None => return Err("expected_team_id is missing".to_owned()),
        Some(Value::Null) => None,
        Some(_) => Some(id_field(
            fields,
            "expected_team_id",
            TeamId::from_uuid_text,
        )?),
    };
    Ok(RestoreRequest {
        agent_id: id_field(fields, "agent_id", AgentId::from_uuid_text)?,
        expected: ArchiveSet {
            agent_ids: id_list(fields, "expected_agent_ids", AgentId::from_uuid_text)?,
            temp_ids: Vec::new(),
            team_ids: expected_team.into_iter().collect(),
        },
    })
}

fn id_field<T>(fields: &Fields, key: &str, parse: impl Fn(&str) -> Option<T>) -> Result<T, String> {
    fields
        .get(key)
        .ok_or_else(|| format!("{key} is missing"))?
        .as_str()
        .and_then(parse)
        .ok_or_else(|| format!("{key} is not valid"))
}

/// A field that must be a list, which may be empty: the question names the
/// set it showed, and an empty list is a set with no temp or no team.
pub(super) fn id_list<T>(
    fields: &Fields,
    key: &str,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<Vec<T>, String> {
    fields
        .get(key)
        .ok_or_else(|| format!("{key} is missing"))?
        .as_array()
        .ok_or_else(|| format!("{key} must be a list"))?
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .and_then(&parse)
                .ok_or_else(|| format!("{key} holds an entry that is not valid"))
        })
        .collect()
}

/// `{ archived, ended_temps, teams, kept_holds }` (0044 contract).
#[must_use]
pub fn archive_json(outcome: &ArchiveOutcome) -> Value {
    json!({
        "archived": agent_texts(&outcome.archived),
        "ended_temps": agent_texts(&outcome.ended_temps),
        "teams": team_texts(&outcome.teams),
        "kept_holds": outcome.kept_holds.iter().map(kept_json).collect::<Vec<_>>(),
    })
}

/// `{ restored: [{ agent_id, role, parent_id, team_id, reason }], team_id }`
/// (0044 contract).
#[must_use]
pub fn restore_json(outcome: &RestoreOutcome) -> Value {
    json!({
        "restored": outcome.restored.iter().map(restored_json).collect::<Vec<_>>(),
        "team_id": outcome.team_id.map(|team| team.as_uuid_text()),
    })
}

fn restored_json(place: &RestoredPlace) -> Value {
    json!({
        "agent_id": place.agent_id.as_uuid_text(),
        "role": place.role.map(hierarchy_domain::Role::as_str),
        "parent_id": place.parent_agent_id.map(|parent| parent.as_uuid_text()),
        "team_id": place.team_id.map(|team| team.as_uuid_text()),
        "reason": place.reason.map(|reason| json!({
            "code": reason.as_str(),
            "text": reason.text(),
        })),
    })
}

/// `{ role, parent_id, parent_name, team_id, team_name, project_id }`: the
/// place that an archived agent had (0044 contract).
#[must_use]
pub fn last_place_json(place: &LastPlace) -> Value {
    json!({
        "role": place.role.map(hierarchy_domain::Role::as_str),
        "parent_id": place.parent_id.map(|parent| parent.as_uuid_text()),
        "parent_name": place.parent_name,
        "team_id": place.team_id.map(|team| team.as_uuid_text()),
        "team_name": place.team_name,
        "project_id": place.project_id.map(|project| project.to_string()),
    })
}

/// The current set of a stale archive, as the `conflict` answer carries it.
#[must_use]
pub fn archive_set_json(set: &ArchiveSet) -> Value {
    json!({
        "agent_ids": agent_texts(&set.agent_ids),
        "temp_ids": agent_texts(&set.temp_ids),
        "team_ids": team_texts(&set.team_ids),
    })
}

fn team_texts(team_ids: &[TeamId]) -> Vec<String> {
    team_ids.iter().map(TeamId::as_uuid_text).collect()
}

pub(super) fn agent_texts(agent_ids: &[AgentId]) -> Vec<String> {
    agent_ids.iter().map(AgentId::as_uuid_text).collect()
}

#[cfg(test)]
mod tests {
    use hierarchy_domain::NoPlaceReason;

    use serde_json::json;

    use super::*;

    fn fields(value: &Value) -> Fields {
        value.as_object().cloned().expect("an object")
    }

    #[test]
    fn a_request_reads_the_agent_and_the_three_expected_lists() {
        let agent = AgentId::generate();
        let temp = AgentId::generate();
        let team = TeamId::generate();
        let read = read_archive(&fields(&json!({
            "agent_id": agent.as_uuid_text(),
            "expected_agent_ids": [agent.as_uuid_text()],
            "expected_temp_ids": [temp.as_uuid_text()],
            "expected_team_ids": [team.as_uuid_text()],
        })))
        .expect("a request");

        assert_eq!(read.agent_id, agent);
        assert_eq!(read.expected.agent_ids, vec![agent]);
        assert_eq!(read.expected.temp_ids, vec![temp]);
        assert_eq!(read.expected.team_ids, vec![team]);
    }

    #[test]
    fn a_request_without_an_expected_list_names_the_field() {
        let agent = AgentId::generate().as_uuid_text();

        let error = read_archive(&fields(&json!({
            "agent_id": agent,
            "expected_agent_ids": [agent],
            "expected_team_ids": [],
        })))
        .expect_err("a missing list");

        assert_eq!(error, "expected_temp_ids is missing");
    }

    #[test]
    fn a_list_entry_that_is_not_an_id_is_named() {
        let agent = AgentId::generate().as_uuid_text();

        let error = read_archive(&fields(&json!({
            "agent_id": agent,
            "expected_agent_ids": ["nope"],
            "expected_temp_ids": [],
            "expected_team_ids": [],
        })))
        .expect_err("a bad entry");

        assert_eq!(error, "expected_agent_ids holds an entry that is not valid");
    }

    #[test]
    fn a_restore_request_reads_a_null_team_as_no_team() {
        let agent = AgentId::generate().as_uuid_text();

        let read = read_restore(&fields(&json!({
            "agent_id": agent,
            "expected_agent_ids": [agent],
            "expected_team_id": null,
        })))
        .expect("a request");

        assert_eq!(read.expected.team_ids, Vec::<TeamId>::new());
    }

    #[test]
    fn a_restore_request_without_the_team_field_names_it() {
        let agent = AgentId::generate().as_uuid_text();

        let error = read_restore(&fields(&json!({
            "agent_id": agent,
            "expected_agent_ids": [agent],
        })))
        .expect_err("a missing field");

        assert_eq!(error, "expected_team_id is missing");
    }

    #[test]
    fn a_last_place_without_a_team_carries_null_names() {
        let place = LastPlace {
            role: None,
            parent_id: None,
            parent_name: None,
            team_id: None,
            team_name: None,
            project_id: None,
        };

        let json = last_place_json(&place);

        assert_eq!(json["role"], Value::Null);
        assert_eq!(json["team_name"], Value::Null);
        assert_eq!(json["project_id"], Value::Null);
    }

    #[test]
    fn a_restored_agent_without_a_place_carries_its_reason_code_and_text() {
        let agent = AgentId::generate();
        let outcome = RestoreOutcome {
            restored: vec![RestoredPlace {
                agent_id: agent,
                role: None,
                parent_agent_id: None,
                team_id: None,
                reason: Some(NoPlaceReason::LeadNotActive),
            }],
            team_id: None,
        };

        let answer = restore_json(&outcome);

        assert_eq!(answer["restored"][0]["reason"]["code"], "lead_not_active");
        assert_eq!(answer["restored"][0]["role"], Value::Null);
        assert_eq!(answer["team_id"], Value::Null);
    }
}
