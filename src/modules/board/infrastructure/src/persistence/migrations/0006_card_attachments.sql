-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The files that are attached to a card. A row says what a file is; the bytes
-- are kept apart in the data folder under the id of the row, never under the
-- name. The rows go with the card (the database turns on foreign keys for
-- every connection); the host removes the files.
CREATE TABLE board_attachments (
    id TEXT PRIMARY KEY,
    card_id TEXT NOT NULL REFERENCES board_cards(id) ON DELETE CASCADE,
    -- As the sender wrote it; it may hold path parts and is only ever shown.
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    size INTEGER NOT NULL CHECK (size >= 0),
    author TEXT NOT NULL CHECK (author IN ('person', 'agent')),
    -- The agent's id and name at the time; set only when author is 'agent'.
    author_agent_id TEXT,
    author_name TEXT,
    created_at INTEGER NOT NULL
);
CREATE INDEX board_attachments_by_card ON board_attachments (card_id, created_at);
