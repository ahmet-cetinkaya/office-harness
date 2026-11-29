-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The project and the assignee of a card, who changed it last, and its
-- revision. The ids belong to other modules, so there is no foreign key: the
-- host clears a link when its agent or project goes away.
ALTER TABLE board_cards ADD COLUMN project_id TEXT;
ALTER TABLE board_cards ADD COLUMN assignee_id TEXT;
-- A card made before this script shows the person.
ALTER TABLE board_cards ADD COLUMN changed_by TEXT NOT NULL DEFAULT 'person'
    CHECK (changed_by IN ('person', 'agent', 'office'));
-- The agent's name at the change; set only when changed_by is 'agent'.
ALTER TABLE board_cards ADD COLUMN changed_by_name TEXT;
-- Rises by 1 with every kept change of the card, the clear of a gone link
-- included, so a window can tell which of two states of a card is newer.
-- Unlike version it is not a conflict token.
ALTER TABLE board_cards ADD COLUMN revision INTEGER NOT NULL DEFAULT 1;
UPDATE board_cards SET revision = version;
