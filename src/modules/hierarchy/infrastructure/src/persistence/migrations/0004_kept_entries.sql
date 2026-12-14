-- SPDX-License-Identifier: AGPL-3.0-or-later

-- A waiting entry of a target's queue, kept across an end of the server
-- (0063/FR-001). One row per entry; the row leaves with the entry.
CREATE TABLE hierarchy_kept_entries (
    entry_id      TEXT    PRIMARY KEY,
    target_id     TEXT    NOT NULL,
    seq           INTEGER NOT NULL,
    run_id        INTEGER,
    delivery_id   TEXT,
    typing_begun  INTEGER NOT NULL DEFAULT 0,
    counted_ms    INTEGER NOT NULL DEFAULT 0,
    kept_since    INTEGER,
    body          TEXT    NOT NULL
);

CREATE INDEX hierarchy_kept_entries_order ON hierarchy_kept_entries (target_id, seq);
