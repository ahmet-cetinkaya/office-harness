-- SPDX-License-Identifier: AGPL-3.0-or-later

-- A team can have no lead (0098). SQLite cannot drop NOT NULL, so the table
-- is built again; every team keeps its rowid, which is the order of the list.
CREATE TABLE hierarchy_teams_rebuilt (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    name_key      TEXT NOT NULL UNIQUE,
    project_id    TEXT,
    lead_agent_id TEXT,
    created_at    INTEGER NOT NULL DEFAULT 0
);
INSERT INTO hierarchy_teams_rebuilt
    (rowid, id, name, name_key, project_id, lead_agent_id, created_at)
    SELECT rowid, id, name, name_key, project_id, lead_agent_id, created_at
    FROM hierarchy_teams;
DROP TABLE hierarchy_teams;
ALTER TABLE hierarchy_teams_rebuilt RENAME TO hierarchy_teams;
