-- SPDX-License-Identifier: AGPL-3.0-or-later

-- The search by meaning (0120). One row; a new office has it off.
CREATE TABLE memory_meaning (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    is_enabled INTEGER NOT NULL CHECK (is_enabled IN (0, 1)),
    -- Moved by each change that makes the vectors useless.
    generation INTEGER NOT NULL,
    is_prepared INTEGER NOT NULL CHECK (is_prepared IN (0, 1)),
    -- The model that the person picked; NULL before the first switch on.
    address TEXT,
    program TEXT,
    model TEXT,
    digest TEXT,
    reach TEXT,
    CHECK ((address IS NULL) = (program IS NULL)
        AND (address IS NULL) = (model IS NULL)
        AND (address IS NULL) = (reach IS NULL)),
    CHECK (is_enabled = 0 OR address IS NOT NULL)
);
INSERT INTO memory_meaning (id, is_enabled, generation, is_prepared) VALUES (1, 0, 0, 0);

-- What the model gave for the current text of an active entry.
CREATE TABLE memory_vectors (
    entry_id TEXT PRIMARY KEY REFERENCES memory_entries(id) ON DELETE CASCADE,
    -- The hash of the text that was sent.
    mark BLOB NOT NULL,
    -- Little-endian 32-bit numbers; NULL when the model gave none.
    vector BLOB
);

-- The vector goes in the step that changes the words or the state.
CREATE TRIGGER memory_vector_outdated
AFTER UPDATE OF title, text, state ON memory_entries
WHEN NEW.title <> OLD.title OR NEW.text <> OLD.text OR NEW.state <> OLD.state
BEGIN
    DELETE FROM memory_vectors WHERE entry_id = NEW.id;
END;
