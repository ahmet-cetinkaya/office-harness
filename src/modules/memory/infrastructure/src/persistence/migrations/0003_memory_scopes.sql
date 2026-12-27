-- SPDX-License-Identifier: AGPL-3.0-or-later
-- What the office keeps for the memory of one project or team (0101). A scope
-- without a row was never written to and never seen.
CREATE TABLE memory_scopes (
    scope_kind TEXT NOT NULL CHECK (scope_kind IN ('project', 'team')),
    scope_id TEXT NOT NULL,
    -- The number of the newest write of an agent that the person has seen.
    seen_change_number INTEGER NOT NULL DEFAULT 0,
    -- Moved by every change of the memory, those of the person too, so that a
    -- list that comes in pages can start again.
    revision INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (scope_kind, scope_id)
);
