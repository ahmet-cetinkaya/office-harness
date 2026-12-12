---
status: draft
shape: full
capability: agent-hierarchy
supersedes: 0012/FR-005
---

# 0058: See and withdraw waiting directives, and keep them across a restart

## Intent

Directives, reports, temp objectives, end notices, and scheduled directives that wait in an agent's queue are invisible today (0012 A7). The only way to stop one is to stop the target or to set a hold. A crash of the background server drops them with no record (0012 A4), and a normal stop withdraws them all, so a restart loses every waiting directive, although the person usually resumes the agents some minutes later (0013). With 12 to 30 agents, the person cannot see why a lead's directive has not arrived, and cannot take back a wrong one. This change shows the waiting entries of each agent with the reason that each one waits, lets the person withdraw any entry and correct the text of most kinds, and keeps the entries across a stop, a crash, or a restart of the machine, so that they arrive once, in order, when the target runs again.

## Context

- This change extends the capability `agent-hierarchy` ([living spec](../../agent-hierarchy/SPEC.md)): the queue of safe delivery (0012). It modifies 0012/FR-005 so that a normal stop of the background server keeps the waiting entries, and an `interrupted` target keeps them (MODIFIED below).
- It reverses two lines of 0012 Out of scope: "A view of waiting directives, and withdrawing one directive by hand (A7)" and "Keeping waiting directives across a restart of the background server (A4)". 0012 A4 and A7 no longer hold; the 0012 Key entity "Waiting directive" no longer lives only while the background server runs (Key entities below).
- One queue per target holds every kind of office text in accept order (0012/FR-001): a directive of a parent agent (0002), a report to a parent (0015/FR-004), the objective of a temp (0020/FR-001), the end notice of a temp (0020/FR-007, in the report places of 0015/FR-010), and a scheduled directive (0025, whose sender is a schedule). Change 0052 (approved, not shipped) adds the task directive: a directive with a task id and a task name, which 0052/FR-002 delivers in several steps.
- Directive text has no control character at all, and a report is one line in visible form (0015/FR-003). So the waiting list and the edit field are one line per entry.
- After a server stop, the agents that ran show `interrupted`, and nothing starts without an explicit action (0001/FR-004). The target then runs again by the person's start, a resume in bulk (0013/FR-003), a continue of a session (0001/FR-025), a new task (0001/FR-024), or an agent-made start (0002/FR-008). An `interrupted` agent is not asleep, so a wake does not apply to it.
- A run of a schedule keeps the result `waiting` while its scheduled directive, or the objective of the temp that it created (0034/FR-002), waits in a queue, and 0025/FR-008 skips each later run of that schedule until the result settles (0025/FR-009). Each way that this change ends an entry therefore settles the run result: a withdrawal (FR-003), a cut-off (FR-006), and a loss (FR-008). Because a stop no longer withdraws, the exception "withdrawn for a reason other than a stop of the background server" of 0025/FR-011 no longer occurs.
- Agents never get events from the office; the answer to a request is the only thing that they get back (0015/PB-7). So a withdrawal or an edit reaches the sender only as an entry in its action record, as the withdrawals of 0012/FR-005 do today.
- This change wakes no agent. 0018 A10 keeps waking on a directive, a report, or an agent request out of scope, and 0018/FR-005 still withdraws the directives and reports of an agent that goes to sleep.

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
| Sender | Who put the entry in the queue: the agent that sent a directive or a report, the creator of a temp for its objective (the person, an agent, or a schedule), the temp for its end notice, or the schedule for a scheduled directive. |
| Place | The position of an entry in its queue, from 1 at the head. |
| Waiting list | The list of FR-001 in the target's Details tab. |
| The wait reasons | The reasons of FR-002 that the waiting list shows for each entry. Later changes may add to them. |
| Being typed | The office has begun to type the entry, or, for a task directive, has begun the steps of 0052/FR-002, and has not yet finished it. |
| Kept entry | A waiting entry that the office keeps across an end of the background server (FR-006). |
| Cut off | An entry whose typing had begun when the background server ended, so that the office does not know how much of it reached the terminal (the same term as 0052/FR-010). |
| Runs again | A target that showed `interrupted` changes to `working` or `waiting for input` after any start: the person's start, a resume (0013/FR-003), a continue (0001/FR-025), a new task (0001/FR-024), or an agent-made start (0002/FR-008). |
| Office record | The record of actions that have no target agent, beside the office hold control (0007 A11). |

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
6. Given a member that shows `interrupted` after a server restart and has 2 kept entries, When the person reads its waiting list, Then the head entry shows "the agent does not run: interrupted".
7. Given the office cannot read the queue for the list, When the person opens the Details tab, Then the list shows "Loading waiting entries" and then "The waiting list could not be read" with Retry, and When Retry succeeds, Then the list shows the entries.

### US2: Withdraw or correct a waiting entry (Priority: P1)

The person takes back a wrong entry, or corrects its text, before the office types it.

**Why this priority:** a wrong directive that waits will be typed later without a person present. Today the person must stop the target or set a hold to prevent it, which also stops every other entry.

**Independent test:** a lead sends 2 directives to a working member. The person withdraws the first and changes the text of the second. When the member waits for input, only the new text of the second directive is typed, and the lead's and the member's action records show one withdrawal and one edit, each with the person as actor.

**Scenarios:**

1. Given a waiting directive at place 1 of 3, When the person withdraws it and confirms, Then the office types no character of it, the other 2 entries move to places 1 and 2, and the lead's and the member's action records get one entry each with the text and the reason "withdrawn by the person", with the person as actor.
2. Given a waiting directive, When the person changes its text to a valid new text and saves, Then the entry keeps its place and its accept time, the list shows the new text within 2 seconds, and when the entry is typed, only the new text is typed.
3. Given a waiting directive, When the person saves a blank text, a text of 8,193 characters, or a text with a line break, Then the office refuses the edit, names the rule, and keeps the old text.
4. Given a waiting report or end notice, When the person opens its actions, Then only withdraw is offered.
5. Given a waiting scheduled directive, When the person changes its text, Then the new text is used for this run only, and the schedule keeps its text for later runs.
6. Given the person opened the edit of an entry, When the office begins to type that entry before the person saves, Then the save is refused with the reason that the typing has begun, and nothing changes.
7. Given the office or the target is on hold, When the person withdraws or edits an entry, Then the hold does not refuse it.
8. Given the objective of a temp waits, When the person chooses to withdraw it, Then the confirmation says that the temp then has no job until its idle limit ends it.
9. Given a waiting scheduled directive, When the person withdraws it, Then the schedule's history shows the run as `withdrawn`, and the next run of the schedule is not skipped as "previous run still waiting".

### US3: Waiting entries survive a restart or a crash (Priority: P2)

When the background server stops, crashes, or the machine restarts, the waiting entries stay, and they arrive once, in order, after the person starts the agents again.

**Why this priority:** US1 and US2 have value on their own while the server runs. A restart is less frequent than a wrong directive, but today it loses every waiting entry, and a crash loses them with no record.

**Independent test:** a lead sends 3 directives to a working member. The background server is killed. After the next start, the member shows `interrupted`, and its waiting list shows the 3 entries. The person resumes the member, and the 3 directives are typed once each, in the order sent.

**Scenarios:**

1. Given 3 waiting entries for a member, When the background server stops normally and starts again, Then the 3 entries are in the member's queue in the same order, and the member's action record has one entry that says 3 entries were kept.
2. Given kept entries for an `interrupted` member, When the person does not start it, Then the office types nothing into its terminal and starts nothing.
3. Given kept entries for an `interrupted` member, When the person resumes it, Then the office types the entries in order under the delivery conditions, each one once.
4. Given the office was typing an entry when the background server crashed, When the server starts again, Then the office does not type that entry again, and records it as cut off, with its text, in the action records that FR-003 names for its kind; for a scheduled directive, the run result becomes `unsubmitted`.
5. Given kept entries whose target has not run again 24 hours after the first server start since it last ran, When the 24 hours end, Then the office withdraws them with the reason that the target did not run again within 24 hours.
6. Given a kept entry that the office cannot read at the start, When the server starts, Then the office types no part of it, records how many entries were lost, removes the unreadable entry, and notifies the person once.
7. Given the sender got the answer that its directive waits, When the background server is killed 1 second later, Then the directive is in the target's queue at the next start.

## Requirements

### ADDED

- **FR-001** (US1): WHILE an agent is selected and its Details tab shows (0031/FR-005), THE SYSTEM SHALL show the waiting list of that agent's queue: one line per waiting entry, in queue order, each with its place from 1, its entry kind (for example directive, task directive with its task id, report with its report kind, temp objective, end notice, or scheduled directive), its sender (the agent's or the temp's name, the schedule's name, or "the person"), the time accepted and the age, the first 80 characters of the text in visible form, with an ellipsis when shortened and the whole text in visible form on demand, and its wait reason (FR-002); THE SYSTEM SHALL show each change of the queue in the list within 2 seconds; WHILE the list loads, THE SYSTEM SHALL show "Loading waiting entries"; IF the list cannot be read, THEN THE SYSTEM SHALL show "The waiting list could not be read" with a Retry action; and WHILE the queue is empty, THE SYSTEM SHALL show "No directives or reports wait for this agent."
- **FR-002** (US1): THE SYSTEM SHALL show as the wait reason of the head entry "being typed" WHILE the office types it; otherwise, WHILE the target's status is `working` or `waiting for input`, the first condition of 0012/FR-002 that does not hold, in words: "the agent works on a turn", "a person typed in the last 30 seconds", "unsent person text waits", "pending office text waits", "a question shows on the screen", "a permission ask is open", or "a compaction runs", and "ready to be typed" when every condition holds; and WHILE the target has another status, "the agent does not run: " followed by its status (for example `interrupted` or `starting`); and THE SYSTEM SHALL show as the wait reason of every other entry "waits behind 1 entry" at place 2 and "waits behind <n> entries" at a later place, where n is its place minus 1.
- **FR-003** (US2): WHEN the person withdraws a waiting entry of any kind and confirms, THE SYSTEM SHALL remove it from the queue without typing any part of it, move each later entry up one place, and record the withdrawal with the text and the reason "withdrawn by the person", with the person as actor: in the sender's and the target's action records for a directive, a task directive, or a temp objective of an agent; in the sender's and the parent's action records for a report (as 0015/FR-009); in the parent's action record for an end notice; in the target's action record only for a temp objective of the person; and, for a scheduled directive or a temp objective of a schedule run (0034/FR-002), once in the target's action record and as a `withdrawn` run result in the schedule's history, as 0012/FR-005 records it.
- **FR-004** (US2): THE SYSTEM SHALL offer an edit only for the kinds that allow an edit: a directive, a task directive (its text only), a temp objective, and a scheduled directive (for this run only, while the schedule keeps its text); THE SYSTEM SHALL take the new text in a one-line field that takes no line break; WHEN the person saves a new text, THE SYSTEM SHALL check it against the text rules of a directive: not blank, at most 8,192 characters, and no control character (C0, DEL, or C1); IF the new text breaks a rule, THEN THE SYSTEM SHALL refuse the edit, name the rule, and keep the old text; otherwise THE SYSTEM SHALL replace the text, keep the entry's place, accept time, task id, and task name, and record the old and the new text with the person as actor, in the same action records as FR-003; and THE SYSTEM SHALL offer only withdraw, and no edit, for a report or an end notice.
- **FR-005** (US2): IF the typing of the entry has begun, the entry has left the queue, or its text changed after the person's waiting list showed it, THEN THE SYSTEM SHALL refuse the person's withdraw or edit, say which of these three happened, change nothing, and show the current state of the queue in the waiting list.
- **FR-006** (US3): THE SYSTEM SHALL keep every waiting entry, with its target, sender, entry kind, text, report kind, task id and task name, schedule run, accept time, place, the time already counted toward the 10-minute limit of 0012/FR-005, and whether its typing has begun, across a normal stop of the background server, a crash of it, and a restart of the machine, in the same order; THE SYSTEM SHALL make the kept entries readable only by the OS user who owns the office, as 0001/FR-009 does for the office token and the stored terminal output, SHALL keep each text after the replacement of 0026/FR-012, SHALL remove the kept text of an entry when the entry leaves the queue, and SHALL remove each entry that it cannot read after FR-008 records the count; THE SYSTEM SHALL type each entry at most once; and IF an entry was being typed when the background server ended, also after a normal stop, THEN THE SYSTEM SHALL not type it again, SHALL record it once at the next start as cut off, with its text, in the action records that FR-003 names for its entry kind, and, for a task directive, with its task id (once also when 0052/FR-010 records it), and, for a scheduled directive or a temp objective of a schedule run (0034/FR-002), SHALL change the run's `waiting` result to `unsubmitted` with the reason that the background server ended during typing.
- **FR-007** (US3): WHEN the background server starts with kept entries, THE SYSTEM SHALL first withdraw, with the reason and as 0012/FR-005 records a withdrawal, each kept entry for which one of these now holds: for a directive, the target is no longer the sender's descendant; for a report, the sender is no longer a child of the parent, except a report or end notice of a temp that the system ended (0015/FR-005); or a hold would refuse it; THE SYSTEM SHALL record in each target's action record one entry with the number of entries kept, and SHALL keep the other entries of a target that does not run in its queue until the target runs again; WHILE such a target does not run because the background server ended, THE SYSTEM SHALL not count the 10-minute limit of 0012/FR-005, and SHALL go on with the count from the time already counted when the target runs again; and IF the target has not run again 24 hours after the first server start since the target last ran, also across later restarts, THEN THE SYSTEM SHALL withdraw its kept entries, as 0012/FR-005 records a withdrawal, with the reason that the target did not run again within 24 hours.
- **FR-008** (US3): IF the system cannot read some kept entries at a start, THEN THE SYSTEM SHALL type no part of an entry that it cannot read, SHALL keep the readable entries in their order, SHALL record in each target's action record how many of its entries were lost, or in the office record when the target is unknown, SHALL change the `waiting` result of each run whose entry was lost to `withdrawn` with the reason that the entry could not be read, and SHALL notify the person once for that start.
- **FR-009** (US2, US3): IF the background server ends at any moment after the sender got the answer that an entry waits, or after the person saw a withdrawal or an edit as done, THEN at the next start THE SYSTEM SHALL hold that entry in the queue, SHALL NOT hold the withdrawn entry, and SHALL hold the new text; and WHEN a normal stop of the background server begins, THE SYSTEM SHALL begin no new typing.

### MODIFIED

- **0012/FR-005** (US2): IF a waiting directive was not typed within 10 minutes, counted as 0058/FR-007 says, its target is `stopped`, `exited`, `failed`, or deleted, the target is no longer the sender's descendant, or a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; a target that shows `interrupted` because the background server ended keeps its waiting directives under 0058/FR-007, and a normal stop of the background server keeps them under 0058/FR-006; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history. (modified by 0025, 0058)

### PRESERVED

- **PB-1:** The queue rules of 0012 stay as they are: one queue per target, typed in accept order, one entry at a time, only under the delivery conditions, Enter only when the text shows, the answer to the sender (submitted, waits with its place, or left unsubmitted), and the cap of 20 entries (0012/FR-001 to 0012/FR-004). Reports keep their places: at most one waiting report per sender and at most 10 reports per queue (0015/FR-010).
- **PB-2:** A withdraw or an edit by the person is a person action: no hold refuses it, and it counts toward no rate limit or automatic hold (0007/PB-1, 0018/PB-3).
- **PB-3:** Agents get no view of the queue and no request for it (0015/PB-7). The subtree read carries no queue content (0014/FR-001 to 0014/FR-003 unchanged).
- **PB-4:** The task line shows the text of the last submitted directive (0012/PB-3). A withdrawn entry never changes it; an edited entry changes it only when it is submitted, and then with its new text.
- **PB-5:** The office writes nothing in a CLI's configuration (0001/FR-021), and no office data leaves the machine (0001/FR-005).
- **PB-6:** 0018/FR-005 is unchanged: a directive or a report that still waits in the queue of an agent that goes to sleep is withdrawn with the reason that the receiver is asleep, and a directive or a report to an asleep agent is refused.
- **PB-7:** After a server stop, nothing starts without an explicit action (0001/FR-004). A kept entry starts and wakes no agent.

## User experience

- **Flow:** the person opens an agent and switches to its Details tab. The waiting list shows under the details of 0031/FR-005. Each line offers "Show whole text", "Withdraw", and, for the kinds that FR-004 allows, "Edit". Withdraw asks one confirmation that shows the place, kind, sender, and start of the text of the entry; for a temp objective, the confirmation also says that the temp then has no job until its idle limit ends it (0020/FR-004). Edit opens the whole text in a one-line field with Save and Cancel; Save applies FR-004 and FR-005.
- **States:**
  - Loading: "Loading waiting entries" (FR-001; US1 scenario 7).
  - Error: "The waiting list could not be read", with Retry (FR-001; US1 scenario 7).
  - Entries wait: one line per entry with place, kind, sender, accept time, age, start of the text, and wait reason (FR-001, FR-002; US1 scenarios 2, 3, 5).
  - Empty: "No directives or reports wait for this agent." (FR-001; US1 scenario 1).
  - Being typed: the head line says "being typed" and its Withdraw and Edit are not offered (FR-002, FR-005; US1 scenario 4).
  - Kept after a restart: the head line says "the agent does not run: interrupted" (FR-002, FR-007; US1 scenario 6).
  - Edit refused by a text rule: the field keeps the person's new text, names the rule, and the entry keeps its old text (FR-004; US2 scenario 3).
  - Withdraw or edit refused by a change: the message names which of the three changes of FR-005 happened, and the list shows the current queue (FR-005; US2 scenario 6).
  - Entries lost at a start: one notification, and the count in the action record or the office record (FR-008; US3 scenario 6).
- **No design link:** the change adds a list with three actions to the existing Details tab. The plan adds a fixed design if it needs one.
- **Accessibility:** every value shows as text, never only as color or an icon (0001/FR-028). The list, its actions, the confirmation, and the edit field work with the keyboard alone. A screen reader reads, for each line, the place, the kind, the sender, the age, and the wait reason. When the focused line leaves the list, the focus moves to the next line, or to the list heading when no line follows. Changes of the list are not announced; only a refusal of FR-004 or FR-005 and the result of the person's own withdraw or edit are announced. In the edit field, a bidirectional format character shows as a visible sign and stays in the text unless the person deletes it.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting entry (extends the 0012 Waiting directive) | One item that the office accepted for a target's queue and has not typed. | entry kind, sender and the sender's name at accept time, target, text, report kind, task id and task name, schedule run, accept time, place, time counted toward the 10-minute limit, typing begun (yes or no), edited (yes or no) | Belongs to one target's queue until it is typed, withdrawn, cut off, or lost. Kept across an end of the background server and a restart of the machine, readable only by the owner (FR-006). |
| Action record entry (extends 0002) | One recorded action. | adds the actions: withdrawn by the person, edited (old and new text), cut off, kept at start (count), lost at start (count), withdrawn because the target did not run again within 24 hours | Shows in the details of the agents that FR-003, FR-006, FR-007, and FR-008 name. A lost count whose target is unknown shows in the office record (FR-008). |
| Run result (extends 0025) | What one run of a schedule did. | adds the reasons: withdrawn by the person, the background server ended during typing (`unsubmitted`), the entry could not be read (`withdrawn`), the target did not run again within 24 hours (`withdrawn`) | One per run; settles each `waiting` result that this change ends (FR-003, FR-006, FR-007, FR-008). |

## Success criteria

- **SC-001:** With a lead and a member that both work on a turn, 20 entries are sent: 4 directives from the lead to the member, 4 scheduled directives from 4 different schedules to the member, 4 reports from 4 different members to the lead, 4 end notices of 4 different temps of the lead, and 4 temp objectives, each in the queue of its own new temp. 20 of 20 show in the waiting list of their target within 2 seconds while they wait, each with its place, kind, sender, age, and wait reason.
- **SC-002:** Of 20 entries set up as in SC-001 that the person withdraws while they wait, 0 characters are typed into a target's terminal, 20 of 20 withdrawals show in every action record that FR-003 names, with the text, the reason, and the person as actor, and the 4 runs of the scheduled directives show `withdrawn` (4 of 4).
- **SC-003:** Of 10 entries that the person edits, 10 of 10 are typed with the new text only, 0 characters of an old text are typed, and 10 of 10 action records hold the old and the new text.
- **SC-004:** Of 15 withdraws or edits on an entry that is being typed, has left the queue, or was changed in a second window (5 of each), 15 of 15 are refused with the right one of the three reasons, and 0 entries change.
- **SC-005:** Across 10 restarts of the background server (5 normal stops and 5 forced kills of its process), each with 5 waiting entries for each of 3 targets, with no hold and no change of the tree, 15 of 15 kept entries per restart, cut-off entries excepted, are typed once, in their order, after their target runs again; 0 are withdrawn, and 0 are typed before their target runs again.
- **SC-006:** Of 10 forced kills of the background server during the typing of an entry, 10 of 10 entries are recorded as cut off at the next start, and 0 are typed again.
- **SC-007:** Of 5 starts with at least 1 kept entry that cannot be read, 0 of those entries are typed, the person gets exactly 1 notification per start, 5 of 5 starts record the number of lost entries, and 0 schedules keep a `waiting` run for a lost entry.
- **SC-008:** Of 10 targets that do not run again after a restart, 10 of 10 have their kept entries withdrawn and recorded within 1 minute after 24 hours, 0 are withdrawn before 24 hours, and 0 schedules keep a `waiting` run.
- **SC-009:** With the keyboard alone, the person reads, withdraws, and edits entries in 3 agents' waiting lists with 0 pointer actions, and a screen reader reads the place, kind, sender, age, and wait reason of 10 of 10 lines.
- **SC-010:** Of 20 forced kills of the background server, each within 1 second after an accept answer, a withdrawal, or an edit, 0 entries are missing at the next start, 0 withdrawn entries come back, and 0 old texts are typed.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The person withdraws the head entry while the office types it. | Concurrent | Refused: the typing has begun (FR-005). The entry is typed as before. |
| The person withdraws the head entry at the moment the target becomes ready. | Concurrent | Whichever comes first wins. If the withdrawal comes first, 0 characters are typed; if the typing comes first, the withdrawal is refused (FR-005). Never both. |
| The entry is typed while the person edits it. | Concurrent | The save is refused: the entry has left the queue (FR-005). |
| Two windows edit the same entry. | Concurrent | The first save applies; the second is refused because the text changed after its list showed it (FR-005). |
| A newer report from the same sender replaces the waiting report that the person is withdrawing (0015/FR-010). | Concurrent | The withdrawal is refused because the entry left the queue (FR-005); the newer report stays. |
| An edit to a blank text, to 8,193 characters, or with a line break or another control character (C0, DEL, or C1). | Invalid | Refused, the rule is named, and the old text stays (FR-004). |
| An edit to exactly 8,192 characters. | Boundary | Accepted (FR-004). |
| An edit of a report or an end notice. | Invalid | Not offered (FR-004). |
| The queue holds 20 entries. | Boundary | The list shows 20 lines. A withdrawal frees one place; an edit frees none (PB-1). |
| The text holds bidirectional format characters, or a report or end notice held control characters. | Invalid | The list shows only the visible form (FR-001). |
| The waiting list cannot be read. | Failure | "The waiting list could not be read" with Retry (FR-001). |
| The background server crashes while an entry is typed. | Failure | The entry is cut off: not typed again, recorded at the next start, and a schedule run becomes `unsubmitted` (FR-006). |
| A normal stop begins while the head entry waits for the delivery conditions. | Boundary | No new typing begins (FR-009); the entry is kept. |
| The kept entries are damaged or cannot be read. | Failure | No unreadable entry is typed; the count is recorded, each lost schedule run becomes `withdrawn`, the entry is removed, and the person is notified once (FR-008, FR-006). |
| A new directive goes to a target that shows `interrupted` with kept entries. | Unauthorized | Refused because the target does not run (0012/PB-1). The kept entries stay. |
| Another OS user of the machine tries to read the kept entries. | Unauthorized | Not possible: they are readable only by the owner (FR-006, 0001/FR-009). |
| The target is deleted while it has kept entries. | Boundary | Its entries are withdrawn with the reason that the target was deleted (MODIFIED 0012/FR-005). |
| The sender is deleted or moved out of the target's ancestors before a restart. | Boundary | The entries are withdrawn with the reason when that happens (0012/FR-005, 0015/FR-005), or at the next start (FR-007). |
| A hold covers the target or the office at the start, for example the resume hold of 0013/FR-005. | Unauthorized | The entries that the hold would refuse are withdrawn with the hold as the reason (FR-007, MODIFIED 0012/FR-005). |
| The target is never started again. | Boundary | Its kept entries are withdrawn after 24 hours (FR-007). |
| The server stops and starts again several times before the target runs. | Boundary | The 24 hours count from the first server start since the target last ran (FR-007). |
| A schedule's run waits as a kept entry across a restart. | Boundary | The run stays `waiting`, and later runs of that schedule are skipped as "previous run still waiting" until the entry settles (0025/FR-008, A9). |
| The temp whose objective waits is removed. | Boundary | The objective is withdrawn with the reason that the target was deleted (MODIFIED 0012/FR-005). |
| The schedule of a waiting scheduled directive is deleted. | Boundary | The entry stays and is typed when the target is ready (0025 A13). The list shows the schedule's name at the run. A withdrawal or edit is recorded in the target's action record only, because the history is gone. |
| The sender of an end notice or of a report of an ended temp no longer exists. | Boundary | The entry stays (0015/FR-005). The list shows the sender's name at accept time. |
| An agent asks to see, withdraw, or edit a waiting entry. | Unauthorized | Not possible: there is no agent request for the queue (PB-3). |

## Assumptions

- **A1:** The person is the only actor who can withdraw or edit, and the person has full rights in the desktop app, as for every person action (0007/PB-1).
- **A2:** The 10-minute limit pauses while the target does not run because the server ended: the time counted before the end stays counted, and the count goes on from the moment the target runs again. If the started target needs more than the rest of the 10 minutes, the entry is withdrawn as today.
- **A3:** The 24-hour bound is clock time from the first server start since the target last ran, so that a long absence does not deliver old directives without a person present.
- **A4:** An entry is typed at most once. When the office cannot tell how much of an entry reached the terminal, it records it as cut off and never types it again, because a duplicate directive can repeat work.
- **A5:** When some kept entries cannot be read, the readable entries stay and keep their order; the order between the lost entries and the readable ones is not known, and the record and the notification tell the person.
- **A6:** An edit of a temp objective changes the objective that the temp gets, and the temps view (0020/FR-009) shows the edited objective; the action record holds both texts.
- **A7:** The task directive kind applies when 0052 has shipped. Until then, the list shows the five other kinds.
- **A8:** The waiting list belongs to the agent region and shows in every window that shows the agent's Details tab; each window shows a change within 2 seconds (FR-001).
- **A9:** A kept run of a schedule stays `waiting` across a restart, so the later runs of that schedule are skipped under 0025/FR-008 until the kept entry is typed, withdrawn, cut off, or lost.
- **A10:** A text that the person types in an edit is not agent-supplied text, so 0026/FR-012 does not replace secret values in it, as for any text that the person types in the desktop app.

## Out of scope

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
- Q: How does the sender learn of a withdrawal or an edit? Answer: only through its action record, as the withdrawals of 0012/FR-005 do today; nothing is typed to the sender (FR-003, FR-004). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens to kept entries after a restart? Answer: they wait for the target to run again; the 10-minute limit pauses while the target does not run because the server ended; 24 hours is the upper bound (FR-007, A2, A3). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a normal stop of the background server still withdraw the waiting entries? Answer: no, a normal stop keeps them (FR-006, MODIFIED 0012/FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a withdrawal ask for a confirmation? Answer: yes, one confirmation that shows the place, kind, sender, and start of the text, because a withdrawal cannot be undone (FR-003, User experience). (decided on the owner's behalf; the owner may overturn it)

## Deviations
