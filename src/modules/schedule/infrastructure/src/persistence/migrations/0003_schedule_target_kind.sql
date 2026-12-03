-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The target kind of a schedule (0034 plan D2): an existing agent, or a new
-- temp that each run makes under a team lead. The fields of a new temp, the
-- last temp a run made, and the off reason `parent_removed` are new, and
-- `target_agent_id` may be NULL for a new-temp schedule. SQLite changes no
-- CHECK of an existing table, so the schedules are rebuilt as in 0002: the
-- runs go to a holding table first, because dropping the schedules while the
-- runs refer to them would delete the runs. Every row so far is an agent
-- schedule.
CREATE TABLE schedule_runs_held AS SELECT * FROM schedule_runs;
DROP TABLE schedule_runs;

CREATE TABLE schedule_schedules_targeted (
    id                     TEXT PRIMARY KEY,
    name                   TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
    -- The lower-cased name, so a name is unique case-insensitively. Lower
    -- casing can make a name longer (one capital letter gives 2 code points),
    -- so it has no upper bound of its own.
    name_key               TEXT NOT NULL UNIQUE CHECK (length(name_key) >= 1),
    text                   TEXT NOT NULL CHECK (length(text) BETWEEN 1 AND 8192),
    -- One of: agent, new_temp.
    target_kind            TEXT NOT NULL DEFAULT 'agent'
        CHECK (target_kind IN ('agent', 'new_temp')),
    -- The target of an agent schedule, else NULL.
    target_agent_id        TEXT,
    -- The template of a new-temp schedule, else NULL.
    temp_parent_id         TEXT,
    temp_cli_command       TEXT,
    temp_working_folder    TEXT,
    temp_own_worktree      INTEGER CHECK (temp_own_worktree IN (0, 1)),
    -- The temp that the latest run made, for a new-temp schedule that has
    -- run, else NULL.
    last_temp_id           TEXT,
    last_temp_name         TEXT,
    -- One of: once, daily, weekly, every_hours.
    repeat_kind            TEXT NOT NULL
        CHECK (repeat_kind IN ('once', 'daily', 'weekly', 'every_hours')),
    -- YYYY-MM-DD for once, else NULL.
    repeat_date            TEXT,
    -- HH:MM for once, daily, and weekly, else NULL.
    repeat_time            TEXT,
    -- Comma-separated mon..sun for weekly, else NULL.
    repeat_days            TEXT,
    -- N for every_hours (1 to 168), else NULL.
    repeat_hours           INTEGER CHECK (repeat_hours BETWEEN 1 AND 168),
    switched_on            INTEGER NOT NULL CHECK (switched_on IN (0, 1)),
    -- Unix milliseconds, from here on.
    anchor                 INTEGER NOT NULL,
    next_due               INTEGER,
    last_handled_due       INTEGER,
    last_missed            INTEGER,
    -- One of: target_deleted, time_missed, parent_removed; NULL when none.
    off_reason             TEXT CHECK (off_reason IN
        ('target_deleted', 'time_missed', 'parent_removed')),
    notified_since_success INTEGER NOT NULL CHECK (notified_since_success IN (0, 1)),
    CHECK (
        (repeat_kind = 'once' AND repeat_date IS NOT NULL AND repeat_time IS NOT NULL
            AND repeat_days IS NULL AND repeat_hours IS NULL)
        OR (repeat_kind = 'daily' AND repeat_date IS NULL AND repeat_time IS NOT NULL
            AND repeat_days IS NULL AND repeat_hours IS NULL)
        OR (repeat_kind = 'weekly' AND repeat_date IS NULL AND repeat_time IS NOT NULL
            AND repeat_days IS NOT NULL AND length(repeat_days) > 0 AND repeat_hours IS NULL)
        OR (repeat_kind = 'every_hours' AND repeat_date IS NULL AND repeat_time IS NULL
            AND repeat_days IS NULL AND repeat_hours IS NOT NULL)
    ),
    -- The fields of the chosen kind are all set, and those of the other kind
    -- are all NULL.
    CHECK (
        (target_kind = 'agent' AND target_agent_id IS NOT NULL
            AND temp_parent_id IS NULL AND temp_cli_command IS NULL
            AND temp_working_folder IS NULL AND temp_own_worktree IS NULL
            AND last_temp_id IS NULL AND last_temp_name IS NULL)
        OR (target_kind = 'new_temp' AND target_agent_id IS NULL
            AND temp_parent_id IS NOT NULL
            AND temp_cli_command IS NOT NULL AND length(trim(temp_cli_command)) > 0
            AND temp_working_folder IS NOT NULL AND length(trim(temp_working_folder)) > 0
            AND temp_own_worktree IS NOT NULL
            AND (last_temp_id IS NULL) = (last_temp_name IS NULL))
    )
);
INSERT INTO schedule_schedules_targeted
    (id, name, name_key, text, target_agent_id, repeat_kind, repeat_date, repeat_time,
     repeat_days, repeat_hours, switched_on, anchor, next_due, last_handled_due, last_missed,
     off_reason, notified_since_success)
    SELECT id, name, name_key, text, target_agent_id, repeat_kind, repeat_date, repeat_time,
     repeat_days, repeat_hours, switched_on, anchor, next_due, last_handled_due, last_missed,
     off_reason, notified_since_success
    FROM schedule_schedules;
DROP TABLE schedule_schedules;
ALTER TABLE schedule_schedules_targeted RENAME TO schedule_schedules;

-- The history of runs, the newest 20 per schedule (D4). The temp that a run
-- made is NULL for an agent schedule and before the temp exists.
CREATE TABLE schedule_runs (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    schedule_id TEXT NOT NULL REFERENCES schedule_schedules (id) ON DELETE CASCADE,
    due         INTEGER NOT NULL,
    started     INTEGER NOT NULL,
    -- One of: due, now.
    via         TEXT NOT NULL CHECK (via IN ('due', 'now')),
    -- NULL while the run is open.
    result      TEXT CHECK (result IN (
        'submitted', 'waiting', 'unsubmitted', 'withdrawn',
        'refused', 'skipped', 'failed', 'missed'
    )),
    reason      TEXT,
    -- The id of the waiting directive in the queue, while there is one.
    queue_entry TEXT,
    temp_id     TEXT,
    temp_name   TEXT
);
INSERT INTO schedule_runs (id, schedule_id, due, started, via, result, reason, queue_entry)
    SELECT id, schedule_id, due, started, via, result, reason, queue_entry
    FROM schedule_runs_held;
DROP TABLE schedule_runs_held;
CREATE INDEX schedule_runs_by_schedule ON schedule_runs (schedule_id, id);
