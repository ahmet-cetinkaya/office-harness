-- SPDX-License-Identifier: AGPL-3.0-or-later

-- Rises by one with each kept definition change (0037). A start writes its
-- `starting` status only while the version it read is still current, so a
-- start uses all old or all new values.
ALTER TABLE agent_agents ADD COLUMN definition_version INTEGER NOT NULL DEFAULT 1;

-- What the session started under (0037): the program (the lower-cased file
-- stem of the command's first word) and the effective folder. NULL means a
-- row from before; the first definition change of its agent fills it with the
-- definition the agent had before that change.
ALTER TABLE agent_sessions ADD COLUMN program TEXT;
ALTER TABLE agent_sessions ADD COLUMN folder TEXT;
