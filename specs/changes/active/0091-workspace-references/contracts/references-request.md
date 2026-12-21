# Contract: `agent.references.send` and `agent.references.settled` (0091)

The person sends the references of a tray to one agent. The office builds one line, puts it in the queue of the agent as an entry of kind `references`, and types and submits it under the delivery conditions of 0012. This file is the contract of D10 and D13 of the plan.

## 1. Request

`agent.references.send` runs on the connection of the person only. It is not in `ALLOWED_REQUESTS` of the agent connection, so an agent that sends it is refused and the refusal is recorded (PB-5).

| Field | Type | Rule |
|---|---|---|
| `agent_id` | text | The id of an agent. |
| `message` | text or null | The words before the references. Blank counts as none. No control character. |
| `references` | list | At least 1 item. Each item is below. |

Each item of `references`:

| Field | Type | Rule |
|---|---|---|
| `path` | text | Relative to the working folder of the agent. No control character. |
| `side` | `"new"` or `"old"` | |
| `source` | `"file"`, `"since_last_commit"`, or `"against_base"` | |
| `first`, `last` | whole number | `1 <= first <= last`. |
| `note` | text or null | One line, no control character. |
| `commit` | text or null | The full id of a commit (40 or 64 lowercase hexadecimal characters). Required when `side` is `"old"`. |

The reference holds no line text (A11).

## 2. Result

```json
{
  "entry_id": "<uuid>",
  "position": 1,
  "reason": {"code": "..."},
  "waits_for_wake": false
}
```

`entry_id` is the id that `agent.references.settled` and the waiting list name. `position` and `reason` are the place and the wait reason of 0058/FR-002, as `needs_you.answer` gives them. `waits_for_wake` is true while the entry waits for the wake of an asleep agent.

## 3. Refusals

Nothing is queued after a refusal, and each refusal that the bridge gives leaves one record (section 6). A refusal of the shape of the request (the first two rows below: a wrong field, more than 50 references) is given before the bridge and leaves no record. The text is shown as given. The path check is advisory: a link that leaves the working folder and dangles passes as "does not exist", an entry can wait up to 10 minutes (24 hours when kept across a restart) before it is typed, and the CLI reads the files with its own rights.

| Code | Text | When |
|---|---|---|
| `invalid` | `<field> ...` or `Reference <n>: <field> ...` | A field has the wrong type or value (for example `side`). No record. |
| `invalid` | `The tray holds 50 references` | `references` has more than 50 items. No record. |
| `invalid` | `The tray holds no reference.` | `references` is empty. |
| `invalid` | `Reference <n>: <reason>` | The path of reference `n` is not a relative path of the file view (empty, absolute, `..`, NUL). |
| `invalid` | `The path of reference <n> holds a control character.` | A line feed or another control character is in the path. |
| `invalid` | `The note of reference <n> holds a control character.` | |
| `invalid` | `The message holds a control character.` | |
| `invalid` | `The message cannot start with !, / or #.` | The first character of the message that is not blank (after the visible form) is `!`, `/` or `#`. The typed line begins with the message, and a CLI reads these as a shell command, a slash command or a memory note. The same character inside the message is fine. |
| `invalid` | `Reference <n> needs the full id of a commit.` | `side` is `"old"` and `commit` is not a full commit id. |
| `invalid` | `Reference <n> has no lines or no commit to name.` | `first` is 0, `last` is under `first`, or an old side has no diff source (`against_base` for an agent that has no worktree, so no base). |
| `invalid` | `The message is <n> characters too long.` | The line is over 8,192 characters (`DIRECTIVE_MAX_CHARS`). |
| `refused` | `Reference <n>: the path is outside the agent's working folder` | The path, with its links resolved, leaves the working folder, or holds a part named `.git`. A path that does not exist passes, so an old-side reference to a deleted file can be sent. |
| `refused` | `The agent does not run.` | The status is not running or asleep. An agent that is going to sleep runs, so it takes the message. |
| `refused` | `The agent is gone.` | |
| `refused` | `the queue of <name> is full: 20 directives wait` | The 21st entry (0012/FR-004). A references entry counts in the 20. |
| `refused` | `the office server is stopping` | A stop of the server has begun. |
| `internal` | `The office could not keep the message.` | The store could not keep the entry. The store's own message goes to the log. |

The checks run in this order: the agent, then each reference (commit id, path), then the text. The first refusal is the answer.

## 4. The line that is typed

The form of each reference follows the CLI of the agent (A5, `research.md`). The text is `[<message> ]References: <r1>; <r2>; ...`. A reference is `@<path>#L<a>-<b>` for `claude`, `<path>:<a>-<b>` for every other CLI, and `<path>:<a>-<b> (old side, last commit <7 characters>)` or `(old side, merge base of <base> <7 characters>)` for an old side in every form. A note follows as ` note: <note>`. The builder is `references_message` in the agent domain.

## 5. Queue and delivery

- The entry goes to the end of the queue, with the person as sender. It is not editable. It can be withdrawn (0058/FR-003).
- It is typed only under 0012/FR-002 (no question shows, no half-typed line of the person) and submitted only under 0012/FR-003 (the text shows at the input line). A hold does not stop it (A7).
- An asleep agent, or one that is going to sleep, is woken as for an answer (0055/FR-003). The wake of the entry is the person's wake.
- The entry waits at most 10 minutes of counted time while the agent runs (0012/FR-005). An entry that the server kept across a restart is also kept at most 24 hours without a run of the agent (0063/D5). A kept entry of an asleep agent waits for the wake like any kept entry; the start does not withdraw it.
- After a wake, a references entry is typed into the new session. It is not withdrawn.

## 6. Record

Every event writes one entry of kind `references` in the action record of the agent, with the person as actor. The detail is the event word, then the entry id, then `: <reason>` when there is a reason (at most 256 characters):

| Detail | When |
|---|---|
| `accepted <entry id>` | The queue took the message. |
| `refused: <reason>` | A refusal of section 3 that the bridge gives, for an agent that exists. It has no entry id. A refusal of the shape of the request leaves none. |
| `submitted <entry id>` | The text showed at the input line and Enter followed. |
| `not_submitted <entry id>: <reason>` | The text was typed and no Enter followed. The reason is `the text did not show at the input line`. |
| `withdrawn <entry id>: <reason>` | The message left the queue untyped, for example `withdrawn by the person`. |
| `cut_off <entry id>: cut off, it may have reached the agent` | The end of the server cut the typing off, found at the next start. |

The record holds no message text. The directive journal gets nothing.

## 7. Event `agent.references.settled`

Every event of section 6 except `accepted` and `refused` publishes this event to every client:

```json
{"agent_id": "<uuid>", "entry_id": "<uuid>", "outcome": "submitted", "reason": null}
```

`outcome` is `submitted`, `not_submitted`, `withdrawn`, or `cut_off`. `reason` is text, or null for `submitted`. The record is written before the event is published.

A refusal publishes no event: the answer to the request carries its reason, and no entry exists.

## 8. Restart (0063)

- A waiting references entry is kept in the store and comes back with the same `entry_id`. Its outcome after the restart publishes `agent.references.settled` for that id.
- A row whose typing had begun gives one `cut_off` outcome at the start, unless the record holds an outcome of that entry id already (the stop came between the outcome and the removal of the row). Then the row only goes.
- A row that cannot be read is lost: the record holds the count of lost entries (0063/FR-003), and no `agent.references.settled` event names it. The tray treats an entry that is in no waiting list and has no event as "The outcome is not known" (D14).
