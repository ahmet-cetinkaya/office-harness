-- SPDX-License-Identifier: AGPL-3.0-or-later

-- One row per card of the board.
CREATE TABLE board_cards (
    id          TEXT PRIMARY KEY,
    title       TEXT NOT NULL,
    note        TEXT NOT NULL,
    status      TEXT NOT NULL
        CHECK (status IN ('todo', 'doing', 'blocked', 'done')),
    -- Orders the cards of the board; the place of a card is its rank by seq
    -- among the cards with its status.
    seq         INTEGER NOT NULL UNIQUE,
    -- Starts at 1 and rises by 1 with each kept change to the card.
    version     INTEGER NOT NULL,
    -- Made by the window when its form opened; one key keeps one card.
    request_key TEXT UNIQUE
);
