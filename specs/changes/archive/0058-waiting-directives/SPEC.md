---
status: shipped
shape: full
capability: directive-delivery
supersedes: 0025/FR-011, 0025/FR-012
approved_by: ahmet-cetinkaya
approved_at: 2026-12-13
---

# 0058: See and withdraw waiting directives

## Intent

Directives, reports, temp objectives, end notices, and scheduled directives that wait in an agent's queue are invisible today (0012 A7). The only way to stop one is to stop the target or to set a hold. With 12 to 30 agents, the person cannot see why a lead's directive has not arrived, and cannot take back a wrong one. This change shows the waiting entries of each agent with the reason that each one waits, and lets the person withdraw any entry and correct the text of most kinds before the office types it. Keeping the entries across a stop, a crash, or a restart of the machine is a separate change, 0063, which builds on this one.

## Context

- This change extends the capability `directive-delivery` ([living spec](../../../living/directive-delivery/SPEC.md)): the queue of safe delivery (0012). It modifies 0025/FR-011 so that a schedule run that the person withdraws sends the person no notification about the person's own action, and 0025/FR-012 so that the action record shows the person, not the schedule, as the actor of that withdrawal (MODIFIED below).
- It reverses one line of 0012 Out of scope: "A view of waiting directives, and withdrawing one directive by hand (A7)". The part of 0012 A7 that says the queue has no view and that only a stop of the target or a hold withdraws waiting directives no longer holds. 0012 A4 (the queue lives only while the background server runs) still holds until 0063 ships.
- One queue per target holds every kind of office text in accept order (0012/FR-001): a directive of a parent agent (0002), a report to a parent (0015/FR-004), the objective of a temp (0020/FR-001), the end notice of a temp (0020/FR-007, in the report places of 0015/FR-010), and a scheduled directive (0025, whose sender is a schedule). Change 0052 (approved, not shipped) adds the task directive: a directive with a task id and a task name, which 0052/FR-002 delivers in several steps. Later changes may add kinds (for example the answer of 0055); FR-003 and FR-004 leave room for them.
- Directive text has no control character at all, and a report is one line in visible form (0015/FR-003). So the waiting list and the edit field are one line per entry.
- A run of a schedule keeps the result `waiting` while its scheduled directive, or the objective of the temp that it created (0034/FR-002), waits in a queue, and 0025/FR-008 skips each later run of that schedule until the result settles (0025/FR-009). A withdrawal by the person (FR-003) therefore settles the run result as `withdrawn`.
- Agents never get events from the office; the answer to a request is the only thing that they get back (0015/PB-7). So a withdrawal or an edit reaches the sender only as an entry in its action record, as the withdrawals of 0012/FR-005 do today.
- A withdraw or an edit must act on one exact entry, also when two entries hold the same text, and must notice that another window changed the entry first. Each entry therefore gets an entry id and a version (Key entities).
- This change wakes no agent. 0018 A10 keeps waking on a directive, a report, or an agent request out of scope.

## Terms

| Term | Meaning |
|---|---|
| Agent, background server, CLI, action record, status | As defined in 0001. The statuses are `starting`, `working`, `waiting for input`, `exited`, `failed`, `stopped`, `interrupted`, and `asleep` (0001/FR-014). |
| Parent agent, directive | As defined in 0002. |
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
| Waiting list | The list of FR-001 in the target's Details tab. |
| The wait reasons | The reasons of FR-002 that the waiting list shows for each entry. Later changes may add to them. |
| Being typed | The office has begun to type the entry, or, for a task directive, has begun the steps of 0052/FR-002, and has not yet finished it. |

## User stories

### US1: See what waits for an agent and why (Priority: P1)

The person opens an agent and sees every entry that waits in its queue, in order, with who sent it, when, and why it waits.

**Why this priority:** without the list, the person cannot find out why a directive has not arrived, and cannot choose which entry to withdraw. Every other story needs it.

**Independent test:** a lead sends 3 directives to a member that works on a turn. The person opens the member's Details tab and reads 3 lines in the order sent: place 1 "the agent works on a turn", places 2 and 3 "waits behind 1 entry" and "waits behind 2 entries", each with the lead's name, the accept time, the age, and the start of the text.

**Scenarios:**

1. Given a member with no waiting entries, When the person opens its Details tab, Then the waiting list says "No directives or reports wait for this agent."
2. Given a member that works on a turn, When its lead sends a directive, Then within 2 seconds the member's waiting list shows a new line at the end of the list with its place, the kind "directive", the lead's name, the accept time, the age, the first 80 characters of the text, and the wait reason "the agent works on a turn".
3. Given a waiting entry whose text is longer than 80 characters, When the person reads its line, Then the line shows the first 80 characters in visible form with an ellipsis, and When the person asks for the whole text, Then the list shows the whole text in visible form.
4. Given the head entry, When the office begins to type it, Then its wait reason changes to "being typed" within 2 seconds, and When it leaves the queue, Then the line goes away and each later entry moves up one place.
5. Given the queue of a lead holds a `question` report of a member, the end notice of a temp, and a scheduled directive, When the person reads the lead's waiting list, Then the lines show the kinds "report (question)", "end notice", and "scheduled directive", with the member's name, the temp's name, and the schedule's name as the senders.
6. Given a member that shows `starting` while 1 entry waits for it, When the person reads its waiting list, Then the head entry shows "the agent does not run: starting".
7. Given the office cannot read the queue for the list, When the person opens the Details tab, Then the list shows "Loading waiting entries" and then "The waiting list could not be read" with Retry, and When Retry succeeds, Then the list shows the entries.

### US2: Withdraw or correct a waiting entry (Priority: P1)

The person takes back a wrong entry, or corrects its text, before the office types it.

**Why this priority:** a wrong directive that waits will be typed later without a person present. Today the person must stop the target or set a hold to prevent it, which also stops every other entry.

**Independent test:** a lead sends 2 directives to a working member. The person withdraws the first and changes the text of the second. When the member waits for input, only the new text of the second directive is typed, and the lead's and the member's action records show one withdrawal and one edit, each with the person as actor.

**Scenarios:**

1. Given a waiting directive at place 1 of 3, When the person withdraws it and confirms, Then the office types no character of it, the other 2 entries move to places 1 and 2, and the lead's and the member's action records get one entry each with the text and the reason "withdrawn by the person", with the person as actor.
2. Given a waiting directive, When the person changes its text to a valid new text and saves, Then the entry keeps its place and its accept time, the list shows the new text within 2 seconds, a save from a second window that showed the old text is refused (FR-005), and when the entry is typed, only the new text is typed.
3. Given a waiting directive, When the person saves a blank text or a text of 8,193 characters, or pastes a text with a line break into the edit field, Then the office refuses the edit, names the rule, and keeps the old text.
4. Given a waiting report or end notice, When the person opens its actions, Then only withdraw is offered.
5. Given a waiting scheduled directive, When the person changes its text, Then the new text is used for this run only, and the schedule keeps its text for later runs.
6. Given the person opened the edit of an entry, When the office begins to type that entry before the person saves, Then the save is refused with the reason that the typing has begun, and nothing changes.
7. Given the office or the target is on hold, When the person withdraws or edits an entry, Then the hold does not refuse it.
8. Given the objective of a temp waits, When the person chooses to withdraw it, Then the confirmation says that the temp then has no job until its idle limit ends it.
9. Given a waiting scheduled directive, When the person withdraws it, Then the schedule's history shows the run as `withdrawn`, the person gets no schedule notification for it, and the next run of the schedule is not skipped as "previous run still waiting".
10. Given two waiting directives with the same text, When the person withdraws the second, Then the first stays and is typed, and only the second leaves the queue.

## Requirements

### ADDED

- **FR-001** (US1): WHILE an agent is selected and its Details tab shows (0031/FR-005), THE SYSTEM SHALL show the waiting list of that agent's queue: one line per waiting entry, in queue order, each with its place from 1, its entry kind (for example directive, task directive with its task id, report with its report kind, temp objective, end notice, or scheduled directive), its sender (the agent's or the temp's name, the schedule's name, or "the person"), the time accepted and the age, the first 80 characters of the text in visible form, with an ellipsis when shortened and the whole text in visible form on demand, and its wait reason (FR-002); THE SYSTEM SHALL show each change of the queue in the list within 2 seconds; WHILE the list loads, THE SYSTEM SHALL show "Loading waiting entries"; IF the list cannot be read, THEN THE SYSTEM SHALL show "The waiting list could not be read" with a Retry action; and WHILE the queue is empty, THE SYSTEM SHALL show "No directives or reports wait for this agent."
- **FR-002** (US1): THE SYSTEM SHALL show as the wait reason of the head entry "being typed" WHILE the office types it; otherwise, WHILE the target's status is `working` or `waiting for input`, the first condition of 0012/FR-002 that does not hold, in words: "the agent works on a turn", "a person typed in the last 30 seconds", "unsent person text waits", "pending office text waits", "a question shows on the screen", "a permission ask is open", or "a compaction runs", and "ready to be typed" when every condition holds; and WHILE the target has another status, "the agent does not run: " followed by its status (for example `starting`); and THE SYSTEM SHALL show as the wait reason of every other entry "waits behind 1 entry" at place 2 and "waits behind <n> entries" at a later place, where n is its place minus 1.
- **FR-003** (US2): WHEN the person withdraws a waiting entry of any kind and confirms, THE SYSTEM SHALL remove that entry, found by its entry id, from the queue without typing any part of it, move each later entry up one place, and record the withdrawal with the text and the reason "withdrawn by the person", with the person as actor: in the sender's and the target's action records for a directive, a task directive, or a temp objective of an agent; in the sender's and the parent's action records for a report (as 0015/FR-009); in the parent's action record for an end notice; in the target's action record only for a temp objective of the person; for a scheduled directive or a temp objective of a schedule run (0034/FR-002), in one entry with the person as actor and the schedule named, which is the action record entry of that run result (0025/FR-012) and also settles the run result as `withdrawn` in the schedule's history; and, for a kind that a later change adds, in the action records that the later change names for it.
- **FR-004** (US2): THE SYSTEM SHALL offer an edit only for the kinds that allow an edit: a directive, a task directive (its text only), a temp objective, a scheduled directive (for this run only, while the schedule keeps its text), and each kind that a later change names as editable; THE SYSTEM SHALL take the new text in a one-line field that takes no line break, so that a pasted line break is refused; WHEN the person saves a new text, THE SYSTEM SHALL check it against the text rules of a directive: not blank, at most 8,192 characters, and no control character (C0, DEL, or C1); IF the new text breaks a rule, THEN THE SYSTEM SHALL refuse the edit, name the rule, and keep the old text; otherwise THE SYSTEM SHALL replace the text, raise the version by 1, keep the entry id, place, accept time, task id, task name, and each attribute that a later change adds to the kind, and record the old and the new text with the person as actor, in the same action records as FR-003; and THE SYSTEM SHALL offer only withdraw, and no edit, for a report or an end notice.
- **FR-005** (US2): THE SYSTEM SHALL apply a withdraw or an edit of the person only to the entry, in the state, that the person's waiting list showed; IF the typing of that entry has begun, that entry no longer waits, or it changed after the list showed it (an edit raises its version), THEN THE SYSTEM SHALL refuse the withdraw or the edit, say which of these three happened ("the typing has begun", "the entry has left the queue", or "the entry changed after the list showed it"), change nothing, and show the current state of the queue in the waiting list.

### MODIFIED

- **0025/FR-011** (US3): WHEN a run ends `skipped` because its target does not run, `failed`, `refused` for a reason other than a hold, `unsubmitted`, or `withdrawn` for a reason other than a stop of the background server or a withdrawal by the person (0058/FR-003), or WHEN the system switches a schedule off under FR-010, THE SYSTEM SHALL notify the person with the schedule's name, its target, the run result, and the reason, and SHALL add no further such notification for that schedule until a run of it succeeds; THE SYSTEM SHALL add no Needs you item for a schedule notification; and WHEN the person opens a schedule notification, THE SYSTEM SHALL show that schedule in the schedules view, or the schedules view itself for a notification of missed runs (FR-006), and SHALL open no terminal. (modified by 0058)
- **0025/FR-012** (US1, US2, US3): THE SYSTEM SHALL add each run result and each schedule-made action, refusal, unsubmitted directive, and withdrawal to the action record once, with the schedule as the actor, named by its name and its id, in the target's details, where for a run of a new-temp schedule (0034) the target is the temp that the run created, or the schedule's parent when the run created no temp; SHALL add each save, edit, switch, Run now, and delete of a schedule with the person as the actor, in the details of its target while the target exists, or of its parent for a new-temp schedule; and SHALL keep the last 20 run results of each schedule in its history, newest first, each with its due time, the time the run started, whether it was due or Run now, the result, the reason, and, for a run that created a temp, the temp's name and id; except the run result that a withdrawal by the person settles, which 0058/FR-003 records with the person as actor. (modified by 0034 and 0058)

### PRESERVED

- **PB-1:** The queue rules of 0012 stay as they are: one queue per target, typed in accept order, one entry at a time, only under the delivery conditions, Enter only when the text shows, the answer to the sender (submitted, waits with its place, or left unsubmitted), the cap of 20 entries, the 10-minute limit, and the withdrawals (0012/FR-001 to 0012/FR-005). Reports keep their places: at most one waiting report per sender and at most 10 reports per queue (0015/FR-010).
- **PB-2:** A withdraw or an edit by the person is a person action: no hold refuses it, and it counts toward no rate limit or automatic hold (0007/PB-1, 0018/PB-3).
- **PB-3:** Agents get no view of the queue and no request for it (0015/PB-7). An agent request to read, withdraw, or edit a waiting entry is refused and recorded as every other request that an agent may not make (0002/FR-009). The subtree read carries no queue content (0014/FR-001 to 0014/FR-003 unchanged).
- **PB-4:** The task line shows the text of the last submitted directive (0012/PB-3). A withdrawn entry never changes it; an edited entry changes it only when it is submitted, and then with its new text.
- **PB-5:** The office writes nothing in a CLI's configuration (0001/FR-021), and no office data leaves the machine (0001/FR-005).
- **PB-6:** This change does not change 0018/FR-005.

## User experience

- **Flow:** the person opens an agent and switches to its Details tab. The waiting list shows under the details of 0031/FR-005. Each line offers "Show whole text", "Withdraw", and, for the kinds that FR-004 allows, "Edit". Withdraw asks one confirmation that shows the place, kind, sender, and start of the text of the entry; for a temp objective, the confirmation also says that the temp then has no job until its idle limit ends it (0020/FR-004). Edit opens the whole text in a one-line field with Save and Cancel; Save applies FR-004 and FR-005.
- **States:**
  - Loading: "Loading waiting entries" (FR-001; US1 scenario 7).
  - Error: "The waiting list could not be read", with Retry (FR-001; US1 scenario 7).
  - Entries wait: one line per entry with place, kind, sender, accept time, age, start of the text, and wait reason (FR-001, FR-002; US1 scenarios 2, 3, 5).
  - Empty: "No directives or reports wait for this agent." (FR-001; US1 scenario 1).
  - Being typed: the head line says "being typed" and its Withdraw and Edit are not offered (FR-002, FR-005; US1 scenario 4).
  - Target does not run: the head line says "the agent does not run: " with the status (FR-002; US1 scenario 6).
  - Edit refused by a text rule: the field keeps the person's new text, names the rule, and the entry keeps its old text (FR-004; US2 scenario 3).
  - Withdraw or edit refused by a change: the message names which of the three changes of FR-005 happened, and the list shows the current queue (FR-005; US2 scenario 6).
- **No design link:** the change adds a list with three actions to the existing Details tab. The plan adds a fixed design if it needs one.
- **Accessibility:** every value shows as text, never only as color or an icon (0001/FR-028). The list, its actions, the confirmation, and the edit field work with the keyboard alone. A screen reader reads, for each line, the place, the kind, the sender, the age, and the wait reason. When the focused line leaves the list, the focus moves to the next line, or to the list heading when no line follows. Changes of the list are not announced; only a refusal of FR-004 or FR-005 and the result of the person's own withdraw or edit are announced. In the edit field, a bidirectional format character shows as a visible sign and stays in the text unless the person deletes it.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting entry (extends the 0012 Waiting directive) | One item that the office accepted for a target's queue and has not typed. | entry id, version, entry kind, sender and the sender's name at accept time, target, text, report kind, task id and task name, schedule run, accept time, place, typing begun (yes or no) | Identified by its entry id, which an edit keeps; an edit raises the version. Belongs to one target's queue until it is typed or withdrawn. |
| Action record entry (extends 0002) | One recorded action. | adds the actions: withdrawn by the person, edited (old and new text) | Shows in the details of the agents that FR-003 and FR-004 name. |
| Run result (extends 0025) | What one run of a schedule did. | adds the reason: withdrawn by the person (`withdrawn`, with no notification) | One per run; settles the `waiting` result that a withdrawal by the person ends (FR-003, MODIFIED 0025/FR-011). |

## Success criteria

- **SC-001:** With a lead and a member that both work on a turn, and the rate limit "directives sent to one target agent" set to 10 (0007 A3) so that no entry is refused, 20 entries are sent within 60 seconds: 4 directives from the lead to the member, 4 scheduled directives from 4 different schedules to the member, 4 reports from 4 different members to the lead, 4 end notices of 4 different temps of the lead, and 4 temp objectives, each in the queue of its own new temp. 20 of 20 show in the waiting list of their target within 2 seconds while they wait, each with its place, kind, sender, age, and wait reason.
- **SC-002:** Of 20 entries set up as in SC-001 that the person withdraws while they wait, 0 characters are typed into a target's terminal, 20 of 20 withdrawals show in every action record that FR-003 names, with the text, the reason, and the person as actor, the 4 runs of the scheduled directives show `withdrawn` (4 of 4), and the person gets 0 schedule notifications for them.
- **SC-003:** Of 10 entries that the person edits, 10 of 10 are typed with the new text only, 0 characters of an old text are typed, and 10 of 10 action records hold the old and the new text.
- **SC-004:** Of 15 withdraws or edits on an entry that is being typed, has left the queue, or was changed in a second window (5 of each), 15 of 15 are refused with the right one of the three reasons, and 0 entries change.
- **SC-005:** With the keyboard alone, the person reads, withdraws, and edits entries in 3 agents' waiting lists with 0 pointer actions, and a screen reader reads the place, kind, sender, age, and wait reason of 10 of 10 lines.
- **SC-006:** Of 10 agent requests to read, withdraw, or edit a waiting entry, 10 are refused, 10 refusals are recorded as 0002/FR-009 requires, and 0 entries change.
- **SC-007:** Of 10 withdrawals of one of two waiting entries with the same text, 10 of 10 remove only the chosen entry, and the other entry is typed once.

## Edge cases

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

## Assumptions

- **A1:** The person is the only actor who can withdraw or edit, and the person has full rights in the desktop app, as for every person action (0007/PB-1).
- **A2:** An edit of a temp objective changes the objective that the temp gets, and the temps view (0020/FR-009) shows the edited objective; the action record holds both texts.
- **A3:** The task directive kind applies when 0052 has shipped. Until then, the list shows the five other kinds.
- **A4:** The waiting list belongs to the agent region and shows in every window that shows the agent's Details tab; each window shows a change within 2 seconds (FR-001).
- **A5:** A text that the person types in an edit is not agent-supplied text, so 0026/FR-012 does not replace secret values in it, as for any text that the person types in the desktop app.

## Out of scope

- Keeping waiting entries across an end of the background server or a restart of the machine: change 0063.
- Reordering entries in a queue.
- Moving an entry to another target.
- A queue view or a queue request for agents (PB-3).
- Editing a report or an end notice (FR-004).
- A list of the outgoing entries of a sender.
- A count badge on agent rows.
- A change of the cap of 20 entries or of the 10-minute limit.
- Waking an asleep agent for a waiting entry (0018 A10).

## Clarifications

### Session 2026-12-13

- Q: Where does the list of waiting entries show? Answer: in the target agent's Details tab, not in a separate view; there is no list of outgoing entries per sender (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: Who can withdraw or edit a waiting entry? Answer: only the person; a sender agent cannot withdraw its own waiting directive (FR-003, FR-004, PB-3). (decided on the owner's behalf; the owner may overturn it)
- Q: Can reports and end notices be withdrawn or edited? Answer: withdrawn, but not edited, because the text is the sender's words under the sender's heading (FR-004). (decided on the owner's behalf; the owner may overturn it)
- Q: How does the sender learn of a withdrawal or an edit? Answer: only through its action record, as the withdrawals of 0012/FR-005 do today; nothing is typed to the sender (FR-003, FR-004). This departs from the gap source, which said that the sender learns from the answer: agents get no events from the office (0015/PB-7), and the answer to the sender's request was given long before the person acts. (decided on the owner's behalf; the owner may overturn it)
- Q: Does a withdrawal ask for a confirmation? Answer: yes, one confirmation that shows the place, kind, sender, and start of the text, because a withdrawal cannot be undone (FR-003, User experience). (decided on the owner's behalf; the owner may overturn it)
- Q: Does the person get a schedule notification when the person withdraws a scheduled directive? Answer: no; the person did it, so 0025/FR-011 notifies for no withdrawal by the person (MODIFIED 0025/FR-011). (decided on the owner's behalf; the owner may overturn it)
- Q: With MODIFIED 0025/FR-011, the spec had 11 entries. Is it split? Answer: yes; keeping entries across a restart (the earlier US3) moves to change 0063, and this change keeps the list, the withdraw, and the edit. (decided on the owner's behalf; the owner may overturn it)
- Q: How does a withdraw or an edit name one exact entry? Answer: by an entry id that an edit keeps, and a version that an edit raises; the office refuses a withdraw or an edit whose version is no longer current (FR-005, Key entities). (decided on the owner's behalf; the owner may overturn it)

## Deviations

- **The entry that is being typed counts as place 1 (FR-001, FR-002, PB-1) (2026-12-13).** In the list, and in the place that a sender is answered, the entry that is being typed is place 1. While one entry is typed, the list can show 21 lines where the Edge cases row for 20 entries says 20, and a sender whose directive goes behind it is answered a place that is one more than before this change. Reason: the list must match what the delivery loop does, and the cap of 20 and the report share stay as they are (PB-1) because they count only the waiting entries. The product owner may reverse this.
- **The sender of a temp objective that the office made shows as "the office" (FR-001) (2026-12-13).** The sender list of FR-001 does not name the office. Reason: the office makes some temp objectives itself, and "the person" would be wrong for them. The product owner may reverse this.
- **The paste guard cannot stop every input path (FR-004) (2026-12-13).** The edit field refuses a pasted or dropped line break, but a dictated "new line" on macOS and a similar command of an input method are not covered, because a one-line input handles them itself. Reason: a one-row text area would cover every path, at a cost for screen readers. The product owner may reverse this.
- **An unknown reason code shows as `waits: <code>` (FR-002) (2026-12-13).** FR-002 does not list this text. Reason: a later change can add a reason code on the server before its text reaches the desktop, and the line must not be dropped. The product owner may reverse this.
- **The change shipped into the capability `directive-delivery` (2026-12-13).** The change named the capability `agent-hierarchy`. The merge would have passed the limit of 30 requirements there, so change 0012 and this change went into the new capability `directive-delivery` (approved 2026-12-13). The product owner may reverse this.
