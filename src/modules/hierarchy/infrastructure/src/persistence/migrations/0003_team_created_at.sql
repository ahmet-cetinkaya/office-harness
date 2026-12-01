-- SPDX-License-Identifier: AGPL-3.0-or-later

-- When a team was made, in milliseconds since the Unix epoch. A team made
-- before this column takes its rowid: that keeps the order the teams had and
-- sorts them below every time a new team takes.
ALTER TABLE hierarchy_teams ADD COLUMN created_at INTEGER NOT NULL DEFAULT 0;
UPDATE hierarchy_teams SET created_at = rowid;
