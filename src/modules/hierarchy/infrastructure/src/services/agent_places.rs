// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::entities::TeamId;
use hierarchy_domain::value_objects::Role;
use hierarchy_domain::{ArchivedRow, TreeRow};
use kernel::{AgentId, ArchiveSetId, Timestamp};
use rusqlite::{Connection, OptionalExtension, Row, params};

/// The ids of the archived agents (0044), as a subquery for the reads that
/// leave an archived lead's team out of the active tree.
pub(crate) const ARCHIVED_AGENT_IDS: &str =
    "SELECT id FROM agent_agents WHERE archived_at IS NOT NULL";

/// An active agent that belongs under the CEO and has no parent: a lead
/// (`?2`), or a member (`?3`) of a team without a lead.
const PARENTLESS_PLACE: &str = "parent_agent_id IS NULL AND archived_at IS NULL \
     AND (role = ?2 OR (role = ?3 AND team_id IN \
         (SELECT id FROM hierarchy_teams WHERE lead_agent_id IS NULL)))";

/// The actor text of the person in the archive columns, as the agent module
/// writes and reads it for `Actor::User`.
const ARCHIVED_BY_PERSON: &str = "user";

/// The stored text of the status `stopped` of the agent module. An archive
/// writes it with the marks, so a status hook cannot leave an archived agent
/// showing a running status (0044 D1).
const STATUS_STOPPED: &str = "stopped";

/// Reads and writes the place columns of the agent module: role,
/// `parent_agent_id`, and `team_id`, and the archive columns of 0044. The
/// columns are added by the agent module's migrations 0004 and 0015; this
/// service is the one writer from the hierarchy side.
pub struct AgentPlaces;

impl AgentPlaces {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Reads the whole active tree in one SELECT: archived agents are not in
    /// it (0044 D3), so no rule, count, or view sees one by accident.
    ///
    /// # Errors
    /// A SQLite error, or a row whose ids or role are not valid.
    pub fn read_tree(&self, connection: &Connection) -> Result<Vec<TreeRow>, String> {
        connection
            .prepare(
                "SELECT id, name, role, parent_agent_id, team_id FROM agent_agents \
                 WHERE role IS NOT NULL AND archived_at IS NULL",
            )
            .map_err(|error| error.to_string())
            .and_then(|mut statement| {
                let rows = statement
                    .query_map([], read_row)
                    .map_err(|error| error.to_string())?
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|error| error.to_string())?;
                Ok(rows)
            })
    }

    /// Reads the archived agents with their last place, which is the place
    /// columns as the archive left them (0044 D2). An agent without a role is
    /// among them; the active tree has none.
    ///
    /// # Errors
    /// A SQLite error, or a row whose ids or role are not valid.
    pub fn read_archived(&self, connection: &Connection) -> Result<Vec<ArchivedRow>, String> {
        connection
            .prepare(
                "SELECT id, name, role, parent_agent_id, team_id, archive_set_id \
                 FROM agent_agents WHERE archived_at IS NOT NULL ORDER BY created_at, rowid",
            )
            .map_err(|error| error.to_string())
            .and_then(|mut statement| {
                statement
                    .query_map([], read_archived_row)
                    .map_err(|error| error.to_string())?
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|error| error.to_string())
            })
    }

    /// Marks one agent archived: the time, the person, and the set, and the
    /// status `stopped`. The place columns stay as the last place. An agent
    /// that is gone changes nothing.
    ///
    /// # Errors
    /// A SQLite error.
    pub fn write_archive_marks(
        &self,
        connection: &Connection,
        agent_id: AgentId,
        archived_at: Timestamp,
        set_id: ArchiveSetId,
    ) -> Result<(), String> {
        connection
            .execute(
                "UPDATE agent_agents SET archived_at = ?1, archived_by = ?2, \
                 archive_set_id = ?3, status = ?4 WHERE id = ?5",
                params![
                    archived_at.as_unix_millis(),
                    ARCHIVED_BY_PERSON,
                    set_id.as_uuid_text(),
                    STATUS_STOPPED,
                    agent_id.as_uuid_text()
                ],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// Makes one archived agent active again. Its status stays `stopped`.
    ///
    /// # Errors
    /// A SQLite error.
    pub fn clear_archive_marks(
        &self,
        connection: &Connection,
        agent_id: AgentId,
    ) -> Result<(), String> {
        connection
            .execute(
                "UPDATE agent_agents SET archived_at = NULL, archived_by = NULL, \
                 archive_set_id = NULL WHERE id = ?1",
                params![agent_id.as_uuid_text()],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// Writes one agent's place columns.
    ///
    /// # Errors
    /// A SQLite error.
    pub fn write_place(
        &self,
        connection: &Connection,
        agent_id: AgentId,
        role: Option<Role>,
        parent_agent_id: Option<AgentId>,
        team_id: Option<TeamId>,
    ) -> Result<(), String> {
        connection
            .execute(
                "UPDATE agent_agents SET role = ?1, parent_agent_id = ?2, team_id = ?3 \
                 WHERE id = ?4",
                params![
                    role.map(hierarchy_domain::Role::as_str),
                    parent_agent_id.map(|id| id.as_uuid_text()),
                    team_id.map(|id| id.as_uuid_text()),
                    agent_id.as_uuid_text()
                ],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// Moves every active team lead that has no parent under the new CEO
    /// (0002 A5), and every member without a parent whose team has no lead
    /// (0098), so the CEO's descendant rules cover them. An archived agent
    /// keeps its last place (0044 D2).
    ///
    /// # Errors
    /// A SQLite error.
    pub fn adopt_parentless_places(
        &self,
        connection: &Connection,
        ceo_id: AgentId,
    ) -> Result<(), String> {
        connection
            .execute(
                &format!(
                    "UPDATE agent_agents SET parent_agent_id = ?1 \
                     WHERE {PARENTLESS_PLACE} AND id <> ?1"
                ),
                params![
                    ceo_id.as_uuid_text(),
                    Role::Lead.as_str(),
                    Role::Member.as_str()
                ],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// Takes the lead off each team that names an agent that was deleted
    /// (0044 O1), so it is a team without a lead like any other (0098). An
    /// archived lead is an agent still, and keeps its team.
    ///
    /// # Errors
    /// A SQLite error.
    pub fn clear_deleted_leads(&self, connection: &Connection) -> Result<(), String> {
        connection
            .execute(
                "UPDATE hierarchy_teams SET lead_agent_id = NULL \
                 WHERE lead_agent_id NOT IN (SELECT id FROM agent_agents)",
                [],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// Puts every active member of a team that sits under no lead below the
    /// lead that arrives (0098/FR-004). A temp keeps its parent, which is a
    /// member and not the CEO.
    ///
    /// # Errors
    /// A SQLite error.
    pub fn adopt_members(
        &self,
        connection: &Connection,
        lead_id: AgentId,
        team_id: TeamId,
    ) -> Result<(), String> {
        connection
            .execute(
                "UPDATE agent_agents SET parent_agent_id = ?1 \
                 WHERE team_id = ?2 AND role = ?3 AND archived_at IS NULL \
                 AND (parent_agent_id IS NULL OR parent_agent_id IN \
                     (SELECT id FROM agent_agents WHERE role = ?4 AND archived_at IS NULL))",
                params![
                    lead_id.as_uuid_text(),
                    team_id.as_uuid_text(),
                    Role::Member.as_str(),
                    Role::Ceo.as_str()
                ],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// The start-up repair of 0002 A5 for an office made before the fix:
    /// when exactly one active CEO exists, every active place without a
    /// parent that belongs under it moves there. An archived CEO is not one
    /// to adopt under. Running it again changes nothing. Answers how many
    /// agents moved.
    ///
    /// # Errors
    /// A SQLite error.
    pub fn adopt_parentless_places_into_the_only_ceo(
        &self,
        connection: &Connection,
    ) -> Result<usize, String> {
        connection
            .execute(
                "UPDATE agent_agents SET parent_agent_id = NULL \
                 WHERE role = ?1 AND archived_at IS NULL \
                 AND parent_agent_id NOT IN (SELECT id FROM agent_agents) \
                 AND team_id IN \
                     (SELECT id FROM hierarchy_teams WHERE lead_agent_id IS NULL)",
                params![Role::Member.as_str()],
            )
            .map_err(|error| error.to_string())?;
        connection
            .execute(
                &format!(
                    "UPDATE agent_agents \
                     SET parent_agent_id = (SELECT id FROM agent_agents \
                         WHERE role = ?1 AND archived_at IS NULL) \
                     WHERE {PARENTLESS_PLACE} \
                     AND (SELECT COUNT(*) FROM agent_agents \
                         WHERE role = ?1 AND archived_at IS NULL) = 1"
                ),
                params![
                    Role::Ceo.as_str(),
                    Role::Lead.as_str(),
                    Role::Member.as_str()
                ],
            )
            .map_err(|error| error.to_string())
    }

    /// Whether the place columns exist yet (migration 0004 has run).
    ///
    /// # Errors
    /// A SQLite error.
    pub fn columns_exist(&self, connection: &Connection) -> Result<bool, String> {
        connection
            .query_row(
                "SELECT 1 FROM pragma_table_info('agent_agents') WHERE name = 'role'",
                [],
                |_| Ok(()),
            )
            .optional()
            .map(|found| found.is_some())
            .map_err(|error| error.to_string())
    }
}

fn read_row(row: &Row<'_>) -> rusqlite::Result<TreeRow> {
    let id: String = row.get(0)?;
    let name: String = row.get(1)?;
    let role: Option<String> = row.get(2)?;
    let parent: Option<String> = row.get(3)?;
    let team: Option<String> = row.get(4)?;
    Ok(TreeRow {
        agent_id: AgentId::from_uuid_text(&id).ok_or(rusqlite::Error::InvalidQuery)?,
        name,
        role: role.as_deref().and_then(Role::from_wire),
        parent_agent_id: parent
            .map(|text| AgentId::from_uuid_text(&text).ok_or(rusqlite::Error::InvalidQuery))
            .transpose()?,
        team_id: team
            .map(|text| TeamId::from_uuid_text(&text).ok_or(rusqlite::Error::InvalidQuery))
            .transpose()?,
    })
}

fn read_archived_row(row: &Row<'_>) -> rusqlite::Result<ArchivedRow> {
    let set_id: String = row.get(5)?;
    Ok(ArchivedRow {
        row: read_row(row)?,
        set_id: ArchiveSetId::from_uuid_text(&set_id).ok_or(rusqlite::Error::InvalidQuery)?,
    })
}

impl Default for AgentPlaces {
    fn default() -> Self {
        Self::new()
    }
}
