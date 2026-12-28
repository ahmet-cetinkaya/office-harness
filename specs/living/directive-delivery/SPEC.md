# Directive delivery

## Intent

Every text that the office types into an agent's terminal for someone else (a directive, a report, a temp objective, an end notice, or a scheduled directive) waits in one queue per target and is typed only when the target can take it safely. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0012-safe-directive-delivery](../../changes/archive/0012-safe-directive-delivery/SPEC.md)
- [0058-waiting-directives](../../changes/archive/0058-waiting-directives/SPEC.md)
- [0063-waiting-directives-restart](../../changes/archive/0063-waiting-directives-restart/SPEC.md)
- [0059-wake-on-directive](../../changes/archive/0059-wake-on-directive/SPEC.md)
- [0094-answer-key-draft](../../changes/archive/0094-answer-key-draft/SPEC.md)
- [0110-keys-wait-for-office-text](../../changes/archive/0110-keys-wait-for-office-text/SPEC.md)

## How to read this file

- An id such as `0012/FR-004` names the requirement `FR-004` of change 0012.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0012/FR-002 | 0024, 0052, 0093, 0094 | Change 0012, Requirements |
| 0012/FR-003 | 0025 | Change 0012, Requirements |
| 0012/FR-005 | 0025, 0063, 0102 | Change 0012, Requirements |
| 0012/PB-1 | 0059 | Change 0012, Preserved behaviors |
| 0012/PB-5 | 0110 | Change 0012, Preserved behaviors |
| 0012/SC-008 | 0094 | Change 0012, Success criteria |
| 0063/FR-002 | 0098 | Change 0063, Requirements |

Changes of other capabilities that this file names:

- 0093: [A question on the screen](../screen-question/SPEC.md)
- 0002, 0052, 0102: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0011: [Agent panel](../agent-panel/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0013: [Resume all interrupted agents](../bulk-resume/SPEC.md)
- 0025, 0034: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0014, 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0018, 0059: [Idle sleep](../idle-sleep/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0031: [Agent panel](../agent-panel/SPEC.md)

## Change 0012: Safe directive delivery

### Intent

A parent agent's directive was typed into the target's terminal at once, with Enter, whenever the target ran. When the target's CLI showed a question for a person, the Enter or a letter of the text could answer it, and nobody saw it. This change puts each directive in a queue per target and types it only when the target waits for input, no person types or has unsent text there, no text the office typed without Enter waits there, and the screen shows no question that the office recognises. Enter follows only after the text, or the CLI's placeholder for it, shows at the input line. The sender learns whether its directive was submitted, waits, or was left unsubmitted, and a directive that cannot be typed in time is withdrawn and recorded. This change modifies 0002/FR-010 and amends 0011 (the task line shows the last submitted directive). What the screen checks cannot cover is under Residual risk in the change spec.

### Requirements

- **0012/FR-001** (US1): THE SYSTEM SHALL keep one queue of directives per target and SHALL type the directives of a queue one at a time, in the order it accepted them, each only after the previous one left the queue and the conditions of 0012/FR-002 hold again.
- **0012/FR-002** (US1): THE SYSTEM SHALL type a directive only WHILE the target waits for input, no person input reached the target's terminal in the last 30 seconds, no unsent person text waits at its input line (an answer key stops counting as 0094/FR-001 says), no pending office text (a startup prompt or an unsubmitted directive) waits in the target's current session, the bottom lines of the target's screen show no open question (a yes-or-no choice, a choice list with a selection mark, a question line (0093 Terms), or a request for permission or approval; a numbered text that the person sent, which `claude`, `codex`, and `gemini` draw behind the same mark (`claude` and `codex` at the first column), is no such question in a session of these three WHILE the cursor stands behind the mark of a prompt below it that is itself no numbered entry), and, WHILE the target's session is exact (0024), no permission ask is open and no compaction runs (0024/FR-016); otherwise THE SYSTEM SHALL keep the directive in the queue. For a task directive that 0052/FR-002 delivers into a new task session, the startup prompt that the office typed at the start of that session is not pending office text, because 0052/FR-002 submits it with the task. (modified by 0024, 0052, 0093, 0094, and by a repair of the question check)
- **0012/FR-003** (US1): WHEN the system has typed a directive, THE SYSTEM SHALL press Enter only IF the end of the directive's text, or a new paste placeholder, appears at the input line of the target's screen within 2 seconds, and otherwise SHALL press no Enter, leave the typed text in the terminal, and record the directive as unsubmitted with the reason in the sender's and the target's action records; for a scheduled directive (0025), THE SYSTEM SHALL record it once, in the target's action record, with the schedule as the actor, and as an `unsubmitted` run result in the schedule's history. (modified by 0025)
- **0012/FR-004** (US2): WHEN the system accepts a directive, THE SYSTEM SHALL answer the sender that the directive was submitted, that it waits with its place in the target's queue, or that it was left unsubmitted; IF 20 directives already wait for the target, THEN THE SYSTEM SHALL refuse the directive, say that the target's queue is full, and record the refusal.
- **0012/FR-005** (US2): IF a waiting directive was not typed within 10 minutes, counted as 0063/FR-002 says, its target stopped running, the target is no longer the sender's descendant, or a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; a target that shows `interrupted` because the background server ended, and a target whose continue of a resume in bulk ended within its check period until the new session of 0013/FR-004 runs, keep its waiting directives under 0063/FR-002 (this exception narrows only the condition "its target stopped running" and pauses the 10-minute count; the other conditions apply), a target that goes to sleep follows 0018/FR-005, and a normal stop of the background server keeps the waiting directives under 0063/FR-001; a name command (0102/FR-003) is no directive: it has no 10-minute limit and ends as 0102/FR-003 says; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history. (modified by 0025, 0063, 0102)

This change modified: 0002/FR-010. The final text is under the change that owns each id.

### Preserved behaviors

- **0012/PB-1:** The checks at sending stay as they are, with their refusals and records: the target must be a running, asleep, or going-to-sleep descendant (0059/FR-001, 0059/FR-002), the text must follow the directive rules (0002/FR-009, 0002/FR-011), and holds and rate limits apply (0007). (modified by 0059)
- **0012/PB-2:** An accepted directive is recorded once in the target's action record, with the sender as the actor (0002/FR-011). A directive that waits is accepted.
- **0012/PB-3:** The task line shows the text of the last directive that was submitted (0011/FR-002). A directive that waits, was withdrawn, or was left unsubmitted does not change it.
- **0012/PB-4:** The office writes nothing into a CLI's configuration (0001/FR-021). Both screen checks read only the screen copy that the office keeps.
- **0012/PB-5:** Person input reaches the terminal unchanged, and at once except WHILE the office sends a text into it (0110/FR-001), which takes at most about 2 seconds (0110, Terms); outside that time the queue never holds it back. (modified by 0110)

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting directive | A directive the office accepted and has not typed yet. | sender, target, text, time accepted, place in the queue | Belongs to one target's queue until it is typed or withdrawn. Kept across an end of the background server and a restart of the machine (0063/FR-001). |

### Success criteria

- **0012/SC-001:** Of 50 directives sent to an agent whose screen shows a permission question, 0 characters are typed into its terminal while the question shows.
- **0012/SC-002:** Of 20 directives sent to an agent that shows an unrecognised question and does not echo input, 0 are followed by Enter.
- **0012/SC-003:** Of 20 directives sent while a person types into the target's terminal, 0 are typed earlier than 30 seconds after the person's last input.
- **0012/SC-004:** 10 directives sent in a row to one working agent are each typed exactly once, 100% in the order they were sent.
- **0012/SC-005:** 100% of withdrawn and unsubmitted directives have an entry with the text and the reason in the sender's and the target's action records.
- **0012/SC-006:** A directive sent to an agent that waits for input and echoes input, with no open question and no person input in the last 30 seconds, is submitted within 2 seconds of sending.
- **0012/SC-007:** Of 10 directives sent to an agent with pending office text, a pasted startup prompt or an unsubmitted directive, 0 are typed before a person input reaches that terminal.
- **0012/SC-008:** Of 10 directives sent while a person's half-typed line waits unsent, 0 are typed until the person sends or clears the line, except a single character typed at a question, which 0094/A2 accepts. (modified by 0094)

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

This change reverses one line of the Out of scope of the archived [0012 spec](../../changes/archive/0012-safe-directive-delivery/SPEC.md): "A view of waiting directives, and withdrawing one directive by hand (A7)". It narrows 0012 A7: the queue had no view, and only a stop of the target or a hold withdrew waiting directives; a view and a withdrawal by the person now exist. Neither line is in this file. 0012 A4 (the queue lives only while the background server runs) held until 0063 shipped.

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

## Change 0063: Keep waiting directives across a restart

### Intent

A crash of the background server dropped every entry that waited in an agent's queue with no record (0012 A4), and a normal stop withdrew them all, so a restart lost every waiting directive, report, temp objective, end notice, and scheduled directive, although the person usually resumes the agents some minutes later (0013). This change keeps the waiting entries across a stop, a crash, or a restart of the machine, so that they arrive once, in order, when the target runs again, and it records each entry that it cannot keep. After a server stop, the agents that ran show `interrupted`, and nothing starts without an explicit action (0001/FR-004); a wake does not apply to an `interrupted` agent.

This change reverses one line of the Out of scope of the archived [0012 spec](../../changes/archive/0012-safe-directive-delivery/SPEC.md): "Keeping waiting directives across a restart of the background server (A4)". 0012 A4 no longer holds, and the Waiting directive entity of 0012 no longer lives only while the background server runs. It reverses two edge cases of 0025 and one of 0034 (see [Scheduled directives](../scheduled-directives/SPEC.md)): a normal stop no longer withdraws a run's waiting directive, and after a crash a run whose directive waited in the queue is no longer recorded as `failed` with the reason that the server stopped. A run whose directive or temp objective waited as a kept entry stays `waiting` and settles as FR-001 to FR-003 say; a run that still created its temp when the server ended stays `failed`; a `waiting` run with no kept entry becomes `failed` at a start, as before. Each way that this change ends an entry settles the run result of a schedule (0025/FR-009). Agents never get events from the office (0015/PB-7): a kept, cut-off, or lost entry reaches the sender only as an entry in its action record.

### Terms

| Term | Meaning |
|---|---|
| Waiting entry, entry kind, entry id, version, sender, place, waiting list, being typed | As defined in 0058. |
| Office record | As defined in 0007: the list of action record entries that have no target agent, beside the office hold control. |
| Kept entry | A waiting entry that the office keeps across an end of the background server (FR-001). |
| Cut off | An entry whose typing had begun when the background server ended, so that the office does not know how much of it reached the terminal (the same term as 0052/FR-010). |
| Check period | The time after a continue that a resume in bulk made, in which the session may end by itself or not start, so that 0013/FR-004 starts the agent once in a new session. |
| Runs again | A target that showed `interrupted` changes to `working` or `waiting for input` after any start: the person's start, a resume (0013/FR-003), a continue (0001/FR-025), a new task (0001/FR-024), or an agent-made start (0002/FR-008). After a continue of a resume in bulk, it runs again only when the check period ended with the session still running, or when the new session of 0013/FR-004 runs. |

### Requirements

- **0063/FR-001** (US1): THE SYSTEM SHALL keep every waiting entry, with its entry id, version, target, sender, entry kind, text, report kind, task id and task name, schedule run, each attribute that a later change adds to its entry kind, accept time, place, the time already counted toward the 10-minute limit of 0012/FR-005, and whether its typing has begun, across a normal stop of the background server, a crash of it, and a restart of the machine, in the same order; THE SYSTEM SHALL make the kept entries readable only by the OS user who owns the office, as 0001/FR-009 does for the office token and the stored terminal output, SHALL keep each text after the replacement of 0026/FR-012, SHALL remove the kept text of an entry when the entry leaves the queue, and SHALL remove each entry that it cannot read after FR-003 records the count; THE SYSTEM SHALL type each entry at most once; and IF an entry was being typed when the background server ended, THEN THE SYSTEM SHALL not type it again, SHALL record it once at the next start as cut off, with its text, in the action records that 0058/FR-003 names for its entry kind, and, for a task directive, with its task id (once also when 0052/FR-010 records it), and, for a scheduled directive or a temp objective of a schedule run (0034/FR-002), SHALL change the run's `waiting` result to `unsubmitted` with the reason that the background server ended during typing.
- **0063/FR-002** (US1): WHEN the background server starts with kept entries, THE SYSTEM SHALL first withdraw, with the reason, each kept entry for which one of these now holds: for each entry kind except a scheduled directive and a report, the target is no longer the sender's descendant; for a report, the agent that it was sent to is no longer above its sender in the tree, except a report or end notice of a temp that the system ended (0015/FR-005); or a hold would refuse it, and SHALL record each withdrawal in the action records that 0058/FR-003 names for its entry kind; THE SYSTEM SHALL record in each target's action record one entry with the number of entries kept; WHILE a target shows `interrupted` because the background server ended, or is within the check period of a continue of a resume in bulk, or has been started by 0013/FR-004 after that check period and has not run again, THE SYSTEM SHALL keep its entries in the queue, SHALL type nothing into its terminal, and SHALL apply to them no condition of 0012/FR-005 other than the target is no longer the sender's descendant and a hold would now refuse the entry, so that this exception narrows only the condition "its target stopped running" of 0012/FR-005 and pauses the 10-minute count, and a hold set or a sender moved in that time still withdraws the entry; THE SYSTEM SHALL not count the 10-minute limit of 0012/FR-005 for those entries while the target has not run again, and SHALL go on with the count from the time already counted when the target runs again; THE SYSTEM SHALL let 0012/FR-005 and 0018/FR-005 decide for the entries of a target with another status; and IF the target has not run again 24 hours after the first server start since the target last ran, also across later restarts, THEN THE SYSTEM SHALL withdraw its kept entries, with the reason that the target did not run again within 24 hours, and record each withdrawal in the action records that 0058/FR-003 names for its entry kind. (modified by 0098)
- **0063/FR-003** (US1): IF the system cannot read some kept entries at a start, THEN THE SYSTEM SHALL type no part of an entry that it cannot read, SHALL keep the readable entries in their order, SHALL record in each target's action record how many of its entries were lost, or in the office record when the target is unknown, SHALL change the `waiting` result of each run whose entry was lost to `withdrawn` with the reason that the entry could not be read, and SHALL notify the person once for that start, with the number of lost entries and the names of the schedules whose runs were lost, in place of a notification per schedule (MODIFIED 0025/FR-011).
- **0063/FR-004** (US1): IF the background server ends at any moment after the sender got the answer that an entry waits, or after the person saw a withdrawal or an edit (0058/FR-003, 0058/FR-004) as done, THEN at the next start THE SYSTEM SHALL have in the queue each entry that still waited, and whose typing had not begun, when the server ended, with its last saved text, and SHALL NOT have an entry that the person withdrew; and WHEN a normal stop of the background server begins, THE SYSTEM SHALL begin no new typing, SHALL let an entry whose typing has begun end under 0012/FR-003, submitted or left unsubmitted, waiting at most the 2 seconds of 0012/FR-003 after its last character was typed, before the server ends, and SHALL start no new step of a task directive (0052/FR-002) and let the step that has begun end, including its wait for a new session (0052/FR-006), before the server ends, so that the entry whose directive text was not yet typed stays kept and no task directive is cut off by a normal stop.

This change modified: 0012/FR-005 (final text under Change 0012) and 0025/FR-011 (see [Scheduled directives](../scheduled-directives/SPEC.md)).

### Preserved behaviors

- **0063/PB-1:** The queue rules of 0012 stay as they are, except 0012/FR-005 as modified here: one queue per target, typed in accept order, one entry at a time, only under the delivery conditions, Enter only when the text shows, the answer to the sender, and the cap of 20 entries (0012/FR-001 to 0012/FR-004). Reports keep their places (0015/FR-010).
- **0063/PB-2:** After a server stop, nothing starts without an explicit action (0001/FR-004). A kept entry starts and wakes no agent.
- **0063/PB-3:** The waiting list, the wait reasons, the withdraw, and the edit of 0058 (0058/FR-001 to 0058/FR-005) work on kept entries as on any waiting entry.
- **0063/PB-4:** The office writes nothing in a CLI's configuration (0001/FR-021), and no office data leaves the machine (0001/FR-005).

### User experience

- **Flow:** this change adds no control. After a start, the person sees the kept entries in each target's waiting list (0058/FR-001), with the head entry's wait reason "the agent does not run: interrupted" until the target runs again. The action records show the kept, cut-off, lost, and withdrawn entries.
- **States:**
  - Kept after a restart: the head line says "the agent does not run: interrupted" (FR-002, 0058/FR-002; US1 scenario 8).
  - Cut off: one entry in each action record that 0058/FR-003 names, with the text (FR-001; US1 scenario 4).
  - Entries lost at a start: one notification with the count and the names of the schedules whose runs were lost, and the count in the action record or the office record (FR-003; US1 scenario 6).
  - Withdrawn after 24 hours: one entry per withdrawal in the action records (FR-002; US1 scenario 5).
- **No design link:** the change adds no control; it uses the waiting list of 0058, the action record, and a notification.
- **Accessibility:** the notification of FR-003 and the action record entries are text, never only color or an icon (0001/FR-028), and the waiting list keeps the accessibility of 0058.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting entry (extends 0058) | One item that the office accepted for a target's queue and has not typed. | adds: time counted toward the 10-minute limit, kept (yes or no) | Kept across an end of the background server and a restart of the machine, readable only by the owner (FR-001). Belongs to one target's queue until it is typed, withdrawn, cut off, or lost. |
| Action record entry (extends 0058) | One recorded action. | adds the actions: cut off, kept at start (count), lost at start (count), withdrawn because the target did not run again within 24 hours | Shows in the details of the agents that FR-001, FR-002, and FR-003 name. A lost count whose target is unknown shows in the office record (FR-003). |
| Run result (extends 0025) | What one run of a schedule did. | adds the reasons: the background server ended during typing (`unsubmitted`), the entry could not be read (`withdrawn`, in the one notification of the start), the target did not run again within 24 hours (`withdrawn`) | One per run; settles each `waiting` result that this change ends (FR-001, FR-002, FR-003). |

### Success criteria

- **0063/SC-001:** Across 10 restarts of the background server (5 normal stops and 5 forced kills of its process), each with 5 waiting entries for each of 3 targets, accepted in two groups at least 60 seconds apart so that the limit of 3 directives per target per 60 seconds of 0007/FR-007 is not reached, with no hold and no change of the tree, and each target continued in its last session after the start, 15 of 15 kept entries per restart, cut-off entries excepted, are typed once, in their order, after their target runs again; 0 are withdrawn, and 0 are typed before their target runs again.
- **0063/SC-002:** Of 10 forced kills of the background server during the typing of an entry, 10 of 10 entries are recorded as cut off at the next start, and 0 are typed again.
- **0063/SC-003:** Of 5 starts with at least 1 kept entry that cannot be read, among them runs of 2 different schedules, 0 of those entries are typed, the person gets exactly 1 notification per start and 0 schedule notifications for the lost runs, 5 of 5 starts record the number of lost entries, and 0 schedules keep a `waiting` run for a lost entry.
- **0063/SC-004:** Of 10 targets that do not run again after a restart, 10 of 10 have their kept entries withdrawn and recorded within 1 minute after 24 hours, 0 are withdrawn before 24 hours, and 0 schedules keep a `waiting` run.
- **0063/SC-005:** Of 20 forced kills of the background server, each within 1 second after an accept answer, a withdrawal, or an edit, 0 entries are missing at the next start, 0 withdrawn entries come back, and 0 old texts are typed.
- **0063/SC-006:** Of 10 normal stops that begin while the office types an entry, 10 of 10 entries end submitted or left unsubmitted under 0012/FR-003 before the server ends, and 0 are recorded as cut off; and of 5 normal stops that begin during a step of a task directive other than its typing, 5 of 5 steps end, 0 further steps begin, and 0 entries are recorded as cut off.
- **0063/SC-007:** Of 5 targets that had 8 minutes counted toward the 10-minute limit when the server was killed, and that run again 1 hour later with the entry still not typed, 5 of 5 entries are withdrawn between 1 and 3 minutes after the target runs again (the count of a crash is approximate, with a tolerance of 1 minute), and 0 before 1 minute.
- **0063/SC-008:** Of 5 resumes in bulk whose continue the CLI refuses within the check period, 5 of 5 targets keep all their kept entries until the new session of 0013/FR-004 runs, 0 entries are typed into the ended session, and 0 are withdrawn for the reason that the target stopped running.
- **0063/SC-009:** Of 5 restarts with kept entries, for 5 of 5 the kept entries are readable by the owner only, and a different OS user cannot read them; and for 5 of 5 entries that leave the queue (typed, withdrawn, cut off, lost), 0 kept texts of them remain.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The server starts with no kept entry. | Empty | Nothing is recorded and nothing is notified (FR-002). |
| The background server crashes while an entry is typed. | Failure | The entry is cut off: not typed again, recorded at the next start, and a schedule run becomes `unsubmitted` (FR-001). |
| A normal stop begins while the office types an entry. | Boundary | The typing and the Enter check end first, at most 2 seconds after the last character (FR-004, SC-006). |
| A normal stop begins while the head entry waits for the delivery conditions. | Boundary | No new typing begins (FR-004); the entry is kept. |
| The kept entries are damaged or cannot be read. | Failure | No unreadable entry is typed; the count is recorded, each lost schedule run becomes `withdrawn`, the entry is removed, and the person is notified once (FR-003, FR-001). |
| A new directive goes to a target that shows `interrupted` with kept entries. | Boundary | Refused because the target does not run (0012/PB-1). The kept entries stay. |
| Another OS user of the machine tries to read the kept entries. | Unauthorized | The machine refuses the read: the kept entries are readable only by the owner (FR-001, 0001/FR-009). |
| The target is deleted while it has kept entries. | Boundary | Its entries are withdrawn with the reason that the target was deleted (MODIFIED 0012/FR-005). |
| The sender is deleted or moved out of the target's ancestors before a restart. | Boundary | The entries are withdrawn with the reason when that happens (0012/FR-005, 0015/FR-005), or at the next start (FR-002). |
| An office hold or an agent hold that the person set before the end of the server still covers the target at the start. | Unauthorized | The entries that the hold would refuse are withdrawn with the hold as the reason (FR-002, MODIFIED 0012/FR-005). |
| The target starts in a new session. | Boundary | The startup prompt waits unsubmitted as pending office text; the kept entries wait until the person submits or clears it, within the rest of the 10 minutes (0012/FR-002, FR-002). |
| The target is never started again. | Boundary | Its kept entries are withdrawn after 24 hours (FR-002). |
| The server stops and starts again several times before the target runs. | Boundary | The 24 hours count from the first server start since the target last ran (FR-002). |
| A schedule's run waits as a kept entry across a restart. | Boundary | The run stays `waiting`, and later runs of that schedule are skipped as "previous run still waiting" until the entry settles (0025/FR-008, A6), and "previous temp still exists" when the run's temp objective waited (0034/FR-003). |
| Lost entries held runs of several schedules. | Failure | One notification names them all; no schedule notification per run (FR-003, MODIFIED 0025/FR-011). |
| A resume in bulk continues a target, the CLI refuses the continue within the check period, and 0013/FR-004 starts a new session. | Concurrent | The kept entries stay, nothing is typed until the new session runs, and none is withdrawn for the reason that the target stopped running (FR-002, US1 scenario 11). |
| A hold is set, or the sender is moved, while the target shows `interrupted`. | Concurrent | The entries that the hold or the move now refuses are withdrawn at once with that reason; only the condition that the target stopped running and the 10-minute count are paused (FR-002, US1 scenario 12). |
| A new directive goes to a target whose kept entries total the cap of 20. | Invalid | Refused with the reason that the queue is full (0012/FR-001); the kept entries stay. |
| The target or the sender is archived while entries are kept. | Boundary | The archive ends the exception of FR-002 for those entries: they are withdrawn at once with the reason "archived" and recorded (0044/FR-002); this change adds no other rule for it. |
| A normal stop begins during a step of a task directive. | Boundary | No new step begins; the current step ends; the entry stays kept if its text was not typed (FR-004, SC-006). |

### Assumptions

- **A1:** The 10-minute limit pauses while the target does not run because the server ended: the time counted before the end stays counted, and the count goes on from the moment the target runs again. If the started target needs more than the rest of the 10 minutes, the entry is withdrawn as today.
- **A2:** The 24-hour bound is clock time from the first server start since the target last ran, so that a long absence does not deliver old directives without a person present.
- **A3:** An entry is typed at most once. When the office cannot tell how much of an entry reached the terminal, it records it as cut off and never types it again, because a duplicate directive can repeat work.
- **A4:** When some kept entries cannot be read, the readable entries stay and keep their order; the order between the lost entries and the readable ones is not known, and the record and the notification tell the person.
- **A5:** The text that the person typed in an edit is kept as typed, with no secret replacement (0058 A5). 0026/FR-002 covers the secret values that the office holds, not free text that the person types, so the stored edit text has the protection of FR-001 (owner-only, removed when the entry leaves the queue; SC-009).
- **A6:** A kept run of a schedule stays `waiting` across a restart, so the later runs of that schedule are skipped under 0025/FR-008 until the kept entry is typed, withdrawn, cut off, or lost. This reverses the 0025 and 0034 edge cases that Context names.

### Out of scope

- Waking an asleep agent for a kept entry, or starting any agent at a server start (PB-2).
- A change of the cap of 20 entries or of the 10-minute limit, other than the pause of FR-002.
- A view of the kept entries other than the waiting list of 0058.

### Notes from Deviations

- **The change shipped into the capability `directive-delivery` (2026-12-13).** The change named the capability `agent-hierarchy`. Change 0012 and change 0058 live in `directive-delivery`, so this change shipped there, and its MODIFIED 0025/FR-011 shipped into `scheduled-directives`. The product owner may reverse this.
- **The start rule for the tree (FR-002) (2026-12-13).** FR-002 names a check "the target is no longer the sender's descendant" for each kind except a scheduled directive and a report. At a start, the office applies the tree rule that the running office applies, kind by kind. An agent's temp objective has no such check: the temp is the creator's child while both exist, a temp cannot move (0040), and a deleted parent ends the temp (0020/FR-005). A person's temp objective has no sender in the tree. An end notice follows the report rule with the exception of 0015/FR-005. Reason: one rule for the running office and the start keeps the two from disagreeing. The product owner may reverse this.
- **A task directive at the head does not wait for the startup prompt of a new session (Context, edge case "The target starts in a new session") (2026-12-13).** The Context bullet on a start in a new session and the edge row say that the kept entries of every kind wait until the person submits or clears the unsubmitted startup prompt. For a kept task directive at the head, this is not so: 0012/FR-002 as modified by 0052 says that the startup prompt of a new task session is not pending office text while the task directive is the head, and 0052/FR-002 submits that prompt with the task. Every other kind, and a task directive that is not the head, waits on the prompt as the row says. Reason: 0052 owns task sessions, and a wait on its own prompt would never end. The product owner may reverse this.
- **SC-009 is measured after the next 30-second tick (SC-009) (2026-12-13).** The office removes the kept row of an entry at once, but the old text can stay in the write log of the database until the next 30-second checkpoint, which empties the log. Reason: a checkpoint at each removal would add a disk sync to every typed entry. The product owner may reverse this.
- **Rebase onto `main` (2026-12-13).** The work began stacked on the 0058 branch before 0058 merged. When 0058 merged, the branch was rebased onto `main`, so this change builds on the shipped 0058 and 0052.
- **Change 0060 is dropped by the owner (Context, 0012/FR-005) (2026-12-13).** The Context bullet on the merge order with 0060 no longer applies. The final text of 0012/FR-005 carries no clause of 0060: no compaction-run exception, no hold rule of a rule run, and no compaction-run record; 0012/FR-003 carries none either. The stop of the background server has no step for compaction runs, and no compaction run is routed around the kept store.
- **Entries that the office cannot keep, and a table that cannot be read (FR-001, FR-003) (2026-12-13).** The spec does not say what happens when the office cannot write an entry. A push whose entry cannot be saved is refused with the words "the office could not keep the entry", and its rate slot is given back, so that an answered entry always survives a kill (FR-004). A person's withdraw or edit that cannot be saved is refused and changes nothing. When the whole table cannot be read at a start, the office records one office-level entry with an unknown count, clears the table, settles every `waiting` run as lost, and sends the one notification. Residual risk: when the read and the clear both fail, a later start can restore rows whose run or task delivery no longer exists. The product owner may reverse this.
- **Smaller departures found at the plan and build stage (2026-12-13).**
  - A failure to write the kept store raises one storage alert for a batch, not one per entry, in the paths that remove several entries at once. Every queue write syncs the write log of the database, so a test that waits 2 seconds for a change is slower on a busy machine.
  - A failed count checkpoint is logged and raises one storage alert until a later one succeeds; a busy log checkpoint is only logged, and the next tick tries again. A target that is deleted is told apart from one that stopped, so the entries of a deleted target are withdrawn with the reason that the target was deleted.
  - The 24-hour stamp is set only by the start step. An entry that only a bulk resume guards has no stamp, and the guard ends with its check period.
  - A normal stop closes the queue and no longer withdraws. A task step that ends during the stop wait is still stored and then cleared. When clearing the typing mark fails, the entry is cut off at the next start.
  - The open runs and the `waiting` runs without a kept entry fail as before at a start; the 0052 sweep of cut-off task directives now runs in the same start step.
  - The clauses on the archive of an agent (0044/FR-002) and on the export of the office (0061) have no test here, because their code is not on `main`; the change that merges second carries them.
  - The test of the stop holds the outcome record for 400 ms, not 2 seconds, and the test that the stop does not block its thread uses a shorter wait than the whole stop. The skip "previous temp still exists" for a kept temp objective has no test of its own; the test of a kept temp objective checks the skip "previous run still waiting".
- **Correction (2026-12-13): "office record" is defined in 0007, not in 0058.** The Terms said that "office record" is as defined in 0058. Approved 0058 has no such term. The term comes from 0007 (Terms "Office record" and A11): the list of action record entries that have no target agent, beside the office hold control. The Terms now name 0007 for it, and FR-003 and the Key entities read as 0007 defines it.

## Change 0094: An answer key is not a half-typed line

### Intent

A person often answers a question of a CLI with one key and no Enter, such as `1`, `y`, or Escape. The office counted that key as unsent text until someone pressed Enter, Ctrl+C, or Ctrl+U, so directives were withdrawn after 10 minutes and the agent did not go to sleep. This change lets such a key stop counting once its question is over.

### Terms

Exact, estimated, and late session, permission ask, and report are as defined in 0024.

| Term | Meaning |
|---|---|
| Unsent person text | Text that a person typed at the input line of a CLI and has not sent with Enter or cleared with Ctrl+C or Ctrl+U (0012 A5). The office reads it from the keys alone. A key whose effect it cannot follow, such as an arrow or a lone Escape, counts as text. Ctrl+J, and a backslash right before Enter, count as a new line in the message, not as sending it. In a program that sends the message in the second case, the text counts as unsent until the next Enter. An answer key stops counting as FR-001 says. |
| Question, exact session | Open from a permission ask until the next report that the office applies to the session, then over. A new ask is also a report and opens a new question. The first key still ends the shown ask (0024/FR-013), but not the question. The screen never ends it, also when the session turns late. |
| Question, any other session | Open while a question line (0093 Terms) shows on the screen; over when none has shown for 1 second. |
| Question keys | The person's keys that reach the terminal while a question is open; on the screen, while its question line shows. All keys of one question are one run. |
| Answer key | A run of exactly one key: one printable character, or Escape. Any other run is no answer key, also one with an arrow or Tab, because those can bring back or complete a whole line. |

### Requirements

- **0094/FR-001:** WHEN the question of an answer key is over, THE SYSTEM SHALL stop counting that answer key as unsent person text, and SHALL still count text typed before the question and keys that are not question keys.
- **0094/FR-002:** WHILE a question is open, and afterwards IF its run is not an answer key, THE SYSTEM SHALL count the whole run as keys outside a question; Enter or a line-clearing key empties the line.

This change modified: 0012/FR-002 and 0012/SC-008. The final text is under Change 0012.

### Preserved behaviors

- **0094/PB-1:** A line that was typed before a question, or after it, holds directives until the person sends or clears it (0012/FR-002).
- **0094/PB-2:** Every key, an answer key included, starts the 30-second pause (0012/SC-003).
- **0094/PB-3:** The wait reasons keep their words and order (0058/FR-002); when unsent text no longer waits, the next one shows.

### Success criteria

With stand-in CLIs, in an exact and an estimated session:

- **0094/SC-001:** For each of `1`, `y`, and Escape (with a report in the exact session), 10 of 10 directives are typed without a further key, within 2 seconds after the question is over and every other condition of 0012/FR-002 holds.
- **0094/SC-002:** 0 of 10 directives are typed before the person sends or clears the line, for each of: two characters at the question; Up alone at the question; Escape then Up, with a report after them in the exact session; a half-typed line before the question, then `1`; `1`, then one character after the question is over; and, only in the exact session, Escape with no report.
- **0094/SC-003:** With idle sleep on, 10 of 10 agents that only an answer key kept awake go to sleep in the time of 0018/SC-002.

### Edge cases

- A second question on the screen within 1 second of the first is the same question: one character for each makes two, which still count.
- Keys typed after Enter while the question is open count as today.
- A question that the office does not recognise is handled as today.

### Assumptions

- **0094/A1:** For an answer key only, this change replaces the part of 0012 A5 that holds a typed character or a lone Escape until Enter or a line-clearing key.
- **0094/A2 (accepted worst error):** A question can take free text, or a quoted dialog can look like one. If the person typed exactly one printable character there and the question then ends, that character can stand before a directive and be sent with it. At most one character per question; two or more keys at one question are never let go. When the person sends such a one-character line, the office reads it as an empty line.
- **0094/A3:** Idle sleep reads the same unsent person text (0018/FR-002 e), so an answer key stops keeping the agent awake too.

### Out of scope

- Reading the input line from the screen, and new question shapes.
- Sending or clearing text for the person, and a new hint or setting.

## Change 0110: Keys of the person wait while the office sends a text

### Intent

The office pastes a text at the input line of an agent and presses Enter when the text shows there. A person who types in that moment sends the text of the office and their own as one message. This change lets the keys of the person wait until the office is done, so that each text goes on its own.

### Terms

| Term | Meaning |
|---|---|
| Office text | Each text that the office types with an Enter: a directive, a task with the startup prompt in front of it, a briefing, a report, or an answer. |
| Sending | It starts with the last check that the input line is free, which the office makes right before it takes an office text for typing. It ends when the Enter of the text is out, when the office gives up on the Enter (0012/FR-003), or when the office does not type the text after all, because the line is in use, the text was withdrawn or changed, or the typing failed. It takes at most about 2 seconds, usually a small part of a second. The Enter follows 0.1 seconds after the text shows, and only when the text still stands at the line then, because a CLI can take an Enter right after a paste for a line break. |
| Input of the person | Everything that a window sends into the terminal: keys, pastes, clicks, the wheel, and a change of the focus. Only the answers that the terminal itself gives to a question of the CLI are not. |

### Requirements

- **0110/FR-001:** WHILE the office is sending into a terminal, THE SYSTEM SHALL accept each input of the person for that terminal at once, so that the window waits for nothing, and SHALL keep it. However the sending ends, THE SYSTEM SHALL then give the kept input to the CLI in the order in which it came, before any later input and before the next office text, and SHALL lose, change, and repeat none of it. This holds for the input of every window. IF the line is in use at the last check, THEN the text waits in the queue, in the place that it has or would get today. IF the office gave up on the Enter, THEN the text stays at the line as 0012/FR-003 says. IF the session ends before the kept input is out, THEN THE SYSTEM SHALL drop that input with the session and never give it to a later session.
- **0110/FR-002:** WHEN the person presses Ctrl+C during the sending and no earlier key or paste waits, THE SYSTEM SHALL press no Enter, end the sending, and record that the person interrupted it. Before the first character of the text is out, it SHALL type nothing of the text, record the text as withdrawn, and give the Ctrl+C to the CLI at once. After that, it SHALL give the Ctrl+C to the CLI right after the last character of the text, never inside it, and record the text as unsubmitted. IF only clicks, the wheel, or changes of the focus wait, THEN they go out first and the Ctrl+C follows at once. IF an earlier key or paste waits, THEN Ctrl+C waits behind it, so that the order stays.
- **0110/FR-003:** THE SYSTEM SHALL give the kept input to the CLI as separate inputs, each as it came, with a short pause after the Enter of the office and between two of them, so that the CLI reads an Enter as an Enter and not as a part of a paste. The pause SHALL be so short that the kept input runs out while the person holds a key or turns the wheel.

This change modified: 0012/PB-5. The final text is under Change 0012. 0018/PB-5, 0025/PB-3, and 0091/PB-3 name the same exception.

### Preserved behaviors

- **0110/PB-1:** Outside the sending, each input of the person reaches the CLI as before, with no wait and in no measurably longer time (SC-007).
- **0110/PB-2:** The conditions of 0012/FR-002 for typing and the Enter rule of 0012/FR-003 stay.
- **0110/PB-3:** The answers of the terminal to a question of the CLI never wait. When one input holds an answer and a key, the answer goes and the key waits.
- **0110/PB-4:** The name command keeps its own rule: after an input of the person the office presses no key (0102/FR-003).
- **0110/PB-5:** An input that waited counts as typing of the person when it reaches the CLI, so the pause of 30 seconds and the unsent text at the line follow from it (0012/FR-002). The office first notes how its own text ended, sent, left at the line, or interrupted, and only then counts the kept input, so an Enter of the person that sends a left text also ends the wait of the queue.

### Success criteria

- **0110/SC-001:** With a CLI that shows the text after 1 second, a line with Enter that the person types at 30 different moments of the sending arrives as its own message after the text of the office (30 of 30), and the office text has no character of it.
- **0110/SC-002:** In 90 starts of an agent that gets its briefing typed, with a line of the person 0 to 290 ms after the agent first waits, the briefing and the line are two messages (90 of 90).
- **0110/SC-003:** 200 single keys from two windows during the sending arrive complete, and the keys of each window in their order (200 of 200).
- **0110/SC-004:** The kept input arrives complete and in order after each other end of the sending: the text never shows, with no Enter of the office; the text is withdrawn between the last check and the typing; the typing fails (1 of 1 each). When the session ends during the sending and a new one starts, the new one gets none of it (1 of 1).
- **0110/SC-005:** Ctrl+C before the text is out: nothing of the text reaches the CLI (1 of 1). Ctrl+C during a text of 8 KB or while the office waits for the text to show: it reaches the CLI within 100 ms after the last character of the text, and no Enter follows (1 of 1 each). The record says why in each case. After a click into the terminal it still stops the sending (1 of 1). After an earlier key it arrives behind that key (1 of 1).
- **0110/SC-006:** A key that the person presses at 200 moments around the last check never stands in front of the office text in one message (200 of 200): either it came first and the text waits in the queue, or it arrives after the text was sent. Each of the two happens at least 20 times.
- **0110/SC-007:** Outside the sending, the median time of 2,000 single keys from the request to the terminal is at most 0.1 ms longer than without this change, measured in one run with blocks of both builds in turns.
- **0110/SC-008:** During a sending into one agent, a key into another agent from the same window arrives within 100 ms (20 of 20).
- **0110/SC-009:** With each supported CLI that runs in the closed test box, a line with Enter that waited is a message of its own after the office text (3 of 3 for each CLI). The report names each CLI that was not tried. The kept input runs out within 1 second after the sending while a key repeats 30 times a second and the wheel turns (1 of 1).

### Edge cases

- A task that first opens its own session: the sending starts only when the session is open and the task text is about to be typed. No key waits for the start of a session.
- The desktop app closes during the sending: the background server has the keys and still gives them to the CLI.
- A briefing that the person interrupts with Ctrl+C after its text is out is not typed again until it changes, and the agent's section says so, as for a briefing that does not show today. A briefing of which nothing was typed is queued again.
- The background server stops during the sending: the sessions end with it, and so do the keys.
- The office gave up on the Enter and the person had already pressed Enter: that Enter also sends the text of the office that is still at the line, as it does today. The person sees both in the terminal.

### Assumptions

- **0110/A1:** After Ctrl+C the CLI clears its input line. A CLI that does not keeps the text there, and the person sees it.

### Out of scope

- The startup prompt of an agent alone: the office types it without an Enter and leaves the sending to the person (0012 A11), so there is no sending.
- The name command: it has its own check (PB-4).

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the agent hierarchy spec.

- 0012-safe-directive-delivery - 2026-11-23
- 0058-waiting-directives - 2026-12-13
- 0063-waiting-directives-restart - 2026-12-13
- 0093-question-on-screen - 2026-12-22 - modified 0012/FR-002; its own requirements are in [A question on the screen](../screen-question/SPEC.md)
- 0094-answer-key-draft - 2026-12-23
- 0098-simple-create-dialogs - 2026-12-23 - modified 0063/FR-002; its own requirements are in [Organization view](../organization-view/SPEC.md)
- 0102-session-rename - 2026-12-23 - modified 0012/FR-005; the change itself is folded into [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0110-keys-wait-for-office-text - 2026-12-25 - modified 0012/PB-5, and, in other capabilities, 0018/PB-5, 0025/PB-3, and 0091/PB-3
- split - 2026-12-13 - from `specs/living/agent-hierarchy/SPEC.md` (capability `agent-hierarchy`); change 0012 moved word for word, its ids kept, because adding 0058 would pass the limit of 30 requirements there; split approved by the maintainer
