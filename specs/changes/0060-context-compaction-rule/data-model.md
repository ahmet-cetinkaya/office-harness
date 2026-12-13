# 0060 data model

The stored rule and runs of the new `compaction` module, the share level state machine, and the run lifecycle. Names of tables and columns follow the module prefix rule (each module owns the tables with its prefix).

## 1. Tables (migration `compaction` 0001, provisional)

The module runs its own migrations on the ledger `compaction_schema_version`, like every other module. The number is provisional only in name: a new module starts its own ledger at 0001, so no other change takes the number. Both tables live in `office.db`, which is already owner-only with secure delete.

### `compaction_rules`

| Column | Type | Rule |
|---|---|---|
| `agent_id` | TEXT PRIMARY KEY | The agent (no foreign key across modules; the host removes the row with the agent). |
| `share_level` | INTEGER NULL | `CHECK (share_level BETWEEN 50 AND 95)`; null means no share level. |
| `daily_minute` | INTEGER NULL | Minutes after local midnight, `CHECK (daily_minute BETWEEN 0 AND 1439)`; null means no daily time. |
| `share_blocked` | TEXT NULL | The 0054/FR-002 reason that the latest session of the agent showed for "no reading", or null. Written by readings (section 3), read by FR-001. |
| `updated_at` | INTEGER | Unix milliseconds of the last change. |

A row with both `share_level` and `daily_minute` null is the rule off (edge row "neither"). A row may exist for an agent whose rule is off, to keep `share_blocked`.

### `compaction_runs`

| Column | Type | Rule |
|---|---|---|
| `id` | INTEGER PRIMARY KEY | Run id. The queue entry carries it. |
| `agent_id` | TEXT NOT NULL | The agent. Index `(agent_id, id DESC)`. |
| `trigger` | TEXT NOT NULL | `share_level`, `daily_time`, or `compact_now`. |
| `actor` | TEXT NOT NULL | `office` for a rule run, `user` for Compact now. |
| `level` | INTEGER NULL | The share level of the rule when a share-level run was asked; the re-check compares with it. |
| `session_run` | TEXT NULL | The run id of the agent's session when the run was asked (D11); `share_after` and the session-end rules use it. |
| `share_before` | INTEGER NULL | The reading that made the level due (share level), or the latest reading of the current session when the run was asked for (other triggers), or null. |
| `asked_at` | INTEGER NOT NULL | Unix milliseconds. |
| `submitted_at` | INTEGER NULL | Set when 0012/FR-003 pressed Enter. |
| `session_reports` | INTEGER NULL | 1 or 0: whether the session sent compaction reports at the submit (FR-005). Null before the submit. |
| `result` | TEXT NULL | `done`, `sent`, `failed`, `unsubmitted`, `withdrawn`, or `skipped`; null while the run waits or runs. |
| `reason` | TEXT NULL | Required for every result other than `done` and `sent` (`CHECK`). |
| `share_after` | INTEGER NULL | The first reading of the same session after the end, when one arrives. |
| `ended_at` | INTEGER NULL | Unix milliseconds of the result. |

No text of the CLI, the person, or the session is stored: the reasons are the fixed texts of contracts section 4 with a hold reason or an agent name at most. Both tables' TEXT columns are classified in `agent_secrets_redaction.rs` as office-derived.

Retention: after a run ends, the ended runs of the agent beyond the newest 20 are deleted (the Details tab shows 20, FR-006). The action record keeps every run (SC-006), so nothing is lost for the audit. An open run is never deleted.

## 2. Share level state (in memory, per agent)

The state lives in memory in the compaction service, because each start of a session arms it (FR-002) and a server start ends every session (0001). It is `Off` when the rule has no share level, and `NotOffered` when FR-001 does not offer the share level; otherwise:

| State | Fields | Meaning |
|---|---|---|
| `Armed` | none | A reading at or above the level makes it due. |
| `Due` | `since` (when it became due), `reading` (the share that made it due), `may_ask` (bool), `held` (bool: a hold or pause covered it while due) | A run is to be asked for. |
| `Waits` | `last_result` (the run result or "compaction" for a report) | A compaction ended while due or waiting; the first reading below the level arms it. |

Transitions (FR-002), checked in this order for each input:

| Input | From | To |
|---|---|---|
| Rule saved with a share level, session started, task session of 0052 opened or reopened | any | `Armed` |
| Reading of the current session `>= level` | `Armed` | `Due { since: now, reading, may_ask: true, held: false }` |
| Reading `< level` | `Due`, `Waits` | `Armed` |
| Compaction ended report, or a run of any trigger ends `done`, `sent`, `failed`, or `skipped` with "already compacted" | `Due`, `Waits` | `Waits { last_result }` |
| A share-level run ends `withdrawn`, `unsubmitted`, or `skipped` for another reason | `Due` | `Due { may_ask: false }` (stays due) |
| The agent makes a prompted change to `waiting for input` after the last run of the level ended, and no office text is pending (PLAN D11a) | `Due` | `Due { may_ask: true }` |
| A hold or pause covers the agent | `Due` | `Due { held: true }` |
| No hold or pause covers the agent any more and `held` | `Due` | `Due { may_ask: true, held: false }` |

Asking (each round, PLAN D6): WHEN the state is `Due` with `may_ask`, no run of the agent is open, the agent's status is `waiting for input`, no office text is pending, and no office hold, agent hold, or pause covers it, the service asks for one share-level run and sets `may_ask` to false. A reading from another session than the current one is ignored.

## 3. Readings (from 0054)

| Reading | Effect |
|---|---|
| A share in percent with its session | The state machine above; also `share_after` of the last ended run whose `session_run` is that session, when it has none. |
| No reading with a 0054/FR-002 reason | `share_blocked` is set to the reason; the share level becomes `NotOffered` until a share arrives. |
| No reading with another reason (no reading yet, unknown form, record check) | No state change; the level asks for nothing while no share arrives (edge row "reading stops"). |
| A share after `share_blocked` | `share_blocked` is cleared, the state goes from `NotOffered` to `Armed`, and the same reading is then applied to `Armed`. |

## 4. Run lifecycle

| From | To | When |
|---|---|---|
| asked | `skipped` | FR-003 skip; FR-004 one already open or queue full; not running |
| asked | waiting | the queue took the entry |
| waiting | `skipped` "already compacted" | the re-check just before typing (FR-004) |
| waiting | `withdrawn` | 10 minutes; a hold for a rule run; target stopped; asleep; session ended; task session opened or reopened; the person withdrew it (0058); server stop |
| waiting | `unsubmitted` | typed, not submitted (0012/FR-003) |
| waiting | submitted | Enter pressed (0012/FR-003) |
| submitted | `done` | first compaction ended report, with `session_reports = 1` |
| submitted | `sent` | first change from `working` to `waiting for input`, with `session_reports = 0` |
| submitted | `failed` | turn failed report with `session_reports = 1`; session end; 10 minutes; server end |

At most one run per agent is open (asked, waiting, or submitted) at any time (FR-004). Each end writes the row and exactly one action record entry (contracts section 3), then sends `compaction.changed`. A run that was open when the background server ended is closed at the stop (normal stop) or at the next start (crash) as `withdrawn` (never submitted) or `failed` (submitted) with "background server ended" (FR-005), and it writes its one entry then.

## 5. Worked-since flag (daily time, FR-003)

Per agent, in memory: `worked` starts false at a server start and at the first session of an agent with no compaction since the server started (PLAN OD-15), keeps its value across later sessions, is true at each status change to `working`, and false again at a compaction ended report or at a run end `done` or `sent`. The run's own `working` comes before its end, so the end clears it. A daily-time run with `worked` false is `skipped` with "no work since the last compaction".
