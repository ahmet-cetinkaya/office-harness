-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The switch "Keep this CEO awake" (0088). Every agent that exists now gets 1,
-- and so does each agent created later. The agent store has no role, so the
-- switch counts only while the hierarchy gives the agent the CEO role.
ALTER TABLE agent_agents ADD COLUMN keep_awake INTEGER NOT NULL DEFAULT 1
    CHECK (keep_awake IN (0, 1));

-- What the office remembers about its keep-awake starts of one CEO: the
-- short runs in a row, the time of the last start in Unix milliseconds,
-- whether that start has run and not yet been counted (in_flight), and
-- whether the office stopped trying. A missing row means no short run and no
-- start.
CREATE TABLE agent_keep_awake (
    agent_id TEXT PRIMARY KEY REFERENCES agent_agents(id) ON DELETE CASCADE,
    short_runs INTEGER NOT NULL DEFAULT 0 CHECK (short_runs BETWEEN 0 AND 3),
    last_start_at INTEGER,
    in_flight INTEGER NOT NULL DEFAULT 0 CHECK (in_flight IN (0, 1)),
    gave_up INTEGER NOT NULL DEFAULT 0 CHECK (gave_up IN (0, 1))
);
