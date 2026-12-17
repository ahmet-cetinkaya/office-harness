-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The persona of an agent and the briefing it was last given (0068 D6, D7).
-- NULL persona is no persona. A persona is not a definition field, so it has
-- no part in definition_version.
ALTER TABLE agent_agents ADD COLUMN persona TEXT;

-- One row per agent: the briefing that reached it last, and how. For the way
-- 'none' the text is empty and the reason says why no briefing was given.
CREATE TABLE agent_given_briefings (
    agent_id TEXT PRIMARY KEY REFERENCES agent_agents(id) ON DELETE CASCADE,
    text TEXT NOT NULL,
    given_at INTEGER NOT NULL,
    way TEXT NOT NULL CHECK (way IN ('start_instructions', 'first_prompt', 'typed', 'none')),
    source TEXT NOT NULL CHECK (source IN ('session_start', 'briefing_update')),
    reason TEXT,
    cut_parts TEXT
);
