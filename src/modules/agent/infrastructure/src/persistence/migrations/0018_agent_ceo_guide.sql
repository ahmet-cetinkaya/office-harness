-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The CEO guide that the person saved for the whole office (0073): at most one
-- row. No row means the default guide that comes with the app.
-- `default_version` is the version of the default guide at the time of the
-- save, so the app can say that a newer default exists.
CREATE TABLE agent_ceo_guide (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    text TEXT NOT NULL,
    default_version INTEGER NOT NULL,
    saved_at INTEGER NOT NULL
);
