# CEO keep-awake

## Intent

The person must not start the CEO by hand after a restart of the machine or of the server. The office keeps each CEO awake through the background server: it continues the CEO when the server starts and starts it again when its CLI ends by itself, within a retry bound and under a switch that the person controls. The person's own Stop and every hold still win. At each server start the CEO gets one startup report of the agents of its team that are interrupted or asleep, and it continues the ones it chooses. A CEO, and a team lead for its own team, may also put an idle agent of its own subtree to sleep and wake an asleep one, under the same rules, holds, limits, and record as its other lifecycle requests. This file is the current truth of the capability. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0088-ceo-always-awake](../../changes/archive/0088-ceo-always-awake/SPEC.md)
- [0095-one-notice-for-a-retried-ceo](../../changes/archive/0095-one-notice-for-a-retried-ceo/SPEC.md)
- [0118-start-ends-office-hold](../../changes/archive/0118-start-ends-office-hold/SPEC.md)

The user stories, the preserved behaviors, the clarifications, and the deviations are in the archived spec. The `US` tags below name its stories.

## How to read this file

- An id such as `0088/FR-004` names the requirement `FR-004` of change 0088.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Change 0095 modified 0088/FR-005; the text here is final. It also modified 0003/FR-006 and 0003/SC-004, whose final text is in [Agent panel](../agent-panel/SPEC.md).
- Change 0118 modified 0088/FR-003; the text here is final. It also modified 0007/FR-006, whose final text is in [Hold switch and agent action limits](../hold-and-limits/SPEC.md).
- Change 0088 also modified entries that live in other files. The final text of 0018/FR-002, 0018/FR-003, and 0018/FR-004 is in [Idle sleep](../idle-sleep/SPEC.md). The final text of 0002/FR-008 is in [Agent hierarchy and directives](../agent-hierarchy/SPEC.md). The final text of the rate limit row "Starts, stops, new tasks, sleeps, and wakes by one agent" is in [Hold switch and agent action limits](../hold-and-limits/SPEC.md).

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0003: [Agent panel](../agent-panel/SPEC.md)
- 0002, 0052, 0074: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0012, 0063: [Directive delivery](../directive-delivery/SPEC.md)
- 0013: [Resume all interrupted agents](../bulk-resume/SPEC.md)
- 0017: [Orphan sweep](../process-cleanup/SPEC.md)
- 0018: [Idle sleep](../idle-sleep/SPEC.md)
- 0019: [CLI sign-in check](../cli-sign-in-check/SPEC.md)

## Requirements

- **FR-001** (US1, US3): THE SYSTEM SHALL offer, in the Settings tab of each CEO, the switch "Keep this CEO awake" with its state as text and one line that says what it does; SHALL keep its state across server and machine restarts; SHALL apply a change at once, without a restart; SHALL set it on for each CEO that the person creates and for each CEO of an office that upgrades (A1); SHALL offer it for no agent other than a CEO; and SHALL let only the person change it, refusing and recording a request of an agent to change it (0074/FR-008).
- **FR-002** (US1): WHEN the server starts, after the sweep of leftover processes (0017/FR-003) has ended, THE SYSTEM SHALL make one keep-awake start for each kept-awake CEO that is `interrupted` or `asleep`, or that is `exited` or `failed` because a keep-awake start of FR-003 still waited when the server stopped (its count of short runs is kept): it SHALL continue the CEO's last session as 0013/FR-003 continues it, with the sign-in check of 0019/FR-001 and the fallback of 0013/FR-004, or wake an asleep CEO as 0018/FR-007 wakes it, and add one action record entry with the office as actor and the reason "kept awake: server start"; IF the sweep cannot rule out a process of the CEO's last session (the mark of 0013/FR-008), THEN THE SYSTEM SHALL make no keep-awake start, SHALL set the keep-awake state to "waiting for you: a process of the last session may still run", and SHALL notify the person once, naming the CEO; and WHEN the person turns the keep-awake switch on for a CEO that is `interrupted`, `asleep`, `exited`, or `failed` and that the person did not stop (FR-004), THE SYSTEM SHALL make the same keep-awake start within 10 seconds.
- **FR-003** (US2): WHEN a kept-awake CEO has an unexpected end, THE SYSTEM SHALL make a keep-awake start after a wait of 10 seconds when no short run came before it, 60 seconds after one short run, and 5 minutes after two short runs in a row, continuing the last session where its CLI can (0001/FR-025) and else starting a new session with the reason as 0013/FR-004 does, and SHALL record each start with the office as actor and the reason "kept awake: the CLI ended by itself"; WHEN a keep-awake start runs longer than 10 minutes, THE SYSTEM SHALL set the count of short runs to zero; WHEN the third short run in a row ends, or the resume hold of 0013/FR-005 holds the CEO, THE SYSTEM SHALL make no further keep-awake start, SHALL put the CEO on hold (0007/FR-003) with the office as actor and the reason that names the 3 short runs, if no hold covers it yet, and SHALL notify the person once, naming the CEO, unless the resume hold already notified the person; IF a server stop ended the third short run, THEN THE SYSTEM SHALL do so at the next server start, in place of the keep-awake start of FR-002; and WHEN the person releases that hold, or ends it by a start, a continue, a wake, or a new task of the CEO (0118/FR-001), THE SYSTEM SHALL set the count to zero and keep the CEO awake again. (modified by 0118)
- **FR-004** (US3): WHEN the person stops a kept-awake CEO, THE SYSTEM SHALL make no keep-awake start of it, across server and machine restarts, until the person starts, continues, wakes, or gives a new task to that CEO; WHILE the office hold (0007/FR-002) or a hold on the CEO (0007/FR-004) is on, THE SYSTEM SHALL make no keep-awake start, SHALL keep the start that is due, and SHALL make it within 10 seconds after the last such hold is released; WHILE a kept-awake CEO is archived, THE SYSTEM SHALL make no keep-awake start of it; and THE SYSTEM SHALL NOT put a kept-awake CEO to sleep, by idle sleep (MODIFIED 0018/FR-002) or by any request.
- **FR-005** (US1, US2, US3): WHILE a CEO is kept awake, THE SYSTEM SHALL show its keep-awake state as text in its Details tab and in its row of the Organization view, within 2 seconds of each change and without a reload: "awake", "starting", "starting again in N seconds (short run K of 3)", "stopped by you", "waiting: office on hold" or "waiting: on hold" with the hold's reason, "stopped trying after 3 short runs", or "waiting for you: a process of the last session may still run"; SHALL give each keep-awake start the result text of 0013/FR-006; and SHALL send an OS notification for the CEO's ends and starts only for the cases that FR-002 and FR-003 name, never for a keep-awake start that succeeds: each exit or failure after which the office starts the CEO again by itself, and the one after which it gives up, adds an unread notification to the list and sends no OS notification (0003/FR-006 (d)), EXCEPT that an exit or a failure notifies as for any other agent WHEN the office did not make the start by itself (a keep-awake start or the fallback of 0013/FR-004) and the CLI ended within the check period of that start, or WHEN a hold covered the CEO at that moment. (modified by 0095)
- **FR-006** (US4): WHEN a CEO's first session after a server start is running and the check period of that start has passed, and at least one agent of its own subtree is `interrupted` or `asleep`, THE SYSTEM SHALL put one startup report as office text into the CEO's queue (0012), whatever started that session; the report SHALL list, at most 50 agents and "and <k> more" after them, each such agent with its name, role, status, the name of its last task (0052) or "no task", the start time of its last session, whether its CLI can continue that session, whether a hold covers it, and the number of directives and reports that wait in its queue (0063); SHALL say that the office continues none of them by itself and name the requests to continue (0074/FR-009) and to wake (FR-008); SHALL carry no terminal text and no secret value; and THE SYSTEM SHALL put no second startup report for the same server start.
- **FR-007** (US5): WHEN a CEO or a team lead asks to put an agent of its own subtree to sleep, THE SYSTEM SHALL put it to sleep as 0018/FR-003 does, with the asking agent as actor, only WHILE the target shows `waiting for input` and none of the blocking conditions (b) to (g) of 0018/FR-002 holds, the idle time excepted, and SHALL check them again right before it ends the CLI; IF the target does not show `waiting for input` or a blocking condition holds, THEN THE SYSTEM SHALL refuse the request with the reason that names the condition, record the refusal, and change nothing; and THE SYSTEM SHALL refuse a sleep of the asking agent itself, of an agent outside its own subtree, and of a kept-awake CEO, and record each refusal.
- **FR-008** (US4, US5): WHEN a CEO or a team lead asks to wake an asleep agent of its own subtree, THE SYSTEM SHALL wake it as 0018/FR-007 wakes it for the person, with the fallback of 0013/FR-004, the resume hold of 0013/FR-005, the sign-in check of 0019/FR-001, and the result texts of 0018/FR-008, SHALL record the wake with the asking agent as actor, and SHALL tell the asking agent the result; IF the target is not asleep, THEN THE SYSTEM SHALL refuse the request with the reason that the agent is not asleep and start nothing.
- **FR-009** (US4, US5): THE SYSTEM SHALL apply to each sleep and each wake that an agent asks for the rules of the agent's other lifecycle requests: the subtree and role rules of 0002/FR-008, the refusal of 0002/FR-009, the holds of 0007/FR-002 and 0007/FR-004 (also when the person's own wake would run under a hold, 0018/FR-006), the limit "Starts, stops, new tasks, sleeps, and wakes by one agent" of 0007 (MODIFIED), the automatic hold of 0007/FR-008, the action record with the agent as actor, and a refusal of a request that names an actor field; and SHALL show each sleep and wake that an agent made in the Organization view and the Office view within 2 seconds, without a reload, with no notification for the person.
- **0118/FR-001:** WHEN the person starts, continues, or wakes a CEO, or gives it a new task, and the office accepts the request, THE SYSTEM SHALL end a hold that the office set on that CEO, in the same way as the person's release ends it: the window shows the end within 2 seconds, the action record gets one release entry with the person as actor, and the hold does not come back after a restart. THE SYSTEM SHALL NOT end a hold for a start that the office, an agent, or a schedule makes.

## Terms

| Term | Meaning |
|---|---|
| CEO, team lead, member, subtree, descendant, directive | As defined in 0002. |
| Interrupted, Resume interrupted, check period, resume hold | As defined in 0013: the status after the server stopped while the agent ran; the person's action; the 20 seconds after a start; the hold of 0013/FR-005. |
| Asleep, idle sleep, wake | As defined in 0018. |
| Keep-awake switch | The new setting "Keep this CEO awake" of one CEO (FR-001). |
| Kept-awake CEO | A CEO whose keep-awake switch is on. |
| Keep-awake start | A start of a kept-awake CEO that the office makes by itself (FR-002, FR-003). |
| Unexpected end | An end of a kept-awake CEO's CLI that the office did not cause: not the person's stop, not a sleep, an archive, a delete, or the server's own stop. |
| Short run | A keep-awake start whose session ends by itself or by a server stop, or does not start, within 10 minutes of its start. |
| Keep-awake state | What the office does about a kept-awake CEO now (FR-005). |
| Startup report | The office text that a CEO gets once after a server start (FR-006). |
| Lifecycle request | A start, stop, new task, continue, sleep, or wake that an agent asks for. |

## User experience

- **Flow:** The Settings tab of a CEO gets one switch, "Keep this CEO awake", with a line: "The office starts this CEO when the server starts and when its CLI ends by itself. Your Stop and every hold still win." The Details tab and the Organization row of a kept-awake CEO show the keep-awake state as text (FR-005). The window gets no new screen for the agent requests; sleeps and wakes by an agent show as status changes and record entries.
- **States:**
  - Keep-awake switch on or off (FR-001).
  - Keep-awake state: awake, starting, starting again in N seconds (short run K of 3), stopped by you, waiting because of a hold (with the reason), stopped trying after 3 short runs, waiting for you because a process of the last session may still run (FR-005).
  - A sleep or a wake by an agent: done, or refused with the reason (FR-007 to FR-009).
- **Accessibility:** the switch works with the keyboard alone, and every state shows as text (0001/FR-028).

## Key entities

- **Keep-awake setting:** the CEO, on or off. It lives in the CEO's definition.
- **Keep-awake state:** the CEO, the state of FR-005, the count of short runs, the time of the next start, and whether the person's stop paused it. It survives a server restart.
- **Startup report:** the CEO, the server start it belongs to, and the listed agents with the fields of FR-006. It lives in the CEO's queue and its record.

## Success criteria

- **SC-001:** After 5 machine restarts with a kept-awake CEO that ran, the CEO runs again within 2 minutes of the server start with no action of the person (5 of 5), each with one record entry "kept awake: server start".
- **SC-002:** With a command that runs for 1 minute and then ends with an error, the office makes exactly 3 keep-awake starts after waits of 10 seconds, 60 seconds, and 5 minutes, then 0 more during 30 minutes, holds the CEO, and sends 1 notification (1 of 1).
- **SC-003:** After the person stops a kept-awake CEO, 0 keep-awake starts happen during 15 minutes and across 1 server restart (1 of 1); after the person starts it again, an unexpected end leads to a keep-awake start (1 of 1).
- **SC-004:** While the office hold is on, 0 keep-awake starts happen; within 10 seconds of the release the CEO starts (1 of 1).
- **SC-005:** With idle sleep on and an idle time of 5 minutes, a kept-awake CEO is still awake after 15 idle minutes (1 of 1), and a CEO with the switch off sleeps (1 of 1).
- **SC-006:** After a server start with 3 interrupted and 1 asleep agents in a CEO's subtree, the CEO gets exactly 1 startup report that lists the 4 agents with the fields of FR-006 and 0 terminal lines (1 of 1), and 0 of the 4 start without a request.
- **SC-007:** A sleep asked by a CEO succeeds for an idle member (1 of 1) and is refused with the named condition for a member that works, has a queued directive, or has a running child (3 of 3); a wake asked by a CEO continues the last session of an asleep member and records the CEO as actor (1 of 1).
- **SC-008:** With the office hold on, a hold on the target, or the 11th lifecycle request in 60 seconds, a sleep and a wake by an agent are refused and recorded (6 of 6).
- **SC-009:** When the sweep cannot rule out a leftover process of the CEO's last session, 0 keep-awake starts happen, the state says why, and 1 notification names the CEO (1 of 1).
- **SC-010:** A request to change the keep-awake switch from the CEO itself, from a team lead, and from a member is refused with the reason that only the person does it, recorded, and leaves the switch unchanged (3 of 3).
- **SC-011:** Each of the 7 keep-awake state texts of FR-005 shows in the CEO's Details tab and in its Organization row within 2 seconds of the change, without a reload (7 of 7).
- **SC-012:** With the server stopped 2 minutes after each start, 3 server starts in a row make 3 keep-awake starts; the 4th server start makes 0, holds the CEO, and sends 1 notification (1 of 1).
- **0095/SC-001:** A CEO that runs a short time after each start and fails gives 4 unread failures in the list, 0 OS notifications for them, and 1 OS notification for the hold (1 of 1).
- **0095/SC-002:** A CEO that fails once and runs on the next try gives 1 unread failure and 0 OS notifications for a failure, a start, or a hold (1 of 1).
- **0095/SC-003:** When the person starts a kept-awake CEO whose command ends at once, the person gets 1 OS notification for that start, 0 for the two tries of the office, and 1 for the hold (1 of 1).
- **0095/SC-004:** The failure of a team lead, and of a CEO with the switch off, each send 1 OS notification at once (2 of 2).
- **0118/SC-001:** For a CEO that the office holds, each of the 5 ways of the person (start, continue of a session, resume of interrupted agents, wake, new task) ends the hold (5 of 5): 0 holds are listed, 1 release entry names the person, and a directive of the CEO and a report of the lead below it are accepted.
- **0118/SC-002:** After such a start a run of a schedule for the lead below the CEO is no longer refused (1 of 1).
- **0118/SC-003:** After three short runs and a start by the person, the CEO is kept awake again: its next unexpected end gets a keep-awake start (1 of 1).
- **0118/SC-004:** A hold of the person on the CEO, the office hold, and a hold of the office on a lead each stay after a start by the person (3 of 3).

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The CEO's CLI cannot continue its last session. | Boundary | A new session with the reason (FR-002, 0013/FR-004). |
| The command ends at once at each start. | Failure | The continue and its one new session both end in the check period; the resume hold of 0013/FR-005 holds the CEO after the first keep-awake start, and the person gets 1 notification (FR-003). |
| The CLI is not signed in at a keep-awake start. | Failure | The start does not run; it counts as a short run (FR-003, 0019/FR-001). |
| The person types the CLI's own exit command in the CEO's terminal. | Boundary | The office cannot tell it from a crash; it counts as an unexpected end and the CEO starts again after the wait. The person uses Stop or the switch to keep it down (A2). |
| The server is stopped within 10 minutes of each of 3 keep-awake starts in a row. | Failure | Each counts as a short run; the next server start makes no start, holds the CEO, and notifies the person once (FR-003, SC-012). |
| The person turns the switch off while a keep-awake start waits. | Concurrent | The waiting start is dropped; the CEO stays as it is (FR-001). |
| The person opens "Resume interrupted" while the office continues the CEO. | Concurrent | The CEO is skipped as no longer interrupted (0013/FR-003). |
| The person changes the CEO's command after 3 short runs. | Boundary | Nothing starts until the person releases the hold or starts the CEO (FR-003). |
| The person starts a CEO that the office holds, and the office refuses the start. | Failure | The hold stays (0118/FR-001). |
| The person starts a CEO that the office holds because it broke a rate limit three times. | Boundary | The hold ends; the next broken limits hold the CEO again, with a new notification (0118/FR-001, 0007/FR-008). |
| The office has two CEOs. | Boundary | Each has its own switch, state, and startup report (FR-001, FR-006). |
| A kept-awake CEO is archived, restored, or deleted. | Boundary | An archived or deleted CEO gets no keep-awake start; a restored CEO keeps its switch and starts only after the person starts it (FR-004). |
| The server stops while a keep-awake start waits. | Concurrent | The wait is dropped; the next server start makes the start of FR-002 with the reason "kept awake: server start" and keeps the count of short runs (FR-002). |
| The CEO is not yet running when the startup report is due. | Boundary | The report waits until the CEO's first session after that start runs; it is never sent twice (FR-006). |
| The subtree has more than 50 interrupted or asleep agents. | Boundary | The report lists 50 and "and <k> more" (FR-006). |
| A CEO asks to put itself or another CEO to sleep. | Unauthorized | Refused with the reason; recorded (FR-007). |
| A CEO asks to wake an agent outside its subtree. | Unauthorized | Refused with the subtree reason; recorded (FR-009). |
| A CEO asks to sleep an agent while a directive is being typed into it. | Concurrent | Refused, or the check right before the end finds the queued entry and the agent stays awake (FR-007). |
| A member asks to wake its sibling. | Unauthorized | Refused with the role reason (FR-009). |

## Assumptions

- **A1:** The keep-awake switch is on by default, also for existing CEOs on upgrade, because the CEO must always be awake. A CEO that is `stopped` at the upgrade stays stopped.
- **A2:** Any end that the office did not cause counts as unexpected, also an end with exit code 0, because the office cannot tell the person's exit command from a crash. The person's Stop and the switch are the ways to keep the CEO down.
- **A3:** The retry bound is 3 short runs in a row, with waits of 10 seconds, 60 seconds, and 5 minutes, and a run longer than 10 minutes counts as healthy. A run that a server stop ends within 10 minutes counts as short too, so that a server that is stopped and started again and again starts the CEO at most 3 times in a row. The check period of 0013 still holds the CEO at once when a new session ends within 20 seconds.
- **A4:** A sleep and a wake by an agent need no switch, as a start and a stop by an agent need none; the continue of 0074/FR-009 keeps the structure switch.
- **A5:** No budget or quota pause exists on `main`. Every hold, automatic holds included, stops keep-awake starts, wakes, and continues by agents. A later change that pauses agents for spend or plan limits is expected to use a hold, so these rules apply to it with no change here.
- **A6:** The office continues only CEOs by itself. The CEO decides which agents of its subtree continue.
- **A7:** A CEO may put to sleep only an agent that waits for input with no queued or open work, so a sleep never ends running work.

## Out of scope

- Keeping a team lead, a member, or a temp awake.
- A start of interrupted agents by the office without a request of the CEO or the person.
- A budget, a quota, or a spend limit of its own.
- Teaching the CEO in its guide when to sleep and wake agents; the startup report names the requests, and a later change can add advice.
- Changes to the server's start at login.

## Notes from Deviations

- **FR-002, kept-awake CEOs that ended by themselves.** At a server start the office makes a keep-awake start for every kept-awake CEO that is `exited` or `failed`, because the office does not store that a start waited and a CLI ends with the server. The person's stop, a hold, and the give-up of FR-003 still prevent the start.
- **FR-007, a CEO as target.** A CEO has no parent, so it is never in the subtree of the asking agent; the subtree rule refuses the sleep of any CEO and records it, and condition (h) of 0018/FR-002 refuses it again.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0088-ceo-always-awake - 2026-12-21
- 0095-one-notice-for-a-retried-ceo - 2026-12-23
- 0118-start-ends-office-hold - 2026-12-29
