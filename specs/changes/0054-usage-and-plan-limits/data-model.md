# Data model: Usage per agent (0054)

New module `usage` with its own migration ledger `usage_schema_version` and the table prefix `usage_`. Migration `0001_usage.sql` is the first script of that ledger. The number is provisional: if another change creates a `usage` ledger first, the change that merges last renumbers its script. No run uses the owner's real office database.

All times are Unix milliseconds (UTC). A local clock hour is stored as the UTC instant of its start, computed with the system time zone (`jiff`) at the time of the call (D9).

## Tables

### `usage_plans`

| Column | Type | Notes |
|---|---|---|
| `id` | INTEGER PRIMARY KEY | |
| `cli` | TEXT NOT NULL | `claude`. |
| `folder` | TEXT NOT NULL | The canonical configuration folder resolved at the session start, so one folder reached by two paths is one plan. |
| | UNIQUE (`cli`, `folder`) | Made at the first reading of a session that uses it (Key entities, Plan). |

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
| `no_source_reason` | TEXT NULL | Reason code (contracts section 5) when the session never had a source (FR-001 last clause). |
| `had_reading` | INTEGER NOT NULL DEFAULT 0 | 1 after the first good read; a session with a source and 0 here counts as without a reading (FR-005). |
| | INDEX (`agent_id`, `started_at`) | |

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

### `usage_deleted_agents`

| Column | Type | Notes |
|---|---|---|
| `agent_id` | TEXT PRIMARY KEY | |
| `last_name` | TEXT NOT NULL | Copied at delete time (FR-005). |
| `deleted_at` | INTEGER NOT NULL | |

Live agents show their current name from the agent store; a deleted agent shows `last_name` with the mark "deleted".

## Retention (FR-005)

A job deletes `usage_hours` rows with `hour_start + 1 h <= now - 30 days`, `usage_sessions` rows whose `ended_at` (or `last_at`) is older than 30 days, then `usage_deleted_agents` rows with no row left in either table, then plans that no row of any table references (a later table, such as the plan readings of 0065, references plans with `ON DELETE RESTRICT`, and the delete skips a plan that a restrict refuses). It runs at server start and every 10 minutes, so an hour leaves within 1 hour after it ages out.

## Redaction test classes

`office-harnessd/tests/agent_secrets_redaction.rs` gets: `usage_deleted_agents.last_name` in `AGENT_TEXT_COLUMNS` with mechanism `frame` (it is a copy of `agent_agents.name`); `usage_plans.cli`, `usage_plans.folder`, `usage_sessions.session_id`, `usage_sessions.agent_id`, `usage_sessions.no_source_reason`, `usage_hours.agent_id`, `usage_deleted_agents.agent_id` in `OTHER_TEXT_COLUMNS` (ids, fixed codes, paths).

## In memory only (MODIFIED 0024/FR-009)

Per running session, held by the usage service and dropped after the final read at the end (A2):

- the configuration folder, the conversation-record location, and the start time;
- the CLI session ids that the session's main reports carried, each with its record's project folder name, file identity (device and inode, or volume serial and file index), and read position;
- per counted call: the CLI's call id, its local hour, its counted tokens and cache reads (so a later entry of the same id updates by delta);
- per agent, across its sessions until a server restart, the counted calls of the last 2 hours with their times, for the reading interface (contracts section 3);
- the context share with its time, and the reason when there is no reading.

Nothing of a record line other than the token counts, the call id, and the time is kept. The person's status line value lives only in the office settings file of the running session (deleted at the end, 0024/FR-010).
