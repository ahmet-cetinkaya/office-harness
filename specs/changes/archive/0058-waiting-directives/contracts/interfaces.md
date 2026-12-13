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
| `typing_begun` | `bool`, false at push | `take_head` (the entry moves to `typing`) or `begin_steps` of a task directive | never back to false (a stored value only: the entry leaves the queue after it) |

`accepted_at` stays the steady time that the 10-minute limit counts from. `Origin::Report` gains `kind: ReportKind`, from a new `kind` field of `ParentReport`. `Origin::Scheduled` gains `objective: bool`, true for the objective of a temp that a schedule run created (0034/FR-002).

`TargetQueue` gains `typing: Option<WaitingDirective>`: the entry that `take_head` took out for typing, kept until `release` or `typed_settled(target, entry_id)`, so the list still shows it at place 1 as being typed. `finish` ends only the claim; `typed_settled` runs last in `settle_typed`, after the outcome is recorded, and clears `typing` only while it still holds that entry id.

The display sender is derived, not stored apart: `Sender::Agent` with `Origin::Objective { by }` shows `by` (the person, the office, an agent, or a schedule); every other agent entry shows the agent; `Sender::Schedule` shows the schedule. `sender_name` holds the name of that display sender, or the empty string for the person and the office.

## 2. Requests (person only)

All three are desktop requests. None is in the agent allowlist (`H/server/agent_call.rs` `ALLOWED_REQUESTS`), so an agent that asks gets the refusal of 0002/FR-009 and a refusal record (PB-3, SC-006).

### `directive.waiting.list`

Request: `{ "agent_id": "<id>" }`.

Answer:

```json
{
  "agent_id": "<id>",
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
- `sender.kind`: `agent`, `schedule`, `person`, or `office`. `office` is not in the sender list of FR-001; it is a Deviation (PLAN.md T9), and the desktop shows "the office". For a temp objective it is `by` of `Origin::Objective`, not the temp. `id` is null for the person and the office. `name` is the name at accept time.
- `accepted_at`: the entry's `accepted_wall` (wall clock, Unix milliseconds), not the steady `accepted_at` of the queue. The desktop computes the age.
- `text`: the raw text. For a report, the report's own words (the record text without its `<kind>: ` start); for an end notice, its record text; for every other kind, the text that will be typed. The desktop makes the visible form.
- `being_typed`: true when the entry is the `typing` entry or has `typing_begun` (a task directive between its steps). Such an entry has the reason `being_typed` and offers neither Withdraw nor Edit.
- `editable`: false for a report, an end notice, and an entry that is being typed.
- `reason.code` and its extra field: see section 3. `not_running` carries `status`, the target's status word: `{ "code": "not_running", "status": "starting" }`; `behind` carries `count`.

Errors, each with no change: `Invalid` for a malformed request; `NotFound` for an unknown `agent_id`; `Internal` with the message "the waiting list could not be read: <cause>" when the queue or the status cannot be read (US1 scenario 7). `wire::ErrorCode` has no other fitting code.

### `directive.waiting.withdraw`

Request: `{ "agent_id": "<id>", "entry_id": "<uuid>", "version": 3 }`. A malformed `entry_id` or a `version` outside `u32` gives `Invalid`; an unknown `agent_id` gives `NotFound`.

Answer: `{ "withdrawn": true, "list": <the list answer> }`, or `{ "withdrawn": false, "refusal": "<code>", "list": <the list answer> }` with a code of section 4. When the fresh list cannot be read after the action, `list` is `null` and the rest of the answer stays true to what happened (for example `{ "withdrawn": true, "list": null }`); it is not an error, and the desktop reads the list again.

### `directive.waiting.edit`

Request: `{ "agent_id": "<id>", "entry_id": "<uuid>", "version": 3, "text": "<new raw text>" }`, parsed as for withdraw.

Answer: `{ "edited": true, "version": 4, "list": <the list answer> }`, or `{ "edited": false, "refusal": "<code>", "rule": "<rule or null>", "list": <the list answer> }`. `list` is `null` when the fresh list cannot be read, as for withdraw.

### Event `directive.waiting.changed`

`{ "type": "directive.waiting.changed", "agent_id": "<id>" }`. Sent to every window when the list answer of that agent would differ from the last one sent (entries, versions, places, typing, or reason codes with their extra field, such as the status word of `not_running`). A window that shows that agent's Details tab reads `directive.waiting.list` again.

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

A code that the desktop does not know (a later change adds one) shows as `waits: <code>` in visible form, and the line keeps its other parts; the same holds for an unknown `status` of `not_running`. The desktop never drops a line for an unknown code.

`question_on_screen` also covers a screen that cannot be read, as `screen_is_clear` treats it today. On the server `not_running` is `WaitCause::NotRunning { status_word, drains }`; the wire sends the code with `status`. `not_running` applies to every status other than `working` and `waiting for input`; it drains the queue only for a status that is not running (`starting` waits). `working_on_turn` is the status `working`. The status words are the words the agent row shows today.

## 4. Refusal codes and texts

| Code | Text | When |
|---|---|---|
| `typing_begun` | The typing has begun. | The entry is the `typing` entry, or a task directive with `typing_begun`. |
| `left_queue` | The entry has left the queue. | No entry with this id waits in this target's queue. |
| `changed` | The entry changed after the list showed it. | The id waits with another version. |
| `not_editable` | This kind of entry can only be withdrawn. | Edit of a report or an end notice. |
| `invalid` | Not saved: `<rule>` | The new text breaks a directive text rule. |

`rule` texts: "the text is blank", "the text is longer than 8,192 characters", "the text has a control character". The paste guard of the desktop uses "the text has a line break" and never reaches the server. A real direction character is not refused: the desktop turns it into its escape text in the field at once (PLAN.md D12, section 6), so the server only ever receives the character that the person's Save reads from escape text, and it accepts it as it accepts any other character that is not a control character.

The checks run in this order under the queue lock, the first that applies wins: `typing_begun`, `left_queue`, `changed`, then for an edit `not_editable` and last `invalid` (`validate_directive_text`, pure). So a blank edit of an entry that left the queue answers `left_queue`, and a blank edit of a report answers `not_editable`. A report that a newer report of the same sender replaced has left the queue (`left_queue`).

## 5. Action record entries

Two new `AgentAction` variants in `M/application`, mapped in `H/bridges/action_recorder.rs` to two new `ActionKind` variants in `A/domain/src/action_kind.rs` with the words `entry_withdrawn` and `entry_edited` (`ALL` grows by 2; the column is text, so no migration, but an older binary cannot read these rows: PLAN.md Rollback). Actor `Actor::User` for both.

| Variant | Detail text |
|---|---|
| `EntryWithdrawn` | `withdrawn by the person: <kind label> "<text>"`, with `task <id>: ` in front for a task directive, and ` of schedule <name> (<short id>)` after the kind label for a scheduled directive or a schedule-made temp objective (short id: the first 8 characters of the schedule id, as `SCHEDULE_ID_SHORT_LENGTH` in `action-entry.ts`); its detail bound is 8,192 characters plus `PERSON_CHANGE_FRAME_MAX_CHARS` (the words around the text: the fixed words, the kind label, the task id, the schedule name and short id), so the text stays whole |
| `EntryEdited` | `edited by the person: <kind label> from "<old text>" to "<new text>"`, with the same task and schedule parts; its detail bound is twice 8,192 characters plus `PERSON_CHANGE_FRAME_MAX_CHARS`, so both texts stay whole |

The schedule's name and id go into the detail text because the desktop shows the actor label only for a schedule actor (`action-entry.ts` `actorText`).

Where each entry is written (FR-003, FR-004). One host function owns this table, `entry_record_targets(&WaitingDirective) -> Vec<AgentId>` in `H/bridges/directive_bridges.rs`, and `record_by_person` writes to what it returns, so 0063 can reuse it:

| Entry kind | Action records |
|---|---|
| directive, task directive | sender and target |
| temp objective of an agent | the creating agent and the temp |
| temp objective of the person or of the office (`Origin::Objective { by: Actor::Office }`) | the temp |
| report | sender and parent (the target), as `ReportJournal::refused` writes today |
| end notice | parent (the target) |
| temp objective of a schedule (`Origin::Objective { by: Actor::Schedule }`) | cannot occur: a schedule queues its temp objective as `Origin::Scheduled { objective: true }`; the kind match maps it to the row below |
| scheduled directive, temp objective of a schedule run | one entry in the target's record, with the schedule named in the detail text. For a withdrawal, `ScheduleBridge::settled` writes it as the run result entry of 0025/FR-012 and `record_by_person` writes nothing; `settled` (for every outcome, every implementor, and `ScheduledOutcomeRelay`, which passes the value through and returns false when not connected) returns true exactly when this call stored the run's result, and for `WithdrawnByPerson` it wrote the entry before it returned true; only when it returns false (no waiting run, the run is not found, any other store error, or a relay that is not connected) `record_by_person` writes the same entry without a run result. For an edit, `record_by_person` writes it. |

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
| Office as sender | the office |
| Actions | Show whole text, Hide whole text, Withdraw, Edit, Save, Cancel |
| Withdraw confirmation | Withdraw place `<n>`, `<kind label>` from `<sender>`: "`<first 80 characters>`"? The office does not type it. |
| Extra line for a temp objective | The temp then has no job until its idle limit ends it. |
| Withdraw result (announced) | Withdrawn: place `<n>`, `<kind label>` from `<sender>`. |
| Edit result (announced) | Saved the new text of place `<n>`. |
| Refusal (announced) | Not done: `<refusal text>` |
| Line label for a screen reader | Place `<n>`, `<kind label>`, from `<sender>`, `<age>`, `<reason text>` |
| Edit field label | New text of place `<n>` |
| Edit field hint | One line, 1 to 8,192 characters |
| Edit field hint, escaped mode (PLAN.md D12) | One line, 1 to 8,192 characters. A backslash shows as two, and \u202E and the like stand for direction characters. |
| Direction character entered (announced, once, when the field changes from raw to escaped mode) | The field now shows direction characters as escape text. |
| Unknown wait reason | waits: `<code>` |
| Line break sign | `␊` in every agent-supplied string outside the edit field |
