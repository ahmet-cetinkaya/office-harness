-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The comments of a card and its activity. Both belong to one card and go
-- with it (the database turns on foreign keys for every connection).
CREATE TABLE board_comments (
    id TEXT PRIMARY KEY,
    card_id TEXT NOT NULL REFERENCES board_cards(id) ON DELETE CASCADE,
    text TEXT NOT NULL,
    author TEXT NOT NULL CHECK (author IN ('person', 'agent')),
    -- The agent's id and name at the comment; set only when author is 'agent'.
    author_agent_id TEXT,
    author_name TEXT,
    created_at INTEGER NOT NULL,
    edited_at INTEGER,
    -- A JSON list of the ids of the agents that the text mentions.
    mention_ids TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX board_comments_by_card ON board_comments (card_id, created_at);

-- The kinds of attachment entries are listed now, so that a later script
-- does not have to rebuild the table to allow them.
CREATE TABLE board_activity (
    id INTEGER PRIMARY KEY,
    card_id TEXT NOT NULL REFERENCES board_cards(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN (
        'history_not_kept', 'created', 'title', 'body', 'status', 'project',
        'assignee', 'attachment_added', 'attachment_removed',
        'attachment_copied', 'comment_removed'
    )),
    old_value TEXT,
    new_value TEXT,
    actor TEXT NOT NULL CHECK (actor IN ('person', 'agent', 'office')),
    -- The agent's name at the change; set only when actor is 'agent'.
    actor_name TEXT,
    at INTEGER NOT NULL
);
CREATE INDEX board_activity_by_card ON board_activity (card_id, id);

-- A card made before this script has no history, so its activity starts with
-- one entry that says so.
INSERT INTO board_activity (card_id, kind, actor, at)
SELECT id, 'history_not_kept', 'office', CAST(unixepoch('subsec') * 1000 AS INTEGER)
FROM board_cards;
