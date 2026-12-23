-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The name of a session that holds no task (0102 D1): NULL until a rename.
-- Every run of one continued session has the same three values. The name of a
-- task session stays in agent_task_sessions; only its giver is new there.
ALTER TABLE agent_sessions ADD COLUMN name TEXT;
ALTER TABLE agent_sessions ADD COLUMN name_in_cli INTEGER NOT NULL DEFAULT 0
    CHECK (name_in_cli IN (0, 1));
ALTER TABLE agent_sessions ADD COLUMN named_by_person INTEGER NOT NULL DEFAULT 0
    CHECK (named_by_person IN (0, 1));
ALTER TABLE agent_task_sessions ADD COLUMN named_by_person INTEGER NOT NULL DEFAULT 0
    CHECK (named_by_person IN (0, 1));
