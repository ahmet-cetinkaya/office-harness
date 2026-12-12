-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The archive of an agent (0044). NULL archived_at is an active agent. An
-- archived agent keeps its row, and its place columns stay as its last place.
-- archive_set_id is shared by the agents that one archive action archived.
-- Plain columns with no foreign key, like the hierarchy columns of script 0005.
-- The number 0014 is provisional until merge: the change that merges second
-- takes 0015.
ALTER TABLE agent_agents ADD COLUMN archived_at INTEGER;
ALTER TABLE agent_agents ADD COLUMN archived_by TEXT;
ALTER TABLE agent_agents ADD COLUMN archive_set_id TEXT;
CREATE INDEX agent_agents_archive_set ON agent_agents (archive_set_id);
