-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The command and working folder that the person last approved (0074). NULL
-- means never approved. An empty approved folder means the person approved
-- an agent with no working folder. Plain columns with no foreign key, like the
-- hierarchy columns of script 0005.
ALTER TABLE agent_agents ADD COLUMN approved_command TEXT;
ALTER TABLE agent_agents ADD COLUMN approved_folder TEXT;

-- The agent that last changed the command or the folder, and when. NULL when
-- the last change was the person's.
ALTER TABLE agent_agents ADD COLUMN agent_command_by TEXT;
ALTER TABLE agent_agents ADD COLUMN agent_command_at INTEGER;
ALTER TABLE agent_agents ADD COLUMN agent_folder_by TEXT;
ALTER TABLE agent_agents ADD COLUMN agent_folder_at INTEGER;

-- An accepted change of an agent's own command or folder that waits until the
-- agent stops, and the confirmation item that accepted it.
ALTER TABLE agent_agents ADD COLUMN pending_command TEXT;
ALTER TABLE agent_agents ADD COLUMN pending_folder TEXT;
ALTER TABLE agent_agents ADD COLUMN pending_item_id TEXT;

-- Every agent that exists now keeps the values it has as the approved ones, so
-- the upgrade marks no existing agent as changed by an agent (0074 A10).
UPDATE agent_agents
SET approved_command = command,
    approved_folder = COALESCE(working_folder, '');
