# 0058 interfaces

The wire, the entry shape, the wait reason codes, the refusal codes, and the action record texts of the plan. Every text that the person reads is fixed here, so the server tests, the desktop tests, and the e2e tests check the same words.

## 1. Waiting entry (hierarchy module, in memory)

`WaitingDirective` gains these fields. 0063 keeps every one of them across a restart.

| Field | Type | Set at | Changed by |
|---|---|---|---|
| `entry_id` | `EntryId`, a UUID v4 value object in `HI/domain` | push | never |
| `version` | `u32`, 1 at push | push | each edit, +1 |
| `accepted_wall` | `Timestamp`, wall clock | push | never (an edit keeps it) |
| `sender_name` | `String`, the name at accept time | push | never |
| `typing_begun` | `bool`, false at push | `begin_steps` of a task directive | never back to false |

`accepted_at` stays the steady time that the 10-minute limit counts from. `Origin::Scheduled` gains `objective: bool`, true for the objective of a temp that a schedule run created (0034/FR-002).

`TargetQueue` gains `typing: Option<WaitingDirective>`: the entry that `take_head` took out for typing, kept until `finish` or `release`, so the list still shows it at place 1 as being typed.

The display sender is derived, not stored apart: `Sender::Agent` with `Origin::Objective { by }` shows `by` (the person, an agent, or a schedule); every other agent entry shows the agent; `Sender::Schedule` shows the schedule. `sender_name` holds the name of that display sender, or the empty string for the person.

## 2. Requests (person only)

All three are desktop requests. None is in the agent allowlist (`H/server/agent_call.rs` `ALLOWED_REQUESTS`), so an agent that asks gets the refusal of 0002/FR-009 and a refusal record (PB-3, SC-006).

### `directive.waiting.list`

Request: `{ "agent_id": "<id>" }`.

Answer:

```json
{
  "agent_id": "<id>",
  "status": "working",
  "entries": [
    {
      "entry_id": "<uuid>",
      "version": 1,
      "place": 1,
      "kind": "directive",
      "report_kind": null,
      "task_id": null,
      "task_name": null,
      "sender": { "kind": "agent", "id": "<id>", "name": "Lead" },
      "accepted_at": 1765584000000,
      "text": "<raw text>",
      "being_typed": false,
      "editable": true,
      "reason": { "code": "working_on_turn" }
    }
  ]
}
```

- `kind`: `directive`, `task_directive`, `report`, `temp_objective`, `end_notice`, `scheduled_directive`. A later change adds its own value; the desktop shows an unknown kind as its raw value and offers only withdraw for it.
- `sender.kind`: `agent`, `schedule`, or `person`. `id` is null for the person. `name` is the name at accept time.
- `accepted_at`: wall clock, Unix milliseconds. The desktop computes the age.
- `text`: the raw text. The desktop makes the visible form.
- `being_typed`: true when the entry is the `typing` entry or has `typing_begun` (a task directive between its steps). Such an entry has the reason `being_typed` and offers neither Withdraw nor Edit.
- `editable`: false for a report, an end notice, and an entry that is being typed.
- `reason.code` and its extra field: see section 3. `status` is the target's status word, used by `not_running`.

Refusal: the usual request error with `Unreadable` when the queue or the status cannot be read (US1 scenario 7).

### `directive.waiting.withdraw`

Request: `{ "agent_id": "<id>", "entry_id": "<uuid>", "version": 3 }`.

Answer: `{ "withdrawn": true, "list": <the list answer> }`, or `{ "withdrawn": false, "refusal": "<code>", "list": <the list answer> }` with a code of section 4.

### `directive.waiting.edit`

Request: `{ "agent_id": "<id>", "entry_id": "<uuid>", "version": 3, "text": "<new raw text>" }`.

Answer: `{ "edited": true, "version": 4, "list": <the list answer> }`, or `{ "edited": false, "refusal": "<code>", "rule": "<rule or null>", "list": <the list answer> }`.

### Event `directive.waiting.changed`

`{ "type": "directive.waiting.changed", "agent_id": "<id>" }`. Sent to every window when the list answer of that agent would differ from the last one sent (entries, versions, places, typing, or reason codes). A window that shows that agent's Details tab reads `directive.waiting.list` again.

## 3. Wait reason codes and texts

The server sends the code; the desktop owns the text. Head entry, first code that applies, in this order:

| Code | Text |
|---|---|
| `being_typed` | being typed (the `typing` entry, or a task directive with `typing_begun`) |
| `not_running` | the agent does not run: `<status>` |
| `working_on_turn` | the agent works on a turn |
| `person_typed` | a person typed in the last 30 seconds |
| `unsent_person_text` | unsent person text waits |
| `pending_office_text` | pending office text waits |
| `question_on_screen` | a question shows on the screen |
| `permission_ask_open` | a permission ask is open |
| `compaction_runs` | a compaction runs |
| `ready` | ready to be typed |

Every other entry: `behind` with `count` (place minus 1): "waits behind 1 entry", "waits behind `<n>` entries".

`question_on_screen` also covers a screen that cannot be read, as `screen_is_clear` treats it today. `not_running` applies to every status other than `working` and `waiting for input`; it drains the queue only for a status that is not running (`starting` waits). `working_on_turn` is the status `working`. The status words are the words the agent row shows today.

## 4. Refusal codes and texts

| Code | Text | When |
|---|---|---|
| `typing_begun` | The typing has begun. | The entry is the `typing` entry, or a task directive with `typing_begun`. |
| `left_queue` | The entry has left the queue. | No entry with this id waits in this target's queue. |
| `changed` | The entry changed after the list showed it. | The id waits with another version. |
| `not_editable` | This kind of entry can only be withdrawn. | Edit of a report or an end notice. |
| `invalid` | Not saved: `<rule>` | The new text breaks a directive text rule. |

`rule` texts: "the text is blank", "the text is longer than 8,192 characters", "the text has a control character". The paste guard of the desktop uses "the text has a line break" and never reaches the server.

The checks run in this order under the queue lock: `typing_begun`, `left_queue`, `changed`, then for an edit `not_editable` and `invalid`.

## 5. Action record entries

Two new `AgentAction` variants in `M/application`, mapped in `H/bridges/action_recorder.rs` to new audit kinds `entry_withdrawn` and `entry_edited` (the audit `action` column is free text, so no migration). Actor `Actor::User` for both.

| Variant | Detail text |
|---|---|
| `EntryWithdrawn { target }` | `withdrawn by the person: <kind label> "<text>"`, with `task <id>: ` in front for a task directive, and ` of schedule <name> (<short id>)` after the kind label for a scheduled directive or a schedule-made temp objective |
| `EntryEdited { target }` | `edited by the person: <kind label> from "<old text>" to "<new text>"`, with the same task and schedule parts; its detail bound is twice 8,192 characters plus the fixed words, so both texts stay whole |

The schedule's name and id go into the detail text because the desktop shows the actor label only for a schedule actor (`action-entry.ts` `actorText`).

Where each entry is written (FR-003, FR-004):

| Entry kind | Action records |
|---|---|
| directive, task directive | sender and target |
| temp objective of an agent | the creating agent and the temp |
| temp objective of the person | the temp |
| report | sender and parent (the target) |
| end notice | parent (the target) |
| temp objective of a schedule (`Origin::Objective { by: Actor::Schedule }`) | cannot occur: a schedule queues its temp objective as `Origin::Scheduled { objective: true }`; the kind match maps it to the row below |
| scheduled directive, temp objective of a schedule run | one entry in the target's record, with the schedule named in the detail text; for a withdrawal it is the run result entry of 0025/FR-012; when the schedule no longer exists, the same entry without a run result |

The schedule history (0025/FR-012) shows the run result `withdrawn` with the reason "withdrawn by the person". No schedule notification follows it (MODIFIED 0025/FR-011).

## 6. Desktop texts

| Place | Text |
|---|---|
| Loading | Loading waiting entries |
| Error | The waiting list could not be read |
| Error action | Retry |
| Empty | No directives or reports wait for this agent. |
| Heading | Waiting entries |
| Kind labels | directive, task directive `<task id>`, report (`<report kind>`), temp objective, end notice, scheduled directive |
| Person as sender | the person |
| Actions | Show whole text, Hide whole text, Withdraw, Edit, Save, Cancel |
| Withdraw confirmation | Withdraw place `<n>`, `<kind label>` from `<sender>`: "`<first 80 characters>`"? The office does not type it. |
| Extra line for a temp objective | The temp then has no job until its idle limit ends it. |
| Withdraw result (announced) | Withdrawn: place `<n>`, `<kind label>` from `<sender>`. |
| Edit result (announced) | Saved the new text of place `<n>`. |
| Refusal (announced) | Not done: `<refusal text>` |
| Line label for a screen reader | Place `<n>`, `<kind label>`, from `<sender>`, `<age>`, `<reason text>` |
| Edit field label | New text of place `<n>` |
| Edit field hint | One line, 1 to 8,192 characters |
