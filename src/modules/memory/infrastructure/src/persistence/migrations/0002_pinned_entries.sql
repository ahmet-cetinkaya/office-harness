-- SPDX-License-Identifier: AGPL-3.0-or-later
-- The briefing watch reads the pinned entries in each pass (0100/FR-009).
CREATE INDEX memory_entries_pinned ON memory_entries (pinned_at) WHERE pinned_at IS NOT NULL;
