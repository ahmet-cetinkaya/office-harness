-- SPDX-License-Identifier: AGPL-3.0-or-later

-- Made by the sender of a comment; a repeat of one key on one card keeps one
-- comment. A comment made before this script has no key, and a comment with no
-- key is never a repeat.
ALTER TABLE board_comments ADD COLUMN request_key TEXT;
CREATE UNIQUE INDEX board_comments_by_key ON board_comments (card_id, request_key)
    WHERE request_key IS NOT NULL;
