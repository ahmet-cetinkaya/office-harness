// SPDX-License-Identifier: AGPL-3.0-or-later

//! Team and hold rows to the `teams` records and the `holds` lists of the
//! agent records of the export file, and back.

use std::collections::HashMap;

use backup_domain::{Agent, Hold, HoldSetter as RecordSetter, Link, Team};
use hierarchy_domain::{Hold as StoredHold, HoldScope, HoldSetter};
use hierarchy_infrastructure::persistence::{HierarchyBackupRows, MemberBackupRow, TeamBackupRow};
use kernel::{AgentId, Timestamp};

use super::{ExportRefs, ImportIds};

/// The teams and the holds of agents as records.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HierarchyRecords {
    pub teams: Vec<Team>,
    /// The holds of each agent, keyed by the agent's file ref. The agent
    /// mapping puts each list on its agent record.
    pub holds_by_agent: HashMap<String, Vec<Hold>>,
}

/// Records every team whose lead the file carries, and gives each its ref
/// (`t1`, `t2`, in rowid order) in `refs.teams`. The agent refs of
/// `refs.agents` must be filled first. A team whose lead is a temp is left
/// out: its ref stays unset, so the agent mapping writes its members with no
/// team (plan D4). Members that are temps are left out of the member list.
pub fn export_hierarchy(rows: &HierarchyBackupRows, refs: &mut ExportRefs) -> HierarchyRecords {
    let mut teams = Vec::new();
    for row in &rows.teams {
        let lead = match &row.lead_agent_id {
            Some(lead_agent_id) => match refs.agents.get(lead_agent_id) {
                Some(reference) => Some(reference.clone()),
                None => continue,
            },
            None => None,
        };
        let reference = format!("t{}", teams.len() + 1);
        refs.teams.insert(row.id.clone(), reference.clone());
        teams.push(Team {
            reference,
            name: row.name.clone(),
            project: row
                .project_id
                .as_ref()
                .and_then(|project_id| refs.projects.get(project_id))
                .cloned(),
            lead,
            members: member_refs(rows, &row.id, refs),
            created_at: row.created_at,
        });
    }
    HierarchyRecords {
        teams,
        holds_by_agent: export_holds(&rows.agent_holds, refs),
    }
}

fn member_refs(rows: &HierarchyBackupRows, team_id: &str, refs: &ExportRefs) -> Vec<String> {
    rows.members
        .iter()
        .filter(|member| member.team_id == team_id)
        .filter_map(|member| refs.agents.get(&member.agent_id))
        .cloned()
        .collect()
}

/// A hold of an agent that the file does not carry (a temp) is left out.
fn export_holds(holds: &[StoredHold], refs: &ExportRefs) -> HashMap<String, Vec<Hold>> {
    let mut by_agent: HashMap<String, Vec<Hold>> = HashMap::new();
    for hold in holds {
        let HoldScope::Agent(agent_id) = hold.scope else {
            continue;
        };
        let Some(reference) = refs.agents.get(&agent_id.as_uuid_text()) else {
            continue;
        };
        by_agent.entry(reference.clone()).or_default().push(Hold {
            set_by: record_setter(hold.set_by),
            reason: hold.reason.clone(),
            since: hold.since.as_unix_millis(),
        });
    }
    by_agent
}

fn record_setter(set_by: HoldSetter) -> RecordSetter {
    match set_by {
        HoldSetter::User => RecordSetter::Person,
        HoldSetter::Office => RecordSetter::Office,
    }
}

fn stored_setter(set_by: RecordSetter) -> HoldSetter {
    match set_by {
        RecordSetter::Person => HoldSetter::User,
        RecordSetter::Office => HoldSetter::Office,
    }
}

/// The rows of the teams, their members, and the holds of agents, with the
/// new ids of `ids`. Members come from the `team` of each agent, in file
/// order; an agent whose parent the file does not carry has no team (plan
/// D8). A member joined when its team was made, because the file keeps no
/// join time.
#[must_use]
pub fn import_hierarchy(teams: &[Team], agents: &[Agent], ids: &ImportIds) -> HierarchyBackupRows {
    HierarchyBackupRows {
        teams: team_rows(teams, ids),
        members: member_rows(teams, agents, ids),
        agent_holds: hold_rows(agents, ids),
    }
}

fn team_rows(teams: &[Team], ids: &ImportIds) -> Vec<TeamBackupRow> {
    teams
        .iter()
        .filter_map(|team| {
            Some(TeamBackupRow {
                id: ids.teams.get(&team.reference)?.clone(),
                name: team.name.clone(),
                project_id: team
                    .project
                    .as_ref()
                    .and_then(|reference| ids.projects.get(reference))
                    .cloned(),
                lead_agent_id: match &team.lead {
                    Some(lead) => Some(ids.agents.get(lead)?.clone()),
                    None => None,
                },
                created_at: team.created_at,
            })
        })
        .collect()
}

fn member_rows(teams: &[Team], agents: &[Agent], ids: &ImportIds) -> Vec<MemberBackupRow> {
    let created_at: HashMap<&str, i64> = teams
        .iter()
        .map(|team| (team.reference.as_str(), team.created_at))
        .collect();
    agents
        .iter()
        .filter(|agent| !matches!(agent.parent, Link::NotCarried(_)))
        .filter_map(|agent| {
            let team = agent.team.as_deref()?;
            Some(MemberBackupRow {
                agent_id: ids.agents.get(&agent.reference)?.clone(),
                team_id: ids.teams.get(team)?.clone(),
                joined_at: *created_at.get(team)?,
            })
        })
        .collect()
}

fn hold_rows(agents: &[Agent], ids: &ImportIds) -> Vec<StoredHold> {
    agents
        .iter()
        .flat_map(|agent| {
            let agent_id = ids
                .agents
                .get(&agent.reference)
                .and_then(|text| AgentId::from_uuid_text(text));
            agent.holds.iter().filter_map(move |hold| {
                Some(StoredHold {
                    scope: HoldScope::Agent(agent_id?),
                    set_by: stored_setter(hold.set_by),
                    since: Timestamp::from_unix_millis(hold.since),
                    reason: hold.reason.clone(),
                })
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "hierarchy.tests.rs"]
mod tests;
