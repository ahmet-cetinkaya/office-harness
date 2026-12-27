-- SPDX-License-Identifier: AGPL-3.0-or-later
-- The daily check of a memory (0101/FR-008).
ALTER TABLE memory_scopes ADD COLUMN daily_check INTEGER NOT NULL DEFAULT 1
    CHECK (daily_check IN (0, 1));
ALTER TABLE memory_scopes ADD COLUMN last_check_at INTEGER;
-- 0 when the last check did not find the folder of the project.
ALTER TABLE memory_scopes ADD COLUMN sources_checked INTEGER NOT NULL DEFAULT 1
    CHECK (sources_checked IN (0, 1));
-- Whether the office found the source as a file in the folder of the project.
-- NULL until it looked. Only a file that was there can be gone.
ALTER TABLE memory_entries ADD COLUMN source_was_file INTEGER
    CHECK (source_was_file IN (0, 1));

-- Why an active entry needs a look.
CREATE TABLE memory_flags (
    entry_id TEXT NOT NULL REFERENCES memory_entries(id) ON DELETE CASCADE,
    reason TEXT NOT NULL CHECK (reason IN ('similar_title', 'not_read', 'source_gone')),
    -- The entry with the similar title.
    other_entry_id TEXT REFERENCES memory_entries(id) ON DELETE CASCADE,
    found_at INTEGER NOT NULL,
    CHECK ((reason = 'similar_title') = (other_entry_id IS NOT NULL))
);
CREATE UNIQUE INDEX memory_flags_once
    ON memory_flags (entry_id, reason, COALESCE(other_entry_id, ''));
CREATE INDEX memory_flags_by_other ON memory_flags (other_entry_id);
