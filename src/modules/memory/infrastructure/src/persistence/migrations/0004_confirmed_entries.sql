-- SPDX-License-Identifier: AGPL-3.0-or-later
-- When the person said last that an active entry is still right (0101).
ALTER TABLE memory_entries ADD COLUMN confirmed_at INTEGER;
