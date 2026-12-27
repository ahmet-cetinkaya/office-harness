-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The notes of a project or a team (0100). A scope is the pair of its kind and
-- the id of that project or team; the host removes the rows of one that is
-- gone. Times are milliseconds since 1970 in UTC.
CREATE TABLE memory_entries (
    id TEXT PRIMARY KEY,
    scope_kind TEXT NOT NULL CHECK (scope_kind IN ('project', 'team')),
    scope_id TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('active', 'proposed', 'rejected', 'archived')),
    -- The current version, whose words this row holds.
    version INTEGER NOT NULL CHECK (version >= 1),
    title TEXT NOT NULL,
    -- The title in lower case, always worked out from the title.
    title_key TEXT NOT NULL,
    text TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('fact', 'decision', 'how-to', 'warning')),
    source TEXT,
    author_kind TEXT NOT NULL CHECK (author_kind IN ('person', 'agent', 'temp')),
    -- The agent's id and name at the time of the write.
    author_id TEXT,
    author_name TEXT NOT NULL,
    -- 1 when the person wrote or approved the current version.
    has_person_word INTEGER NOT NULL CHECK (has_person_word IN (0, 1)),
    changed_at INTEGER NOT NULL,
    state_changed_at INTEGER NOT NULL,
    last_read_at INTEGER,
    pinned_at INTEGER,
    -- The number of the write of an agent that added the entry and of the
    -- latest one, from memory_counters; 0 when it was the person.
    added_change_number INTEGER NOT NULL,
    change_number INTEGER NOT NULL
);
-- Two equal adds at the same moment cannot both be kept.
CREATE UNIQUE INDEX memory_active_titles
    ON memory_entries (scope_kind, scope_id, title_key) WHERE state = 'active';
CREATE INDEX memory_entries_by_scope ON memory_entries (scope_kind, scope_id, state);

-- Every kept version of an entry, the current one too.
CREATE TABLE memory_versions (
    entry_id TEXT NOT NULL REFERENCES memory_entries(id) ON DELETE CASCADE,
    number INTEGER NOT NULL,
    title TEXT NOT NULL,
    text TEXT NOT NULL,
    kind TEXT NOT NULL,
    source TEXT,
    author_kind TEXT NOT NULL,
    author_id TEXT,
    author_name TEXT NOT NULL,
    has_person_word INTEGER NOT NULL,
    written_at INTEGER NOT NULL,
    PRIMARY KEY (entry_id, number)
);

-- Changes of an active entry that wait for the person. A proposed new entry is
-- a row of memory_entries.
CREATE TABLE memory_proposals (
    id TEXT PRIMARY KEY,
    entry_id TEXT NOT NULL REFERENCES memory_entries(id) ON DELETE CASCADE,
    action TEXT NOT NULL CHECK (action IN ('change', 'removal')),
    -- The version that the author read.
    base_version INTEGER NOT NULL,
    title TEXT,
    text TEXT,
    kind TEXT,
    source TEXT,
    reason TEXT,
    author_kind TEXT NOT NULL,
    author_id TEXT,
    author_name TEXT NOT NULL,
    made_at INTEGER NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('waiting', 'rejected')),
    state_changed_at INTEGER NOT NULL,
    change_number INTEGER NOT NULL,
    CHECK (action = 'removal' OR (title IS NOT NULL AND text IS NOT NULL AND kind IS NOT NULL))
);
CREATE INDEX memory_proposals_by_entry ON memory_proposals (entry_id, state);

-- One row. It counts the writes of agents and never goes down.
CREATE TABLE memory_counters (
    last_change_number INTEGER NOT NULL
);
INSERT INTO memory_counters (last_change_number) VALUES (0);
