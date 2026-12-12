---
status: draft
shape: full
capability: idle-sleep
supersedes: 0018/FR-004, 0018/FR-005, 0015/FR-005, 0012/PB-1, 0025/FR-010, 0018/SC-009, 0025/PB-6
---

# 0059: Wake an asleep agent on a directive or a report

## Intent

With idle sleep on (0018), a lead's directive to an asleep member is refused, and so is a member's report to an asleep lead (0018/FR-005). The lead learns that the receiver is asleep, but it cannot wake it, so the person must wake the member by hand, and a report to an asleep lead is lost. A run of a schedule already wakes its asleep target (0025/FR-010). This change makes a directive or a report to an asleep agent wake that agent in its last session, and then delivers the entry through the queue of 0012. It also gives the person one "Wake all" action that wakes every asleep agent.

## Context

- This change extends the capability `idle-sleep` ([living spec](../../idle-sleep/SPEC.md)). It modifies 0018/FR-004 (a directive or a report now ends `asleep`), 0018/FR-005 (accept and wake instead of refuse and withdraw), 0015/FR-005 and 0012/PB-1 (an asleep or going-to-sleep receiver is no longer refused as not running), and 0025/FR-010 (a schedule run makes no second wake). It removes 0018/SC-009 and 0025/PB-6, which counted or stated the old refusal. All seven ids are in `supersedes`.
- 0018 A10 kept an agent-made start of an asleep agent as a start, not a wake, and put "waking an agent on a directive, a report, or an agent request" out of scope. 0018 Out of scope also lists "a Wake all action". This change takes up the directive, the report, and Wake all. Every other agent request still treats an asleep agent as not running (PB-8).
- The wake of this change is the wake of 0018/FR-007, as 0025/FR-010 uses it for a schedule run: it continues the last session, runs the sign-in check of 0019/FR-001, and applies the fallback of 0013/FR-004 and the hold of 0013/FR-005. Only the actor and the cause differ.
- "Last session" has the meaning of 0052 (approved, not merged): the current task session when the run holds task sessions (0052/FR-008). The rows on task directives apply once 0052 has shipped (A8).
- 0058 ships before this change. It shows the waiting entries of an agent in its Details tab (0058/FR-001), gives each entry a wait reason from a list that later changes may extend (0058/FR-002), lets the person withdraw an entry (0058/FR-003), and keeps entries across any end of the background server (0058/FR-006, 0058/FR-007, 0058/FR-009). This change adds one wait reason (FR-003). Under 0058, a target "runs again" only after it showed `interrupted`; a wake is not such a start.
- 0055 ships before this change. It wakes an asleep agent for an answer of the person (0055/FR-003) and makes an answer keep an agent awake (0018/FR-002 (d) as 0055 modifies it: "a directive, a report, or an answer waits in its queue"). This change covers senders that are agents and does not change 0018/FR-002.

## Terms

| Term | Meaning |
|---|---|
| Agent, session, action record | As defined in 0001. |
| Parent agent, member, team lead, CEO, directive | As defined in 0002. |
| Task directive, last session | As defined in 0052. |
| Report, report to a parent | As defined in 0015. |
| Answer | As defined in 0055: text that the person sends to an agent from Needs you. |
| Asleep, going to sleep, wake, wake result | As defined in 0018. "Going to sleep" is the time from the moment the office begins to put an agent to sleep until its CLI has ended. The wake results are those of 0018/FR-008: waking, checking, continued, new session, on hold, and no longer asleep. |
| Check period | As defined in 0013: the 20 seconds after a start in which the office watches whether the session ends by itself. |
| Hold, agent-made action, rate limit | As defined in 0007. |
| Entry | One item that waits in an agent's queue, of any kind that 0058/FR-001 lists. |
| Wait reasons | As defined in 0058 (0058/FR-002). |
| Delivery conditions | The conditions of 0012/FR-002 under which the office may type into a terminal. |
| Sender | The agent that sent a directive or a report. |
| Receiver | The target of a directive, or the parent that a report goes to. |
| Wake on directive | A wake that the office makes because it accepted a directive or a report for an asleep receiver (FR-001, FR-002). |
| Waiting entries of a wake | The entries in the receiver's queue that wait for the result of one wake of the receiver, whatever caused that wake. |
| Wake all | The action of FR-005, with which the person wakes every asleep agent. |

## User stories

### US1: A directive or a report reaches an asleep agent without the person (Priority: P1)

A lead sends a directive to an asleep member, or a member sends a report to its asleep lead. The office wakes the receiver in its last session and then delivers the entry.

**Why this priority:** this is the problem of the change. Without it, every directive to an asleep member needs the person, and a report to an asleep lead is lost.

**Independent test:** with idle sleep on, a `claude` member is asleep. Its lead sends the directive "run the tests". The lead's answer says that the directive waits at place 1 and that the member is being woken. The member's CLI continues its last session, and after the check period "run the tests" is submitted there. The person does nothing.

**Scenarios:**

1. Given an asleep member, When its lead sends a directive, Then the office accepts it, answers the lead that it waits with its place and that the member is being woken, wakes the member in its last session, and submits the directive under the rules of 0012.
2. Given an asleep lead, When its member sends a report to it, Then the office accepts the report, answers the member in the same way, wakes the lead, and types the report into the lead's terminal under 0015/FR-004.
3. Given an asleep member, When its CEO and its lead each send a directive within 1 second, Then the office makes exactly one wake, and both directives are submitted in the order the office accepted them.
4. Given a member that is going to sleep, When its lead sends a directive, Then the office accepts it, waits until the member is asleep, and then wakes it.
5. Given an asleep member whose CLI can continue its last session, When the wake runs, Then the office types nothing until the check period ends with the result `continued`, and then submits the directive in the continued session.
6. Given an asleep member whose current task session is T-2, When its lead sends a task directive for T-3, Then the wake continues the session of T-2, and then 0052/FR-002 opens a new task session for T-3 that holds none of the conversation of T-2, because a continued run is not a run with no input.
7. Given entries that wait for a wake, When the person opens the receiver's Details tab, Then the waiting list shows each entry, and the entry at the head has the wait reason "the agent is being woken: " followed by the wake result, for example "the agent is being woken: checking".

### US2: A failed wake does not leave an entry waiting forever (Priority: P2)

When the wake fails, the office withdraws every entry that waited for it, and the sender's action record says why.

**Why this priority:** without it, an entry waits until the 10-minute limit and gets a reason that does not name the cause. US1 has value before this story, because most wakes succeed.

**Independent test:** a member's CLI is not signed in, and the member is asleep. Its lead sends a directive. The sign-in check refuses the start, the member shows `failed`, and the directive is withdrawn with 0 characters typed. The lead's and the member's action records each show the withdrawal with the not-signed-in reason.

**Scenarios:**

1. Given an asleep member whose CLI ends within 1 second of every start, When its lead sends a directive, Then the wake ends `on hold` (0013/FR-005), no character of the directive goes into either session, and the office withdraws the directive with the reason of the hold and records it in the lead's and the member's action records.
2. Given an asleep member whose CLI is not signed in, When its lead sends two directives, Then the office makes one wake, the sign-in check refuses the start (0019/FR-002), both directives are withdrawn with the not-signed-in reason, and the person gets one notification for the member.
3. Given a member that is `stopped`, `exited`, `failed`, or `interrupted`, When its lead sends a directive, Then the office refuses it as today, because the member is not running, and starts nothing.
4. Given an asleep lead whose CLI ends within 1 second of every start, When one of its members sends a report to it, Then the wake ends `on hold`, the hold covers the lead and its members (0007/FR-004), a later report of another member is refused with the reason of the hold, and the person gets exactly 1 notification (0013/FR-005).
5. Given a directive waits for the wake of an asleep member, When the person withdraws it before the wake starts the CLI, Then nothing starts, and the member stays asleep.

### US3: The person wakes every asleep agent with one action (Priority: P3)

The person comes back after a break and wants the whole team awake before giving new work.

**Why this priority:** the person can already wake each agent by hand (0018/FR-006). This action saves time with many agents but adds no new outcome.

**Independent test:** with 6 asleep agents in one team (1 CEO, 1 lead, 4 members), the person chooses "Wake all (6)" and confirms. The 4 members wake first, then the lead, then the CEO, each shows its wake result as text, and one summary is announced when all 6 results are final.

**Scenarios:**

1. Given 3 asleep agents, When the person looks at the action, Then it reads "Wake all (3)".
2. Given no asleep agent, When the person looks for the action, Then it is not offered.
3. Given the person opens Wake all, When the person cancels, Then nothing starts, and focus returns to the action.
4. Given the confirm is open, When one more agent goes to sleep, Then the confirm shows the new number and name before the person confirms.
5. Given the person confirms Wake all, When one of the listed agents was woken by a directive in the meantime, Then the office skips it with the reason that it is no longer asleep and wakes the others.
6. Given the person confirms Wake all, When the request fails, Then the action shows the reason, and no agent that has not started yet starts.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the system accepts a directive (a task directive included) or a report to a parent whose receiver is asleep, after every check at sending has passed (the descendant and role rules of 0002/FR-008, the text rules of a directive (0002/FR-009) or a report (0015/FR-001), holds (0007/FR-002, 0007/FR-004), rate limits (0007/FR-007, 0015/FR-006), and queue room (0012/FR-004, 0015/FR-010)), THE SYSTEM SHALL put the entry in the receiver's queue, SHALL answer the sender that the entry waits, with its place in the queue, and that the receiver is asleep and is being woken, SHALL wake the receiver as 0018/FR-007 wakes it for the person, with the sign-in check of 0019/FR-001, the fallback of 0013/FR-004, and the hold of 0013/FR-005, and SHALL add one wake entry to the receiver's action record with the sender as the actor and the reason "a directive from <sender name>" or "a report from <sender name>", with the reason of 0018/FR-007 added when the wake started a new session; WHILE a wake of the receiver runs or waits, for any cause, THE SYSTEM SHALL start no second wake: a later directive or report, a run of a schedule (0025/FR-010), the person's Wake, or an answer (0055) that finds such a wake starts none, its entry joins the waiting entries of that wake behind the earlier ones, and the person's Wake shows that wake's result.
- **FR-002** (US1): WHEN the system accepts a directive or a report to a parent as FR-001 says and the receiver is going to sleep, THE SYSTEM SHALL accept it in the same way, SHALL wait until the receiver is asleep, and SHALL then wake it as FR-001 says; IF the receiver does not become asleep for any reason (the last check of 0018/FR-002, or 0018/FR-009), THEN THE SYSTEM SHALL drop that wake and keep the entries in the queue under the delivery conditions.
- **FR-003** (US1): WHILE the waiting entries of a wake wait for its result, the check period included, THE SYSTEM SHALL type none of them, SHALL keep each in its place in the queue, SHALL give the entry at the head the wait reason "the agent is being woken: " followed by the wake result (0018/FR-008), or "the agent is being woken: going to sleep" while the wake waits (FR-002), and SHALL count the 10 minutes of 0012/FR-005 for each of them from the moment the wake result is `continued` or `new session`, not from the moment the system accepted it; and WHEN the background server ends while the receiver of kept entries (0058/FR-006) is asleep or being woken, THE SYSTEM SHALL count no time toward the 10 minutes for those entries until a later wake of the receiver ends `continued` or `new session` (or, for a receiver that shows `interrupted`, as 0058/FR-007 says), and SHALL apply the 24 hours of 0058/FR-007 to them.
- **FR-004** (US2): WHEN a wake on directive is about to start the receiver's CLI, the start of the fallback (0013/FR-004) included, THE SYSTEM SHALL first withdraw the waiting entries of each sender that a hold now covers, with the reason of that hold, and IF no waiting entry of the wake remains or a hold covers the receiver, THEN THE SYSTEM SHALL start nothing, withdraw the remaining entries with the reason of the receiver's hold, and leave the receiver `asleep` with the same last session; IF a wake that has waiting entries ends `on hold`, the sign-in check refuses its start (0019/FR-002, 0019/FR-005), or its session does not start, THEN THE SYSTEM SHALL start nothing more for that wake, SHALL withdraw every waiting entry of the wake without typing any part of it, with the wake's reason, and SHALL notify the person once for that receiver, with no further such notification until a wake of it ends `continued` or `new session` (as 0025/FR-011 does for a schedule), unless the end of the wake already notified the person (0013/FR-005, 0019/FR-005); and THE SYSTEM SHALL record each withdrawal of this requirement once, with the entry text and the reason, as the rules of each entry kind record a withdrawal (0012/FR-005, 0015/FR-009, 0058/FR-003), and SHALL NOT withdraw or record the same entry again under another condition of 0012/FR-005.
- **FR-005** (US3): WHILE at least one agent of the office is asleep, THE SYSTEM SHALL offer the person a "Wake all" action, beside the "Resume interrupted" action or in its place when that action is not offered, that shows the number of asleep agents; WHEN the person opens it, THE SYSTEM SHALL show a confirm that lists the asleep agents by name, in wake order, with their number, kept current while it is open, and SHALL start nothing before the confirm; WHEN the person confirms, THE SYSTEM SHALL wake each agent that the confirm listed at that moment and that is still asleep, as 0018/FR-007 wakes it, with the person as actor, every member before its lead and every lead before the CEO (the order of 0013/FR-003), and an agent with none of these roles after the CEO, in name order; SHALL skip each listed agent that is no longer asleep, with that reason; SHALL show the result of each agent as text, as 0018/FR-008 says, in the action and in the agent's details; SHALL announce one summary with the number of each result when every result is final; and IF the request of Wake all fails, THEN THE SYSTEM SHALL show the reason in the action and start no agent that has not started yet.

### MODIFIED

- **0018/FR-004** (US1, US2): WHILE an agent is asleep, THE SYSTEM SHALL keep it `asleep` across server and machine restarts and after idle sleep is turned off, until the person wakes it, a run of a schedule wakes it (0025/FR-010), a directive or a report wakes it (0059/FR-001), the person or an agent-made action stops it (it then shows `stopped`), deletes it, starts a new task on it (0001/FR-024), or continues one of its sessions (0001/FR-025), or an agent-made action starts it as 0002/FR-008 allows for an agent that is not running; and SHALL NOT list it in "Resume interrupted" (0013/FR-001). (modified by 0025, 0059)
- **0018/FR-005** (US4): WHILE an agent is going to sleep or asleep, THE SYSTEM SHALL accept a directive to it and a report to it as 0059/FR-001 and 0059/FR-002 say, SHALL answer the sender that the receiver is asleep and is being woken, with the place of the entry in the queue, and SHALL record the directive or the report, and each refusal at sending, as 0002/FR-011 and 0015/FR-009 require; and WHEN a directive or a report still waits in the queue of an agent that is going to sleep, THE SYSTEM SHALL keep it in its place instead of withdrawing it, SHALL wake the agent once it is asleep (0059/FR-002), and SHALL record a withdrawal of it, when 0059/FR-004 or 0012/FR-005 withdraws it, as 0012/FR-005 requires. (modified by 0059)
- **0015/FR-005** (US1): IF the sender's parent is not running and is neither asleep nor going to sleep (0059/FR-001, 0059/FR-002), THEN THE SYSTEM SHALL refuse a report to it, say that the parent is not running, and record the refusal; IF a waiting report's sender is no longer a child of the report's parent, THEN THE SYSTEM SHALL withdraw it as 0012/FR-005 withdraws a directive whose target left the sender's subtree, EXCEPT a waiting report or end notice of a temp that the system ended, which stays in the queue. (modified by 0020, 0059)
- **0012/PB-1:** The checks at sending stay as they are, with their refusals and records: the target must be a running, asleep, or going-to-sleep descendant (0059/FR-001, 0059/FR-002), the text must follow the directive rules (0002/FR-009, 0002/FR-011), and holds and rate limits apply (0007). (modified by 0059)
- **0025/FR-010** (US1, US3): WHEN a run of an agent schedule passes FR-007 and FR-008 and its target is asleep, THE SYSTEM SHALL wake the target as 0018/FR-007 wakes it for the person, with the sign-in check of 0019/FR-001, the fallback of 0013/FR-004, and the hold of 0013/FR-005, and with the schedule as the actor of the wake entry, and SHALL then go on under FR-009 WHEN the wake result is `continued` or `new session`; WHERE the target is going to sleep, THE SYSTEM SHALL wait until it is asleep and then wake it; WHERE a wake of the target already runs or waits (0059/FR-001), THE SYSTEM SHALL make no wake of its own, SHALL put the scheduled directive at once into the target's queue as one of the waiting entries of that wake (0059/FR-003), and SHALL record the run result under FR-009, `withdrawn` with that wake's reason when 0059/FR-004 withdraws it; IF the wake ends `on hold`, or the session does not start, THEN THE SYSTEM SHALL send no directive and record the run as `failed` with the wake's reason; IF the target is `stopped`, `exited`, `failed`, or `interrupted`, THEN THE SYSTEM SHALL start nothing and record the run as `skipped` with the target's status as the reason; and WHEN the target of an agent schedule is deleted by the person, or removed because it was a temp that ended (0020/FR-006), THE SYSTEM SHALL switch that schedule off at once and show the off reason; and THE SYSTEM SHALL NOT switch a new-temp schedule (0034) off when a temp that one of its runs created ends, because such a schedule has no lasting target and only 0034/FR-006 switches it off. (modified by 0034, 0059)

### REMOVED

- **0018/SC-009:** replaced by SC-001 and SC-002 of this change, which count directives and reports that wake an asleep agent instead of refusals.
- **0025/PB-6:** its first half repeats 0018/FR-002 (d), and its second half, the refusal of a directive or a report to an asleep agent, is replaced by 0059/FR-001.

### PRESERVED

- **PB-1:** No agent starts without an explicit action (0018/PB-1, 0025/PB-1). The office starts no agent by itself, at a server start or at any other time. Each wake of this change has a cause that the action record names: an accepted directive or report (an agent-made action, recorded with that agent as actor), or the person's Wake all. An agent that is still asleep at a server start is not woken at that start, also when entries for it were kept (0058/FR-006, 0058/PB-7).
- **PB-2:** Holds and the tree rules refuse at sending as before, so no wake happens: a directive to a target that a hold covers, or from a sender that a hold covers, is refused (0007/FR-002, 0007/FR-004, 0002/FR-009), and so is a directive to an agent that is not a descendant of the sender (0002/FR-008). Rate limits and the queue limits count as before (0007/FR-007, 0015/FR-006, 0012/FR-004, 0015/FR-010); a wake adds nothing to any count.
- **PB-3:** A directive or a report to an agent that is `stopped`, `exited`, `failed`, or `interrupted` is refused as not running, as today (0012/PB-1 and 0015/FR-005, as modified here). Nothing starts.
- **PB-4:** A run of a schedule wakes its asleep target as before (0025/FR-010); only when a wake of the target already runs or waits does it join that wake.
- **PB-5:** The end notice of a temp wakes no parent. It follows 0020/FR-007 as today: it goes into the parent's queue only WHERE the parent runs.
- **PB-6:** While idle sleep is off, the office puts no agent to sleep and starts nothing because of idle time (0018/PB-2). An office with no asleep agent behaves as before this change.
- **PB-7:** The person's Wake button and the Enter wake work as before (0018/FR-006, 0018/FR-007, 0018/FR-008), also under a hold (0018/PB-3). When a wake of the agent already runs, the person's Wake starts nothing and shows that wake's result.
- **PB-8:** An agent-made start of an asleep agent stays a start, not a wake, and an agent-made stop makes it `stopped` (0018 A10). Every agent request other than a directive and a report to a parent treats an asleep agent as not running, as before. Agents get no wake request.
- **PB-9:** Agents get no events from the office (0015/PB-7): the sender learns of a wake only from the answer to its request, and of a withdrawal only from its action record.
- **PB-10:** office-harness creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021), and the office never submits a startup prompt outside 0052/FR-002 (0019/PB-3).

## User experience

- **Flow (wake on directive):** the sender's answer says that the entry waits, with its place, and that the receiver is asleep and is being woken. In the receiver's details and terminal view, the wake result shows as text (0018/FR-008): waking, checking, then continued or new session with the reason. The waiting list of the receiver's Details tab (0058/FR-001) shows the entries; the head entry has the wait reason "the agent is being woken: " with the wake result. After the check period, the office types the entries under 0012. After a fallback to a new session, the startup prompt waits unsubmitted, and the head entry shows "pending office text waits" until the person submits or clears it. A failed wake shows `on hold` or the not-signed-in reason in the wake result, the person gets one notification for the receiver, and the withdrawals show in the action records.
- **Flow (Wake all):** beside the "Resume interrupted" action, or in its place when that action is not offered, the person sees "Wake all (N)", where N is the number of asleep agents. The person opens it. A confirm lists the asleep agents by name in wake order, with N, and keeps the list current; it offers Confirm and Cancel. After Confirm, focus moves to the result list. The list shows each agent with its result, updated as it changes: waking, checking, continued, new session with the reason, on hold with the reason, or skipped because the agent is no longer asleep. When every result is final, one summary is announced, for example "6 woken, 0 skipped, 0 on hold". The person can close the action at any time; the wakes go on without it. After Cancel or close, focus returns to the Wake all action, or to the place where it was when it is no longer offered.
- **States:**

| State | What the person sees | Covered by |
|---|---|---|
| No asleep agent | No "Wake all" action. | FR-005, US3 scenario 2 |
| Asleep agents | "Wake all (N)". | FR-005, US3 scenario 1 |
| Confirm | The asleep agents by name, N, Confirm, and Cancel, kept current. Nothing has started. | FR-005, US3 scenarios 3 and 4 |
| Results | Each agent with its wake result or "skipped" with the reason, updated live; one summary when all are final. | FR-005, US3 scenario 5 |
| Wake all request failed | The reason in the action; no agent that has not started yet starts. | FR-005, US3 scenario 6 |
| Entries wait for a wake | The head entry's wait reason "the agent is being woken: " with the wake result. | FR-003, US1 scenario 7 |
| Wake on directive runs | The wake result in the receiver's details and terminal view. | FR-001, US1 |
| Startup prompt waits after a fallback | The head entry's wait reason "pending office text waits". | Edge cases, A2 |
| Wake failed | The wake result `on hold` or the not-signed-in reason; one notification; the withdrawals in the action records. | FR-004, US2 |

- **No design link:** no fixed design exists. The change adds one action beside "Resume interrupted", a confirm, and text in places that exist (the wake result, the waiting list, the action record). The plan adds a fixed design only if it adds another control.
- **Accessibility:** the Wake all action, Confirm, Cancel, and close work with the keyboard alone (0001/FR-028); focus is always visible, moves as the Flow says, and Escape closes the confirm and the results. Each result shows as text, never only as color (0018/PB-7). The summary is announced once, politely, to assistive technology, and single result changes are not announced one by one. The count N is part of the action's accessible name.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Entry (extends 0012 and 0058) | One item in an agent's queue. | adds: whether it waits for a wake of its receiver | As in 0058. The waiting entries of one wake all belong to one receiver. |
| Wake (extends 0018) | One wake of one agent. | adds the causes: a directive, a report; actor: the sender for a wake on directive, the person for Wake all; the reason; the result (0018/FR-008) | At most one wake runs or waits per agent at a time (FR-001). It is recorded in the receiver's action record. |
| Wake all | One use of the Wake all action by the person. | the agents that the confirm listed at the confirm, in wake order, the result of each, the summary | Not stored, as the wake result of 0018 is not stored; the action record keeps each wake. |
| Action record entry (extends 0018) | One recorded action. | adds the wake reasons "a directive from <sender name>" and "a report from <sender name>" | Belongs to the receiver. A withdrawal of FR-004 also shows in the records that the rules of its entry kind name. |

## Success criteria

- **SC-001:** Of 20 directives that leads send to 20 asleep `claude` members whose CLI can continue its session, one directive to each member, 20 of 20 are submitted in the member's last session within 60 seconds of sending, with 0 person actions.
- **SC-002:** Of 10 reports that 10 members send to their asleep leads, 10 of 10 are typed into the lead's last session within 60 seconds of sending, with 0 person actions.
- **SC-003:** 3 directives and 2 reports from 2 senders to one asleep agent within 5 seconds give exactly 1 wake entry in its action record, and 5 of 5 are delivered in the order the office accepted them.
- **SC-004:** Of 10 wakes that end `on hold` and 10 wakes whose sign-in check refuses the start, each with 2 waiting entries, 40 of 40 entries are withdrawn with 0 characters typed, each withdrawal shows exactly once in each action record that its entry kind names, with the wake's reason, and the person gets exactly 1 notification per failed wake.
- **SC-005:** Of 20 directives and reports sent to agents that are `stopped`, `exited`, `failed`, or `interrupted` (5 to each status), 20 of 20 are refused, and 0 agents start.
- **SC-006:** With 10 asleep agents in 2 teams, Wake all wakes 10 of 10, every member before its lead and every lead before the CEO, adds 10 wake entries with the person as actor, and announces exactly 1 summary; with 0 asleep agents, the action is not shown.
- **SC-007:** In 10 rounds, 1 directive each, accepted while the receiver is going to sleep, 10 of 10 are submitted after one wake, and 0 are withdrawn because of the sleep.
- **SC-008:** In 5 rounds in which the wake result `continued` comes 3 minutes after the office accepted a directive, 0 directives are withdrawn by the 10-minute limit before 10 minutes have passed since that result, and in 5 rounds in which the woken receiver then never meets the delivery conditions, 5 of 5 entries are withdrawn between 10 and 11 minutes after that result.
- **SC-009:** With a CLI that ends within 1 second of every continue, in 10 wakes with one waiting directive each, 0 characters of any entry go into the refused session.
- **SC-010:** In 5 rounds in which a member's report wakes an asleep lead whose CLI ends within 1 second of every start, 5 of 5 later reports of the lead's other members are refused with the reason of the hold, and the person gets exactly 1 notification per round.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| Two senders send to the same asleep agent at the same time. | Concurrent | One wake; both entries wait in the order the office accepted them (FR-001, SC-003). |
| A directive arrives while the wake runs. | Concurrent | It joins the waiting entries behind the earlier ones; no second wake (FR-001). |
| A directive arrives while the person's wake, a schedule's wake, or the wake for an answer (0055/FR-003) of the receiver runs. | Concurrent | No second wake; the entry joins the waiting entries of that wake, and FR-004 applies when it fails (FR-001). |
| A run of a schedule is due while a wake on directive of its target runs or waits. | Concurrent | The run makes no wake; its directive joins the waiting entries at once, and the run result is `waiting` with the place, then `submitted`, `unsubmitted`, or `withdrawn` with the wake's reason (0025/FR-010 as modified). |
| The person sends an answer (0055) while a wake on directive of the agent runs. | Concurrent | No second wake; the answer joins the waiting entries, and 0055/FR-003 decides what happens to it after the wake result. |
| The person presses Wake on a receiver whose wake on directive runs. | Concurrent | Nothing starts; the person sees that wake's result (FR-001, PB-7). |
| The continued session ends by itself within the check period. | Failure | No entry was typed into it (FR-003, SC-009); the fallback of 0013/FR-004 runs after the check of FR-004. |
| The wake falls back to a new session, and the new session shows the startup prompt unsubmitted. | Boundary | The entries wait with the reason "pending office text waits" until the person submits or clears it (0012/FR-002, 0019/PB-3), and the 10-minute limit applies from the wake result `new session` (FR-003). |
| The wake ends `on hold`. | Failure | Every waiting entry is withdrawn with the reason of the hold and recorded once; the 0013/FR-005 notification is the only one (FR-004). |
| The wake of a lead ends `on hold` after a member's report woke it. | Failure | The hold covers the lead and its members (0007/FR-004). Later reports and actions of the members are refused with the reason of the hold until the person releases it (A9, SC-010). |
| The sign-in check refuses the start, or the sign-in screen shows in the watch. | Failure | The receiver shows `failed` (0019/FR-002, 0019/FR-005); every waiting entry is withdrawn with the not-signed-in reason (FR-004). |
| A hold begins to cover the receiver after the office accepted an entry and before a start of the wake. | Unauthorized | Nothing starts; every waiting entry is withdrawn with the reason of the hold; the receiver stays `asleep` (FR-004). |
| A hold begins to cover a sender after acceptance. | Unauthorized | Before the next start of the wake, that sender's entries are withdrawn with the reason of the hold. When other entries remain, the wake goes on; otherwise nothing starts (FR-004). |
| The person withdraws the only waiting entry (0058/FR-003) before the wake starts the CLI. | Boundary | Nothing starts; the receiver stays `asleep` (FR-004, US2 scenario 5). |
| The person withdraws the only waiting entry after the wake started the CLI. | Boundary | The wake completes. Before a fallback start, the check of FR-004 finds no entry: nothing more starts, and the receiver is `asleep` again with the same last session (A10). The agent can go to sleep again later by idle time (0018/FR-002). |
| The person stops the receiver during the wake. | Concurrent | The wake starts nothing more (0013 watch); the entries are withdrawn because the target is `stopped` (0012/FR-005). |
| The person deletes the receiver during the wake. | Concurrent | The entries are withdrawn as 0012/FR-005 says for a deleted target. |
| The sender is deleted or leaves the receiver's subtree before a start of the wake. | Concurrent | Its entries are withdrawn as 0012/FR-005 or 0015/FR-005 says; when no entry remains, nothing starts (FR-004). |
| The receiver that is going to sleep does not become asleep (the last check of 0018/FR-002, or a failed sleep of 0018/FR-009). | Failure | The wake is dropped; the entries wait under the delivery conditions (FR-002). |
| A task directive (0052) goes to an asleep member. | Boundary | The wake continues the current task session (0052/FR-008); then 0052/FR-002 opens a new task session for a new task, or 0052/FR-005 types into the task's own session (US1 scenario 6, A8). |
| A lead sends a report to an asleep CEO. | Boundary | The CEO is woken as any receiver (FR-001). |
| A temp ends while its parent is asleep. | Boundary | The end notice wakes no parent; it follows 0020/FR-007 (PB-5). |
| A sender sends a newer report while its earlier report waits for a wake. | Boundary | The newer report replaces the earlier one in the same place (0015/FR-010); still one wake. |
| Many directives go to many asleep members. | Boundary | One wake per receiver. Each directive counts toward the rate limits as before (0007/FR-007); no extra limit (PB-2). |
| The receiver's queue is full, the text breaks a rule, or a rate limit refuses the entry. | Invalid | Refused at sending as today; no wake (FR-001, PB-2). |
| The receiver is `stopped`, `exited`, `failed`, or `interrupted`. | Invalid | Refused as not running; nothing starts (PB-3). |
| Idle sleep is off, and an agent is still asleep from before (0018/FR-004). | Boundary | A directive or a report to it wakes it as FR-001 says (A3). |
| Wake all with 0 asleep agents. | Empty | The action is not offered (FR-005). |
| An agent goes to sleep, or wakes, while the Wake all confirm is open. | Concurrent | The confirm shows the current list and number; Confirm wakes the agents listed at that moment (FR-005). |
| Wake all while one listed agent is already waking. | Concurrent | That agent is skipped as no longer asleep (FR-005). |
| An agent goes to sleep after the confirm of Wake all. | Concurrent | It is not part of this Wake all; the person can use the action again. |
| An asleep agent has no role of the tree. | Boundary | Wake all wakes it after the CEO, in name order (FR-005). |
| The Wake all request fails. | Failure | The action shows the reason; no agent that has not started yet starts (FR-005). |
| The server ends while a wake runs. | Failure | The receiver shows `interrupted` at the next start (0001/FR-004). Its entries are kept and counted as 0058/FR-007 says (FR-003). Nothing starts by itself (PB-1). |
| The server ends after it accepted an entry for an asleep receiver and before the wake began. | Failure | The receiver shows `asleep` at the next start (0018/FR-004) and is not woken at that start (PB-1). Its entries count no time toward the 10-minute limit until a later wake succeeds, within the 24 hours of 0058/FR-007 (FR-003). A new directive or report to it, the person's Wake, or Wake all makes that wake, and the kept entries are its waiting entries. |

## Assumptions

- **A1:** A wake on directive is the same start as the person's wake (0018/FR-007), as for a schedule run (0025/FR-010): the last session, the sign-in check, the fallback, and the hold. Only the actor and the reason differ.
- **A2:** After a wake that continues the last session, no startup prompt waits, so the office types the entries under the rules of 0012 and 0015 with no person action, as it types the directive of a schedule after its wake (0025/SC-009). A fallback to a new session shows the startup prompt unsubmitted (0019/PB-3); that is pending office text (0012/FR-002, 0012/SC-007), so the entries wait until the person submits or clears it. This change adds no typing rule and never submits a startup prompt.
- **A3:** Wake on directive has no setting of its own. It applies to every asleep agent, also to one that stays asleep after the person turned idle sleep off (0018/FR-004), because a refusal would lose the entry.
- **A4:** The wake is part of the sender's accepted directive or report. Holds and rate limits check that action at sending (PB-2), the wake adds nothing to any count, and the office checks the holds again right before each start of the wake (FR-004).
- **A5:** The 60 seconds of SC-001 and SC-002 hold the start of the wake (at most 10 seconds, 0018/SC-005), the check period of 20 seconds, the quiet period, and the delivery conditions of 0012/FR-002.
- **A6:** Wake all wakes agents that a hold covers, because the person's wake is carried out under a hold (0018/FR-006). It wakes asleep temps too, because they are agents.
- **A7:** The result list of Wake all is not stored, as the wake result of 0018 is not stored. The action record keeps each wake.
- **A8:** The rows on task directives (US1 scenario 6 and Edge cases) apply once 0052 has shipped. Until then, no task directive exists, and the rows have no effect.
- **A9:** The hold of 0013/FR-005 after a failed fallback covers the receiver and its descendants (0007/FR-004). So a member's report to an asleep lead whose CLI fails puts the whole team under hold, and the person releases it. This change accepts that, because the same hold follows the person's wake and a schedule's wake, and a CLI that cannot start needs the person anyway.
- **A10:** When the check of FR-004 finds no waiting entry before a fallback start, the receiver goes back to `asleep` with the same last session, so that a later wake can continue it. Nothing starts because of an entry that no longer waits.

## Out of scope

- Waking an asleep agent on any agent request other than a directive or a report to a parent (subtree read, start, stop, new task, schedule and board requests); they treat it as not running (PB-8).
- Waking or starting an agent that is `stopped`, `exited`, `failed`, or `interrupted` (PB-3).
- A setting that turns wake on directive off (A3).
- Waking a parent for the end notice of a temp (PB-5).
- Waking an agent at a server start for kept entries (PB-1).
- A choice of agents in Wake all; it wakes every asleep agent that the confirm lists.
- The wake for an answer of the person; 0055/FR-003 covers it.
- A hold of the receiver alone, without its descendants, after a failed wake (A9).
- Changes to the idle time rules, 0018/FR-002, the 10-minute limit, or the queue limits.
- Split: proposed 0059 wake on directive and a separate Wake all change; kept as one, because the owner's gap list scopes Wake all with this item and both reuse the same wake.

## Clarifications

### Session 2026-12-13

- Q: Does wake on directive need its own setting? Answer: no; it is always on while idle sleep is on (A3). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a report to an asleep parent wake it, and does the end notice of a temp? Answer: a report wakes it; an end notice does not (FR-001, PB-5). (decided on the owner's behalf; the owner may overturn it)
- Q: Does the sender wait for the wake result before it gets its answer? Answer: no; it gets its answer at once: the entry waits, and the receiver is being woken (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: How many wakes do several entries for one asleep receiver cause? Answer: one wake per receiver, however many entries wait, also when a schedule run, the person's Wake, or an answer comes during that wake (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: Does Wake all ask for a confirm, and in which order does it wake? Answer: it asks for a confirm that lists the asleep agents and stays current, and uses the order of the bulk resume, 0013/FR-003, with agents that have no role last, in name order (FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: When does the 10-minute limit of 0012/FR-005 start for an entry that waits for a wake? Answer: when the wake succeeds, that is, when the wake result is `continued` or `new session` (FR-003). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a directive wake an agent that stays asleep after the person turned idle sleep off? Answer: yes, because the agent is still asleep and a refusal would lose the entry (A3). (decided on the owner's behalf; the owner may overturn it)
- Q: Does the office wake an asleep agent at a server start when entries for it were kept? Answer: no; the office starts nothing at a server start, and the entries wait until a later wake (PB-1, FR-003). (decided on the owner's behalf; the owner may overturn it)
- Q: Does Wake all include agents that a hold covers? Answer: yes, because the person's wake is carried out under a hold (A6). (decided on the owner's behalf; the owner may overturn it)
- Q: Is it acceptable that a failed wake of a lead, caused by a member's report, puts the lead's team under hold? Answer: yes; it is the hold of 0013/FR-005 that follows every failed wake, and the person releases it (A9). (decided on the owner's behalf; the owner may overturn it)
- Q: Should Wake all be a separate change? Answer: no; it stays in this change, because the owner's gap list scopes it with this item and both reuse the same wake (Out of scope). (decided on the owner's behalf; the owner may overturn it)

## Deviations
