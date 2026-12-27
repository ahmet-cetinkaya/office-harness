-- SPDX-License-Identifier: AGPL-3.0-or-later

-- How many memory entries a delete would take when an agent asked for it
-- (0100). The accept passes only while the number is the same.
ALTER TABLE notification_confirmations
    ADD COLUMN expected_memory_entries INTEGER NOT NULL DEFAULT 0;
