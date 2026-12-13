-- SPDX-License-Identifier: AGPL-3.0-or-later

-- One row per agent: the compaction rule, and the reason that the latest
-- session showed for no context share. Both values null is the rule off.
CREATE TABLE compaction_rules (
    agent_id      TEXT PRIMARY KEY,
    share_level   INTEGER CHECK (share_level BETWEEN 50 AND 95),
    -- Minutes after local midnight.
    daily_minute  INTEGER CHECK (daily_minute BETWEEN 0 AND 1439),
    share_blocked TEXT,
    -- Unix milliseconds of the last change.
    updated_at    INTEGER NOT NULL
);

-- One row per run of a compaction. A run with no result is open.
CREATE TABLE compaction_runs (
    id             INTEGER PRIMARY KEY,
    agent_id       TEXT NOT NULL,
    "trigger"      TEXT NOT NULL
        CHECK ("trigger" IN ('share_level', 'daily_time', 'compact_now')),
    actor          TEXT NOT NULL CHECK (actor IN ('office', 'user')),
    -- The share level of the rule when a share level run was asked.
    level          INTEGER,
    session_run    TEXT,
    -- Both shares are rounded down to a whole percent.
    share_before   INTEGER,
    asked_at       INTEGER NOT NULL,
    submitted_at   INTEGER,
    session_reports INTEGER CHECK (session_reports IN (0, 1)),
    result         TEXT
        CHECK (result IN ('done', 'sent', 'failed', 'unsubmitted', 'withdrawn', 'skipped')),
    reason         TEXT,
    share_after    INTEGER,
    ended_at       INTEGER,
    CHECK (result IS NULL OR result IN ('done', 'sent') OR reason IS NOT NULL)
);

CREATE INDEX compaction_runs_by_agent ON compaction_runs (agent_id, id DESC);
