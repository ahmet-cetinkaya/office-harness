# Data model: Usage per agent (0054)

New module `usage` with its own migration ledger `usage_schema_version` and the table prefix `usage_`. Migration `0001_usage.sql` is the first script of that ledger. The number is provisional: if another change creates a `usage` ledger first, the change that merges last renumbers its script. No run uses the owner's real office database.

All times are Unix milliseconds (UTC). A local clock hour is stored as the UTC instant of its start, computed from the call's own time with the system time zone (`jiff`) as it is when the office reads the call (D9).

## Tables

### `usage_plans`

| Column | Type | Notes |
|---|---|---|
| `id` | INTEGER PRIMARY KEY | |
| `cli` | TEXT NOT NULL | `claude`. |
| `folder` | TEXT NOT NULL | The canonical configuration folder resolved at the session start, so one folder reached by two paths is one plan; a folder that does not exist yet is canonicalized through its deepest existing parent; on Windows without the `\\?\` prefix (D5). |
| | UNIQUE (`cli`, `folder`) | Made at the start of the first `claude` session that uses it, with or without a source (OD-19; a Deviation from Key entities "made at the first reading", recorded by T10). |

### `usage_sessions`

One row per office session of any CLI, so the usage list knows which agents ran in a period and why a session had no reading.

| Column | Type | Notes |
|---|---|---|
| `session_id` | TEXT PRIMARY KEY | Office session id. |
| `agent_id` | TEXT NOT NULL | No foreign key: the row outlives the agent. |
| `plan_id` | INTEGER NULL REFERENCES `usage_plans`(`id`) ON DELETE RESTRICT | Set for every `claude` session (canonical configuration folder), with or without a source; null for other CLIs. |
| `started_at` | INTEGER NOT NULL | |
| `last_at` | INTEGER NOT NULL | Updated at each applied read and at the end. |
| `ended_at` | INTEGER NULL | Set at the end; at server start, open rows get `ended_at = last_at` (D11). |
| `reason_code` | TEXT NULL | Reason code (contracts section 5) of a session without a reading: set at the start when the session has no source (FR-001 last clause), or at the end of a session with a source and `had_reading = 0` (the reason of its last state, D10a). Null for a session with a reading. |
| `reason_detail` | TEXT NULL | The fixed office text that goes with the code, such as the 0024 note of `no_settings_file`; never content of a CLI file. |
| `had_reading` | INTEGER NOT NULL DEFAULT 0 | 1 after the first good read; a session with a source and 0 here counts as without a reading (FR-005). |
| | INDEX (`agent_id`, `started_at`) | |
| | INDEX (`plan_id`) | Retention of plans. |

### `usage_agent_plans`

The plan of the last `claude` session of each existing agent, for `agent_plans` of the reading interface (0065 lists the plans of existing agents).

| Column | Type | Notes |
|---|---|---|
| `agent_id` | TEXT PRIMARY KEY | No foreign key (other module). |
| `plan_id` | INTEGER NOT NULL REFERENCES `usage_plans`(`id`) ON DELETE RESTRICT | Upserted at each `claude` session start, in the one transaction that also writes the plan row (if new) and the session row. |
| `at` | INTEGER NOT NULL | Start of that session. |
| | INDEX (`plan_id`) | Retention of plans. |

Retention never deletes a row here; the agent delete removes the agent's row in the transaction that writes `usage_deleted_agents`, on the usage worker after any start of that agent queued before it (D10, D11).

### `usage_hours`

| Column | Type | Notes |
|---|---|---|
| `agent_id` | TEXT NOT NULL | |
| `plan_id` | INTEGER NOT NULL REFERENCES `usage_plans`(`id`) ON DELETE RESTRICT | |
| `hour_start` | INTEGER NOT NULL | Start of the local clock hour. |
| `counted` | INTEGER NOT NULL | Input plus output plus cache write tokens. |
| `cache_read` | INTEGER NOT NULL | |
| | PRIMARY KEY (`agent_id`, `plan_id`, `hour_start`) | Upsert by delta (D8). |
| | INDEX (`hour_start`) | Retention and period sums. |
| | INDEX (`plan_id`) | Retention of plans. |

### `usage_deleted_agents`

| Column | Type | Notes |
|---|---|---|
| `agent_id` | TEXT PRIMARY KEY | |
| `last_name` | TEXT NOT NULL | Copied at delete time (FR-005). |
| `deleted_at` | INTEGER NOT NULL | |

Live agents show their current name from the agent store; a deleted agent shows `last_name` with the mark "deleted".

## Retention (FR-005)

A job runs on the usage worker (D10, D11) at server start and every 10 minutes, so an hour leaves within 1 hour after it ages out, and it never runs between the writes of one session start. `office.db` runs with `foreign_keys = ON`, where one restricted row fails a whole `DELETE` statement, so the job works in three steps:

1. One transaction, committed on its own: delete `usage_hours` rows with `hour_start + 1 h <= now - 30 days` and ended `usage_sessions` rows whose `ended_at` is older than 30 days (open rows stay).
2. Delete `usage_deleted_agents` rows with no row left in `usage_hours` or `usage_sessions`.
3. Select the plans that `usage_hours`, `usage_sessions`, and `usage_agent_plans` do not reference (`NOT EXISTS` for each), then delete them one row at a time, each in its own statement. A delete that a foreign key refuses (a later table, such as the plan readings of 0065, still references the plan with `ON DELETE RESTRICT`) leaves that plan and goes on with the next. So steps 1 and 2 never depend on a later table, and each existing agent keeps its latest plan.

## Redaction test classes

`office-harnessd/tests/agent_secrets_redaction.rs` gets: `usage_deleted_agents.last_name` in `AGENT_TEXT_COLUMNS` with mechanism `frame` (it is a copy of `agent_agents.name`); `usage_plans.cli`, `usage_plans.folder`, `usage_sessions.session_id`, `usage_sessions.agent_id`, `usage_sessions.reason_code`, `usage_sessions.reason_detail`, `usage_agent_plans.agent_id`, `usage_hours.agent_id`, `usage_deleted_agents.agent_id` in `OTHER_TEXT_COLUMNS` (ids, fixed codes, fixed office texts, paths).

## In memory only (MODIFIED 0024/FR-009)

Per running session, held by the usage service and dropped after the final read at the end (A2):

- the configuration folder, the conversation-record location with its pinned identity, the start time, and, once the session ends, its end time (D10);
- the CLI session ids that the session's main reports carried, at most 32 (OD-17), each with its record's project folder name, file identity (device and inode, or volume serial and file index), and read position;
- per counted call: the CLI's call id, its local hour, its counted tokens and cache reads (so a later entry of the same id updates by delta);
- per agent, across its sessions until a server restart, the counted calls of the last 2 hours with their times, for the reading interface (contracts section 3);
- the context share with its time, and the reason when there is no reading.

Nothing of a record line other than the token counts, the call id, and the time is kept. The person's status line value lives only in the office settings file of the running session (deleted at the end, 0024/FR-010).
