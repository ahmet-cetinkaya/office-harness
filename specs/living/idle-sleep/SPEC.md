# Idle sleep

## Intent

Idle agents go to sleep and wake on demand, also when they have a waiting item. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0018-idle-sleep](../../changes/archive/0018-idle-sleep/SPEC.md)
- [0022-waiting-item-sleep](../../changes/archive/0022-waiting-item-sleep/SPEC.md)
- [0059-wake-on-directive](../../changes/archive/0059-wake-on-directive/SPEC.md)
- [0112-sleep-after-ended-question](../../changes/archive/0112-sleep-after-ended-question/SPEC.md)
- [0088-ceo-always-awake](../../changes/archive/0088-ceo-always-awake/SPEC.md), folded in as the modified 0018/FR-002, 0018/FR-003, and 0018/FR-004 only; its own requirements are in [CEO keep-awake](../ceo-keep-awake/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: 0018/SC-009 (removed by 0059). Its entry stays under the original id and states the removal.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0018/FR-002 | 0022, 0024, 0055, 0088, 0093, 0112 | Change 0018, Requirements |
| 0018/FR-003 | 0088 | Change 0018, Requirements |
| 0018/FR-004 | 0025, 0059, 0088 | Change 0018, Requirements |
| 0018/FR-005 | 0059, 0097 | Change 0018, Requirements |
| 0018/FR-008 | 0059 | Change 0018, Requirements |
| 0018/FR-009 | 0022 | Change 0018, Requirements |
| 0018 Terms, Idle and Idle since | 0022 | Change 0022, Terms |
| 0018/SC-009 | removed by 0059 | Change 0018, Success criteria |
| 0022/PB-2 | 0111 | Change 0022, Preserved behaviors |
| 0022 Terms, Waiting item | 0112 | Change 0022, Terms |
| 0022 Key entities, Item | 0112 | Change 0022, Key entities |
| 0022/A10 | 0050 | Change 0022, Notes from Deviations |
| 0059/FR-001, 0059/FR-004, 0059/SC-008 | 0097 | Change 0059 |

Changes of other capabilities that this file names:

- 0093: [A question on the screen](../screen-question/SPEC.md)
- 0097: [Organization view](../organization-view/SPEC.md)
- 0094: [Directive delivery](../directive-delivery/SPEC.md)
- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0088: [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- 0012, 0058, 0063: [Directive delivery](../directive-delivery/SPEC.md)
- 0052: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0003: [Agent panel](../agent-panel/SPEC.md)
- 0014, 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0013: [Resume all interrupted agents](../bulk-resume/SPEC.md)
- 0019: [CLI sign-in check before a start](../cli-sign-in-check/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0008, 0055: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0005: [Office scene](../office-scene/SPEC.md)
- 0017: [Leftover processes and ended commands](../process-cleanup/SPEC.md)
- 0025, 0034: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)

## Change 0018: Put idle agents to sleep

### Intent

With 20 to 30 agents, many of them wait for input for hours. Each idle CLI, and the helper servers that it starts, keeps its memory all that time. This change adds an "Idle sleep" setting, off by default. When the person turns it on, the office puts an agent to sleep after it stays idle longer than a set time: it ends the CLI with the normal stop, keeps the session, and keeps the last screen visible. One key or one button wakes the agent, and the office continues the same session. When the CLI cannot continue it, the office uses the fallback and the hold of 0013.

### Requirements

- **0018/FR-001** (US1): THE SYSTEM SHALL let the person turn idle sleep on and off in the office settings, with idle sleep off by default and an idle time of 30 minutes when the person first turns it on; SHALL accept an idle time only as a whole number of minutes from 5 to 1440, and refuse any other value with that rule and keep the previous value; SHALL keep the setting in the background server across server and machine restarts; and SHALL apply each change at once, without a restart.
- **0018/FR-002** (US1): WHILE idle sleep is on, THE SYSTEM SHALL begin to put an agent to sleep within 60 seconds of the first moment at which the agent shows `waiting for input`, the idle time has passed since its idle-since moment, and none of these blocking conditions holds: (a) the agent does not show `waiting for input`; (b) it has an item in Needs you that is not a plain waiting item, that is, an item that recorded a bell, a failure, an exit, an automatic hold, a resume hold, or a kept leftover, an item whose latest event is a permission ask (0024), an item that holds a report for the person, or a waiting item whose agent's screen shows an open question under the question check of 0012/FR-002; (c) a hold covers it (0007/FR-004); (d) a directive, a report, or an answer waits in its queue (0012, 0015, 0055); (e) pending office text or unsent person text waits at its input line (0012); (f) one of its children runs; (g) the agent's session is exact and a permission ask is open, or a screen ask is open (0093/FR-001), also when the agent has no item (0024/FR-017); (h) the agent is a CEO whose keep-awake switch is on (0088/FR-001). The idle-since moment is the latest of the agent's last prompted change to `waiting for input`, the last person input that reached its terminal, and the last time the person turned idle sleep on or changed the idle time; an unprompted change does not move it. THE SYSTEM SHALL check all eight conditions again right before it ends the CLI, and SHALL NOT end it when one of them holds. (modified by 0022, 0024, 0055, 0088, 0093, 0112)
- **0018/FR-003** (US1): WHEN the system puts an agent to sleep, THE SYSTEM SHALL end the agent's CLI as the person's stop does (0001 A3), SHALL show the agent as `asleep` once the CLI has ended, SHALL keep the last session as the session that a wake continues, SHALL keep the recent output of that session with the lines that the CLI printed while it ended, SHALL add one action record entry for the sleep, and no separate stop entry, with the office as actor and the reason "idle for N minutes", or, for a sleep that an agent asked for (0088/FR-007), with that agent as actor and the reason "put to sleep by <agent name>", and SHALL NOT notify the person or add a Needs you item for the sleep or for the end of the CLI that the sleep caused. (modified by 0088)
- **0018/FR-004** (US1, US2): WHILE an agent is asleep, THE SYSTEM SHALL keep it `asleep` across server and machine restarts and after idle sleep is turned off, until the person wakes it, a run of a schedule wakes it (0025/FR-010), a directive or a report wakes it (0059/FR-001), its CEO or team lead wakes it (0088/FR-008), the office wakes a kept-awake CEO (0088/FR-002), the person or an agent-made action stops it (it then shows `stopped`), deletes it, starts a new task on it (0001/FR-024), or continues one of its sessions (0001/FR-025), or an agent-made action starts it as 0002/FR-008 allows for an agent that is not running; and SHALL NOT list it in "Resume interrupted" (0013/FR-001). (modified by 0025, 0059, 0088)
- **0018/FR-005** (US4): WHILE an agent is going to sleep or asleep, THE SYSTEM SHALL accept a directive to it and a report to it as 0059/FR-001 and 0059/FR-002 say, SHALL answer the sender that the receiver is asleep and is being woken, with the place of the entry in the queue, and SHALL record the directive or the report, and each refusal at sending, as 0002/FR-011 and 0015/FR-009 require; IF the agent's CLI cannot continue its last session for another reason than a moved session (0097/FR-004), THEN THE SYSTEM SHALL refuse the directive or the report with the reason that the receiver is asleep and its session cannot be continued (0059/FR-001); and WHEN a directive or a report still waits in the queue of an agent that is going to sleep, THE SYSTEM SHALL keep it in its place instead of withdrawing it, SHALL wake the agent once it is asleep (0059/FR-002), and SHALL record a withdrawal of it, when 0059/FR-004 or 0012/FR-005 withdraws it, as 0012/FR-005 requires. (modified by 0059, 0097)
- **0018/FR-006** (US2): WHILE an agent is asleep, THE SYSTEM SHALL offer the person a Wake button in the agent's details and in its terminal view; WHILE an agent is asleep and its terminal view has keyboard focus, THE SYSTEM SHALL wake the agent when the person presses Enter and SHALL send no key from that view to any CLI; and THE SYSTEM SHALL carry out a wake while the office or the agent is on hold.
- **0018/FR-007** (US2, US3): WHEN the person wakes an agent, THE SYSTEM SHALL continue the agent's last session where its CLI supports it (0001/FR-025) and otherwise start a new session at once with the reason, SHALL apply the fallback of 0013/FR-004 and the hold of 0013/FR-005 to this start as 0013 applies them to a start of its action, and SHALL add one action record entry for the wake with the person as actor, with the reason when the wake started a new session; IF the agent is not asleep when the system carries out the wake, THEN THE SYSTEM SHALL start nothing and tell the person that the agent is no longer asleep.
- **0018/FR-008** (US2, US3): THE SYSTEM SHALL show the result of each wake as text in the agent's details and terminal view as soon as it is known: waking, checking (during the check period), continued, new session (with the reason), on hold (with the reason), not continued (with the reason, only for a wake on directive that starts no new session or starts nothing, 0059/FR-004), or no longer asleep. (modified by 0059)
- **0018/FR-009** (US1): IF the agent's CLI does not end when the system puts the agent to sleep (the 0001 stop fails), THEN THE SYSTEM SHALL leave the agent's status as the CLI shows it, SHALL record the failure once in the agent's action record with the office as actor and the reason, and SHALL NOT try to put that agent to sleep again until it has made a prompted change to `waiting for input` after the failure and the idle time has passed since that change; an unprompted change SHALL NOT allow a new try. (modified by 0022)

This change modified: 0001/FR-014. The final text is under the change that owns that id.

Change 0022 modified 0018/FR-002, 0018/FR-009, and the Terms Idle and Idle since. Change 0055 modified 0018/FR-002 again, for condition (d). Change 0059 modified 0018/FR-004, 0018/FR-005, and 0018/FR-008, and removed 0018/SC-009. Change 0088 modified 0018/FR-002 (condition (h): a kept-awake CEO is never put to sleep), 0018/FR-003 (the actor and reason of a sleep that an agent asked for), and 0018/FR-004 (a wake by the CEO or team lead, and the office's wake of a kept-awake CEO). Change 0094 changed no text here, but an answer key at a question of the CLI stops counting as unsent person text in condition (e) once the question is over (0094/FR-001). The text above is final. The Terms are under Change 0022, Terms.

### Preserved behaviors

- **0018/PB-1:** No agent starts without an explicit action. The office starts no agent by itself, at a server start or at any other time (0001/FR-004, 0013 PB-1). The fallback of FR-007 follows only the person's wake.
- **0018/PB-2:** While idle sleep is off, the office behaves as before this change: it ends no CLI and starts nothing because of idle time.
- **0018/PB-3:** A hold refuses only agent-made actions. The office carries out the person's own actions, Wake included, as before (0007 PB-1, PB-2). A hold stops no CLI by itself; a hold keeps an agent awake (FR-002 c).
- **0018/PB-4:** The person's stop, new task, continue, and delete do what they did before (0001/FR-012, FR-024, FR-025). Each start, continue, stop, and hold is recorded in the action record with its actor (0001/FR-011, 0007/FR-010).
- **0018/PB-5:** Person input reaches the terminal of every agent whose CLI runs unchanged, and at once except WHILE the office sends a text into it (0110/FR-001), which takes at most about 2 seconds (0110, Terms), and the app shortcuts still leave a focused terminal (0001/FR-017 as modified by 0003, 0012 PB-5).
- **0018/PB-6:** The notification of a wake hold is a notification of an automatic hold under 0003/FR-006 as modified by 0007: it names the agent and the event, and the focused-terminal exception does not apply to it (0013 PB-6).
- **0018/PB-7:** Every status, `asleep` included, shows as text, never color alone, in the agent list, the office scene, and the subtree read of 0014/FR-001 (0001/FR-014, 0005 PB-3, 0014/FR-001).
- **0018/PB-8:** office-harness creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Idle sleep setting | Whether the office puts idle agents to sleep. | on or off, idle time in minutes, when it was last turned on or changed | One per office; kept by the background server. |
| Agent (extends 0001) | One agent. | status: also `asleep`; idle since (kept only while the background server runs) | As in 0001. |
| Session (extends 0001) | One run of an agent CLI. | the last session of an asleep agent is the one a wake continues | As in 0001. |
| Action record entry (extends 0001) | One recorded action. | actions now also sleep, failed sleep, and wake; reason (optional) | Belongs to the agent it names (0001/FR-011). |
| Wake result | What a wake did. | agent, result (waking, checking, continued, new session, on hold, not continued, no longer asleep), reason | Shown in the agent's details and terminal view; not stored; it shows until the agent's next sleep, the person's next action on the agent, or a server restart. |

### Success criteria

- **0018/SC-001:** With idle sleep never turned on, 10 agents that wait for input for 24 hours cause 0 sleeps, 0 starts by the office, and 0 sleep entries in the action record.
- **0018/SC-002:** With an idle time of 5 minutes and 10 idle agents for which no blocking condition holds, 100% of them show `asleep` within 6 minutes and 10 seconds of their idle-since moment (5 minutes of idle time, at most 60 seconds to begin, at most 10 seconds of stop grace time).
- **0018/SC-003:** For each of the blocking conditions (b) to (f) of FR-002, an idle agent for which only that condition holds is put to sleep 0 times in 3 times the idle time; for condition (a), an agent that changes to `working` between the first and the last check is stopped 0 times in 10 tries.
- **0018/SC-004:** After the person turns idle sleep on with 30 minutes, 10 agents that were idle for 3 hours cause 0 sleeps in the first 30 minutes.
- **0018/SC-005:** For an asleep agent whose CLI can continue its session, 1 key press (Enter) or 1 button press wakes it, and in 100% of 20 wakes the agent runs its last session again within 10 seconds of the press.
- **0018/SC-006:** Over 20 sleep and wake cycles, each sleep adds exactly 1 action record entry (office as actor) and each successful wake adds exactly 1 (person as actor), and the sleeps cause 0 notifications and 0 Needs you items.
- **0018/SC-007:** A wake of an agent whose CLI ends within 1 second of every start starts the agent at most 2 times; then the agent is on hold and exactly 1 notification names it.
- **0018/SC-008:** After 10 server restarts, 5 of them after a SIGKILL of the server, 100% of the agents that were asleep still show `asleep`, 0 of them start without a person action, and "Resume interrupted" lists 0 of them.
- **0018/SC-009:** Removed by 0059. It counted the refusals of directives and reports to an asleep agent. 0059/SC-001 and 0059/SC-002 count the directives and reports that wake an asleep agent instead. (removed by 0059)

### Notes from Deviations

- **A sleep whose CLI ended on its own (0018/FR-009).** A sleep whose CLI ended on its own just before the stop records one failed `sleep` entry with the reason "the CLI had already ended", answers `conflict` with that text, and changes no status: the exit event of the CLI sets it as for any exit. The agent is not asleep then. The office does not bar the agent, because the stop did not fail, and it has left `waiting for input` anyway.
- **A client cannot wake an agent past the watch.** A user client cannot send `agent.wake`. It gets `invalid` "agent.wake is made by wake.start only", as for `agent.sleep`, because a bare wake skips the 0013 watch. `wake.start` and the bulk resume run it inside the server. The desktop app sends only `wake.start`.
- **Refused directive to an asleep agent (0018/FR-005, before 0059).** Change 0059 replaced this refusal for an asleep agent whose CLI can continue its last session (see 0018/FR-005 as modified). The action record shows the refusal with the same `invalid: ` prefix that the not-running refusal has. The wire message is the contract text "the agent is not running, it is asleep: <name>".
- **Idle time check in two places.** The desktop app checks the idle time (0, or 5 to 1440) before it sends `settings.set`, and the server checks it again. The server decides.
- **Sign-in check before a wake.** `agent.wake` is a starting request, so the sign-in check of 0019 also runs before a wake, and a stopping server refuses a wake as it refuses any start.
- **The wake result is not stored (assumption A13 of 0018).** It shows until the agent's next sleep, the person's next action on the agent, or a server restart. The action record, the status, and the hold list keep what happened.

## Change 0022: Idle agents sleep past their waiting item, and one wait gives one item

### Intent

A hands-on run of idle sleep (0018) with a real `claude` showed two faults. First, each change from `working` to `waiting for input` adds a Needs you item, and any item keeps the agent awake, so an idle agent sleeps only after the person opens its terminal or dismisses the item. Second, `claude` redraws a hint line now and then while it waits. The office reads that output as `working` for a moment, the item leaves, and the return to `waiting for input` adds a new item and a new notification: the run saw 4 to 8 of them per agent with no input. With 20 to 30 agents, an idle `claude` that nobody looks at never sleeps, and the person learns to ignore the alerts. This change lets an item that only says "waiting for input" stop keeping an agent awake, keeps every other item kind as a blocker, and makes one wait give one item and one notification.

### Requirements

- **0022/FR-001** (US1): WHEN the system puts an agent that has a plain waiting item to sleep, THE SYSTEM SHALL keep that item in Needs you with its wait time and its latest event, SHALL record no event on it for the sleep, and SHALL remove it only as 0008/FR-004 and 0008/FR-005 say, for example when the person opens the agent's terminal, dismisses the item, or wakes the agent and it changes to `starting`.
- **0022/FR-002** (US1): IF the system cannot read the screen of an agent that has a waiting item at a check of 0018/FR-002, THEN THE SYSTEM SHALL treat that item as not plain and SHALL NOT put the agent to sleep at that check.

This change modified: 0003/FR-006, 0003/SC-004, 0008/FR-001, 0008/FR-005, 0018/FR-002, 0018/FR-009, and the 0018 Terms Idle and Idle since. The final text of 0003/FR-006, 0003/SC-004, 0018/FR-002, 0018/FR-009, and the Terms is under the change that owns each id, or under Terms below. The final text of 0008/FR-001 and 0008/FR-005 is under [Change 0008](../needs-you-queue/SPEC.md).

### Preserved behaviors

- **0022/PB-1:** An item that recorded a bell, an automatic hold, a resume hold, or a kept leftover, an item that holds a report for the person, and a waiting item whose agent's screen shows an open question under the 0012 question check keep the agent awake (0018/FR-002 b, as modified). Holds, waiting directives and reports, pending office text, unsent person text, and running children keep it awake as before (0018/FR-002 c to f).
- **0022/PB-2:** When the person opens an agent's terminal by any route or dismisses its item, the item leaves Needs you at once (0008/FR-004), and opening the terminal marks the agent's notifications read (0003/FR-009). A click on a system notification is an exception, as 0008/FR-004 and 0003/FR-009 say. Dismiss changes no status and is not recorded (0008 A4). (modified by 0111)
- **0022/PB-3:** An agent that works after a wait end, such as a person input, a directive, a report, or office text, and then changes back to `waiting for input` gets a new item and 1 notification, under the read rule of 0003/FR-006 (b), and its earlier item leaves when it changes to `working` (0008 US1 scenario 5).
- **0022/PB-4:** A bell, an exit, a failure, an automatic hold, a resume hold, a kept leftover, and a report for the person notify and change the item as before, with the coalescing of 0003/FR-006 (a). This change touches only the change between `working` and `waiting for input`.
- **0022/PB-5:** The status that the office shows does not change: an unprompted change still shows `working` for as long as the CLI prints, in the agent list, the office scene, and the subtree read of 0014 (0001/FR-014).
- **0022/PB-6:** While idle sleep is off, the office puts no agent to sleep and starts nothing because of idle time (0018 PB-2). A sleep adds no notification and no item (0018/FR-003).
- **0022/PB-7:** A failed sleep leaves the agent's status as the CLI shows it and adds exactly 1 action record entry, with the office as actor and the reason (0018/FR-009, as modified).
- **0022/PB-8:** office-harness creates, changes, or deletes nothing in a CLI's configuration, and the question check reads only the screen copy that the office keeps (0001/FR-021, 0012 PB-4).

### Terms

Terms that this change defines. The other terms are as in 0001, 0003, 0007, 0008, 0012, 0013, 0015, 0017, and 0018.

| Term | Meaning |
|---|---|
| Work bound | The quiet period plus 10 seconds: 15 seconds with the default quiet period of 5 seconds (A10). |
| Wait end | One of these events for one agent: (1) a person input reaches its terminal; (2) the office types text into its terminal, such as a directive, a report, a startup prompt, or other office text, with or without Enter; (3) a session of its CLI starts, continues, or ends for any reason (exit, failure, stop, sleep, sign-in check, server stop); (4) the agent has shown `working` without a break for longer than the work bound. |
| Unprompted change | A change of an agent's status from `waiting for input` to `working`, or from `working` back to `waiting for input`, when no wait end occurred since the agent last changed to `waiting for input` in its current session. A redraw of a hint line is one example. A change to `working` is unprompted at first; when that stretch of `working` passes the work bound, the stretch is a wait end (4), and the return to `waiting for input` is prompted. |
| Prompted change | A change of status between `working` and `waiting for input` that is not unprompted. The first change to `waiting for input` in a session is always prompted, because the start of the session is a wait end. |
| Wait | The time from an agent's prompted change to `waiting for input` until its next wait end. Unprompted changes stay inside the same wait. |
| Waiting item | An item in Needs you whose events since it was added are only waits for input and permission asks, whose latest event is a wait for input, and that holds no report for the person. A wait for input is a change to `waiting for input`, or the event that an item gets when its screen ask ended, or its ask ended with the turn, and the agent still waits (0093/FR-002, 0024/FR-013). (modified by 0112) |
| Plain waiting item | A waiting item for which the question check finds no open question on the agent's screen at a check of 0018/FR-002. |

Modified terms of 0018 (final text):

- **Idle:** The agent's status is `waiting for input`. The idle time counts from the idle-since moment, which an unprompted change (0022 Terms) does not move.
- **Idle since:** The latest of three moments: the agent's last prompted change to `waiting for input` (0022 Terms), the last person input that reached its terminal, and the last time the person turned idle sleep on or changed the idle time. An unprompted change does not move it.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Wait | The time from a prompted change to `waiting for input` until the next wait end. | agent, start time, whether a wait end has occurred, start of the current stretch of `working` | At most one open wait per agent. It ends at a wait end. It is not shown and lives only while the session runs; a server stop is a wait end. |
| Item (extends 0008) | One agent that waits for the person. | adds: whether it recorded any event other than a wait for input or a permission ask | As in 0008: at most one per agent, kept by the background server. Whether it is a waiting item follows from this attribute, its latest event, and its report; whether a waiting item is plain follows from the question check at each sleep check. |

### Success criteria

- **0022/SC-001:** With an idle time of 5 minutes and 10 idle agents that each have a plain waiting item and no other blocking condition, and with no person action, 100% of them show `asleep` within 6 minutes and 10 seconds of their idle-since moment, and 100% of their items are still in Needs you afterwards.
- **0022/SC-002:** For each of these item kinds alone, a recorded bell, a recorded automatic hold, a recorded resume hold, a report for the person, and an open question on the screen (a yes-or-no choice, a choice list with a selection mark, and a request for permission), an idle agent whose only blocking condition is that item is put to sleep 0 times in 3 times the idle time.
- **0022/SC-003:** A test CLI that answers one prompt and then prints one line on its own every 30 seconds for 20 minutes, with no input, causes exactly 1 `waiting for input` notification and exactly 1 item, and the item's wait time at the end is at least 20 minutes.
- **0022/SC-004:** With a real `claude` that answers one prompt and then gets no input for 30 minutes, the person gets exactly 1 `waiting for input` notification for that agent (the 0018 hands-on run saw 4 to 8), and with an idle time of 5 minutes the agent shows `asleep` within 6 minutes and 10 seconds of its prompted change, with 0 dismisses and 0 terminal opens.
- **0022/SC-005:** In 10 rounds in which a directive reaches an agent that has an item, 10 of 10 items leave when the agent changes to `working`, and 10 of 10 returns to `waiting for input` each add exactly 1 new item and 1 notification.
- **0022/SC-006:** In 10 sleep checks of an agent that has a waiting item and whose screen cannot be read, the agent is put to sleep 0 times.
- **0022/SC-007:** In 10 rounds in which the person opens an agent's item and the agent then works for 2 minutes on its own, with no input, and returns to `waiting for input`, 10 of 10 returns each add exactly 1 new item and 1 notification, and with an idle time of 5 minutes the agent is put to sleep 0 times before 5 minutes have passed since that return.

### Notes from Deviations

- **No requirement is deferred or changed.** The Deviations section of 0022 is empty.
- **Criteria that tests ran with fewer rounds or shorter times (QA report).** 0022/SC-001, 0022/SC-003, 0022/SC-005, and 0022/SC-007 ran with fewer agents or rounds, a shortened quiet period, a shortened idle time, or a shorter run than the criterion states. 0022/SC-004 passed in a 30-minute run with a real signed-in `claude`: 1 notification, and a sleep 311.4 seconds after the prompted wait, with no dismiss and no terminal view open.
- **A failing stop (0018/FR-009, as modified).** The fake CLIs cannot make a stop fail, so a unit test covers the rule that a failed sleep bars the agent until a prompted wait, and no integration test covers it.
- **Assumption that the text names.** The bare `A10` in the Terms above names this assumption of 0022:
  **A10:** The work bound is the quiet period plus 10 seconds. A single redraw of a hint line no longer shows `working` (0050/FR-002), but a short run of visible output does, and the status then stays `working` until one quiet period passes with no visible output, so such a run shows `working` for about one quiet period. A fixed 10 seconds would make every such run count as work once the person sets a quiet period of 10 seconds or more. 10 more seconds keep these runs inside the bound and still end the wait for real work within seconds. A CLI that prints by itself without a break for longer than the bound while it waits, such as a long animation, gives 1 new item and 1 notification at its return. (modified by 0050)

## Change 0059: Wake an asleep agent on a directive or a report

### Intent

With idle sleep on (0018), a lead's directive to an asleep member is refused, and so is a member's report to an asleep lead (0018/FR-005). The lead learns that the receiver is asleep, but it cannot wake it, so the person must wake the member by hand, and a report to an asleep lead is lost. A run of a schedule already wakes its asleep target (0025/FR-010). This change makes a directive or a report to an asleep agent wake that agent in its last session, and then delivers the entry through the queue of 0012. A wake that cannot continue the last session starts no new session: it withdraws the entries and tells the person.

### Terms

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

### Requirements

- **0059/FR-001** (US1, US2): WHEN the system accepts a directive (a task directive included) or a report to a parent whose receiver is asleep, after every check at sending has passed (the descendant and role rules of 0002/FR-008, the text rules of a directive (0002 Terms, refused as 0002/FR-009 says) or of a report (0015/FR-001), holds (0007/FR-002, 0007/FR-004), rate limits (0007/FR-007, 0015/FR-006), and queue room (0012/FR-004, 0015/FR-010)), THE SYSTEM SHALL put the entry in the receiver's queue, SHALL answer the sender that the entry waits, with its place in the queue, and that the receiver is asleep and is being woken, SHALL wake the receiver by continuing its last session as 0018/FR-007 continues it, with the sign-in check of 0019/FR-001 and without the fallback of 0013/FR-004 or the hold of 0013/FR-005, and SHALL add one wake entry to the receiver's action record with the sender as the actor and the reason "a directive from <sender name>" or "a report from <sender name>"; IF the last session of the receiver is a moved session (0097 Terms), THEN THE SYSTEM SHALL wake the receiver in a new session with the reason (0097/FR-004) in place of the continue; IF the receiver's CLI cannot continue its last session for any other reason (0001/FR-025), THEN THE SYSTEM SHALL refuse the directive or the report with the reason that the receiver is asleep and its session cannot be continued, record the refusal as 0002/FR-011 and 0015/FR-009 require, and start nothing; WHILE a wake of the receiver runs or waits, for any cause, THE SYSTEM SHALL start no second wake: a later directive or report, or a run of a schedule (0025/FR-010), that finds such a wake starts none, and its entry joins the waiting entries of that wake behind the earlier ones; and WHEN the person's Wake (0018/FR-006) or an answer (0055/FR-003) finds a wake on directive of the receiver, THE SYSTEM SHALL start no second wake, SHALL make that wake the person's wake from that moment, with one added wake entry that names the person as actor, so that the checks of FR-004 before the start and its not-continued clause no longer apply to it, and the fallback of 0013/FR-004 and the hold of 0013/FR-005 apply as to the person's wake, and SHALL show the person that wake's result. (modified by 0097)
- **0059/FR-002** (US1): WHEN the system accepts a directive or a report to a parent as FR-001 says and the receiver is going to sleep, THE SYSTEM SHALL accept it in the same way, SHALL wait until the receiver is asleep, and SHALL then wake it as FR-001 says; IF the receiver does not become asleep for any reason (the last check of 0018/FR-002, or 0018/FR-009), THEN THE SYSTEM SHALL drop that wake and keep the entries in the queue under the delivery conditions.
- **0059/FR-003** (US1): WHILE the waiting entries of a wake wait for its result, the check period included, THE SYSTEM SHALL type none of them, SHALL keep each in its place in the queue, and SHALL give the entry at the head the wait reason "the agent is being woken: " followed by the wake result (0018/FR-008), or "the agent is being woken: going to sleep" while the wake waits (FR-002); this wait reason SHALL take the place of the reasons of 0058/FR-002 for the head entry until the wake result is final, and the reasons of 0058/FR-002 SHALL apply again after it; and THE SYSTEM SHALL count the 10 minutes of 0012/FR-005 for each entry from the moment it accepted the entry, as for every entry.
- **0059/FR-004** (US2): WHEN a wake on directive is about to start the receiver's CLI, THE SYSTEM SHALL first withdraw the waiting entries of each sender that an office hold (0007/FR-002) or an agent hold (0007/FR-004) now covers, with the reason of that hold, and IF no waiting entry of the wake remains, or such a hold covers the receiver, THEN THE SYSTEM SHALL start nothing, withdraw the remaining entries with the reason of the receiver's hold, and leave the receiver `asleep` with the same last session, SHALL show the wake result `not continued` with that reason, and SHALL add no notification; IF the continued session of a wake on directive, or its new session of 0097/FR-004, ends by itself within the check period, does not start, or the sign-in check refuses its start (0019/FR-002, 0019/FR-005), THEN THE SYSTEM SHALL start no further session for that wake, SHALL show the wake result `not continued` with the reason, SHALL leave the receiver with the status that its ended or not-started CLI, or 0019/FR-002, set, SHALL withdraw every waiting entry of the wake without typing any part of it, with the wake's reason, and SHALL add no notification of its own: the exit or failure notification of 0003/FR-006, or that of 0019/FR-005, is the one notification for that wake; IF any other wake that has waiting entries ends `on hold` or its session does not start, THEN THE SYSTEM SHALL withdraw every waiting entry of that wake without typing any part of it, with the wake's reason, and SHALL add no notification of its own; and THE SYSTEM SHALL record each withdrawal of this requirement once, with the entry text and the reason, as the rules of each entry kind record a withdrawal (0012/FR-005, 0015/FR-009, 0058/FR-003), and SHALL NOT withdraw or record the same entry again under another condition of 0012/FR-005. (modified by 0097)

This change modified: 0018/FR-004, 0018/FR-005, 0018/FR-008 (final text under Change 0018), 0015/FR-005 (see [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)), 0012/PB-1 (see [Directive delivery](../directive-delivery/SPEC.md)), and 0025/FR-010 (see [Scheduled directives](../scheduled-directives/SPEC.md)). It removed 0018/SC-009 and 0025/PB-6.

### Preserved behaviors

- **0059/PB-1:** No agent starts without an explicit action (0018/PB-1, 0025/PB-1). The office starts no agent by itself, at a server start or at any other time. Each wake of this change has a cause that the action record names: an accepted directive or report, an agent-made action recorded with that agent as actor. An agent that is still asleep at a server start is not woken at that start, also when entries for it were kept (0063/FR-001, 0063/PB-2). A wake on directive has no fallback, so 0018/PB-1 stays true; a schedule's fallback comes from 0025/FR-010 unchanged.
- **0059/PB-2:** Holds and the tree rules refuse at sending as before, so no wake happens: a directive to a target that a hold covers, or from a sender that a hold covers, is refused (0007/FR-002, 0007/FR-004, 0002/FR-009), and so is a directive to an agent that is not a descendant of the sender (0002/FR-008). Rate limits and the queue limits count as before (0007/FR-007, 0015/FR-006, 0012/FR-004, 0015/FR-010); a wake adds nothing to any count.
- **0059/PB-3:** A directive or a report to an agent that is `stopped`, `exited`, `failed`, or `interrupted` is refused as not running, as today (0012/PB-1 and 0015/FR-005, as modified here). Nothing starts.
- **0059/PB-4:** A run of a schedule wakes its asleep target as before (0025/FR-010), with the fallback; only when a wake of the target already runs or waits does it join that wake.
- **0059/PB-5:** The end notice of a temp wakes no parent. It follows 0020/FR-007 as today: it goes into the parent's queue only WHERE the parent runs.
- **0059/PB-6:** While idle sleep is off, the office puts no agent to sleep and starts nothing because of idle time (0018/PB-2). An office with no asleep agent behaves as before this change.
- **0059/PB-7:** The person's Wake button and the Enter wake work as before (0018/FR-006, 0018/FR-007, 0018/FR-008), also under a hold (0018/PB-3). When a wake on directive of the agent already runs or waits, the person's Wake starts nothing new: it makes that wake the person's wake and shows its result (FR-001).
- **0059/PB-8:** An agent-made start of an asleep agent stays a start, not a wake, and an agent-made stop makes it `stopped` (0018 A10). Every agent request other than a directive and a report to a parent treats an asleep agent as not running, as before. Agents get no wake request.
- **0059/PB-9:** Agents get no events from the office (0015/PB-7): the sender learns of a wake only from the answer to its request, and of a withdrawal only from its action record.
- **0059/PB-10:** office-harness creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021), and the office never submits a startup prompt outside 0052/FR-002 (0019/PB-3).

### User experience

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

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Entry (extends 0012 and 0058) | One item in an agent's queue. | adds: whether it waits for a wake of its receiver | As in 0058. The waiting entries of one wake all belong to one receiver. |
| Wake (extends 0018) | One wake of one agent. | adds the causes: a directive, a report; actor: the sender for a wake on directive, the person from the moment the person's Wake or an answer joins it; the result `not continued` with the reason | At most one wake runs or waits per agent at a time (FR-001). It is recorded in the receiver's action record. |
| Action record entry (extends 0018) | One recorded action. | adds the wake reasons "a directive from <sender name>" and "a report from <sender name>", and the refusal "asleep and its session cannot be continued" | Belongs to the receiver. A withdrawal of FR-004 also shows in the records that the rules of its entry kind name. |

### Success criteria

- **0059/SC-001:** Of 20 directives that leads send to 20 asleep `claude` members whose CLI can continue its session, one directive to each member, 20 of 20 are submitted in the member's last session within 60 seconds of sending, with 0 person actions.
- **0059/SC-002:** Of 10 reports that 10 members send to their asleep leads, 10 of 10 are typed into the lead's last session within 60 seconds of sending, with 0 person actions.
- **0059/SC-003:** To one asleep lead, within 5 seconds, its parent sends 3 directives and 2 of its members send 1 report each. Its action record gets exactly 1 wake entry, and 5 of 5 entries are delivered in the order the office accepted them.
- **0059/SC-004:** Of 10 wakes on directive whose continued session ends within 1 second and 10 whose sign-in check refuses the start, each on a different receiver with 2 waiting directives, 40 of 40 directives are withdrawn with 0 characters typed, each withdrawal shows exactly once in each action record that its entry kind names, with the wake's reason, 0 new sessions start, and the person gets exactly 1 notification per failed wake.
- **0059/SC-005:** Of 20 directives and reports sent to agents that are `stopped`, `exited`, `failed`, or `interrupted` (5 to each status), 20 of 20 are refused, and 0 agents start.
- **0059/SC-006:** Of 10 wakes on directive that the person's Wake joins while the sign-in check runs, with a CLI that ends within 1 second of every continue, 10 of 10 fall back once to a new session (0013/FR-004), and 10 of 10 receivers have a wake entry with the person as actor.
- **0059/SC-007:** In 10 rounds, 1 directive each, accepted while the receiver is going to sleep and after the last check of 0018/FR-002, 10 of 10 are submitted after one wake, and 0 are withdrawn because of the sleep.
- **0059/SC-008:** Of 10 directives to asleep receivers whose CLI cannot continue its last session for another reason than a moved session (0097/FR-004), 10 of 10 are refused at sending with the reason, 10 refusals are recorded, and 0 agents start.
- **0059/SC-009:** With a CLI that ends within 1 second of every continue, in 10 wakes on directive with one waiting directive each, 0 characters of any entry go into the refused session, and 0 new sessions start.
- **0059/SC-010:** Of 5 asleep temps whose wake on directive is not continued, 5 of 5 temps end as 0020/FR-005 says, their entries are withdrawn once, and 0 holds are set.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| Two senders send to the same asleep agent at the same time. | Concurrent | One wake; both entries wait in the order the office accepted them (FR-001, SC-003). |
| A directive arrives while the wake runs. | Concurrent | It joins the waiting entries behind the earlier ones; no second wake (FR-001). |
| A directive arrives while the person's wake, a schedule's wake, or the wake for an answer (0055/FR-003) of the receiver runs. | Concurrent | No second wake; the entry joins the waiting entries of that wake, which keeps its fallback; FR-004 applies when it ends `on hold` or its session does not start (FR-001). |
| A run of a schedule is due while a wake on directive of its target runs or waits. | Concurrent | The run makes no wake; its directive joins the waiting entries at once, and the run result is `waiting` with the place, then `submitted` or `unsubmitted`, or `failed` with the wake's reason when the wake is not continued (0025/FR-010 as modified); that failed run adds the notification of 0025/FR-011 to the exit or failure notification of the wake. |
| The person presses Wake, or sends an answer (0055), while a wake on directive of the agent waits for its start (the sign-in check included). | Concurrent | No second wake; the wake becomes the person's wake, the checks of FR-004 before the start and its not-continued clause no longer apply, and the fallback of 0013/FR-004 applies (FR-001, PB-7, SC-006). |
| The receiver's CLI cannot continue its last session, and it is no moved session (0097/FR-004). | Invalid | Refused at sending with the reason, also when another wake of the receiver waits; nothing starts (FR-001, SC-008). |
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

### Assumptions

- **A1:** A wake on directive continues the last session as the person's wake does (0018/FR-007), with the sign-in check, as for a schedule run (0025/FR-010). Only the actor, the reason, and the missing fallback differ.
- **A2:** After a wake that continues the last session, no startup prompt waits, so the office types the entries under the rules of 0012 and 0015 with no person action, as it types the directive of a schedule after its wake (0025/SC-009). A new session would show the startup prompt unsubmitted (0019/PB-3), which is pending office text (0012/FR-002, 0012/SC-007), so the entries would wait for the person, keep the agent awake, and run out under the 10 minutes. That is why a wake on directive has no fallback. This change adds no typing rule and never submits a startup prompt.
- **A3:** Wake on directive has no setting of its own. It applies to every asleep agent, also to one that stays asleep after the person turned idle sleep off (0018/FR-004), because a refusal would lose the entry.
- **A4:** The wake is part of the sender's accepted directive or report. Holds and rate limits check that action at sending (PB-2), the wake adds nothing to any count, and the office checks the holds again right before the wake starts the CLI (FR-004).
- **A5:** The 60 seconds of SC-001 and SC-002 hold the start of the wake (at most 10 seconds, 0018/SC-005), the check period of 20 seconds, the quiet period, and the delivery conditions of 0012/FR-002.
- **A6:** The rows on task directives (US1 scenario 6 and Edge cases) apply once 0052 has shipped with FR-002 amended. They need 0052/FR-002 to reuse only a run that started a new session: read literally, "a run that has had no input other than its unsubmitted startup prompt" also takes a run that a wake continued, and would put T-3 into the conversation of T-2. The person's wake has the same gap once 0052 ships. The required amendment of 0052/FR-002 is the replacement of its last clause "WHEN the target's run has had no input other than its unsubmitted startup prompt, THE SYSTEM SHALL use that run's session as the new task session." with "WHEN the target's run started a new session and has had no input other than its unsubmitted startup prompt, THE SYSTEM SHALL use that run's session as the new task session, and SHALL NOT use the session of a run that a continue, a resume, or a wake continued." This change records the amendment here as a dependency, and the plan of 0052 takes it before 0052 ships.
- **A7:** A failed wake on directive sets no hold. The receiver shows `exited` or `failed`, as after any CLI that ends, and the person starts it again. No team is put on hold because a member's report woke a lead whose CLI cannot start.

### Out of scope

- Waking an asleep agent on any agent request other than a directive or a report to a parent (subtree read, start, stop, new task, schedule and board requests); they treat it as not running (PB-8).
- Waking or starting an agent that is `stopped`, `exited`, `failed`, or `interrupted` (PB-3).
- A fallback to a new session for a wake on directive (A2).
- A setting that turns wake on directive off (A3).
- Waking a parent for the end notice of a temp (PB-5).
- Waking an agent at a server start for kept entries (PB-1).
- The wake for an answer of the person; 0055/FR-003 covers it.
- A "Wake all" action that wakes every asleep agent at once: a later change (follow-up), split out to keep this change within the size rule.
- Changes to the idle time rules, 0018/FR-002, the 10-minute limit, or the queue limits.

### Notes from Deviations

- **A wake on directive that the person joined also ends with `not_continued` when its first start fails (FR-001, FR-004, MODIFIED 0018/FR-008, the edge row on a join) (2026-12-16).** The edge row says that after the person joins, the not-continued clause of FR-004 no longer applies, FR-004 names the result `not_continued` for a wake that is not the person's, and 0018/FR-008 allows `not_continued` only for a wake on directive. The joined wake also publishes `not_continued`, with the reason, when its first start fails. Reason: nothing else ends the "waking" that the person's press showed, so the view always gets an end. The waiting entries of that wake are settled as for any wake of the person (one withdrawal each, with the reason "the wake did not start: <message>"), and the fallback of 0013/FR-004 does not run, because the start did not begin. (decided on the owner's behalf; the owner may overturn it)
- **In production, an answer to an asleep agent whose wake ends `on hold` is withdrawn with "the agent started a new session" (FR-001, 0055/FR-003) (2026-12-16).** Every wake that ends `on hold` has started a new session first (the fallback of 0013/FR-004), so the session change of 0055/FR-001 withdraws the waiting answer before the hold is the reason. The reason "the wake ended on hold" is reached only through a wake of the person whose session does not change. Reason: found in review of the code; both reasons withdraw the answer once and show "answer not delivered", so the person loses nothing. (decided on the owner's behalf; the owner may overturn it)
- **The fallback after a refused continue, with the person joined, is a wake of the office without `continue_only` (FR-001, FR-004) (2026-12-16).** When the continue of a wake on directive is refused (the session cannot be continued any more) and the person joined the wake or a person entry waits, the fallback of 0013/FR-004 is a normal wake with the office as actor (recorded as a wake, with the sender's detail kept), not a call of the resume handler's fallback step, because that step needs a status `exited` or `failed` and a refused session id, and the agent is still `asleep`. Reason: the wake still starts one new session at most, as the person's wake does, and the refusal stays the one wake entry with the sender as actor. (decided on the owner's behalf; the owner may overturn it)

## Change 0112: Sleep after a question that has ended

### Intent

An agent asks for permission on its screen, the person answers, and the agent waits again. It should then go to sleep like any idle agent. When the server pauses for about a second at the moment in which the question leaves the screen, it sees no work after the answer. The item in Needs you then stays, and because it once recorded a permission ask, it keeps the agent awake until the person opens the agent or dismisses the item. This change lets the agent sleep.

This change modified 0018/FR-002, the 0022 term Waiting item, and the 0022 key entity Item. Their final text is under the change that owns each.

### Preserved behaviors

- **0112/PB-1:** An item whose latest event is `asks permission` keeps its agent awake (0024/FR-017), and so does an open permission ask or screen ask without an item (0018/FR-002 g).
- **0112/PB-2:** A waiting item keeps the agent awake while the screen shows an open question under the question check, or cannot be read (0018/FR-002 b, 0022/FR-002).
- **0112/PB-3:** An item that recorded a bell, a failure, an exit, a hold, or a kept leftover, or that holds a report, keeps the agent awake, also when a permission ask came and ended after it (0022/PB-1).
- **0112/PB-4:** The item stays in Needs you when the agent goes to sleep, with its wait time and its latest event (0022/FR-001).
- **0112/PB-5:** A temporary agent with an item in Needs you is not ended because it is idle (0020/FR-004).

### Success criteria

- **0112/SC-001:** Of 10 agents whose question left the screen, and whose end the office saw later than the quiet period after their last output, 10 go to sleep in the time of 0018/SC-002, and 10 of 10 items are still in Needs you.
- **0112/SC-002:** Of 10 agents whose question still shows, 0 go to sleep in 3 times the idle time.
- **0112/SC-003:** For each other cause in PB-3, an item with that cause, then a permission ask, then its end keeps the agent awake.

### Edge cases

- A second question comes after the first one ended: its ask is the latest event, so the agent stays awake until this one ends too.
- The question leaves the bottom lines without an answer, for example behind new output: the ask is over by 0093/FR-002. The agent sleeps only when the question check finds no open question on its screen, and the item stays for the person.
- The item was stored by an earlier version after its ask had ended: it keeps the agent awake as before, until it leaves.

### Out of scope

- What the office takes as a question (0093), and when an ask ends.
- The status that shows after an ask.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0018-idle-sleep - 2026-11-23
- 0022-waiting-item-sleep - 2026-11-23
- 0055-answer-from-needs-you - 2026-12-16 - folded in as the modified 0018/FR-002 only; its own requirements are in the [Needs-you queue](../needs-you-queue/SPEC.md)
- 0088-ceo-always-awake - 2026-12-21 - modified 0018/FR-002, 0018/FR-003, and 0018/FR-004; its own requirements are in [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- 0093-question-on-screen - 2026-12-22 - modified 0018/FR-002; its own requirements are in [A question on the screen](../screen-question/SPEC.md)
- 0111-linux-hands-on-faults - 2026-12-27 - modified 0022/PB-2; its own requirements are in the [Needs-you queue](../needs-you-queue/SPEC.md)
- 0097-project-folder - 2026-12-23 - modified 0018/FR-005, 0059/FR-001, 0059/FR-004, and 0059/SC-008; its own requirements are in [Organization view](../organization-view/SPEC.md)
- 0112-sleep-after-ended-question - 2026-12-27 - extended on 2026-12-27: the term Waiting item also names the ask of an exact session that ended with its turn (0024/FR-013)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
