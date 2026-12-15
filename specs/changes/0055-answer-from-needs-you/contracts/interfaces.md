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

Answer `ok`: `{ "result": "accepted", "place": <n>, "wait_reason": { "code": "<code>", ... }, "waits_for_wake": <bool> }`, with the reason object of 0058 contracts section 3.

Refusal: the wire error `Refused` (`wire::ErrorCode`) with the reason text as its message, exactly one of:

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
| `the office server is stopping` | The server is stopping, so the queue takes nothing (0063). |

The checks run in the order of this table; the first that fails gives the reason. The row for a stopping server applies when no earlier row does.

After every check passes, a store failure answers the wire error `Internal` with the fixed message `the office could not keep the answer`: the kept entry store refused the push (0063), or the item save failed after the push and the entry was taken back (PLAN D10). The store message goes only to the log and the storage alert (0063 OD-16). Nothing waits, the item stays as it was, the field keeps the text, and the refusal is recorded. When the entry could not be taken back (already taken for typing, or its row delete failed), the Send answers as accepted and the answer is typed (PLAN D10).

### Event `needs_you.changed` (server to desktop): fields added to each item

| Field | Type | Meaning |
|---|---|---|
| `event_id` | string | Id of the latest event. |
| `report.id` | string | Id of the report that the item holds (inside the existing `report` object). |
| `answer.offered` | bool | The item is answerable, the agent's current session is the answer session, and the state is not `typed_not_sent`. The desktop also requires an answerable status of the agent (FR-001) from its agent store. |
| `answer.state` | string | `none`, `waits`, `typed_not_sent`, or `not_delivered`. |
| `answer.reason` | string or null | The reason of `not_delivered`, or of `typed_not_sent`. |
| `answer.undelivered_text` | string or null | The undelivered text: the person's text as accepted or last edited (PLAN OD-6); null after a loss at a start. The desktop shows it in visible form. |
| `answer.place` | number or null | The answer's place in the queue while it waits. |
| `answer.wait_reason` | object or null | While it waits, the reason object of 0058 contracts section 3 (`{ "code": "<code>" }` with its extra field, `status` or `count`), never a text; the desktop maps it with 0058's texts. |
| `answer.waits_for_wake` | bool | True while the answer waits for the wake of FR-003; the item then shows "waits for the wake" (PLAN OD-8), and the waiting list keeps the reason of 0058/FR-002. |
| `answer.wake_result` | string or null | The latest wake result of 0018/FR-008 (`checking`, `continued`, `new_session`, `held`) of the wake that FR-003 started for this answer, as text on the item. |
| `answer.quoted` | object or null | `{ "kind", "at" }` of the quoted report of the last answer from the item. |

The host builds the `answer` object for both `needs_you.changed` and the `needs_you.list` answer, because the queue, the status, and the current session are outside the notification module. The server publishes `needs_you.changed` when the answer state, place, wait reason, or wake result of any item changes, when an agent's current session changes, and when the status of an agent with a waiting answer changes.

When an item's answer is submitted, the desktop reloads `notification.list`, because the server marks the agent's earlier notifications read (FR-005) and sends no read event (PB-2: no new notification event).

## 3. Waiting list row (0058/FR-001) for the kind `answer`

Wire row of `directive.waiting.list` (0058 contracts section 2):

| Field | Value for an answer |
|---|---|
| `kind` | `answer` |
| `report_kind` | The quoted report's kind, or null without a quoted report. |
| `quoted_at` | New field: the quoted report's accept time (Unix milliseconds), or null; null for every other kind. |
| `task_id`, `task_name` | null |
| `sender` | `{ "kind": "person", "id": null, "name": "" }` |
| `text` | The answer text as accepted or last edited, without the heading. |
| `editable` | true, unless the answer is being typed. |
| `reason` | 0058's reason object, as for every entry. |

Desktop: kind label `answer to the <kind> report of <time>` (time as `HH:MM`, with ` on YYYY-MM-DD` when not today, from `quoted_at`), or `answer` without a quoted report; sender `the person`. Withdraw and Edit are offered (0058/FR-003, 0058/FR-004). An edit keeps the quoted report, the answer session, the shown item state, the accept time, and the place, and writes 0058's `EntryEdited` record with the kind label `answer` in the agent's record. A withdrawal here writes no `EntryWithdrawn`: it is the answer result "withdrawn" of section 4 with the reason "withdrawn by the person", and the item shows "answer not delivered" (US3 scenario 3).

## 4. Action record entries (FR-007)

All with the person as actor, in the agent's action record, as one `AgentAction::Answer` mapped to the audit word `answer` (`ActionKind::Answer`); the desktop labels it and shows the detail. `<text>` is the answer text in visible form; the record net of 0026/FR-012 replaces secrets in it as in every record.

| Event | Text |
|---|---|
| Accepted | `answer accepted at place <n>, to the <kind> report of <time>: <text>`, or `answer accepted at place <n>: <text>` |
| Refused | `answer refused: <reason>` (also for a store failure: `answer refused: the office could not keep the answer`) |
| Submitted | `answer submitted` |
| Unsubmitted | `answer typed but not sent: <reason>` |
| Withdrawn | `answer withdrawn: <reason>: <text>` (a person's withdrawal in the waiting list has the reason `withdrawn by the person`) |
| Cut off | `answer cut off, it may have reached the agent: <text>` |
| Lost | `answer lost at the start` |

The wake of FR-003 keeps its own entry of 0018/FR-007 with the person as actor.

The detail bound of an answer record is six times 8,192 characters plus the fixed words, so a text whose every character shows as a six-character escape stays whole (PLAN D10).
