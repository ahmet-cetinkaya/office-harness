# 0055 interfaces

The exact texts, wire fields, and records of the answer from Needs you. The plan (PLAN.md) names the tasks that build and test each part.

## 1. Answer heading

The office types one line: the answer heading, one space, and the answer text.

- With a quoted report: `[answer from the person to your <kind> report of <time>: "<quote>"] <text>`
- Without a quoted report: `[answer from the person] <text>`

Fields:

| Field | Value |
|---|---|
| `<kind>` | The quoted report's kind: `question`, `blocked`, `done`, or `info`. |
| `<time>` | The clock time at which the office accepted the quoted report, in the server's local time, as `HH:MM`. When that day is not the day of typing, `HH:MM on YYYY-MM-DD`. |
| `<quote>` | The first 200 characters (Unicode scalar values) of the report text as the item stores it (already in visible form, 0015/FR-003), then `…` (U+2026) when the stored text is longer. After the cut, each `\`, `"`, and `]` is replaced by the six characters `\u005C`, `\u0022`, and `\u005D`, so the quote never holds the closing text `"]` and an escape in the report cannot imitate a replaced character. |
| `<text>` | The answer text after the text rule of FR-002, with each bidirectional format character in the `\uXXXX` form of `visible_text` (0015/FR-003). The text holds no control character, so nothing else changes. |

The first character is `[`, which no supported CLI reads as a command prefix (`/`, `!`, `#`, `@`). The fixed closing text of the heading is `"]` with a quote and `]` alone without one. The length limit (8,192) counts the answer text before the bidirectional form (A4); the heading does not count.

Examples:

- `[answer from the person to your question report of 14:05: "Use option A or B?"] use option B`
- `[answer from the person to your blocked report of 09:12 on 2026-12-12: "The build needs \u0022make\u0022 2…"] restart the build`
- `[answer from the person] continue`

## 2. Wire

### Request `needs_you.answer` (desktop to server)

| Field | Type | Meaning |
|---|---|---|
| `agent_id` | string | The item's agent. |
| `text` | string | The answer text as typed. |
| `report_id` | string or null | The id of the report that the field showed (shown item state). |
| `event_id` | string | The id of the latest event that the field showed (shown item state). |

Answer `ok`: `{ "result": "accepted", "place": <n>, "wait_reason": "<text>" }`.

Refusal: error code `answer_refused` with `reason`, one of:

| Reason | When |
|---|---|
| `the answer is blank` | Blank or only spaces. |
| `the answer has more than 8,192 characters` | Over the limit. |
| `the answer holds a line break or another control character` | C0, DEL, or C1. |
| `the item is gone` | No item for the agent, also for a deleted agent. |
| `the agent is <status>` | Status `interrupted`, `stopped`, `exited`, or `failed`. |
| `the item is no longer answerable` | The latest event is not answerable. |
| `the item changed` | `report_id` or `event_id` differs from the item. |
| `the agent shows another session` | The current session is not the answer session, or none is known. |
| `an answer waits for this agent; edit or withdraw it in the waiting list` | An answer to the agent waits. |
| `an answer was typed but not sent; open the terminal` | The item shows "answer typed but not sent". |

The checks run in the order of this table; the first that fails gives the reason.

### Event `needs_you.changed` (server to desktop): fields added to each item

| Field | Type | Meaning |
|---|---|---|
| `event_id` | string | Id of the latest event. |
| `report.id` | string | Id of the report that the item holds (inside the existing `report` object). |
| `answer.offered` | bool | The item is answerable, the agent's current session is the answer session, and the state is not `typed_not_sent`. The desktop also requires an answerable status of the agent (FR-001) from its agent store. |
| `answer.state` | string | `none`, `waits`, `typed_not_sent`, or `not_delivered`. |
| `answer.reason` | string or null | The reason of `not_delivered`. |
| `answer.undelivered_text` | string or null | The undelivered text (visible form, after the secret replacement of 0026/FR-012); null after a loss at a start. |
| `answer.place` | number or null | The answer's place in the queue while it waits. |
| `answer.wait_reason` | string or null | The wait reason of 0058/FR-002 while it waits, or, on the item only, "waits for the wake" while the answer waits for the wake of FR-003 (the waiting list keeps the reason of 0058/FR-002). |
| `answer.wake_result` | string or null | The latest wake result of 0018/FR-008 (`checking`, `continued`, `new_session`, `held`) of the wake that FR-003 started for this answer, as text on the item. |
| `answer.quoted` | object or null | `{ "kind", "at" }` of the quoted report of the last answer from the item. |

The host builds the `answer` object for both `needs_you.changed` and the `needs_you.list` answer, because the queue, the status, and the current session are outside the notification module. The server publishes `needs_you.changed` when the answer state, place, wait reason, or wake result of any item changes, when an agent's current session changes, and when the status of an agent with a waiting answer changes.

When an item's answer is submitted, the desktop reloads `notification.list`, because the server marks the agent's earlier notifications read (FR-005) and sends no read event (PB-2: no new notification event).

## 3. Waiting list row (0058/FR-001) for the kind `answer`

Kind text `answer to the <kind> report of <time>`, or `answer` without a quoted report; sender `the person`. Withdraw and edit are offered (0058/FR-003, 0058/FR-004). An edit keeps the quoted report, the answer session, the shown item state, the accept time, and the place.

## 4. Action record entries (FR-007)

All with the person as actor, in the agent's action record. `<text>` is the answer text in visible form after the secret replacement.

| Event | Text |
|---|---|
| Accepted | `answer accepted at place <n>, to the <kind> report of <time>: <text>`, or `answer accepted at place <n>: <text>` |
| Refused | `answer refused: <reason>` |
| Submitted | `answer submitted` |
| Unsubmitted | `answer typed but not sent: <reason>` |
| Withdrawn | `answer withdrawn: <reason>: <text>` |
| Cut off | `answer cut off, it may have reached the agent: <text>` |
| Lost | `answer lost at the start` |

The wake of FR-003 keeps its own entry of 0018/FR-007 with the person as actor.
