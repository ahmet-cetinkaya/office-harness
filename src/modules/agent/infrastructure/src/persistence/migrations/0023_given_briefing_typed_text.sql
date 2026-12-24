-- SPDX-License-Identifier: AGPL-3.0-or-later
-- Whether the session also holds a typed text of the office (0106/FR-001).
-- A row without parts is older than the change note: a continued session may
-- have written its way again over the one of a typed text.
ALTER TABLE agent_given_briefings ADD COLUMN has_typed_text INTEGER NOT NULL DEFAULT 0;
UPDATE agent_given_briefings SET has_typed_text = 1
 WHERE way = 'typed' OR note_text IS NOT NULL OR parts IS NULL;
