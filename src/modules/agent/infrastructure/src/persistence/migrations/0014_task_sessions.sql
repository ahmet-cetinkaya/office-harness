-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The tasks that task directives name (0052). The id compares ignoring case,
-- so `T-1` and `t-1` are one task, and keeps the case of its first send. Rows
-- are never deleted, so an office-given `T-<number>` is never given twice.
CREATE TABLE agent_tasks (
    task_id       TEXT PRIMARY KEY COLLATE NOCASE,
    name          TEXT NOT NULL,
    first_sent_at INTEGER NOT NULL
);

-- The CLI session that the office opened for one task on one agent
-- (0052/FR-004). It goes with its agent; its task stays.
CREATE TABLE agent_task_sessions (
    id             TEXT PRIMARY KEY,
    agent_id       TEXT NOT NULL REFERENCES agent_agents (id) ON DELETE CASCADE,
    task_id        TEXT NOT NULL COLLATE NOCASE REFERENCES agent_tasks (task_id),
    session_name   TEXT NOT NULL,
    name_in_cli    INTEGER NOT NULL CHECK (name_in_cli IN (0, 1)),
    cli_session_id TEXT,
    can_reopen     INTEGER NOT NULL CHECK (can_reopen IN (0, 1)),
    started_at     INTEGER NOT NULL,
    last_used_at   INTEGER NOT NULL,
    last_text      TEXT,
    submitted_at   INTEGER
);

-- An agent has at most one task session that can be reopened for each task.
CREATE UNIQUE INDEX agent_task_sessions_reopenable
    ON agent_task_sessions (agent_id, task_id) WHERE can_reopen = 1;
CREATE INDEX agent_task_sessions_by_agent ON agent_task_sessions (agent_id, started_at);

-- One accepted task directive until its task is submitted, it is withdrawn,
-- or a server end without a normal stop cuts it off (0052 D13). It goes with
-- its sender or its target.
CREATE TABLE agent_task_deliveries (
    id              TEXT PRIMARY KEY,
    task_id         TEXT NOT NULL COLLATE NOCASE REFERENCES agent_tasks (task_id),
    sender_agent_id TEXT NOT NULL REFERENCES agent_agents (id) ON DELETE CASCADE,
    target_agent_id TEXT NOT NULL REFERENCES agent_agents (id) ON DELETE CASCADE,
    task_session_id TEXT REFERENCES agent_task_sessions (id) ON DELETE CASCADE,
    accepted_at     INTEGER NOT NULL,
    ended_at        INTEGER,
    end_reason      TEXT CHECK (end_reason IN ('submitted', 'withdrawn', 'cut_off'))
);

CREATE INDEX agent_task_deliveries_open ON agent_task_deliveries (ended_at);

-- The task session a run holds; NULL for a run that holds none. Every run of
-- a task session points to it.
ALTER TABLE agent_sessions ADD COLUMN task_session_id TEXT
    REFERENCES agent_task_sessions (id) ON DELETE SET NULL;
