-- SPDX-License-Identifier: AGPL-3.0-or-later

-- Item ids, sessions, and the state of the last answer (0055). Every column
-- is NULL or has a default, so a row written before this script reads as
-- "no answer".
ALTER TABLE notification_needs_you ADD COLUMN latest_id TEXT;
ALTER TABLE notification_needs_you ADD COLUMN latest_session TEXT;
ALTER TABLE notification_needs_you ADD COLUMN report_id TEXT;
ALTER TABLE notification_needs_you ADD COLUMN report_session TEXT;
ALTER TABLE notification_needs_you ADD COLUMN answer_entry TEXT;
ALTER TABLE notification_needs_you ADD COLUMN answer_state TEXT NOT NULL DEFAULT 'none';
ALTER TABLE notification_needs_you ADD COLUMN answer_reason TEXT;
ALTER TABLE notification_needs_you ADD COLUMN answer_text TEXT;
ALTER TABLE notification_needs_you ADD COLUMN answer_report_id TEXT;
ALTER TABLE notification_needs_you ADD COLUMN answer_quoted_kind TEXT;
ALTER TABLE notification_needs_you ADD COLUMN answer_quoted_at INTEGER;

-- Each old row gets its own UUID v4 text here, so no read ever writes an id
-- and no read races a new event: the version digit is 4 and the variant
-- digit is one of 8, 9, a, b. A row that holds a report gets one for the
-- report too, since a held report always has an id.
UPDATE notification_needs_you
SET latest_id = lower(hex(randomblob(4))) || '-'
    || lower(hex(randomblob(2))) || '-4'
    || substr(lower(hex(randomblob(2))), 2) || '-'
    || substr('89ab', 1 + (abs(random()) % 4), 1)
    || substr(lower(hex(randomblob(2))), 2) || '-'
    || lower(hex(randomblob(6))),
    report_id = CASE WHEN report_kind IS NULL THEN NULL ELSE
        lower(hex(randomblob(4))) || '-'
        || lower(hex(randomblob(2))) || '-4'
        || substr(lower(hex(randomblob(2))), 2) || '-'
        || substr('89ab', 1 + (abs(random()) % 4), 1)
        || substr(lower(hex(randomblob(2))), 2) || '-'
        || lower(hex(randomblob(6)))
    END;
