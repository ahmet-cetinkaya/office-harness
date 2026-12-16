---
status: shipped
shape: full
capability: idle-sleep
supersedes: 0018/FR-004, 0018/FR-005, 0018/FR-008, 0015/FR-005, 0012/PB-1, 0025/FR-010, 0018/SC-009, 0025/PB-6
approved_by: ahmet-cetinkaya
approved_at: 2026-12-13
---

# 0059: Wake an asleep agent on a directive or a report

## Intent

With idle sleep on (0018), a lead's directive to an asleep member is refused, and so is a member's report to an asleep lead (0018/FR-005). The lead learns that the receiver is asleep, but it cannot wake it, so the person must wake the member by hand, and a report to an asleep lead is lost. A run of a schedule already wakes its asleep target (0025/FR-010). This change makes a directive or a report to an asleep agent wake that agent in its last session, and then delivers the entry through the queue of 0012. A wake that cannot continue the last session starts no new session: it withdraws the entries and tells the person.

## Context

- This change extends the capability `idle-sleep` ([living spec](../../../idle-sleep/SPEC.md)). It modifies 0018/FR-004 (a directive or a report now ends `asleep`), 0018/FR-005 (accept and wake instead of refuse and withdraw), 0018/FR-008 (the wake result `not continued`), 0015/FR-005 and 0012/PB-1 (an asleep or going-to-sleep receiver is no longer refused as not running), and 0025/FR-010 (a schedule run makes no second wake). It removes 0018/SC-009 and 0025/PB-6, which counted or stated the old refusal. All eight ids are in `supersedes`.
- 0018 A10 kept an agent-made start of an asleep agent as a start, not a wake, and put "waking an agent on a directive, a report, or an agent request" out of scope. This change takes up the directive and the report. Every other agent request still treats an asleep agent as not running (PB-8). The "Wake all" action of 0018 Out of scope stays out of scope here and is left to a later change.
- A wake on directive continues the last session as the person's wake does (0018/FR-007), with the sign-in check of 0019/FR-001. Unlike the person's wake and a schedule's wake (0025/FR-010), it has no fallback of 0013/FR-004 and so no hold of 0013/FR-005. A fallback would start a new session whose startup prompt waits unsubmitted (0019/PB-3), so the entries would wait for the person, keep the agent awake, and run out under the 10-minute limit (A2). 0018/PB-1 ("the fallback of FR-007 follows only the person's wake") holds as it is.
- A receiver whose CLI cannot continue its last session (0001/FR-025) is refused at sending, as today, because a wake on directive would need a new session (FR-001).
- "Last session" has the meaning of 0052 (approved, not merged): the current task session when the run holds task sessions (0052/FR-008). The rows on task directives apply once 0052 has shipped (A6).
- 0058 ships before this change. It shows the waiting entries of an agent in its Details tab (0058/FR-001), gives each entry a wait reason from a list that later changes may extend (0058/FR-002), and lets the person withdraw an entry (0058/FR-003). 0063 keeps entries across any end of the background server (0063/FR-001, 0063/FR-002, 0063/FR-004). This change adds one wait reason (FR-003). Under 0063, a target "runs again" only after it showed `interrupted`; a wake is not such a start.
- 0055 ships before this change. It wakes an asleep agent for an answer of the person (0055/FR-003) and makes an answer keep an agent awake (0018/FR-002 (d) as 0055 modifies it). This change covers senders that are agents and does not change 0018/FR-002. When the person's Wake or an answer finds a wake on directive, that wake becomes the person's wake (FR-001), so the person keeps the rights of 0018/FR-006 and 0018/PB-3.
- The 10 minutes of 0012/FR-005 count from the accept, as for every entry. A wake takes at most about 30 seconds of them: at most 10 seconds to start (0018/SC-005) and the 20-second check period.

## Terms

| Term | Meaning |
|---|---|
| Agent, session, action record | As defined in 0001. |
| Parent agent, member, team lead, CEO, directive, directive text rules | As defined in 0002. The text rules of a directive are in the Terms of 0002; 0002/FR-009 refuses and records a request that breaks them. |
| Task directive, last session | As defined in 0052. |
| Report, report to a parent | As defined in 0015. |
| Answer | As defined in 0055: text that the person sends to an agent from Needs you. |
| Asleep, going to sleep, wake, wake result | As defined in 0018. "Going to sleep" is the time from the moment the office begins to put an agent to sleep until its CLI has ended. The wake results are those of 0018/FR-008 as modified here: waking, checking, continued, new session, on hold, not continued, and no longer asleep. |
| Check period | As defined in 0013: the 20 seconds after a start in which the office watches whether the session ends by itself. |
| Hold, office hold, agent hold, agent-made action, rate limit | As defined in 0007: the office hold of 0007/FR-002 and the agent hold of 0007/FR-004. |
| Entry | One item that waits in an agent's queue, of any kind that 0058/FR-001 lists. |
| Wait reasons | As defined in 0058 (0058/FR-002). |
| Delivery conditions | The conditions of 0012/FR-002 under which the office may type into a terminal. |
| Sender | The agent that sent a directive or a report. |
| Receiver | The target of a directive, or the parent that a report goes to. |
| Wake on directive | A wake that the office makes because it accepted a directive or a report for an asleep receiver (FR-001, FR-002). It continues the last session only. |
| Waiting entries of a wake | The entries in the receiver's queue that wait for the result of one wake of the receiver, whatever caused that wake. |

## User stories

### US1: A directive or a report reaches an asleep agent without the person (Priority: P1)

A lead sends a directive to an asleep member, or a member sends a report to its asleep lead. The office wakes the receiver in its last session and then delivers the entry.

**Why this priority:** this is the problem of the change. Without it, every directive to an asleep member needs the person, and a report to an asleep lead is lost.

**Independent test:** with idle sleep on, a `claude` member is asleep. Its lead sends the directive "run the tests". The lead's answer says that the directive waits at place 1 and that the member is being woken. The member's CLI continues its last session, and after the check period "run the tests" is submitted there. The person does nothing.

**Scenarios:**

1. Given an asleep member, When its lead sends a directive, Then the office accepts it, answers the lead that it waits with its place and that the member is being woken, wakes the member in its last session, and submits the directive under the rules of 0012.
2. Given an asleep lead, When its member sends a report to it, Then the office accepts the report, answers the member in the same way, wakes the lead, and types the report into the lead's terminal under 0015/FR-004.
3. Given an asleep member, When its CEO and its lead each send a directive within 1 second, Then the office makes exactly one wake, and both directives are submitted in the order the office accepted them.
4. Given a member that is going to sleep, When its lead sends a directive after the last check of 0018/FR-002, Then the office accepts it, waits until the member is asleep, and then wakes it.
5. Given an asleep member whose CLI can continue its last session, When the wake runs, Then the office types nothing until the check period ends with the result `continued`, and then submits the directive in the continued session.
6. Given an asleep member whose current task session is T-2, When its lead sends a task directive for T-3, Then the wake continues the session of T-2, and then 0052/FR-002 opens a new task session for T-3 that holds none of the conversation of T-2 (A6).
7. Given entries that wait for a wake, When the person opens the receiver's Details tab, Then the waiting list shows each entry, and the entry at the head has the wait reason "the agent is being woken: " followed by the wake result, for example "the agent is being woken: checking".
8. Given an asleep member whose CLI cannot continue its last session, When its lead sends a directive, Then the office refuses it with the reason that the member is asleep and its session cannot be continued, records the refusal, and starts nothing.

### US2: A failed wake does not leave an entry waiting (Priority: P2)

When the wake cannot continue the last session, the office starts no new session, withdraws every entry that waited for it, and the sender's action record says why.

**Why this priority:** without it, an entry waits until the 10-minute limit and gets a reason that does not name the cause. US1 has value before this story, because most wakes succeed.

**Independent test:** a member's CLI is not signed in, and the member is asleep. Its lead sends a directive. The sign-in check refuses the start, the member shows `failed`, and the directive is withdrawn with 0 characters typed. The lead's and the member's action records each show the withdrawal with the not-signed-in reason, and no new session starts.

**Scenarios:**

1. Given an asleep member whose CLI ends within 1 second of every continue, When its lead sends a directive, Then the wake result is `not continued` with the reason, no new session starts, the member keeps the status that its ended or not-started CLI, or 0019/FR-002, set (`exited` or `failed`), no character of the directive goes into any session, the office withdraws the directive with the wake's reason and records it in the lead's and the member's action records, and the person gets the exit or failure notification of 0003/FR-006 for that end, and FR-004 adds none.
2. Given an asleep member whose CLI is not signed in, When its lead sends two directives, Then the office makes one wake, the sign-in check refuses the start (0019/FR-002), both directives are withdrawn with the not-signed-in reason, and the person gets the failure notification of 0003/FR-006 for the member, which FR-004 does not add to.
3. Given a member that is `stopped`, `exited`, `failed`, or `interrupted`, When its lead sends a directive, Then the office refuses it as today, because the member is not running, and starts nothing.
4. Given an asleep lead whose CLI ends within 1 second of every continue, When one of its members sends a report to it, Then no hold is set, the lead shows `exited` or `failed`, and a later report of another member is refused because the lead does not run.
5. Given a directive waits for the wake of an asleep member, When the person withdraws it before the wake starts the CLI, Then nothing starts, the wake result is `not continued` with the reason, no notification is added, and the member stays asleep.
6. Given a wake on directive of a member runs or waits, When the person presses Wake or sends an answer (0055) to the member, Then no second wake starts, the wake becomes the person's wake, and, if the continue then fails, the office falls back once to a new session as 0013/FR-004 says.

## Requirements

### ADDED

- **FR-001** (US1, US2): WHEN the system accepts a directive (a task directive included) or a report to a parent whose receiver is asleep, after every check at sending has passed (the descendant and role rules of 0002/FR-008, the text rules of a directive (0002 Terms, refused as 0002/FR-009 says) or of a report (0015/FR-001), holds (0007/FR-002, 0007/FR-004), rate limits (0007/FR-007, 0015/FR-006), and queue room (0012/FR-004, 0015/FR-010)), THE SYSTEM SHALL put the entry in the receiver's queue, SHALL answer the sender that the entry waits, with its place in the queue, and that the receiver is asleep and is being woken, SHALL wake the receiver by continuing its last session as 0018/FR-007 continues it, with the sign-in check of 0019/FR-001 and without the fallback of 0013/FR-004 or the hold of 0013/FR-005, and SHALL add one wake entry to the receiver's action record with the sender as the actor and the reason "a directive from <sender name>" or "a report from <sender name>"; IF the receiver's CLI cannot continue its last session (0001/FR-025), THEN THE SYSTEM SHALL refuse the directive or the report with the reason that the receiver is asleep and its session cannot be continued, record the refusal as 0002/FR-011 and 0015/FR-009 require, and start nothing; WHILE a wake of the receiver runs or waits, for any cause, THE SYSTEM SHALL start no second wake: a later directive or report, or a run of a schedule (0025/FR-010), that finds such a wake starts none, and its entry joins the waiting entries of that wake behind the earlier ones; and WHEN the person's Wake (0018/FR-006) or an answer (0055/FR-003) finds a wake on directive of the receiver, THE SYSTEM SHALL start no second wake, SHALL make that wake the person's wake from that moment, with one added wake entry that names the person as actor, so that the checks of FR-004 before the start and its not-continued clause no longer apply to it, and the fallback of 0013/FR-004 and the hold of 0013/FR-005 apply as to the person's wake, and SHALL show the person that wake's result.
- **FR-002** (US1): WHEN the system accepts a directive or a report to a parent as FR-001 says and the receiver is going to sleep, THE SYSTEM SHALL accept it in the same way, SHALL wait until the receiver is asleep, and SHALL then wake it as FR-001 says; IF the receiver does not become asleep for any reason (the last check of 0018/FR-002, or 0018/FR-009), THEN THE SYSTEM SHALL drop that wake and keep the entries in the queue under the delivery conditions.
- **FR-003** (US1): WHILE the waiting entries of a wake wait for its result, the check period included, THE SYSTEM SHALL type none of them, SHALL keep each in its place in the queue, and SHALL give the entry at the head the wait reason "the agent is being woken: " followed by the wake result (0018/FR-008), or "the agent is being woken: going to sleep" while the wake waits (FR-002); this wait reason SHALL take the place of the reasons of 0058/FR-002 for the head entry until the wake result is final, and the reasons of 0058/FR-002 SHALL apply again after it; and THE SYSTEM SHALL count the 10 minutes of 0012/FR-005 for each entry from the moment it accepted the entry, as for every entry.
- **FR-004** (US2): WHEN a wake on directive is about to start the receiver's CLI, THE SYSTEM SHALL first withdraw the waiting entries of each sender that an office hold (0007/FR-002) or an agent hold (0007/FR-004) now covers, with the reason of that hold, and IF no waiting entry of the wake remains, or such a hold covers the receiver, THEN THE SYSTEM SHALL start nothing, withdraw the remaining entries with the reason of the receiver's hold, and leave the receiver `asleep` with the same last session, SHALL show the wake result `not continued` with that reason, and SHALL add no notification; IF the continued session of a wake on directive ends by itself within the check period, does not start, or the sign-in check refuses its start (0019/FR-002, 0019/FR-005), THEN THE SYSTEM SHALL start no new session for that wake, SHALL show the wake result `not continued` with the reason, SHALL leave the receiver with the status that its ended or not-started CLI, or 0019/FR-002, set, SHALL withdraw every waiting entry of the wake without typing any part of it, with the wake's reason, and SHALL add no notification of its own: the exit or failure notification of 0003/FR-006, or that of 0019/FR-005, is the one notification for that wake; IF any other wake that has waiting entries ends `on hold` or its session does not start, THEN THE SYSTEM SHALL withdraw every waiting entry of that wake without typing any part of it, with the wake's reason, and SHALL add no notification of its own; and THE SYSTEM SHALL record each withdrawal of this requirement once, with the entry text and the reason, as the rules of each entry kind record a withdrawal (0012/FR-005, 0015/FR-009, 0058/FR-003), and SHALL NOT withdraw or record the same entry again under another condition of 0012/FR-005.

### MODIFIED

- **0018/FR-004** (US1, US2): WHILE an agent is asleep, THE SYSTEM SHALL keep it `asleep` across server and machine restarts and after idle sleep is turned off, until the person wakes it, a run of a schedule wakes it (0025/FR-010), a directive or a report wakes it (0059/FR-001), the person or an agent-made action stops it (it then shows `stopped`), deletes it, starts a new task on it (0001/FR-024), or continues one of its sessions (0001/FR-025), or an agent-made action starts it as 0002/FR-008 allows for an agent that is not running; and SHALL NOT list it in "Resume interrupted" (0013/FR-001). (modified by 0025, 0059)
- **0018/FR-005** (US4): WHILE an agent is going to sleep or asleep, THE SYSTEM SHALL accept a directive to it and a report to it as 0059/FR-001 and 0059/FR-002 say, SHALL answer the sender that the receiver is asleep and is being woken, with the place of the entry in the queue, and SHALL record the directive or the report, and each refusal at sending, as 0002/FR-011 and 0015/FR-009 require; IF the agent's CLI cannot continue its last session, THEN THE SYSTEM SHALL refuse the directive or the report with the reason that the receiver is asleep and its session cannot be continued (0059/FR-001); and WHEN a directive or a report still waits in the queue of an agent that is going to sleep, THE SYSTEM SHALL keep it in its place instead of withdrawing it, SHALL wake the agent once it is asleep (0059/FR-002), and SHALL record a withdrawal of it, when 0059/FR-004 or 0012/FR-005 withdraws it, as 0012/FR-005 requires. (modified by 0059)
- **0018/FR-008** (US2, US3): THE SYSTEM SHALL show the result of each wake as text in the agent's details and terminal view as soon as it is known: waking, checking (during the check period), continued, new session (with the reason), on hold (with the reason), not continued (with the reason, only for a wake on directive that starts no new session or starts nothing, 0059/FR-004), or no longer asleep. (modified by 0059)
- **0015/FR-005** (US1): IF the sender's parent is not running and is neither asleep nor going to sleep (0059/FR-001, 0059/FR-002), THEN THE SYSTEM SHALL refuse a report to it, say that the parent is not running, and record the refusal; IF a waiting report's sender is no longer a child of the report's parent, THEN THE SYSTEM SHALL withdraw it as 0012/FR-005 withdraws a directive whose target left the sender's subtree, EXCEPT a waiting report or end notice of a temp that the system ended, which stays in the queue. (modified by 0020, 0059)
- **0012/PB-1:** The checks at sending stay as they are, with their refusals and records: the target must be a running, asleep, or going-to-sleep descendant (0059/FR-001, 0059/FR-002), the text must follow the directive rules (0002/FR-009, 0002/FR-011), and holds and rate limits apply (0007). (modified by 0059)
- **0025/FR-010** (US1, US3): WHEN a run of an agent schedule passes FR-007 and FR-008 and its target is asleep, THE SYSTEM SHALL wake the target as 0018/FR-007 wakes it for the person, with the sign-in check of 0019/FR-001, the fallback of 0013/FR-004, and the hold of 0013/FR-005, and with the schedule as the actor of the wake entry, and SHALL then go on under FR-009 WHEN the wake result is `continued` or `new session`; WHERE the target is going to sleep, THE SYSTEM SHALL wait until it is asleep and then wake it; WHERE a wake of the target already runs or waits (0059/FR-001), THE SYSTEM SHALL make no wake of its own, SHALL put the scheduled directive at once into the target's queue as one of the waiting entries of that wake (0059/FR-003), and SHALL record the run result under FR-009, or `failed` with that wake's reason when 0059/FR-004 withdraws it; IF the wake ends `on hold`, or the session does not start, THEN THE SYSTEM SHALL send no directive and record the run as `failed` with the wake's reason; IF the target is `stopped`, `exited`, `failed`, or `interrupted`, THEN THE SYSTEM SHALL start nothing and record the run as `skipped` with the target's status as the reason; and WHEN the target of an agent schedule is deleted by the person, or removed because it was a temp that ended (0020/FR-006), THE SYSTEM SHALL switch that schedule off at once and show the off reason; and THE SYSTEM SHALL NOT switch a new-temp schedule (0034) off when a temp that one of its runs created ends, because such a schedule has no lasting target and only 0034/FR-006 switches it off. (modified by 0034, 0059)

### REMOVED

- **0018/SC-009:** replaced by SC-001 and SC-002 of this change, which count directives and reports that wake an asleep agent instead of refusals.
- **0025/PB-6:** its first half repeats 0018/FR-002 (d), and its second half, the refusal of a directive or a report to an asleep agent, is replaced by 0059/FR-001.

### PRESERVED

- **PB-1:** No agent starts without an explicit action (0018/PB-1, 0025/PB-1). The office starts no agent by itself, at a server start or at any other time. Each wake of this change has a cause that the action record names: an accepted directive or report, an agent-made action recorded with that agent as actor. An agent that is still asleep at a server start is not woken at that start, also when entries for it were kept (0063/FR-001, 0063/PB-2). A wake on directive has no fallback, so 0018/PB-1 stays true; a schedule's fallback comes from 0025/FR-010 unchanged.
- **PB-2:** Holds and the tree rules refuse at sending as before, so no wake happens: a directive to a target that a hold covers, or from a sender that a hold covers, is refused (0007/FR-002, 0007/FR-004, 0002/FR-009), and so is a directive to an agent that is not a descendant of the sender (0002/FR-008). Rate limits and the queue limits count as before (0007/FR-007, 0015/FR-006, 0012/FR-004, 0015/FR-010); a wake adds nothing to any count.
- **PB-3:** A directive or a report to an agent that is `stopped`, `exited`, `failed`, or `interrupted` is refused as not running, as today (0012/PB-1 and 0015/FR-005, as modified here). Nothing starts.
- **PB-4:** A run of a schedule wakes its asleep target as before (0025/FR-010), with the fallback; only when a wake of the target already runs or waits does it join that wake.
- **PB-5:** The end notice of a temp wakes no parent. It follows 0020/FR-007 as today: it goes into the parent's queue only WHERE the parent runs.
- **PB-6:** While idle sleep is off, the office puts no agent to sleep and starts nothing because of idle time (0018/PB-2). An office with no asleep agent behaves as before this change.
- **PB-7:** The person's Wake button and the Enter wake work as before (0018/FR-006, 0018/FR-007, 0018/FR-008), also under a hold (0018/PB-3). When a wake on directive of the agent already runs or waits, the person's Wake starts nothing new: it makes that wake the person's wake and shows its result (FR-001).
- **PB-8:** An agent-made start of an asleep agent stays a start, not a wake, and an agent-made stop makes it `stopped` (0018 A10). Every agent request other than a directive and a report to a parent treats an asleep agent as not running, as before. Agents get no wake request.
- **PB-9:** Agents get no events from the office (0015/PB-7): the sender learns of a wake only from the answer to its request, and of a withdrawal only from its action record.
- **PB-10:** office-harness creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021), and the office never submits a startup prompt outside 0052/FR-002 (0019/PB-3).

## User experience

- **Flow:** the sender's answer says that the entry waits, with its place, and that the receiver is asleep and is being woken. In the receiver's details and terminal view, the wake result shows as text (0018/FR-008): waking, checking, then continued. The waiting list of the receiver's Details tab (0058/FR-001) shows the entries; the head entry has the wait reason "the agent is being woken: " with the wake result. After the check period, the office types the entries under 0012. After a start or a sign-in refusal, a wake on directive that cannot continue shows `not continued` with the reason; the receiver shows `exited` or `failed`, the person gets the exit or failure notification of 0003/FR-006 for the receiver (FR-004 adds none), and the withdrawals show in the action records. A wake cancelled before the start shows `not continued` with the reason, the receiver stays `asleep`, and the person gets no notification. When the person's Wake or an answer joins the wake, it is the person's wake: after a fallback to a new session, the startup prompt waits unsubmitted, and the head entry shows "pending office text waits" until the person submits or clears it.
- **States:**

| State | What the person sees | Covered by |
|---|---|---|
| Entries wait for a wake | The head entry's wait reason "the agent is being woken: " with the wake result. | FR-003, US1 scenario 7 |
| Wake on directive runs | The wake result in the receiver's details and terminal view. | FR-001, US1 |
| Wake not continued after a start or a sign-in refusal | The wake result `not continued` with the reason; the receiver's status `exited` or `failed`; the withdrawals in the action records. The notification is the exit or failure notification of 0003/FR-006; FR-004 adds none. | FR-004, US2 scenarios 1 and 2 |
| Wake cancelled before the start | The wake result `not continued` with the reason; the receiver stays `asleep`; no notification; the withdrawals in the action records. | FR-004, US2 scenario 5 |
| Receiver cannot continue | The sender's refusal with the reason; nothing starts. | FR-001, US1 scenario 8 |
| Joined by the person | The person's Wake shows the result of the running wake. | FR-001, PB-7, US2 scenario 6 |
| Startup prompt waits after the fallback of a person's wake | The head entry's wait reason "pending office text waits". | Edge cases, A2 |

- **No design link:** no fixed design exists. The change adds text in places that exist (the wake result, the waiting list, the action record, a notification), and no control.
- **Accessibility:** each wake result and wait reason shows as text, never only as color (0018/PB-7), and the notification is text (0003/FR-006).

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Entry (extends 0012 and 0058) | One item in an agent's queue. | adds: whether it waits for a wake of its receiver | As in 0058. The waiting entries of one wake all belong to one receiver. |
| Wake (extends 0018) | One wake of one agent. | adds the causes: a directive, a report; actor: the sender for a wake on directive, the person from the moment the person's Wake or an answer joins it; the result `not continued` with the reason | At most one wake runs or waits per agent at a time (FR-001). It is recorded in the receiver's action record. |
| Action record entry (extends 0018) | One recorded action. | adds the wake reasons "a directive from <sender name>" and "a report from <sender name>", and the refusal "asleep and its session cannot be continued" | Belongs to the receiver. A withdrawal of FR-004 also shows in the records that the rules of its entry kind name. |

## Success criteria

- **SC-001:** Of 20 directives that leads send to 20 asleep `claude` members whose CLI can continue its session, one directive to each member, 20 of 20 are submitted in the member's last session within 60 seconds of sending, with 0 person actions.
- **SC-002:** Of 10 reports that 10 members send to their asleep leads, 10 of 10 are typed into the lead's last session within 60 seconds of sending, with 0 person actions.
- **SC-003:** To one asleep lead, within 5 seconds, its parent sends 3 directives and 2 of its members send 1 report each. Its action record gets exactly 1 wake entry, and 5 of 5 entries are delivered in the order the office accepted them.
- **SC-004:** Of 10 wakes on directive whose continued session ends within 1 second and 10 whose sign-in check refuses the start, each on a different receiver with 2 waiting directives, 40 of 40 directives are withdrawn with 0 characters typed, each withdrawal shows exactly once in each action record that its entry kind names, with the wake's reason, 0 new sessions start, and the person gets exactly 1 notification per failed wake.
- **SC-005:** Of 20 directives and reports sent to agents that are `stopped`, `exited`, `failed`, or `interrupted` (5 to each status), 20 of 20 are refused, and 0 agents start.
- **SC-006:** Of 10 wakes on directive that the person's Wake joins while the sign-in check runs, with a CLI that ends within 1 second of every continue, 10 of 10 fall back once to a new session (0013/FR-004), and 10 of 10 receivers have a wake entry with the person as actor.
- **SC-007:** In 10 rounds, 1 directive each, accepted while the receiver is going to sleep and after the last check of 0018/FR-002, 10 of 10 are submitted after one wake, and 0 are withdrawn because of the sleep.
- **SC-008:** Of 10 directives to asleep receivers whose CLI cannot continue its last session, 10 of 10 are refused at sending with the reason, 10 refusals are recorded, and 0 agents start.
- **SC-009:** With a CLI that ends within 1 second of every continue, in 10 wakes on directive with one waiting directive each, 0 characters of any entry go into the refused session, and 0 new sessions start.
- **SC-010:** Of 5 asleep temps whose wake on directive is not continued, 5 of 5 temps end as 0020/FR-005 says, their entries are withdrawn once, and 0 holds are set.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| Two senders send to the same asleep agent at the same time. | Concurrent | One wake; both entries wait in the order the office accepted them (FR-001, SC-003). |
| A directive arrives while the wake runs. | Concurrent | It joins the waiting entries behind the earlier ones; no second wake (FR-001). |
| A directive arrives while the person's wake, a schedule's wake, or the wake for an answer (0055/FR-003) of the receiver runs. | Concurrent | No second wake; the entry joins the waiting entries of that wake, which keeps its fallback; FR-004 applies when it ends `on hold` or its session does not start (FR-001). |
| A run of a schedule is due while a wake on directive of its target runs or waits. | Concurrent | The run makes no wake; its directive joins the waiting entries at once, and the run result is `waiting` with the place, then `submitted` or `unsubmitted`, or `failed` with the wake's reason when the wake is not continued (0025/FR-010 as modified); that failed run adds the notification of 0025/FR-011 to the exit or failure notification of the wake. |
| The person presses Wake, or sends an answer (0055), while a wake on directive of the agent waits for its start (the sign-in check included). | Concurrent | No second wake; the wake becomes the person's wake, the checks of FR-004 before the start and its not-continued clause no longer apply, and the fallback of 0013/FR-004 applies (FR-001, PB-7, SC-006). |
| The receiver's CLI cannot continue its last session. | Invalid | Refused at sending with the reason, also when another wake of the receiver waits; nothing starts (FR-001, SC-008). |
| The continued session ends by itself within the check period. | Failure | No entry was typed into it; the wake result is `not continued`; no new session starts; the entries are withdrawn (FR-004, SC-009). |
| The sign-in check refuses the start, or the sign-in screen shows in the watch. | Failure | The receiver shows `failed` (0019/FR-002, 0019/FR-005); every waiting entry is withdrawn with the not-signed-in reason; the notification is the failure notification of 0003/FR-006 (0019/FR-005 sends it as such for a sign-in screen), and FR-004 adds none. |
| A wake of the person or of a schedule that the entries joined falls back to a new session, and the new session shows the startup prompt unsubmitted. | Boundary | The entries wait with the reason "pending office text waits" until the person submits or clears it (0012/FR-002, 0019/PB-3), within the 10 minutes from their accept (FR-003). |
| A wake of the person or of a schedule that the entries joined ends `on hold`. | Failure | Every waiting entry is withdrawn with the reason of the hold and recorded once; FR-004 adds no notification. |
| An office hold or an agent hold begins to cover the receiver after the office accepted an entry and before the wake starts the CLI. | Unauthorized | Nothing starts; every waiting entry is withdrawn with the reason of the hold; the wake result is `not continued` with that reason; no notification is added; the receiver stays `asleep` (FR-004). |
| An office hold or an agent hold begins to cover a sender after acceptance. | Unauthorized | Before the wake starts the CLI, that sender's entries are withdrawn with the reason of the hold. When other entries remain, the wake goes on; otherwise nothing starts (FR-004). |
| The person withdraws the only waiting entry (0058/FR-003) before the wake starts the CLI. | Boundary | Nothing starts; the wake result is `not continued` with the reason; no notification is added; the receiver stays `asleep` (FR-004, US2 scenario 5). |
| The person withdraws the only waiting entry after the wake started the CLI. | Boundary | The wake goes on; nothing is typed; the agent can go to sleep again by idle time (0018/FR-002). |
| The person stops the receiver during the wake. | Concurrent | The wake starts nothing more (0013 watch); the entries are withdrawn because the target is `stopped` (0012/FR-005). |
| The person deletes the receiver during the wake. | Concurrent | The entries are withdrawn as 0012/FR-005 says for a deleted target. |
| The sender is deleted or leaves the receiver's subtree before the wake starts the CLI. | Concurrent | Its entries are withdrawn as 0012/FR-005 or 0015/FR-005 says; when no entry remains, nothing starts (FR-004). |
| The receiver that is going to sleep does not become asleep (the last check of 0018/FR-002, or a failed sleep of 0018/FR-009). | Failure | The wake is dropped; the entries wait under the delivery conditions (FR-002). |
| An asleep temp reaches its idle limit while entries wait for its wake. | Boundary | 0020/FR-004 ends the temp; its entries are withdrawn because the target stopped running (0012/FR-005). |
| The wake on directive of a temp is not continued. | Failure | The temp ends as 0020/FR-005 says (`exited` or `failed`); no hold is set; the entries are withdrawn once (FR-004, SC-010). |
| A task directive (0052) goes to an asleep member. | Boundary | The wake continues the current task session (0052/FR-008); then 0052/FR-002 opens a new task session for a new task, or 0052/FR-005 types into the task's own session (US1 scenario 6, A6). |
| A lead sends a report to an asleep CEO. | Boundary | The CEO is woken as any receiver (FR-001). |
| A temp ends while its parent is asleep. | Boundary | The end notice wakes no parent; it follows 0020/FR-007 (PB-5). |
| A sender sends a newer report while its earlier report waits for a wake. | Boundary | The newer report replaces the earlier one in the same place (0015/FR-010); still one wake. |
| Many directives go to many asleep members. | Boundary | One wake per receiver. Each directive counts toward the rate limits as before (0007/FR-007); no extra limit (PB-2). |
| The receiver's queue is full, the text breaks a rule, or a rate limit refuses the entry. | Invalid | Refused at sending as today; no wake (FR-001, PB-2). |
| The receiver is `stopped`, `exited`, `failed`, or `interrupted`. | Invalid | Refused as not running; nothing starts (PB-3). |
| Idle sleep is off, and an agent is still asleep from before (0018/FR-004). | Boundary | A directive or a report to it wakes it as FR-001 says (A3). |
| No agent is asleep. | Empty | Nothing changes: directives and reports follow 0012 and 0015 as before (PB-6). |
| The server ends while a wake runs. | Failure | The receiver shows `interrupted` at the next start (0001/FR-004). Its entries are kept and counted as 0063/FR-002 says. Nothing starts by itself (PB-1). |
| The server ends after it accepted an entry for an asleep receiver and before the wake began. | Failure | The receiver shows `asleep` at the next start (0018/FR-004) and is not woken at that start (PB-1). Its kept entries go on counting toward the 10 minutes from the time already counted (0063/FR-001). A new directive or report to it, a run of a schedule, an answer (0055/FR-003), or the person's Wake, within that time makes the wake, and the kept entries are its waiting entries; otherwise 0012/FR-005 withdraws them. |

## Assumptions

- **A1:** A wake on directive continues the last session as the person's wake does (0018/FR-007), with the sign-in check, as for a schedule run (0025/FR-010). Only the actor, the reason, and the missing fallback differ.
- **A2:** After a wake that continues the last session, no startup prompt waits, so the office types the entries under the rules of 0012 and 0015 with no person action, as it types the directive of a schedule after its wake (0025/SC-009). A new session would show the startup prompt unsubmitted (0019/PB-3), which is pending office text (0012/FR-002, 0012/SC-007), so the entries would wait for the person, keep the agent awake, and run out under the 10 minutes. That is why a wake on directive has no fallback. This change adds no typing rule and never submits a startup prompt.
- **A3:** Wake on directive has no setting of its own. It applies to every asleep agent, also to one that stays asleep after the person turned idle sleep off (0018/FR-004), because a refusal would lose the entry.
- **A4:** The wake is part of the sender's accepted directive or report. Holds and rate limits check that action at sending (PB-2), the wake adds nothing to any count, and the office checks the holds again right before the wake starts the CLI (FR-004).
- **A5:** The 60 seconds of SC-001 and SC-002 hold the start of the wake (at most 10 seconds, 0018/SC-005), the check period of 20 seconds, the quiet period, and the delivery conditions of 0012/FR-002.
- **A6:** The rows on task directives (US1 scenario 6 and Edge cases) apply once 0052 has shipped with FR-002 amended. They need 0052/FR-002 to reuse only a run that started a new session: read literally, "a run that has had no input other than its unsubmitted startup prompt" also takes a run that a wake continued, and would put T-3 into the conversation of T-2. The person's wake has the same gap once 0052 ships. The required amendment of 0052/FR-002 is the replacement of its last clause "WHEN the target's run has had no input other than its unsubmitted startup prompt, THE SYSTEM SHALL use that run's session as the new task session." with "WHEN the target's run started a new session and has had no input other than its unsubmitted startup prompt, THE SYSTEM SHALL use that run's session as the new task session, and SHALL NOT use the session of a run that a continue, a resume, or a wake continued." This change records the amendment here as a dependency, and the plan of 0052 takes it before 0052 ships.
- **A7:** A failed wake on directive sets no hold. The receiver shows `exited` or `failed`, as after any CLI that ends, and the person starts it again. No team is put on hold because a member's report woke a lead whose CLI cannot start.

## Out of scope

- Waking an asleep agent on any agent request other than a directive or a report to a parent (subtree read, start, stop, new task, schedule and board requests); they treat it as not running (PB-8).
- Waking or starting an agent that is `stopped`, `exited`, `failed`, or `interrupted` (PB-3).
- A fallback to a new session for a wake on directive (A2).
- A setting that turns wake on directive off (A3).
- Waking a parent for the end notice of a temp (PB-5).
- Waking an agent at a server start for kept entries (PB-1).
- The wake for an answer of the person; 0055/FR-003 covers it.
- A "Wake all" action that wakes every asleep agent at once: a later change (follow-up), split out to keep this change within the size rule.
- Changes to the idle time rules, 0018/FR-002, the 10-minute limit, or the queue limits.

## Clarifications

### Session 2026-12-13

- Q: Does wake on directive need its own setting? Answer: no; it is always on while idle sleep is on (A3). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a report to an asleep parent wake it, and does the end notice of a temp? Answer: a report wakes it; an end notice does not (FR-001, PB-5). (decided on the owner's behalf; the owner may overturn it)
- Q: Does the sender wait for the wake result before it gets its answer? Answer: no; it gets its answer at once: the entry waits, and the receiver is being woken (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: How many wakes do several entries for one asleep receiver cause? Answer: one wake per receiver, however many entries wait, also when a schedule run, the person's Wake, or an answer comes during that wake (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a wake on directive fall back to a new session when the continue fails? Answer: no; it starts no new session, shows `not continued`, withdraws the entries, and adds no notification of its own, so that the person gets the one exit or failure notification of 0003/FR-006 and no startup prompt waits, no hold is set, and the agent is not kept awake by entries that would run out (FR-004, A2, A7). (decided on the owner's behalf; the owner may overturn it)
- Q: What if the receiver's CLI cannot continue its last session at all? Answer: the office refuses the directive or the report at sending, as today, with the reason (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: When does the 10-minute limit of 0012/FR-005 start for an entry that waits for a wake? Answer: when the office accepts the entry, as for every entry; the wake takes at most about 30 seconds of it, so 0012/FR-005 does not change (FR-003). This replaces the earlier answer "when the wake succeeds". (decided on the owner's behalf; the owner may overturn it)
- Q: Does a directive wake an agent that stays asleep after the person turned idle sleep off? Answer: yes, because the agent is still asleep and a refusal would lose the entry (A3). (decided on the owner's behalf; the owner may overturn it)
- Q: Does the office wake an asleep agent at a server start when entries for it were kept? Answer: no; the office starts nothing at a server start, and the entries wait for a later wake within their 10 minutes (PB-1). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens when the person's Wake or an answer finds a wake on directive? Answer: no second wake starts; the wake becomes the person's wake, with the fallback and without the pre-start hold checks, so the person keeps the rights of 0018/FR-006 and 0055/FR-002 (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: The gap source says that a failed wake returns the directive to the sender as refused. Answer: the office withdraws the entry and records the withdrawal in the sender's action record instead, because the sender already got the answer that the entry waits, and agents get no later events (0015/PB-7). (decided on the owner's behalf; the owner may overturn it)
- Q: Is Wake all part of this change? Answer: no; with MODIFIED 0018/FR-008 the change would have 11 entries, so Wake all moves to a later change, recorded as a follow-up (Out of scope). This replaces the earlier answer that kept it here. (decided on the owner's behalf; the owner may overturn it)

## Deviations

- **A wake on directive that the person joined also ends with `not_continued` when its first start fails (FR-001, FR-004, MODIFIED 0018/FR-008, the edge row on a join) (2026-12-16).** The edge row says that after the person joins, the not-continued clause of FR-004 no longer applies, FR-004 names the result `not_continued` for a wake that is not the person's, and 0018/FR-008 allows `not_continued` only for a wake on directive. The joined wake also publishes `not_continued`, with the reason, when its first start fails. Reason: nothing else ends the "waking" that the person's press showed, so the view always gets an end. The waiting entries of that wake are settled as for any wake of the person (one withdrawal each, with the reason "the wake did not start: <message>"), and the fallback of 0013/FR-004 does not run, because the start did not begin. (decided on the owner's behalf; the owner may overturn it)
- **In production, an answer to an asleep agent whose wake ends `on hold` is withdrawn with "the agent started a new session" (FR-001, 0055/FR-003) (2026-12-16).** Every wake that ends `on hold` has started a new session first (the fallback of 0013/FR-004), so the session change of 0055/FR-001 withdraws the waiting answer before the hold is the reason. The reason "the wake ended on hold" is reached only through a wake of the person whose session does not change. Reason: found in review of the code; both reasons withdraw the answer once and show "answer not delivered", so the person loses nothing. (decided on the owner's behalf; the owner may overturn it)
- **The fallback after a refused continue, with the person joined, is a wake of the office without `continue_only` (FR-001, FR-004) (2026-12-16).** When the continue of a wake on directive is refused (the session cannot be continued any more) and the person joined the wake or a person entry waits, the fallback of 0013/FR-004 is a normal wake with the office as actor (recorded as a wake, with the sender's detail kept), not a call of the resume handler's fallback step, because that step needs a status `exited` or `failed` and a refused session id, and the agent is still `asleep`. Reason: the wake still starts one new session at most, as the person's wake does, and the refusal stays the one wake entry with the sender as actor. (decided on the owner's behalf; the owner may overturn it)
- **The answer to an entry that arrives after the continue started has no `wake` field (FR-001) (2026-12-17).** Once the continue has started the receiver is running, so the entry gets the ordinary answer of a running receiver (`delivery: waiting`, `position`) and waits behind the wake's result. Reason: seen in the hands-on run; the entry is queued and delivered in order, and an agent that reads only `delivery` and `position` is not affected. Contracts section 4.1 now says so.
- **The wire message of the refusal at sending carries the prefix `invalid: ` (FR-001) (2026-12-17).** Every refusal of the kind `Invalid` has it, the earlier asleep refusal included; contracts section 4.2 shows the text without it.
- **Archiving the receiver while its wake checks sends no final wake result (FR-004, MODIFIED 0018/FR-008) (2026-12-17).** A stop during the check period ends with the result `continued`, but an archive ends the wake with no final result, so a view that showed "checking" for that agent keeps the text until it is refreshed. Reason: found in the hands-on run; the archived agent has left its office views and no entry waits for it (they are withdrawn once, with the archive reason), so no person acts on the stale text. Not fixed in this change.
