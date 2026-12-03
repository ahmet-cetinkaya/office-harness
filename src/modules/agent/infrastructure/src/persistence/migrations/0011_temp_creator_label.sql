-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The name a schedule had when its run made a temp (0034): the temp shows it
-- as its creator, also after the schedule is renamed or deleted. NULL for a
-- temp that a person or an agent made, and for every row from before.
ALTER TABLE agent_agents ADD COLUMN temp_creator_label TEXT;
ALTER TABLE agent_finished_temps ADD COLUMN creator_label TEXT;
