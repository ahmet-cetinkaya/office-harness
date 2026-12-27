-- SPDX-License-Identifier: AGPL-3.0-or-later

-- A version that an undo brought back is no write of its author, so a later
-- undo leaves it (0101/FR-004).
ALTER TABLE memory_versions ADD COLUMN is_undo INTEGER NOT NULL DEFAULT 0;
