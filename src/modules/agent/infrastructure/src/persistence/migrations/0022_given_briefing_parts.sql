-- SPDX-License-Identifier: AGPL-3.0-or-later
-- The parts of the given briefing and the last change note (0106/FR-001).
ALTER TABLE agent_given_briefings ADD COLUMN parts TEXT;
ALTER TABLE agent_given_briefings ADD COLUMN note_text TEXT;
ALTER TABLE agent_given_briefings ADD COLUMN noted_at INTEGER;
