# Directive delivery

## Intent

Every text that the office types into an agent's terminal for someone else (a directive, a report, a temp objective, an end notice, or a scheduled directive) waits in one queue per target and is typed only when the target can take it safely. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0012-safe-directive-delivery](../changes/archive/0012-safe-directive-delivery/SPEC.md)
- [0058-waiting-directives](../changes/archive/0058-waiting-directives/SPEC.md)

## How to read this file

- An id such as `0012/FR-004` names the requirement `FR-004` of change 0012.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0012/FR-002 | 0024, 0052 | Change 0012, Requirements |
| 0012/FR-003 | 0025 | Change 0012, Requirements |
| 0012/FR-005 | 0025 | Change 0012, Requirements |

Changes of other capabilities that this file names:

- 0002, 0052: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0011: [Agent panel](../agent-panel/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0025, 0034: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0014, 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0018: [Idle sleep](../idle-sleep/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0031: [Agent panel](../agent-panel/SPEC.md)

## Change 0012: Safe directive delivery

### Intent

A parent agent's directive was typed into the target's terminal at once, with Enter, whenever the target ran. When the target's CLI showed a question for a person, the Enter or a letter of the text could answer it, and nobody saw it. This change puts each directive in a queue per target and types it only when the target waits for input, no person types or has unsent text there, no text the office typed without Enter waits there, and the screen shows no question that the office recognises. Enter follows only after the text, or the CLI's placeholder for it, shows at the input line. The sender learns whether its directive was submitted, waits, or was left unsubmitted, and a directive that cannot be typed in time is withdrawn and recorded. This change modifies 0002/FR-010 and amends 0011 (the task line shows the last submitted directive). What the screen checks cannot cover is under Residual risk in the change spec.

### Requirements

- **0012/FR-001** (US1): THE SYSTEM SHALL keep one queue of directives per target and SHALL type the directives of a queue one at a time, in the order it accepted them, each only after the previous one left the queue and the conditions of 0012/FR-002 hold again.
- **0012/FR-002** (US1): THE SYSTEM SHALL type a directive only WHILE the target waits for input, no person input reached the target's terminal in the last 30 seconds, no unsent person text waits at its input line, no pending office text (a startup prompt or an unsubmitted directive) waits in the target's current session, the bottom lines of the target's screen show no open question (a yes-or-no choice, a choice list with a selection mark, or a request for permission or approval), and, WHILE the target's session is exact (0024), no permission ask is open and no compaction runs (0024/FR-016); otherwise THE SYSTEM SHALL keep the directive in the queue. For a task directive that 0052/FR-002 delivers into a new task session, the startup prompt that the office typed at the start of that session is not pending office text, because 0052/FR-002 submits it with the task. (modified by 0024, 0052)
- **0012/FR-003** (US1): WHEN the system has typed a directive, THE SYSTEM SHALL press Enter only IF the end of the directive's text, or a new paste placeholder, appears at the input line of the target's screen within 2 seconds, and otherwise SHALL press no Enter, leave the typed text in the terminal, and record the directive as unsubmitted with the reason in the sender's and the target's action records; for a scheduled directive (0025), THE SYSTEM SHALL record it once, in the target's action record, with the schedule as the actor, and as an `unsubmitted` run result in the schedule's history. (modified by 0025)
- **0012/FR-004** (US2): WHEN the system accepts a directive, THE SYSTEM SHALL answer the sender that the directive was submitted, that it waits with its place in the target's queue, or that it was left unsubmitted; IF 20 directives already wait for the target, THEN THE SYSTEM SHALL refuse the directive, say that the target's queue is full, and record the refusal.
- **0012/FR-005** (US2): IF a waiting directive was not typed within 10 minutes, its target stopped running, the target is no longer the sender's descendant, a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), or the background server stops normally, THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history. (modified by 0025)

This change modified: 0002/FR-010. The final text is under the change that owns each id.

### Preserved behaviors

- **0012/PB-1:** The checks at sending stay as they are, with their refusals and records: the target must be a running descendant, the text must follow the directive rules (0002/FR-009, 0002/FR-011), and holds and rate limits apply (0007).
- **0012/PB-2:** An accepted directive is recorded once in the target's action record, with the sender as the actor (0002/FR-011). A directive that waits is accepted.
- **0012/PB-3:** The task line shows the text of the last directive that was submitted (0011/FR-002). A directive that waits, was withdrawn, or was left unsubmitted does not change it.
- **0012/PB-4:** The office writes nothing into a CLI's configuration (0001/FR-021). Both screen checks read only the screen copy that the office keeps.
- **0012/PB-5:** Person input reaches the terminal at once and unchanged (0001); the queue never holds it back.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting directive | A directive the office accepted and has not typed yet. | sender, target, text, time accepted, place in the queue | Belongs to one target's queue until it is typed or withdrawn. Lives only while the background server runs; a normal stop withdraws it (0012/FR-005), and a crash drops it without a withdrawal entry. |

### Success criteria

- **0012/SC-001:** Of 50 directives sent to an agent whose screen shows a permission question, 0 characters are typed into its terminal while the question shows.
- **0012/SC-002:** Of 20 directives sent to an agent that shows an unrecognised question and does not echo input, 0 are followed by Enter.
- **0012/SC-003:** Of 20 directives sent while a person types into the target's terminal, 0 are typed earlier than 30 seconds after the person's last input.
- **0012/SC-004:** 10 directives sent in a row to one working agent are each typed exactly once, 100% in the order they were sent.
- **0012/SC-005:** 100% of withdrawn and unsubmitted directives have an entry with the text and the reason in the sender's and the target's action records.
- **0012/SC-006:** A directive sent to an agent that waits for input and echoes input, with no open question and no person input in the last 30 seconds, is submitted within 2 seconds of sending.
- **0012/SC-007:** Of 10 directives sent to an agent with pending office text, a pasted startup prompt or an unsubmitted directive, 0 are typed before a person input reaches that terminal.
- **0012/SC-008:** Of 10 directives sent while a person's half-typed line waits unsent, 0 are typed until the person sends or clears the line.

### Notes from Deviations

- **One delivery per target, not one write lock for all.** A delivery can wait up to 2 seconds for the input line, so the handler marks one delivery per target. Directives to other targets go on meanwhile, and writes and receipts of one target keep their order.
- **Readiness has three answers.** The handler needs only ready, busy, or gone, so the reasons a target is busy are not carried.
- **Input-line check by count.** The check counts how often the text's end, and a paste placeholder, show at the input line before and after typing, so a line that already held the same text elsewhere does not count.
- **Commits.** The hierarchy change and the server change do not build apart, so their code and tests are one commit, and the documents are another.
- **Gap found after ship (2026-11-23).** 0012/FR-002 is not met for an unnumbered choice list, such as the start question of `claude` in a new folder: the office typed the directive after the quiet period, without Enter (0012/FR-003 held). #127 closed it: the check now reads such a list as an open question.
- **A late sender in the full-queue race gives its rate slots back (0012/A6).** A6 says that a queue-full refusal takes no rate-limit slot and feeds no automatic hold. A directive that finds the queue full at the first check, which runs before the hold guard, never takes a slot. When two senders race for the last place, the later one has already passed the hold guard when the push finds the queue full. It gives its rate slots back then, so the refusal counts toward no limit, as the first check does. The refusal itself is not a rate-limit refusal.

## Change 0058: See and withdraw waiting directives

### Intent

Directives, reports, temp objectives, end notices, and scheduled directives that wait in an agent's queue were invisible (0012 A7). The only way to stop one was to stop the target or to set a hold. With 12 to 30 agents, the person could not see why a lead's directive had not arrived, and could not take back a wrong one. This change shows the waiting entries of each agent with the reason that each one waits, and lets the person withdraw any entry and correct the text of most kinds before the office types it. Keeping the entries across a stop, a crash, or a restart of the machine is a separate change, 0063, which builds on this one.

This change reverses one line of the Out of scope of the archived [0012 spec](../changes/archive/0012-safe-directive-delivery/SPEC.md): "A view of waiting directives, and withdrawing one directive by hand (A7)". It narrows 0012 A7: the queue had no view, and only a stop of the target or a hold withdrew waiting directives; a view and a withdrawal by the person now exist. Neither line is in this file. 0012 A4 (the queue lives only while the background server runs) still holds until 0063 ships.

### Terms

| Term | Meaning |
|---|---|
| Delivery conditions | The conditions of 0012/FR-002 under which the office may type into a target's terminal. |
| Task directive | A directive with a task id and a task name, as defined in 0052. |
| Report, report kind, visible form | As defined in 0015: the report kinds are `done`, `question`, `blocked`, and `info`; the visible form replaces each control character, escape code, and bidirectional format character with a visible sign (0015/FR-003). |
| Temp, objective, end notice, idle limit | As defined in 0020. |
| Scheduled directive, schedule run, run result | As defined in 0025. |
| Waiting entry | One item in a target's queue that the office accepted and has not typed. |
| Entry kind | The kind of a waiting entry: a directive, a task directive, a report, a temp objective, an end notice, or a scheduled directive. Later changes may add kinds. |
| Entry id | The identity of one waiting entry. The office gives it at accept time, never gives it to another entry, and keeps it through an edit. |
| Version | A number of a waiting entry that starts at 1 at accept time and goes up by 1 with each edit. |
| Sender | Who put the entry in the queue: the agent that sent a directive or a report, the creator of a temp for its objective (the person, an agent, or a schedule), the temp for its end notice, or the schedule for a scheduled directive. |
| Place | The position of an entry in its queue, from 1 at the head. |
| Waiting list | The list of 0058/FR-001 in the target's Details tab. |
| The wait reasons | The reasons of 0058/FR-002 that the waiting list shows for each entry. Later changes may add to them. |
| Being typed | The office has begun to type the entry, or, for a task directive, has begun the steps of 0052/FR-002, and has not yet finished it. |

### Requirements

- **0058/FR-001** (US1): WHILE an agent is selected and its Details tab shows (0031/FR-005), THE SYSTEM SHALL show the waiting list of that agent's queue: one line per waiting entry, in queue order, each with its place from 1, its entry kind (for example directive, task directive with its task id, report with its report kind, temp objective, end notice, or scheduled directive), its sender (the agent's or the temp's name, the schedule's name, or "the person"), the time accepted and the age, the first 80 characters of the text in visible form, with an ellipsis when shortened and the whole text in visible form on demand, and its wait reason (FR-002); THE SYSTEM SHALL show each change of the queue in the list within 2 seconds; WHILE the list loads, THE SYSTEM SHALL show "Loading waiting entries"; IF the list cannot be read, THEN THE SYSTEM SHALL show "The waiting list could not be read" with a Retry action; and WHILE the queue is empty, THE SYSTEM SHALL show "No directives or reports wait for this agent."
- **0058/FR-002** (US1): THE SYSTEM SHALL show as the wait reason of the head entry "being typed" WHILE the office types it; otherwise, WHILE the target's status is `working` or `waiting for input`, the first condition of 0012/FR-002 that does not hold, in words: "the agent works on a turn", "a person typed in the last 30 seconds", "unsent person text waits", "pending office text waits", "a question shows on the screen", "a permission ask is open", or "a compaction runs", and "ready to be typed" when every condition holds; and WHILE the target has another status, "the agent does not run: " followed by its status (for example `starting`); and THE SYSTEM SHALL show as the wait reason of every other entry "waits behind 1 entry" at place 2 and "waits behind <n> entries" at a later place, where n is its place minus 1.
- **0058/FR-003** (US2): WHEN the person withdraws a waiting entry of any kind and confirms, THE SYSTEM SHALL remove that entry, found by its entry id, from the queue without typing any part of it, move each later entry up one place, and record the withdrawal with the text and the reason "withdrawn by the person", with the person as actor: in the sender's and the target's action records for a directive, a task directive, or a temp objective of an agent; in the sender's and the parent's action records for a report (as 0015/FR-009); in the parent's action record for an end notice; in the target's action record only for a temp objective of the person; for a scheduled directive or a temp objective of a schedule run (0034/FR-002), in one entry with the person as actor and the schedule named, which is the action record entry of that run result (0025/FR-012) and also settles the run result as `withdrawn` in the schedule's history; and, for a kind that a later change adds, in the action records that the later change names for it.
- **0058/FR-004** (US2): THE SYSTEM SHALL offer an edit only for the kinds that allow an edit: a directive, a task directive (its text only), a temp objective, a scheduled directive (for this run only, while the schedule keeps its text), and each kind that a later change names as editable; THE SYSTEM SHALL take the new text in a one-line field that takes no line break, so that a pasted line break is refused; WHEN the person saves a new text, THE SYSTEM SHALL check it against the text rules of a directive: not blank, at most 8,192 characters, and no control character (C0, DEL, or C1); IF the new text breaks a rule, THEN THE SYSTEM SHALL refuse the edit, name the rule, and keep the old text; otherwise THE SYSTEM SHALL replace the text, raise the version by 1, keep the entry id, place, accept time, task id, task name, and each attribute that a later change adds to the kind, and record the old and the new text with the person as actor, in the same action records as FR-003; and THE SYSTEM SHALL offer only withdraw, and no edit, for a report or an end notice.
- **0058/FR-005** (US2): THE SYSTEM SHALL apply a withdraw or an edit of the person only to the entry, in the state, that the person's waiting list showed; IF the typing of that entry has begun, that entry no longer waits, or it changed after the list showed it (an edit raises its version), THEN THE SYSTEM SHALL refuse the withdraw or the edit, say which of these three happened ("the typing has begun", "the entry has left the queue", or "the entry changed after the list showed it"), change nothing, and show the current state of the queue in the waiting list.

This change modified: 0025/FR-011 and 0025/FR-012 (see [Scheduled directives](../scheduled-directives/SPEC.md)).

### Preserved behaviors

- **0058/PB-1:** The queue rules of 0012 stay as they are: one queue per target, typed in accept order, one entry at a time, only under the delivery conditions, Enter only when the text shows, the answer to the sender (submitted, waits with its place, or left unsubmitted), the cap of 20 entries, the 10-minute limit, and the withdrawals (0012/FR-001 to 0012/FR-005). Reports keep their places: at most one waiting report per sender and at most 10 reports per queue (0015/FR-010).
- **0058/PB-2:** A withdraw or an edit by the person is a person action: no hold refuses it, and it counts toward no rate limit or automatic hold (0007/PB-1, 0018/PB-3).
- **0058/PB-3:** Agents get no view of the queue and no request for it (0015/PB-7). An agent request to read, withdraw, or edit a waiting entry is refused and recorded as every other request that an agent may not make (0002/FR-009). The subtree read carries no queue content (0014/FR-001 to 0014/FR-003 unchanged).
- **0058/PB-4:** The task line shows the text of the last submitted directive (0012/PB-3). A withdrawn entry never changes it; an edited entry changes it only when it is submitted, and then with its new text.
- **0058/PB-5:** The office writes nothing in a CLI's configuration (0001/FR-021), and no office data leaves the machine (0001/FR-005).
- **0058/PB-6:** This change does not change 0018/FR-005.

### User experience

- **Flow:** the person opens an agent and switches to its Details tab. The waiting list shows under the details of 0031/FR-005. Each line offers "Show whole text", "Withdraw", and, for the kinds that FR-004 allows, "Edit". Withdraw asks one confirmation that shows the place, kind, sender, and start of the text of the entry; for a temp objective, the confirmation also says that the temp then has no job until its idle limit ends it (0020/FR-004). Edit opens the whole text in a one-line field with Save and Cancel; Save applies FR-004 and FR-005.
- **States:**
  - Loading: "Loading waiting entries" (FR-001).
  - Error: "The waiting list could not be read", with Retry (FR-001).
  - Entries wait: one line per entry with place, kind, sender, accept time, age, start of the text, and wait reason (FR-001, FR-002).
  - Empty: "No directives or reports wait for this agent." (FR-001).
  - Being typed: the head line says "being typed" and its Withdraw and Edit are not offered (FR-002, FR-005).
  - Target does not run: the head line says "the agent does not run: " with the status (FR-002).
  - Edit refused by a text rule: the field keeps the person's new text, names the rule, and the entry keeps its old text (FR-004).
  - Withdraw or edit refused by a change: the message names which of the three changes of FR-005 happened, and the list shows the current queue (FR-005).
- **No design link:** the change adds a list with three actions to the existing Details tab.
- **Accessibility:** every value shows as text, never only as color or an icon (0001/FR-028). The list, its actions, the confirmation, and the edit field work with the keyboard alone. A screen reader reads, for each line, the place, the kind, the sender, the age, and the wait reason. When the focused line leaves the list, the focus moves to the next line, or to the list heading when no line follows. Changes of the list are not announced; only a refusal of FR-004 or FR-005 and the result of the person's own withdraw or edit are announced. In the edit field, a bidirectional format character shows as a visible sign and stays in the text unless the person deletes it.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting entry (extends the 0012 Waiting directive) | One item that the office accepted for a target's queue and has not typed. | entry id, version, entry kind, sender and the sender's name at accept time, target, text, report kind, task id and task name, schedule run, accept time, place, typing begun (yes or no) | Identified by its entry id, which an edit keeps; an edit raises the version. Belongs to one target's queue until it is typed or withdrawn. |
| Action record entry (extends 0002) | One recorded action. | adds the actions: withdrawn by the person, edited (old and new text) | Shows in the details of the agents that FR-003 and FR-004 name. |
| Run result (extends 0025) | What one run of a schedule did. | adds the reason: withdrawn by the person (`withdrawn`, with no notification) | One per run; settles the `waiting` result that a withdrawal by the person ends (FR-003, 0025/FR-011 as modified). |

### Success criteria

- **0058/SC-001:** With a lead and a member that both work on a turn, and the rate limit "directives sent to one target agent" set to 10 (0007 A3) so that no entry is refused, 20 entries are sent within 60 seconds: 4 directives from the lead to the member, 4 scheduled directives from 4 different schedules to the member, 4 reports from 4 different members to the lead, 4 end notices of 4 different temps of the lead, and 4 temp objectives, each in the queue of its own new temp. 20 of 20 show in the waiting list of their target within 2 seconds while they wait, each with its place, kind, sender, age, and wait reason.
- **0058/SC-002:** Of 20 entries set up as in SC-001 that the person withdraws while they wait, 0 characters are typed into a target's terminal, 20 of 20 withdrawals show in every action record that FR-003 names, with the text, the reason, and the person as actor, the 4 runs of the scheduled directives show `withdrawn` (4 of 4), and the person gets 0 schedule notifications for them.
- **0058/SC-003:** Of 10 entries that the person edits, 10 of 10 are typed with the new text only, 0 characters of an old text are typed, and 10 of 10 action records hold the old and the new text.
- **0058/SC-004:** Of 15 withdraws or edits on an entry that is being typed, has left the queue, or was changed in a second window (5 of each), 15 of 15 are refused with the right one of the three reasons, and 0 entries change.
- **0058/SC-005:** With the keyboard alone, the person reads, withdraws, and edits entries in 3 agents' waiting lists with 0 pointer actions, and a screen reader reads the place, kind, sender, age, and wait reason of 10 of 10 lines.
- **0058/SC-006:** Of 10 agent requests to read, withdraw, or edit a waiting entry, 10 are refused, 10 refusals are recorded as 0002/FR-009 requires, and 0 entries change.
- **0058/SC-007:** Of 10 withdrawals of one of two waiting entries with the same text, 10 of 10 remove only the chosen entry, and the other entry is typed once.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The queue is empty. | Empty | "No directives or reports wait for this agent." (FR-001). |
| The person withdraws the head entry while the office types it. | Concurrent | Refused: the typing has begun (FR-005). The entry is typed as before. |
| The person withdraws the head entry at the moment the target becomes ready. | Concurrent | Whichever comes first wins. If the withdrawal comes first, 0 characters are typed; if the typing comes first, the withdrawal is refused (FR-005). Never both. |
| The entry is typed while the person edits it. | Concurrent | The save is refused: the entry has left the queue (FR-005). |
| Two windows edit the same entry. | Concurrent | The first save applies and raises the version; the second is refused because the entry changed after its list showed it (FR-005). |
| Two entries in one queue hold the same text. | Boundary | A withdraw or an edit acts on the entry with the chosen entry id only (FR-003, FR-005). |
| A newer report from the same sender replaces the waiting report that the person is withdrawing (0015/FR-010). | Concurrent | The withdrawal is refused because the entry left the queue (FR-005); the newer report stays. |
| An edit to a blank text, to 8,193 characters, or with a line break or another control character (C0, DEL, or C1). | Invalid | Refused, the rule is named, and the old text stays (FR-004). |
| An edit to exactly 8,192 characters. | Boundary | Accepted (FR-004). |
| An edit of a report or an end notice. | Invalid | Not offered (FR-004). |
| The queue holds 20 entries. | Boundary | The list shows 20 lines. A withdrawal frees one place; an edit frees none (PB-1). |
| The text holds bidirectional format characters, or a report or end notice held control characters. | Invalid | The list shows only the visible form (FR-001). |
| The waiting list cannot be read. | Failure | "The waiting list could not be read" with Retry (FR-001). |
| The target is deleted, stops, or goes to sleep while entries wait. | Boundary | The entries are withdrawn as 0012/FR-005 and 0018/FR-005 say; the list empties (PB-1, PB-6). |
| The sender is deleted or moved out of the target's ancestors. | Boundary | The entries are withdrawn with the reason when that happens (0012/FR-005, 0015/FR-005). |
| The temp whose objective waits is removed. | Boundary | The objective is withdrawn with the reason that the target was deleted (0012/FR-005). |
| The schedule of a waiting scheduled directive is deleted. | Boundary | The entry stays and is typed when the target is ready (0025 A13). The list shows the schedule's name at the run. A withdrawal or edit is recorded in the target's action record only, because the history is gone. |
| The sender of an end notice or of a report of an ended temp no longer exists. | Boundary | The entry stays (0015/FR-005). The list shows the sender's name at accept time. |
| An agent asks to see, withdraw, or edit a waiting entry. | Unauthorized | Refused and recorded as 0002/FR-009 requires; no entry changes (PB-3, SC-006). |

### Assumptions

- **A1:** The person is the only actor who can withdraw or edit, and the person has full rights in the desktop app, as for every person action (0007/PB-1).
- **A2:** An edit of a temp objective changes the objective that the temp gets, and the temps view (0020/FR-009) shows the edited objective; the action record holds both texts.
- **A3:** The task directive kind applies when 0052 has shipped. Until then, the list shows the five other kinds.
- **A4:** The waiting list belongs to the agent region and shows in every window that shows the agent's Details tab; each window shows a change within 2 seconds (FR-001).
- **A5:** A text that the person types in an edit is not agent-supplied text, so 0026/FR-012 does not replace secret values in it, as for any text that the person types in the desktop app.

### Out of scope

- Keeping waiting entries across an end of the background server or a restart of the machine: change 0063.
- Reordering entries in a queue.
- Moving an entry to another target.
- A queue view or a queue request for agents (PB-3).
- Editing a report or an end notice (FR-004).
- A list of the outgoing entries of a sender.
- A count badge on agent rows.
- A change of the cap of 20 entries or of the 10-minute limit.
- Waking an asleep agent for a waiting entry (0018 A10).

### Notes from Deviations

- **The entry that is being typed counts as place 1 (0058/FR-001, 0058/FR-002, 0058/PB-1) (2026-12-13).** In the list, and in the place that a sender is answered, the entry that is being typed is place 1. While one entry is typed, the list can show 21 lines where the Edge cases row for 20 entries says 20, and a sender whose directive goes behind it is answered a place that is one more than before this change. Reason: the list must match what the delivery loop does, and the cap of 20 and the report share stay as they are (0058/PB-1) because they count only the waiting entries. The product owner may reverse this.
- **The sender of a temp objective that the office made shows as "the office" (0058/FR-001) (2026-12-13).** The sender list of 0058/FR-001 does not name the office. Reason: the office makes some temp objectives itself, and "the person" would be wrong for them. The product owner may reverse this.
- **The paste guard cannot stop every input path (0058/FR-004) (2026-12-13).** The edit field refuses a pasted or dropped line break, but a dictated "new line" on macOS and a similar command of an input method are not covered, because a one-line input handles them itself. Reason: a one-row text area would cover every path, at a cost for screen readers. The product owner may reverse this.
- **An unknown reason code shows as `waits: <code>` (0058/FR-002) (2026-12-13).** 0058/FR-002 does not list this text. Reason: a later change can add a reason code on the server before its text reaches the desktop, and the line must not be dropped. The product owner may reverse this.
- **The change shipped into the capability `directive-delivery` (2026-12-13).** The change named the capability `agent-hierarchy`. The merge would have passed the limit of 30 requirements there, so change 0012 and this change went into the new capability `directive-delivery`. The product owner may reverse this.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the agent hierarchy spec.

- 0012-safe-directive-delivery - 2026-11-23
- 0058-waiting-directives - 2026-12-13
- split - 2026-12-13 - from `specs/agent-hierarchy/SPEC.md` (capability `agent-hierarchy`); change 0012 moved word for word, its ids kept, because adding 0058 would pass the limit of 30 requirements there; split approved by the maintainer
