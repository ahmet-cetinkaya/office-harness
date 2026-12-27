---
status: shipped
shape: full
capability: agent-hierarchy
supersedes: 0012/FR-005, 0025/FR-011
approved_by: ahmet-cetinkaya
approved_at: 2026-12-13
---

# 0063: Keep waiting directives across a restart

## Intent

A crash of the background server drops every entry that waits in an agent's queue with no record (0012 A4), and a normal stop withdraws them all, so a restart loses every waiting directive, report, temp objective, end notice, and scheduled directive, although the person usually resumes the agents some minutes later (0013). This change keeps the waiting entries across a stop, a crash, or a restart of the machine, so that they arrive once, in order, when the target runs again, and it records each entry that it cannot keep.

## Context

- This change extends the capability `agent-hierarchy` ([living spec](../../../living/agent-hierarchy/SPEC.md)): the queue of safe delivery (0012). It builds on change 0058, which shows the waiting entries (0058/FR-001), gives each one a wait reason (0058/FR-002), and lets the person withdraw (0058/FR-003) or edit (0058/FR-004) one. 0058 ships first. This change was the third story of 0058, and moved here to keep both changes within the size rule.
- It modifies 0012/FR-005 so that a normal stop of the background server keeps the waiting entries, and a target that shows `interrupted` because the server ended keeps them (MODIFIED below). It modifies 0025/FR-011 so that the lost runs of one start give one notification, not one per schedule, and drops the exception for a stop of the background server, which no longer withdraws (MODIFIED below).
- It reverses one line of 0012 Out of scope: "Keeping waiting directives across a restart of the background server (A4)". 0012 A4 no longer holds, and the 0012 Key entity "Waiting directive" no longer lives only while the background server runs (Key entities below).
- It reverses two edge cases of 0025 and one of 0034: a normal stop no longer withdraws a run's waiting directive, and after a crash a run whose directive waited in the queue is no longer recorded as `failed` with the reason that the server stopped. The shipped office marks every `waiting` run as `failed` at a start; after this change, a run whose directive or temp objective waited as a kept entry stays `waiting` (A6) and settles as FR-001 to FR-003 say. A run that still created its temp when the server ended stays `failed`, as the 0034 row says. A run that is `waiting` at a start and has no kept entry (for example an entry that no longer exists) becomes `failed` at that start as today, so that no schedule stays skipped for ever after an upgrade or a crash. A run that had no result because its target was being woken keeps the 0025 row.
- After a server stop, the agents that ran show `interrupted`, and nothing starts without an explicit action (0001/FR-004). The target then runs again by the person's start, a resume in bulk (0013/FR-003), a continue of a session (0001/FR-025), a new task (0001/FR-024), or an agent-made start (0002/FR-008). An `interrupted` agent is not asleep, so a wake does not apply to it.
- A start in a new session shows the agent's startup prompt unsubmitted (0019/PB-3), which is pending office text (0012/FR-002), so the kept entries of a target that starts in a new session wait until the person submits or clears that prompt. A continue gets no startup prompt. A continue that a bulk resume made can end within its check period, and then 0013/FR-004 starts the agent in a new session; in between, the target shows `exited` or `failed`, and it is not a target that stopped for 0012/FR-005 (FR-002).
- Each way that this change ends an entry settles the run result of a schedule (0025/FR-009): a cut-off (FR-001), a loss (FR-003), and the 24-hour bound (FR-002).
- Merge order: change 0060 (context compaction rule) also modifies 0012/FR-005, and modifies 0012/FR-003, on which FR-001 and FR-004 build. Whichever change merges second carries the clauses of the other into both requirements: the count, `interrupted`, check-period, sleep, and normal-stop clauses of this change, and the hold rule of a rule run, the compaction-run exception, and the compaction-run record of 0060. A compaction run of 0060 is not a kept entry: it ends at a stop or a crash as 0060/FR-005 says.
- Agents never get events from the office (0015/PB-7). A kept, cut-off, or lost entry reaches the sender only as an entry in its action record.

## Terms

| Term | Meaning |
|---|---|
| Agent, background server, CLI, action record, status | As defined in 0001. |
| Parent agent, directive | As defined in 0002. |
| Delivery conditions | The conditions of 0012/FR-002 under which the office may type into a target's terminal. |
| Task directive | As defined in 0052. |
| Report, report kind | As defined in 0015. |
| Temp, objective, end notice | As defined in 0020. |
| Scheduled directive, schedule run, run result | As defined in 0025. |
| Waiting entry, entry kind, entry id, version, sender, place, waiting list, being typed | As defined in 0058. |
| Office record | As defined in 0007: the list of action record entries that have no target agent, beside the office hold control. |
| Kept entry | A waiting entry that the office keeps across an end of the background server (FR-001). |
| Cut off | An entry whose typing had begun when the background server ended, so that the office does not know how much of it reached the terminal (the same term as 0052/FR-010). |
| Check period | The time after a continue that a resume in bulk made, in which the session may end by itself or not start, so that 0013/FR-004 starts the agent once in a new session. |
| Runs again | A target that showed `interrupted` changes to `working` or `waiting for input` after any start: the person's start, a resume (0013/FR-003), a continue (0001/FR-025), a new task (0001/FR-024), or an agent-made start (0002/FR-008). After a continue of a resume in bulk, it runs again only when the check period ended with the session still running, or when the new session of 0013/FR-004 runs. |

## User stories

### US1: Waiting entries survive a restart or a crash (Priority: P1)

When the background server stops, crashes, or the machine restarts, the waiting entries stay, and they arrive once, in order, after the person starts the agents again.

**Why this priority:** this is the only story of the change. A restart is less frequent than a wrong directive, but today it loses every waiting entry, and a crash loses them with no record.

**Independent test:** a lead sends 3 directives to a working member. The background server is killed. After the next start, the member shows `interrupted`, and its waiting list shows the 3 entries. The person continues the member's session, and the 3 directives are typed once each, in the order sent.

**Scenarios:**

1. Given 3 waiting entries for a member, When the background server stops normally and starts again, Then the 3 entries are in the member's queue in the same order, and the member's action record has one entry that says 3 entries were kept.
2. Given kept entries for an `interrupted` member, When the person does not start it, Then the office types nothing into its terminal and starts nothing.
3. Given kept entries for an `interrupted` member, When the person continues its session, Then the office types the entries in order under the delivery conditions, each one once.
4. Given the office was typing an entry when the background server crashed, When the server starts again, Then the office does not type that entry again, and records it as cut off, with its text, in the action records that 0058/FR-003 names for its kind; for a scheduled directive, the run result becomes `unsubmitted`.
5. Given kept entries whose target has not run again 24 hours after the first server start since it last ran, When the 24 hours end, Then the office withdraws them with the reason that the target did not run again within 24 hours.
6. Given a kept entry that the office cannot read at the start, When the server starts, Then the office types no part of it, records how many entries were lost, removes the unreadable entry, and notifies the person once, also when the lost entries held runs of several schedules.
7. Given the sender got the answer that its directive waits, When the background server is killed 1 second later, Then the directive is in the target's queue at the next start.
8. Given a member that shows `interrupted` after a server restart and has 2 kept entries, When the person reads its waiting list, Then the head entry shows "the agent does not run: interrupted".
9. Given the office has typed part of an entry, When a normal stop begins, Then the office ends the typing and the Enter check of 0012/FR-003 before the server ends, and the entry is not cut off.
10. Given the person withdrew a kept entry, When the background server is killed 1 second later, Then the entry does not come back at the next start.
11. Given 2 kept entries for an `interrupted` member and a resume in bulk (0013/FR-003) whose continue the CLI refuses within the check period, When the session ends and 0013/FR-004 starts a new session, Then the 2 entries stay in the queue during the whole time, the office types nothing before the new session runs and the check period of that start ends, and the entries are not withdrawn for the reason that the target stopped running.
12. Given a kept entry for an `interrupted` member, When the person sets a hold that would refuse the entry, or moves the sender out of the target's ancestors, before the target runs again, Then the office withdraws the entry with that reason, and the pause of the 10-minute count does not delay it.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL keep every waiting entry, with its entry id, version, target, sender, entry kind, text, report kind, task id and task name, schedule run, each attribute that a later change adds to its entry kind, accept time, place, the time already counted toward the 10-minute limit of 0012/FR-005, and whether its typing has begun, across a normal stop of the background server, a crash of it, and a restart of the machine, in the same order; THE SYSTEM SHALL make the kept entries readable only by the OS user who owns the office, as 0001/FR-009 does for the office token and the stored terminal output, SHALL keep each text after the replacement of 0026/FR-012, SHALL remove the kept text of an entry when the entry leaves the queue, and SHALL remove each entry that it cannot read after FR-003 records the count; THE SYSTEM SHALL type each entry at most once; and IF an entry was being typed when the background server ended, THEN THE SYSTEM SHALL not type it again, SHALL record it once at the next start as cut off, with its text, in the action records that 0058/FR-003 names for its entry kind, and, for a task directive, with its task id (once also when 0052/FR-010 records it), and, for a scheduled directive or a temp objective of a schedule run (0034/FR-002), SHALL change the run's `waiting` result to `unsubmitted` with the reason that the background server ended during typing.
- **FR-002** (US1): WHEN the background server starts with kept entries, THE SYSTEM SHALL first withdraw, with the reason, each kept entry for which one of these now holds: for each entry kind except a scheduled directive and a report, the target is no longer the sender's descendant; for a report, the sender is no longer a child of the parent, except a report or end notice of a temp that the system ended (0015/FR-005); or a hold would refuse it, and SHALL record each withdrawal in the action records that 0058/FR-003 names for its entry kind; THE SYSTEM SHALL record in each target's action record one entry with the number of entries kept; WHILE a target shows `interrupted` because the background server ended, or is within the check period of a continue of a resume in bulk, or has been started by 0013/FR-004 after that check period and has not run again, THE SYSTEM SHALL keep its entries in the queue, SHALL type nothing into its terminal, and SHALL apply to them no condition of 0012/FR-005 other than the target is no longer the sender's descendant and a hold would now refuse the entry, so that this exception narrows only the condition "its target stopped running" of 0012/FR-005 and pauses the 10-minute count, and a hold set or a sender moved in that time still withdraws the entry; THE SYSTEM SHALL not count the 10-minute limit of 0012/FR-005 for those entries while the target has not run again, and SHALL go on with the count from the time already counted when the target runs again; THE SYSTEM SHALL let 0012/FR-005 and 0018/FR-005 decide for the entries of a target with another status; and IF the target has not run again 24 hours after the first server start since the target last ran, also across later restarts, THEN THE SYSTEM SHALL withdraw its kept entries, with the reason that the target did not run again within 24 hours, and record each withdrawal in the action records that 0058/FR-003 names for its entry kind.
- **FR-003** (US1): IF the system cannot read some kept entries at a start, THEN THE SYSTEM SHALL type no part of an entry that it cannot read, SHALL keep the readable entries in their order, SHALL record in each target's action record how many of its entries were lost, or in the office record when the target is unknown, SHALL change the `waiting` result of each run whose entry was lost to `withdrawn` with the reason that the entry could not be read, and SHALL notify the person once for that start, with the number of lost entries and the names of the schedules whose runs were lost, in place of a notification per schedule (MODIFIED 0025/FR-011).
- **FR-004** (US1): IF the background server ends at any moment after the sender got the answer that an entry waits, or after the person saw a withdrawal or an edit (0058/FR-003, 0058/FR-004) as done, THEN at the next start THE SYSTEM SHALL have in the queue each entry that still waited, and whose typing had not begun, when the server ended, with its last saved text, and SHALL NOT have an entry that the person withdrew; and WHEN a normal stop of the background server begins, THE SYSTEM SHALL begin no new typing, SHALL let an entry whose typing has begun end under 0012/FR-003, submitted or left unsubmitted, waiting at most the 2 seconds of 0012/FR-003 after its last character was typed, before the server ends, and SHALL start no new step of a task directive (0052/FR-002) and let the step that has begun end, including its wait for a new session (0052/FR-006), before the server ends, so that the entry whose directive text was not yet typed stays kept and no task directive is cut off by a normal stop.

### MODIFIED

- **0012/FR-005** (US2): IF a waiting directive was not typed within 10 minutes, counted as 0063/FR-002 says, its target stopped running, the target is no longer the sender's descendant, or a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; a target that shows `interrupted` because the background server ended, and a target whose continue of a resume in bulk ended within its check period until the new session of 0013/FR-004 runs, keep its waiting directives under 0063/FR-002 (this exception narrows only the condition "its target stopped running" and pauses the 10-minute count; the other conditions apply), a target that goes to sleep follows 0018/FR-005, and a normal stop of the background server keeps the waiting directives under 0063/FR-001; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history. (modified by 0025, 0063)
- **0025/FR-011** (US3): WHEN a run ends `skipped` because its target does not run, `failed`, `refused` for a reason other than a hold, `unsubmitted`, or `withdrawn` for a reason other than a withdrawal by the person (0058/FR-003) or the loss of its entry at a start (0063/FR-003), or WHEN the system switches a schedule off under FR-010, THE SYSTEM SHALL notify the person with the schedule's name, its target, the run result, and the reason, and SHALL add no further such notification for that schedule until a run of it succeeds; THE SYSTEM SHALL add no Needs you item for a schedule notification; and WHEN the person opens a schedule notification, THE SYSTEM SHALL show that schedule in the schedules view, or the schedules view itself for a notification of missed runs (FR-006), and SHALL open no terminal. (modified by 0058, 0063)

### PRESERVED

- **PB-1:** The queue rules of 0012 stay as they are, except 0012/FR-005 as modified here: one queue per target, typed in accept order, one entry at a time, only under the delivery conditions, Enter only when the text shows, the answer to the sender, and the cap of 20 entries (0012/FR-001 to 0012/FR-004). Reports keep their places (0015/FR-010).
- **PB-2:** After a server stop, nothing starts without an explicit action (0001/FR-004). A kept entry starts and wakes no agent.
- **PB-3:** The waiting list, the wait reasons, the withdraw, and the edit of 0058 (0058/FR-001 to 0058/FR-005) work on kept entries as on any waiting entry.
- **PB-4:** The office writes nothing in a CLI's configuration (0001/FR-021), and no office data leaves the machine (0001/FR-005).

## User experience

- **Flow:** this change adds no control. After a start, the person sees the kept entries in each target's waiting list (0058/FR-001), with the head entry's wait reason "the agent does not run: interrupted" until the target runs again. The action records show the kept, cut-off, lost, and withdrawn entries.
- **States:**
  - Kept after a restart: the head line says "the agent does not run: interrupted" (FR-002, 0058/FR-002; US1 scenario 8).
  - Cut off: one entry in each action record that 0058/FR-003 names, with the text (FR-001; US1 scenario 4).
  - Entries lost at a start: one notification with the count and the names of the schedules whose runs were lost, and the count in the action record or the office record (FR-003; US1 scenario 6).
  - Withdrawn after 24 hours: one entry per withdrawal in the action records (FR-002; US1 scenario 5).
- **No design link:** the change adds no control; it uses the waiting list of 0058, the action record, and a notification.
- **Accessibility:** the notification of FR-003 and the action record entries are text, never only color or an icon (0001/FR-028), and the waiting list keeps the accessibility of 0058.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting entry (extends 0058) | One item that the office accepted for a target's queue and has not typed. | adds: time counted toward the 10-minute limit, kept (yes or no) | Kept across an end of the background server and a restart of the machine, readable only by the owner (FR-001). Belongs to one target's queue until it is typed, withdrawn, cut off, or lost. |
| Action record entry (extends 0058) | One recorded action. | adds the actions: cut off, kept at start (count), lost at start (count), withdrawn because the target did not run again within 24 hours | Shows in the details of the agents that FR-001, FR-002, and FR-003 name. A lost count whose target is unknown shows in the office record (FR-003). |
| Run result (extends 0025) | What one run of a schedule did. | adds the reasons: the background server ended during typing (`unsubmitted`), the entry could not be read (`withdrawn`, in the one notification of the start), the target did not run again within 24 hours (`withdrawn`) | One per run; settles each `waiting` result that this change ends (FR-001, FR-002, FR-003). |

## Success criteria

- **SC-001:** Across 10 restarts of the background server (5 normal stops and 5 forced kills of its process), each with 5 waiting entries for each of 3 targets, accepted in two groups at least 60 seconds apart so that the limit of 3 directives per target per 60 seconds of 0007/FR-007 is not reached, with no hold and no change of the tree, and each target continued in its last session after the start, 15 of 15 kept entries per restart, cut-off entries excepted, are typed once, in their order, after their target runs again; 0 are withdrawn, and 0 are typed before their target runs again.
- **SC-002:** Of 10 forced kills of the background server during the typing of an entry, 10 of 10 entries are recorded as cut off at the next start, and 0 are typed again.
- **SC-003:** Of 5 starts with at least 1 kept entry that cannot be read, among them runs of 2 different schedules, 0 of those entries are typed, the person gets exactly 1 notification per start and 0 schedule notifications for the lost runs, 5 of 5 starts record the number of lost entries, and 0 schedules keep a `waiting` run for a lost entry.
- **SC-004:** Of 10 targets that do not run again after a restart, 10 of 10 have their kept entries withdrawn and recorded within 1 minute after 24 hours, 0 are withdrawn before 24 hours, and 0 schedules keep a `waiting` run.
- **SC-005:** Of 20 forced kills of the background server, each within 1 second after an accept answer, a withdrawal, or an edit, 0 entries are missing at the next start, 0 withdrawn entries come back, and 0 old texts are typed.
- **SC-006:** Of 10 normal stops that begin while the office types an entry, 10 of 10 entries end submitted or left unsubmitted under 0012/FR-003 before the server ends, and 0 are recorded as cut off; and of 5 normal stops that begin during a step of a task directive other than its typing, 5 of 5 steps end, 0 further steps begin, and 0 entries are recorded as cut off.
- **SC-007:** Of 5 targets that had 8 minutes counted toward the 10-minute limit when the server was killed, and that run again 1 hour later with the entry still not typed, 5 of 5 entries are withdrawn between 1 and 3 minutes after the target runs again (the count of a crash is approximate, with a tolerance of 1 minute), and 0 before 1 minute.
- **SC-008:** Of 5 resumes in bulk whose continue the CLI refuses within the check period, 5 of 5 targets keep all their kept entries until the new session of 0013/FR-004 runs, 0 entries are typed into the ended session, and 0 are withdrawn for the reason that the target stopped running.
- **SC-009:** Of 5 restarts with kept entries, for 5 of 5 the kept entries are readable by the owner only, and a different OS user cannot read them; and for 5 of 5 entries that leave the queue (typed, withdrawn, cut off, lost), 0 kept texts of them remain.

## Edge cases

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

## Assumptions

- **A1:** The 10-minute limit pauses while the target does not run because the server ended: the time counted before the end stays counted, and the count goes on from the moment the target runs again. If the started target needs more than the rest of the 10 minutes, the entry is withdrawn as today.
- **A2:** The 24-hour bound is clock time from the first server start since the target last ran, so that a long absence does not deliver old directives without a person present.
- **A3:** An entry is typed at most once. When the office cannot tell how much of an entry reached the terminal, it records it as cut off and never types it again, because a duplicate directive can repeat work.
- **A4:** When some kept entries cannot be read, the readable entries stay and keep their order; the order between the lost entries and the readable ones is not known, and the record and the notification tell the person.
- **A5:** The text that the person typed in an edit is kept as typed, with no secret replacement (0058 A5). 0026/FR-002 covers the secret values that the office holds, not free text that the person types, so the stored edit text has the protection of FR-001 (owner-only, removed when the entry leaves the queue; SC-009).
- **A6:** A kept run of a schedule stays `waiting` across a restart, so the later runs of that schedule are skipped under 0025/FR-008 until the kept entry is typed, withdrawn, cut off, or lost. This reverses the 0025 and 0034 edge cases that Context names.

## Out of scope

- Waking an asleep agent for a kept entry, or starting any agent at a server start (PB-2).
- A change of the cap of 20 entries or of the 10-minute limit, other than the pause of FR-002.
- A view of the kept entries other than the waiting list of 0058.

## Clarifications

### Session 2026-12-13

- Q: What happens to kept entries after a restart? Answer: they wait for the target to run again; the 10-minute limit pauses while the target does not run because the server ended; 24 hours is the upper bound (FR-002, A1, A2). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a normal stop of the background server still withdraw the waiting entries? Answer: no, a normal stop keeps them (FR-001, MODIFIED 0012/FR-005), and it lets typing that has begun end first (FR-004). (decided on the owner's behalf; the owner may overturn it)
- Q: How many notifications does a start with lost entries give? Answer: one for the start, which names the schedules whose runs were lost; no notification per schedule (FR-003, MODIFIED 0025/FR-011). (decided on the owner's behalf; the owner may overturn it)
- Q: Is this a separate change from 0058? Answer: yes; it was the third story of 0058 and moved here when MODIFIED 0025/FR-011 made 0058 exceed the size rule. (decided on the owner's behalf; the owner may overturn it)

## Deviations

- **Capability (2026-12-13).** The change named the capability `agent-hierarchy`. Change 0012 and change 0058 now live in the capability `directive-delivery` (0058 moved them there), so this change shipped into `directive-delivery`, and its MODIFIED 0025/FR-011 shipped into `scheduled-directives`. The product owner may reverse this.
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

## Corrections

- **Correction (2026-12-13): "office record" is defined in 0007, not in 0058.** The Terms said that "office record" is as defined in 0058. Approved 0058 has no such term. The term comes from 0007 (Terms "Office record" and A11): the list of action record entries that have no target agent, beside the office hold control. The Terms now name 0007 for it, and FR-003 and the Key entities read as 0007 defines it.
