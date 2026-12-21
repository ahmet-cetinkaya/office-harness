-- SPDX-License-Identifier: AGPL-3.0-or-later

-- When a card was made and when a kept change last touched it, in
-- milliseconds since the epoch. A card made before this script has neither,
-- so both stay null for it.
ALTER TABLE board_cards ADD COLUMN created_at INTEGER;
ALTER TABLE board_cards ADD COLUMN changed_at INTEGER;
