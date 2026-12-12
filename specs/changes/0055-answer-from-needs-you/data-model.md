# 0055 data model

## Session key (agent module, in memory)

`SessionKey` is the id of the root row of the agent's current session in `agent_sessions`: the row itself when `continued_from` is null, else the root of the row it continues. Every continue (person pick, bulk resume, wake, 0052 task reopen) sets `continued_from` (`session_launcher.rs` `begin_session`), so a continue keeps the key, and a new session (new task, wake result `new session`, 0052 task session opened new) gives a new key. A CLI that reports its session id later (codex) keeps the key of its row. The host keeps a map from each agent to its `SessionKey`, filled at server start from the latest row of each agent and changed at each `begin_session`. An agent that is `starting` before its row exists has no key, and an agent with no key matches no answer session. Outside the agent module the key travels as a plain string (the row id), so the notification and hierarchy modules never depend on an agent-module type (`scripts/check-boundaries.sh`).

## Needs you item (notification module, SQLite)

Migration `0007_needs_you_answer.sql` in `src/modules/notification/infrastructure/src/persistence/migrations/` (number provisional, PLAN D13). All columns are nullable or have a default, so rows written before it read as "no answer".

| Column | Type | Meaning |
|---|---|---|
| `latest_id` | TEXT | UUID v4 of the latest event; a new one at each recorded event. Rows from before read as a fresh UUID given at load and saved. |
| `latest_session` | TEXT | Session key when the latest event happened; null when none was known. |
| `report_id` | TEXT | UUID v4 of the held report; a new one at each recorded report. |
| `report_session` | TEXT | Session key when the office accepted the held report. |
| `answer_entry` | TEXT | Entry id (0058) of the last answer from this item; null for none. |
| `answer_state` | TEXT NOT NULL DEFAULT 'none' | `none`, `waits`, `typed_not_sent`, `not_delivered`. |
| `answer_reason` | TEXT | Reason of `not_delivered` or `typed_not_sent`. |
| `answer_text` | TEXT | Undelivered text, visible form after secret replacement; null for a loss at a start. |
| `answer_accepted_at` | INTEGER | Wall-clock accept time of the last answer, used only for the mark-read cut of FR-005. |
| `answer_report_id` | TEXT | `report_id` of the shown item state of the last answer; after a submit, the item stays exactly when its `report_id` differs (FR-005). |
| `answer_quoted_kind` | TEXT | Kind of the quoted report, or null. |
| `answer_quoted_at` | INTEGER | Accept time of the quoted report, or null. |

Answer session of an item: `report_session` when the item holds a report, else `latest_session` (FR-001).

The item's outcome updates apply only when the item's `answer_entry` equals the entry id of the outcome, so a result of an answer from a dismissed item never changes a later item of the same agent.

## Answer entry (hierarchy module, queue)

A new entry kind in the queue of 0012 (`directive_queue.rs`), with sender "the person" in the form that 0058 gives a person-sent entry.

| Attribute | Meaning |
|---|---|
| entry id, version, accept time, place | As every entry (0058). |
| `text` | The answer text as accepted (after edit: the new text). |
| `quoted` | `{ report_id, kind, at, quote }` or none. |
| `session` | The answer session, as the plain string of the session key. |
| `item_state` | `{ report_id, event_id }` that Send carried. |
| `awaiting_wake` | True from accept until the wake of FR-003 ends (PLAN D7). In memory only: 0063 does not keep it, so a kept answer never blocks its queue after a restart (PLAN D8). |

Rules: at most one answer per target; the answer counts toward neither `QUEUE_LIMIT` (20) nor `REPORT_SHARE` (10). 0063 keeps all attributes above except `awaiting_wake` with the entry (0063/FR-001 "each attribute that a later change adds").
