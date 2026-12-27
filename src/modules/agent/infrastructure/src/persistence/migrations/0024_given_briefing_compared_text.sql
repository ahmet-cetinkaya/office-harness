-- SPDX-License-Identifier: AGPL-3.0-or-later
-- The given briefing without its pinned titles, which the watch compares
-- (0100/FR-009). NULL for a row of an earlier build.
ALTER TABLE agent_given_briefings ADD COLUMN compared_text TEXT;
