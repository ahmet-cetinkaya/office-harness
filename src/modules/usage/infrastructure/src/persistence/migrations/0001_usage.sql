-- SPDX-License-Identifier: AGPL-3.0-or-later

-- One row per CLI and canonical configuration folder (0054 data model).
CREATE TABLE usage_plans (
    id     INTEGER PRIMARY KEY,
    cli    TEXT NOT NULL,
    folder TEXT NOT NULL,
    UNIQUE (cli, folder)
);

-- One row per office session of any CLI. No foreign key on the agent: the
-- row outlives the agent. Times are Unix milliseconds.
CREATE TABLE usage_sessions (
    session_id    TEXT PRIMARY KEY,
    agent_id      TEXT NOT NULL,
    plan_id       INTEGER REFERENCES usage_plans (id) ON DELETE RESTRICT,
    started_at    INTEGER NOT NULL,
    last_at       INTEGER NOT NULL,
    ended_at      INTEGER,
    -- The reason code and fixed office text of a session without a reading.
    reason_code   TEXT,
    reason_detail TEXT,
    had_reading   INTEGER NOT NULL DEFAULT 0 CHECK (had_reading IN (0, 1))
);
CREATE INDEX usage_sessions_agent_started ON usage_sessions (agent_id, started_at);
-- Retention looks up the rows of each plan before it deletes the plan.
CREATE INDEX usage_sessions_plan ON usage_sessions (plan_id);

-- The plan of the last `claude` session of each existing agent.
CREATE TABLE usage_agent_plans (
    agent_id TEXT PRIMARY KEY,
    plan_id  INTEGER NOT NULL REFERENCES usage_plans (id) ON DELETE RESTRICT,
    at       INTEGER NOT NULL
);
CREATE INDEX usage_agent_plans_plan ON usage_agent_plans (plan_id);

-- Counted tokens per agent, plan, and local clock hour; `hour_start` is the
-- UTC instant of the hour's start. Written by delta.
CREATE TABLE usage_hours (
    agent_id   TEXT NOT NULL,
    plan_id    INTEGER NOT NULL REFERENCES usage_plans (id) ON DELETE RESTRICT,
    hour_start INTEGER NOT NULL,
    counted    INTEGER NOT NULL,
    cache_read INTEGER NOT NULL,
    PRIMARY KEY (agent_id, plan_id, hour_start)
);
CREATE INDEX usage_hours_hour_start ON usage_hours (hour_start);
CREATE INDEX usage_hours_plan ON usage_hours (plan_id);

-- The last name of a deleted agent, kept while its hours or sessions remain.
CREATE TABLE usage_deleted_agents (
    agent_id   TEXT PRIMARY KEY,
    last_name  TEXT NOT NULL,
    deleted_at INTEGER NOT NULL
);
