-- SPDX-License-Identifier: AGPL-3.0-or-later

-- A waiting entry has one limit, 24 hours from its acceptance, which the body
-- holds (0012/FR-005). The paused count and its first start are gone.
ALTER TABLE hierarchy_kept_entries DROP COLUMN counted_ms;
ALTER TABLE hierarchy_kept_entries DROP COLUMN kept_since;
