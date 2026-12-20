-- SPDX-License-Identifier: AGPL-3.0-or-later

-- Confirmation items (0074): requests of an agent that wait for the
-- person's answer. They are Needs you entries of their own and never share
-- the one-row-per-agent table. Id lists are comma-joined id texts. No column
-- holds a secret value; the raw_new_* columns hold the values that an
-- accepted own change applies and are never sent out.
CREATE TABLE notification_confirmations (
    id TEXT PRIMARY KEY,
    asker_id TEXT NOT NULL,
    asker_name TEXT NOT NULL,
    action TEXT NOT NULL,
    target_kind TEXT NOT NULL,
    target_id TEXT NOT NULL,
    target_name TEXT NOT NULL,
    expected_agent_ids TEXT NOT NULL DEFAULT '',
    expected_temp_ids TEXT NOT NULL DEFAULT '',
    expected_team_ids TEXT NOT NULL DEFAULT '',
    expected_team_id TEXT,
    target_fingerprint TEXT,
    secret_name TEXT,
    current_command TEXT,
    new_command TEXT,
    current_folder TEXT,
    new_folder TEXT,
    raw_new_command TEXT,
    raw_new_folder TEXT,
    shown_command TEXT,
    shown_folder TEXT,
    command_mark TEXT,
    folder_mark TEXT,
    mark_detail TEXT,
    state TEXT NOT NULL,
    reason TEXT,
    created_at INTEGER NOT NULL,
    decided_at INTEGER
);

CREATE INDEX notification_confirmations_asker
    ON notification_confirmations (asker_id, state);

-- One open item per key; a replacing request makes the old one stale in the
-- same transaction before it inserts. An own change is keyed by the fields it
-- names too, so a new folder never replaces a waiting command.
CREATE UNIQUE INDEX notification_confirmations_open_key
    ON notification_confirmations
    (asker_id, action, target_kind, target_id, COALESCE(secret_name, ''),
     raw_new_command IS NOT NULL, raw_new_folder IS NOT NULL)
    WHERE state = 'open';
