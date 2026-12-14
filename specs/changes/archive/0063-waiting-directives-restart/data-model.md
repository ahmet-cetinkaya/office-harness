# 0063 data model

One new table in the hierarchy module, on the hierarchy ledger (`hierarchy_schema_version`). It lives in `office.db`, which the office opens owner-only (`H/bootstrap/database.rs` `open_database` through `private_fs::open_private_file`), in WAL mode with `secure_delete = ON`. So FR-001's owner-only rule and the removal of a kept text need no new file and no new mode.

## Migration

`src/modules/hierarchy/infrastructure/src/persistence/migrations/0004_kept_entries.sql`, added at the end of `SCRIPTS`. The number is provisional: if another change adds a hierarchy migration first, the change that merges last renumbers its script. No test or hands-on run uses the owner's real office database.

```sql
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
```

No foreign key: a row must outlive a deleted target or sender until the start reads it and records why it left.

## Columns

| Column | Holds | Why a column and not in `body` |
|---|---|---|
| `entry_id` | The 0058 `EntryId` (UUID text). | Key of every write. |
| `target_id` | The target's agent id. | A lost row still names its target for the count of FR-003. |
| `seq` | Order inside the target's queue: one office-wide counter, `max(seq) + 1` at insert; a replaced report takes the `seq` of the report it replaces. | Accept order across restarts; the queue never moves an entry, so no renumbering. |
| `run_id` | The schedule run of `Origin::Scheduled`, or null. | A lost row still settles its run (FR-003), and the start keeps the run `waiting` (A6). |
| `delivery_id` | The 0052 delivery of a task directive, or null. | The 0052 start sweep skips the delivery of a kept task directive (plan D9). |
| `typing_begun` | 1 from the moment typing begins (the `typing` entry of 0058 D3, or `begin_steps` of a task directive) until the row is removed or a normal stop clears it for a task directive between its steps. | The cut-off test of FR-001 at the next start. |
| `counted_ms` | Milliseconds counted toward the 10-minute limit of 0012/FR-005, written at each checkpoint (plan D6). | Updated without rewriting the body. |
| `kept_since` | Unix milliseconds of the first server start since the target last ran, or null while the target runs. | The 24-hour bound of FR-002. |
| `body` | JSON, version 1, of every other field (below). | One place where later entry kinds add their attributes (0055) without a migration. |

## Body (JSON, `"v": 1`)

| Field | From `WaitingDirective` |
|---|---|
| `v` | Format version, `1`. A row with another version is unreadable (FR-003). |
| `version` | 0058 version. |
| `sender` | `{ "kind": "agent" \| "schedule", "id": "<id>" }`. |
| `sender_name` | 0058 name at accept time. |
| `text` | The text to type, after the replacement of 0026/FR-012 (the agent call frame replaces it before it reaches the queue), or the person's edit text as typed (A5). |
| `accepted_wall` | 0058 wall accept time, Unix milliseconds. |
| `from_temp` | 0020/FR-007 flag. |
| `origin` | `{ "kind": "directive" }`, `{ "kind": "report", "text": "...", "report_kind": "done" \| "question" \| "blocked" \| "info" }` (the report kind is required, FR-001), `{ "kind": "objective", "by": "<actor text>" }`, `{ "kind": "end_notice", "text": "..." }`, `{ "kind": "scheduled", "run_id": 7, "objective": false }`, `{ "kind": "task_directive", "task_id": "...", "name": "...", "delivery_id": "..." }`. The match is closed: a kind that a later change adds names its JSON form, or its start fails to compile. |

A row is unreadable when any of these holds: `body` is not JSON of version 1; a field is missing or has the wrong type; `entry_id`, `target_id`, or a sender id is not a valid id; the origin kind is unknown; the text breaks `validate_directive_text`; or `run_id` or `delivery_id` disagrees with the body. The cap of 20 is applied by the start step after the cut-off step (plan D9 step 7), because a row being typed sits outside the 20 (0058 D3). The reader never panics on a row. When the table cannot be read at all, the start records an unknown count and clears the table, and sends its one notification after the waiting runs settle (plan D9 steps 1, 4, and 9, OD-14). A readable row with `typing_begun = 0` whose run exists and is no longer `waiting`, or whose task delivery is no longer open, is counted lost at the start, not restored; a row whose run no longer exists is restored (plan D9 step 4).

## Redaction classification

`src/apps/office-harnessd/tests/agent_secrets_redaction.rs`: `hierarchy_kept_entries.body` is `frame` (every agent text in it is replaced at the agent call frame before it reaches the queue; the person's edit text is A5), `entry_id`, `target_id`, `delivery_id` are ids (`OTHER_TEXT_COLUMNS`).

## Lifecycle of a row

Every write runs under the queue lock before memory changes; a failed write leaves memory unchanged (plan D3, OD-13).

| Event | Write (under the queue lock) |
|---|---|
| `push`, `push_report` add | insert with `seq = max + 1`, `typing_begun = 0`, `counted_ms = 0`, `kept_since` null |
| `push_report` replace | one transaction: delete the old row, insert the new one with the old `seq` |
| `take_head` (typing begins) or `begin_steps` | `typing_begun = 1`; the take fails when the write fails |
| typed entry settled (`typed_settled` of 0058, last in `settle_typed`) | delete by entry id, also when `typing` holds a newer entry; a failed delete goes to the retry list (plan D3) |
| office withdrawal, expiry, drain, `take_head_untyped` | delete; a failed delete leaves the entry in the queue for the next round |
| person withdraw (0058) | delete; a failed delete refuses the withdraw with `not_kept` and leaves the entry |
| person edit (0058) | update `body` (text, version); a failed update refuses the edit with `not_kept` |
| target runs again (plan D5) | `kept_since = null` for its rows, and its counts start; only when the target has a paused entry or a `kept_since` |
| checkpoint every 30 s (plan D6) | `counted_ms` of each entry whose count runs; after a delete since the last tick, `PRAGMA wal_checkpoint(TRUNCATE)` |
| normal stop (plan D8) | exact `counted_ms` of every row; `typing_begun = 0` for a task directive between its steps |
| start (plan D9) | delete every row when the table cannot be read at all; otherwise `kept_since = start time` where null, and delete each cut-off, lost, and withdrawn row |
