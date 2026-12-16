# 0055 data model

## Session key (agent module, in memory)

`SessionKey` is the id of the root row of the agent's current session in `agent_sessions`: the row itself when `continued_from` is null, else the root of the row it continues. Every continue (person pick, bulk resume, wake, 0052 task reopen) sets `continued_from` (`session_launcher.rs` `begin_session`), so a continue keeps the key, and a new session (new task, wake result `new session`, 0052 task session opened new) gives a new key. A CLI that reports its session id later (codex) keeps the key of its row. The host keeps a map from each agent to its `SessionKey`, filled at server start from the latest row of each agent (before 0063's start step runs) and changed right after each session row is stored. The office writes `starting` before the row: a start of a new session clears the agent's key at that write, so the agent has no key until its new row is stored; a continue keeps the key (PLAN D2). An agent with no key matches no answer session. Outside the agent module the key travels as a plain string (the row id), so the notification and hierarchy modules never depend on an agent-module type (`scripts/check-boundaries.sh`).

## Needs you item (notification module, SQLite)

Migration `0007_needs_you_answer.sql` in `src/modules/notification/infrastructure/src/persistence/migrations/` (number provisional, PLAN D13). All columns are nullable or have a default, so rows written before it read as "no answer".

| Column | Type | Meaning |
|---|---|---|
| `latest_id` | TEXT | UUID v4 of the latest event; a new one at each recorded event. The migration fills it for rows from before with a UUID v4 text built in its SQL, so no read writes it (PLAN D13). |
| `latest_session` | TEXT | Session key when the latest event happened; null when none was known. |
| `report_id` | TEXT | UUID v4 of the held report; a new one at each recorded report. |
| `report_session` | TEXT | Session key when the office accepted the held report. |
| `answer_entry` | TEXT | Entry id (0058) of the last answer from this item; null for none. |
| `answer_state` | TEXT NOT NULL DEFAULT 'none' | `none`, `waits`, `typed_not_sent`, `not_delivered`. |
| `answer_reason` | TEXT | Reason of `not_delivered` or `typed_not_sent`. |
| `answer_text` | TEXT | Undelivered text: the person's answer text as accepted or last edited, with no secret replacement (PLAN OD-6); null for a loss at a start. |
| `answer_report_id` | TEXT | `report_id` of the shown item state of the last answer; after a submit, the item stays exactly when its `report_id` differs (FR-005). |
| `answer_quoted_kind` | TEXT | Kind of the quoted report, or null. |
| `answer_quoted_at` | INTEGER | Accept time of the quoted report, or null. |

Answer session of an item: `report_session` when the item holds a report, else `latest_session` (FR-001).

The item's outcome updates apply only when the item's `answer_entry` equals the entry id of the outcome, so a result of an answer from a dismissed item never changes a later item of the same agent.

Redaction classification (`src/apps/office-harnessd/tests/agent_secrets_redaction.rs`): `latest_id`, `latest_session`, `report_id`, `report_session`, `answer_entry`, `answer_state`, and `answer_report_id` are ids and fixed words (`OTHER_TEXT_COLUMNS`); `answer_quoted_kind` is `derived` (`AGENT_TEXT_COLUMNS`), as `report_kind` is; `answer_text` is text the person typed (`OTHER_TEXT_COLUMNS`); `answer_reason` is `derived` (`AGENT_TEXT_COLUMNS`), since a hold or wake reason in it is built from replaced names. The INTEGER columns are not text.

## Answer entry (hierarchy module, queue)

A new entry kind in the queue of 0012 (`directive_queue.rs`), `Origin::Answer`, sent by a new `Sender::Person` (PLAN D5, OD-12): 0058 has only `Sender { Agent, Schedule }`.

| Attribute | Meaning |
|---|---|
| entry id, version, accept time, place | As every entry (0058). |
| `text` | The answer text as accepted (after edit: the new text). |
| `quoted` | `{ report_id, kind, at, quote }` or none. |
| `session` | The answer session, as the plain string of the session key. |
| `item_state` | `{ report_id, event_id }` that Send carried. |
| `awaiting_wake` | True from accept until the wake of FR-003 ends (PLAN D7). In memory only: 0063 does not keep it, so a kept answer never blocks its queue after a restart (PLAN D8). |

Rules: at most one answer per target; the answer counts toward neither `QUEUE_LIMIT` (20) nor `REPORT_SHARE` (10), and 0063's start cap of 20 per target counts no answer row (PLAN D8). 0063 keeps all attributes above except `awaiting_wake` with the entry (0063/FR-001 "each attribute that a later change adds").

## Kept form (0063 body, JSON version 1)

0063's body gets two additive forms; its closed matches fail to compile until both exist (PLAN D5, T4).

| Field | Form |
|---|---|
| `sender` | `{ "kind": "person" }`, no `id`. A person sender on any origin other than `answer` makes the row unreadable (0063/FR-003). |
| `origin` | `{ "kind": "answer", "quoted": null or { "report_id": "<uuid>", "kind": "question" or "blocked" or "done" or "info", "at": <Unix ms>, "quote": "<text>" }, "session": "<key>", "item_state": { "report_id": "<uuid>" or null, "event_id": "<uuid>" } }` |

`text`, `version`, `sender_name` (empty), `accepted_wall`, and `from_temp` (always false for an answer) use 0063's common fields. The mark-read cut of FR-005 uses `accepted_wall` (PLAN D9), so the item stores no accept time of its own. A missing or wrongly typed answer field makes the row unreadable, as every 0063 rule does. The answer `text` in the kept body is text the person typed, kept as typed with no replacement, as 0063's data-model says for a person's edit text (A5); the body stays classified `frame` there, and this plan adds no column.
