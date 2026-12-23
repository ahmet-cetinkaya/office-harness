// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads and writes the hierarchy rows of an office backup: teams, the
//! membership ledger, and the holds of agents. The place columns of an agent
//! (role, parent, team) live on the agent table and the agent store carries
//! them. The office hold is state of a running office and is never read or
//! written here.

use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_domain::value_objects::TeamName;
use hierarchy_domain::{Hold, HoldScope};
use rusqlite::{Connection, Transaction, params};

use super::repositories::hold_repository::{OFFICE_SCOPE, read_hold, write_hold};

const KIND_TEAMS: &str = "teams";

/// One row of `hierarchy_teams`. Ids are stored UUID text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamBackupRow {
    pub id: String,
    pub name: String,
    pub project_id: Option<String>,
    pub lead_agent_id: Option<String>,
    pub created_at: i64,
}

/// One row of the membership ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberBackupRow {
    pub agent_id: String,
    pub team_id: String,
    pub joined_at: i64,
}

/// What the hierarchy keeps for a backup. Teams are in rowid order, the order
/// the tree shows them in; holds are of agents only and in the order the
/// hold store lists them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HierarchyBackupRows {
    pub teams: Vec<TeamBackupRow>,
    pub members: Vec<MemberBackupRow>,
    pub agent_holds: Vec<Hold>,
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "used as a `map_err` callback, which hands the error over by value"
)]
fn storage(error: impl ToString) -> HierarchyApplicationError {
    HierarchyApplicationError::Storage(error.to_string())
}

/// Reads every team, member, and agent hold.
///
/// # Errors
/// `Storage` on a SQLite error or a hold row that is not valid.
pub fn read(connection: &Connection) -> Result<HierarchyBackupRows, HierarchyApplicationError> {
    Ok(HierarchyBackupRows {
        teams: read_teams(connection)?,
        members: read_members(connection)?,
        agent_holds: read_agent_holds(connection)?,
    })
}

fn read_teams(connection: &Connection) -> Result<Vec<TeamBackupRow>, HierarchyApplicationError> {
    connection
        .prepare(
            "SELECT id, name, project_id, lead_agent_id, created_at \
             FROM hierarchy_teams ORDER BY rowid",
        )
        .map_err(storage)?
        .query_map([], |row| {
            Ok(TeamBackupRow {
                id: row.get(0)?,
                name: row.get(1)?,
                project_id: row.get(2)?,
                lead_agent_id: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .and_then(Iterator::collect)
        .map_err(storage)
}

fn read_members(
    connection: &Connection,
) -> Result<Vec<MemberBackupRow>, HierarchyApplicationError> {
    connection
        .prepare("SELECT agent_id, team_id, joined_at FROM hierarchy_team_members ORDER BY rowid")
        .map_err(storage)?
        .query_map([], |row| {
            Ok(MemberBackupRow {
                agent_id: row.get(0)?,
                team_id: row.get(1)?,
                joined_at: row.get(2)?,
            })
        })
        .and_then(Iterator::collect)
        .map_err(storage)
}

fn read_agent_holds(connection: &Connection) -> Result<Vec<Hold>, HierarchyApplicationError> {
    connection
        .prepare(
            "SELECT scope, set_by, reason, since FROM hierarchy_holds \
             WHERE scope <> ?1 ORDER BY since, rowid",
        )
        .map_err(storage)?
        .query_map(params![OFFICE_SCOPE], read_hold)
        .and_then(Iterator::collect)
        .map_err(storage)
}

/// Writes the rows. The rows carry their new ids, so nothing is looked up.
/// The caller owns the transaction and rolls it back when this fails.
///
/// # Errors
/// `Storage` on a SQLite error, a team name that is not valid, or a hold of
/// the office, which a backup never writes.
pub fn write(
    transaction: &Transaction<'_>,
    rows: &HierarchyBackupRows,
) -> Result<(), HierarchyApplicationError> {
    for team in &rows.teams {
        write_team(transaction, team)?;
    }
    for member in &rows.members {
        transaction
            .execute(
                "INSERT INTO hierarchy_team_members (agent_id, team_id, joined_at) \
                 VALUES (?1, ?2, ?3)",
                params![member.agent_id, member.team_id, member.joined_at],
            )
            .map_err(storage)?;
    }
    for hold in &rows.agent_holds {
        if hold.scope == HoldScope::Office {
            return Err(storage("a backup never writes the office hold"));
        }
        write_hold(transaction, hold).map_err(storage)?;
    }
    Ok(())
}

fn write_team(
    transaction: &Transaction<'_>,
    team: &TeamBackupRow,
) -> Result<(), HierarchyApplicationError> {
    let name = TeamName::parse(&team.name).map_err(storage)?;
    transaction
        .execute(
            "INSERT INTO hierarchy_teams \
             (id, name, name_key, project_id, lead_agent_id, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                team.id,
                name.display(),
                name.key(),
                team.project_id,
                team.lead_agent_id,
                team.created_at
            ],
        )
        .map(|_| ())
        .map_err(storage)
}

/// The kinds of this module that the office holds: `teams` when a team
/// exists. Holds do not count (an empty office may carry them).
///
/// # Errors
/// `Storage` on a SQLite error.
pub fn kinds_present(
    connection: &Connection,
) -> Result<Vec<&'static str>, HierarchyApplicationError> {
    let has_team: bool = connection
        .query_row("SELECT EXISTS (SELECT 1 FROM hierarchy_teams)", [], |row| {
            row.get(0)
        })
        .map_err(storage)?;
    Ok(if has_team {
        vec![KIND_TEAMS]
    } else {
        Vec::new()
    })
}

#[cfg(test)]
#[path = "backup_store.tests.rs"]
mod tests;
