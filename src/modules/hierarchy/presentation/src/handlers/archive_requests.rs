// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wire side of `agent.archive` (0044 contract): reading the request,
//! and the answer of an archive that worked.

use hierarchy_application::{ArchiveOutcome, ArchiveRequest};
use hierarchy_domain::{ArchiveSet, TeamId};
use kernel::AgentId;
use serde_json::{Map, Value, json};

use super::place_change_requests::kept_json;

pub const AGENT_ARCHIVE: &str = "agent.archive";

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
}
