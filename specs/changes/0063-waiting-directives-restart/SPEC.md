---
status: draft
shape: full
capability: agent-hierarchy
supersedes: 0012/FR-005, 0025/FR-011
---

# 0063: Keep waiting directives across a restart

## Intent

A crash of the background server drops every entry that waits in an agent's queue with no record (0012 A4), and a normal stop withdraws them all, so a restart loses every waiting directive, report, temp objective, end notice, and scheduled directive, although the person usually resumes the agents some minutes later (0013). This change keeps the waiting entries across a stop, a crash, or a restart of the machine, so that they arrive once, in order, when the target runs again, and it records each entry that it cannot keep.

## Context

- This change extends the capability `agent-hierarchy` ([living spec](../../agent-hierarchy/SPEC.md)): the queue of safe delivery (0012). It builds on change 0058, which shows the waiting entries (0058/FR-001), gives each one a wait reason (0058/FR-002), and lets the person withdraw (0058/FR-003) or edit (0058/FR-004) one. 0058 ships first. This change was the third story of 0058, and moved here to keep both changes within the size rule.
- It modifies 0012/FR-005 so that a normal stop of the background server keeps the waiting entries, and a target that shows `interrupted` because the server ended keeps them (MODIFIED below). It modifies 0025/FR-011 so that the lost runs of one start give one notification, not one per schedule, and drops the exception for a stop of the background server, which no longer withdraws (MODIFIED below).
- It reverses one line of 0012 Out of scope: "Keeping waiting directives across a restart of the background server (A4)". 0012 A4 no longer holds, and the 0012 Key entity "Waiting directive" no longer lives only while the background server runs (Key entities below).
- It reverses two edge cases of 0025 and one of 0034: a normal stop no longer withdraws a run's waiting directive, and after a crash a run whose directive waited in the queue is no longer recorded as `failed` with the reason that the server stopped. The shipped office marks every `waiting` run as `failed` at a start; after this change, a kept run stays `waiting` (A6) and settles as FR-001 to FR-003 say. A run that had no result because its target was being woken, or because it created its temp, keeps the 0025 and 0034 rows.
- After a server stop, the agents that ran show `interrupted`, and nothing starts without an explicit action (0001/FR-004). The target then runs again by the person's start, a resume in bulk (0013/FR-003), a continue of a session (0001/FR-025), a new task (0001/FR-024), or an agent-made start (0002/FR-008). An `interrupted` agent is not asleep, so a wake does not apply to it.
- A start in a new session shows the agent's startup prompt unsubmitted (0019/PB-3), which is pending office text (0012/FR-002), so the kept entries of a target that starts in a new session wait until the person submits or clears that prompt. A continue gets no startup prompt.
- Each way that this change ends an entry settles the run result of a schedule (0025/FR-009): a cut-off (FR-001), a loss (FR-003), and the 24-hour bound (FR-002).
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
| Waiting entry, entry kind, entry id, version, sender, place, waiting list, being typed, office record | As defined in 0058. |
| Kept entry | A waiting entry that the office keeps across an end of the background server (FR-001). |
| Cut off | An entry whose typing had begun when the background server ended, so that the office does not know how much of it reached the terminal (the same term as 0052/FR-010). |
| Runs again | A target that showed `interrupted` changes to `working` or `waiting for input` after any start: the person's start, a resume (0013/FR-003), a continue (0001/FR-025), a new task (0001/FR-024), or an agent-made start (0002/FR-008). |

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

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL keep every waiting entry, with its entry id, version, target, sender, entry kind, text, report kind, task id and task name, schedule run, each attribute that a later change adds to its entry kind, accept time, place, the time already counted toward the 10-minute limit of 0012/FR-005, and whether its typing has begun, across a normal stop of the background server, a crash of it, and a restart of the machine, in the same order; THE SYSTEM SHALL make the kept entries readable only by the OS user who owns the office, as 0001/FR-009 does for the office token and the stored terminal output, SHALL keep each text after the replacement of 0026/FR-012, SHALL remove the kept text of an entry when the entry leaves the queue, and SHALL remove each entry that it cannot read after FR-003 records the count; THE SYSTEM SHALL type each entry at most once; and IF an entry was being typed when the background server ended, THEN THE SYSTEM SHALL not type it again, SHALL record it once at the next start as cut off, with its text, in the action records that 0058/FR-003 names for its entry kind, and, for a task directive, with its task id (once also when 0052/FR-010 records it), and, for a scheduled directive or a temp objective of a schedule run (0034/FR-002), SHALL change the run's `waiting` result to `unsubmitted` with the reason that the background server ended during typing.
- **FR-002** (US1): WHEN the background server starts with kept entries, THE SYSTEM SHALL first withdraw, with the reason and as 0012/FR-005 records a withdrawal, each kept entry for which one of these now holds: for a directive, the target is no longer the sender's descendant; for a report, the sender is no longer a child of the parent, except a report or end notice of a temp that the system ended (0015/FR-005); or a hold would refuse it; THE SYSTEM SHALL record in each target's action record one entry with the number of entries kept; THE SYSTEM SHALL keep the other entries of a target that shows `interrupted` in its queue until the target runs again, and SHALL let 0012/FR-005 and 0018/FR-005 decide for the entries of a target with another status; WHILE a target shows `interrupted` because the background server ended, THE SYSTEM SHALL not count the 10-minute limit of 0012/FR-005 for its entries, and SHALL go on with the count from the time already counted when the target runs again; and IF the target has not run again 24 hours after the first server start since the target last ran, also across later restarts, THEN THE SYSTEM SHALL withdraw its kept entries, as 0012/FR-005 records a withdrawal, with the reason that the target did not run again within 24 hours.
- **FR-003** (US1): IF the system cannot read some kept entries at a start, THEN THE SYSTEM SHALL type no part of an entry that it cannot read, SHALL keep the readable entries in their order, SHALL record in each target's action record how many of its entries were lost, or in the office record when the target is unknown, SHALL change the `waiting` result of each run whose entry was lost to `withdrawn` with the reason that the entry could not be read, and SHALL notify the person once for that start, with the number of lost entries and the names of the schedules whose runs were lost, in place of a notification per schedule (MODIFIED 0025/FR-011).
- **FR-004** (US1): IF the background server ends at any moment after the sender got the answer that an entry waits, or after the person saw a withdrawal or an edit (0058/FR-003, 0058/FR-004) as done, THEN at the next start THE SYSTEM SHALL have in the queue each entry that still waited when the server ended, with its last saved text, and SHALL NOT have an entry that the person withdrew; and WHEN a normal stop of the background server begins, THE SYSTEM SHALL begin no new typing, and SHALL let an entry whose typing has begun end under 0012/FR-003, submitted or left unsubmitted, waiting at most the 2 seconds of 0012/FR-003 after its last character was typed, before the server ends.

### MODIFIED

- **0012/FR-005** (US2): IF a waiting directive was not typed within 10 minutes, counted as 0063/FR-002 says, its target stopped running, the target is no longer the sender's descendant, or a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; a target that shows `interrupted` because the background server ended keeps its waiting directives under 0063/FR-002, a target that goes to sleep follows 0018/FR-005, and a normal stop of the background server keeps the waiting directives under 0063/FR-001; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history. (modified by 0025, 0063)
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

- **SC-001:** Across 10 restarts of the background server (5 normal stops and 5 forced kills of its process), each with 5 waiting entries for each of 3 targets, with no hold and no change of the tree, and each target continued in its last session after the start, 15 of 15 kept entries per restart, cut-off entries excepted, are typed once, in their order, after their target runs again; 0 are withdrawn, and 0 are typed before their target runs again.
- **SC-002:** Of 10 forced kills of the background server during the typing of an entry, 10 of 10 entries are recorded as cut off at the next start, and 0 are typed again.
- **SC-003:** Of 5 starts with at least 1 kept entry that cannot be read, among them runs of 2 different schedules, 0 of those entries are typed, the person gets exactly 1 notification per start and 0 schedule notifications for the lost runs, 5 of 5 starts record the number of lost entries, and 0 schedules keep a `waiting` run for a lost entry.
- **SC-004:** Of 10 targets that do not run again after a restart, 10 of 10 have their kept entries withdrawn and recorded within 1 minute after 24 hours, 0 are withdrawn before 24 hours, and 0 schedules keep a `waiting` run.
- **SC-005:** Of 20 forced kills of the background server, each within 1 second after an accept answer, a withdrawal, or an edit, 0 entries are missing at the next start, 0 withdrawn entries come back, and 0 old texts are typed.
- **SC-006:** Of 10 normal stops that begin while the office types an entry, 10 of 10 entries end submitted or left unsubmitted under 0012/FR-003 before the server ends, and 0 are recorded as cut off.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The server starts with no kept entry. | Empty | Nothing is recorded and nothing is notified (FR-002). |
| The background server crashes while an entry is typed. | Failure | The entry is cut off: not typed again, recorded at the next start, and a schedule run becomes `unsubmitted` (FR-001). |
| A normal stop begins while the office types an entry. | Boundary | The typing and the Enter check end first, at most 2 seconds after the last character (FR-004, SC-006). |
| A normal stop begins while the head entry waits for the delivery conditions. | Boundary | No new typing begins (FR-004); the entry is kept. |
| The kept entries are damaged or cannot be read. | Failure | No unreadable entry is typed; the count is recorded, each lost schedule run becomes `withdrawn`, the entry is removed, and the person is notified once (FR-003, FR-001). |
| A new directive goes to a target that shows `interrupted` with kept entries. | Unauthorized | Refused because the target does not run (0012/PB-1). The kept entries stay. |
| Another OS user of the machine tries to read the kept entries. | Unauthorized | The machine refuses the read: the kept entries are readable only by the owner (FR-001, 0001/FR-009). |
| The target is deleted while it has kept entries. | Boundary | Its entries are withdrawn with the reason that the target was deleted (MODIFIED 0012/FR-005). |
| The sender is deleted or moved out of the target's ancestors before a restart. | Boundary | The entries are withdrawn with the reason when that happens (0012/FR-005, 0015/FR-005), or at the next start (FR-002). |
| An office hold or an agent hold that the person set before the end of the server still covers the target at the start. | Unauthorized | The entries that the hold would refuse are withdrawn with the hold as the reason (FR-002, MODIFIED 0012/FR-005). |
| The target starts in a new session. | Boundary | The startup prompt waits unsubmitted as pending office text; the kept entries wait until the person submits or clears it, within the rest of the 10 minutes (0012/FR-002, FR-002). |
| The target is never started again. | Boundary | Its kept entries are withdrawn after 24 hours (FR-002). |
| The server stops and starts again several times before the target runs. | Boundary | The 24 hours count from the first server start since the target last ran (FR-002). |
| A schedule's run waits as a kept entry across a restart. | Boundary | The run stays `waiting`, and later runs of that schedule are skipped as "previous run still waiting" until the entry settles (0025/FR-008, A6). |
| Lost entries held runs of several schedules. | Failure | One notification names them all; no schedule notification per run (FR-003, MODIFIED 0025/FR-011). |

## Assumptions

- **A1:** The 10-minute limit pauses while the target does not run because the server ended: the time counted before the end stays counted, and the count goes on from the moment the target runs again. If the started target needs more than the rest of the 10 minutes, the entry is withdrawn as today.
- **A2:** The 24-hour bound is clock time from the first server start since the target last ran, so that a long absence does not deliver old directives without a person present.
- **A3:** An entry is typed at most once. When the office cannot tell how much of an entry reached the terminal, it records it as cut off and never types it again, because a duplicate directive can repeat work.
- **A4:** When some kept entries cannot be read, the readable entries stay and keep their order; the order between the lost entries and the readable ones is not known, and the record and the notification tell the person.
- **A5:** The text that the person typed in an edit is kept as typed, with no secret replacement (0058 A5).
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
