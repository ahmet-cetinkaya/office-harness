# 0121: Data model

## Waiting entry

One item in the queue of one agent, kept in `hierarchy_kept_entries`.

| Field | Meaning and constraints |
|---|---|
| id, version | The id is permanent. The version starts at 1 and grows with each change of the text, or of the outcomes of a notice. |
| target, place | The agent that gets the text, and the order in its queue. |
| sender, sender name | An agent, a schedule, the person, or the office. |
| kind | Directive, task directive, report, temp objective, end notice, scheduled directive, answer, references, memory review, office notice, startup report, briefing update, name command, or outcome notice. |
| text | What is typed. 1 to 8,192 characters. |
| accepted at | Wall clock time. The 24 hours of 0012/FR-005 count from it. |
| from temp | Whether the sender was a temp at accept. |
| typing begun | Whether the typing started. An entry with this mark is never typed again after a crash. |
| sent beginning | New, optional. The beginning of the text before the first edit by the person. |
| target name | New, optional. The name of the target at accept, for a target that is gone at the end. |

- **Validation:** an outcome notice has the office as sender, and no other sender has that kind (FR-002).
- **Removed fields:** the counted time and the first start since the target ran (0012/FR-005, 0063/FR-002).
- **Transitions:** waiting → being typed → submitted or left unsubmitted; waiting → withdrawn (24 hours, target gone, tree, hold, person, failed wake, archive, replaced by a newer `info` report); at a start: kept, cut off, or lost.

## Outcome notice

A waiting entry of its own kind, at most one that waits for each agent (FR-002).

| Field | Meaning and constraints |
|---|---|
| outcomes | 1 to 10, oldest first. |
| more | The number of outcomes beyond 10. |

Each outcome: target name; reason, at most 200 characters, in the words of the action record; beginning of the text, or none; ending (`not typed`, `typed without Enter`, `cut off`, `lost`); told before (yes or no).

- **Transitions:** waiting → typed; waiting → withdrawn by the person or because the agent is no longer reachable, and nothing follows; left unsubmitted, not typed because of an error, cut off, or lost → each outcome that was not told before goes into the next notice, marked as told before.

## State of a sent text

One row in `hierarchy_sent_texts` for each sent text that ended. A text that waits has no row; its state comes from the queue.

| Field | Meaning and constraints |
|---|---|
| entry id | Key. The id of the waiting entry, or a new id for a text typed at once. |
| sender | The agent that sent it. For a temp objective, the agent that created the temp. |
| target, target name | The name at the time of the end. |
| kind, report kind, task id | The last two only for a report or a task directive. |
| accepted at, ended at | Wall clock time. |
| beginning | At most 80 characters and an ellipsis, or none. |
| edited | Whether the person edited the text. |
| state | `arrived` or `ended`. |
| reason | Only for `ended`: the words of the action record, without any text. |
| notice due | Whether the sender still has to hear of this end. Cleared in the write that stores the notice. |
| ending | As in the outcome: `not typed`, `typed without Enter`, `cut off`, `lost`. |

- **Validation:** a sender that no longer exists gets no row (FR-004).
- **Lifetime:** 24 hours after the end, or until its sender is deleted (FR-004).
- **Access:** the data folder is owner-only (0063/FR-001). An agent reads only rows that name it as sender.
