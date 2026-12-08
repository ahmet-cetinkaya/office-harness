-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The name of the agent that made the schedule whose run made a temp (0035):
-- the temp shows it beside its creator, as the name the agent had at the make.
-- NULL means the person made the schedule, the creator is no schedule, or the
-- row is from before.
ALTER TABLE agent_agents ADD COLUMN temp_creator_maker TEXT;
ALTER TABLE agent_finished_temps ADD COLUMN creator_maker TEXT;
