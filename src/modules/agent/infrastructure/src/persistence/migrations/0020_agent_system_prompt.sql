-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The custom system prompt of an agent and its Expert mode flag (0079 D2).
-- NULL system_prompt is no custom text: the agent uses the default text of its
-- role. Neither column is a definition field, so neither has a part in
-- definition_version, and both stay with the row through a move, an archive,
-- a restore, and a change of role.
ALTER TABLE agent_agents ADD COLUMN system_prompt TEXT;
ALTER TABLE agent_agents ADD COLUMN is_expert_mode INTEGER NOT NULL DEFAULT 0
    CHECK (is_expert_mode IN (0, 1));
