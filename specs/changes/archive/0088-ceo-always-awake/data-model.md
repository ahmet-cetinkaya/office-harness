# Data model: the CEO stays awake (0088)

The agent store gets one new column and one new table, in the agent migration `0018_agent_keep_awake.sql`, listed after `0017_agent_approved_settings.sql` in `SCRIPTS`. No other module stores anything new. The startup report is not stored (D7 of the plan).

## Keep-awake switch (FR-001)

| Column of `agent_agents` | Type | Rule |
|---|---|---|
| `keep_awake` | `INTEGER NOT NULL DEFAULT 1 CHECK (keep_awake IN (0, 1))` | 1 is on. Every row gets 1 on upgrade and on create. |

The agent store has no role column; the role lives in the hierarchy module. The switch therefore has an effect only while the agent is a CEO of the hierarchy tree: a member or a team lead with `keep_awake = 1` is not kept awake, and the window does not show the switch for it. An agent that becomes a CEO later is kept awake from then on, which is the default that FR-001 asks for a CEO that the person creates. The column is not a definition field: no status locks it and it does not change `definition_version`.

## Keep-awake state (FR-003, FR-004, FR-005)

Table `agent_keep_awake`, one row per kept-awake CEO that the office started at least once. A missing row means no short run and no start yet.

| Column | Type | Rule |
|---|---|---|
| `agent_id` | `TEXT PRIMARY KEY REFERENCES agent_agents(id) ON DELETE CASCADE` | The CEO. |
| `short_runs` | `INTEGER NOT NULL DEFAULT 0 CHECK (short_runs BETWEEN 0 AND 3)` | The count of short runs in a row. |
| `last_start_at` | `INTEGER` | The time of the last keep-awake start, in Unix milliseconds. NULL when none. |
| `gave_up` | `INTEGER NOT NULL DEFAULT 0 CHECK (gave_up IN (0, 1))` | 1 after the third short run, until the person releases the hold or starts, continues, or wakes the CEO. |

What is not stored, and why:

- "Stopped by you" comes from the status `stopped`. Only the person stops a CEO: a CEO has no ancestor agent, and the office's own ends give `asleep`, `interrupted`, `failed`, or an archived agent, never `stopped`.
- The time of the next start and the state text are derived on each tick from the row, the status, the holds, and the session end time. They are sent to the window and not stored.

## Backup

`keep_awake` is not carried by the office backup, so backup format v1 and its golden list `carried-v1.txt` stay unchanged; `coverage.rs` lists the column as not carried, with that reason. A restored CEO gets the default, on (A1). An imported CEO is not `interrupted` or `asleep`, so the start of FR-002 starts nothing at import. `agent_keep_awake` is runtime state and is not carried either; an import starts with no short runs.
