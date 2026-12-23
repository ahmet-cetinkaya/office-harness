---
status: shipped
shape: full
capability: ceo-keep-awake
supersedes:
approved_by: ahmet-cetinkaya
approved_at: 2026-12-20
---

# 0088: The CEO stays awake and wakes its team

## Intent

The owner opens the app after a restart of the machine or of the server and must start the CEO by hand, and then each agent whose work should continue. The owner wants the CEO to be always awake, and wants the CEO to decide which agents of its team continue, and to put agents to sleep and wake them when that saves resources. This change keeps each CEO awake through the background server: the office continues the CEO when the server starts and starts it again when its CLI ends by itself, within a retry bound and under a switch that the person controls. The person's own Stop and every hold still win. At each server start the CEO gets one startup report of the agents of its team that were interrupted or are asleep, and it continues the ones it chooses. A CEO, and a team lead for its own team, may also put an idle agent of its subtree to sleep and wake an asleep one, under the same rules, holds, limits, and record as its other lifecycle requests.

## Context

- **Why the person starts the CEO by hand today.** When the server starts, it marks every agent that was `starting`, `working`, or `waiting for input` as `interrupted`, and their sessions too (`src/apps/office-harnessd/src/bootstrap/services.rs:169-173`, `src/modules/agent/infrastructure/src/persistence/repositories/agent_repository.rs:434-448`). When the server stops, it ends each running agent and marks it `interrupted` (`src/apps/office-harnessd/src/bootstrap/interrupt_agents.rs:12-19`, called from `src/apps/office-harnessd/src/main.rs:92`). Nothing in the server starts an interrupted agent by itself: only the person's "Resume interrupted" action (0013/FR-001 to FR-003, `src/apps/office-harnessd/src/server/resume_requests.rs`) or a start by the person continues it. The documentation says so: "No agent starts without you" (`docs/getting-started-linux.md:124`, `docs/agent-lifecycle.md:5` and the section "Start at login").
- **When this happens.** The server starts at login and keeps running while the app is closed (`docs/agent-lifecycle.md`, "Start at login"). So agents become `interrupted` after a logout, a machine restart, a crash of the server, or the "Restart server" choice after an upgrade, which "stops every running agent" (`docs/operations.md:47`). An agent that idle sleep put to sleep stays `asleep` across restarts until the person or a directive wakes it (0018/FR-004).
- **What a CEO can do today.** On `main`, an agent may start, stop, and give new tasks to its descendants (0002/FR-008); a start opens a new session, so the earlier context is lost. A directive or a report to an asleep agent wakes it (0059/FR-001). No agent can put another agent to sleep, and no agent can wake one without sending text.
- **What 0074 adds (in this branch, not yet on `main`).** 0074/FR-009 lets a CEO or a team lead, while the structure switch of 0074 is on, "continue the last session of an interrupted descendant" and read its earlier sessions; a stopped descendant is started with a start (0074 DV-3). The startup report of this change (US4) lists interrupted agents, so the continue of 0074 covers what US4 needs, and this change does not modify it (DV-1). 0074 has no request to put an agent to sleep or to wake an asleep one. This change depends on 0074 and adds the sleep and the wake.
- **What 0068 gives (server part on `main`).** Each session start gets a briefing; office text can reach an agent through its queue (0012). The startup report of this change is office text in that queue, as the end notice of a temp is (0020/FR-007).
- **Guardrails on `main`.** The office hold and the agent holds refuse every agent-made action (0007/FR-002, FR-004); the rate limits of 0007 refuse bursts and hold an agent that hits them three times (0007/FR-008); a start that fails twice in the check period holds the agent (0013/FR-005). The usage, plan limit, spend, and daily token cap changes (0054, 0056, 0065, 0067) are not on `main`; this change names no budget or quota of its own (A5).
- **Documentation that this change makes wrong.** `docs/agent-lifecycle.md:5` ("none starts by itself"), `docs/agent-lifecycle.md:36` (an asleep agent: "Nothing starts it except your action"), `docs/agent-lifecycle.md:46` ("No agent starts without your action"), and `docs/getting-started-linux.md:124` ("No agent starts without you"). The plan updates each of them for the kept-awake CEO and for the sleeps and wakes by agents.
- This change modifies 0002/FR-008 (in the text that 0074 gives it), 0018/FR-002, 0018/FR-003, 0018/FR-004, and the row "Starts, stops, and new tasks by one agent" of the 0007 rate limit table; the MODIFIED block holds their full revised text.
- The requirements describe behavior only. The plan decides how to build them.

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

## User stories

### US1: The CEO is awake when the person comes back (Priority: P1)

**Why this priority:** It is the owner's first complaint and the smallest slice that removes the manual step.

**Independent test:** A kept-awake CEO runs. The person restarts the machine and logs in. Without opening the app, the person waits 2 minutes, then opens the app. The CEO shows `waiting for input` or `working` in its continued session, and its action record holds one keep-awake start with the office as actor.

1. Given a kept-awake CEO that was running when the server stopped, When the server starts, Then the office continues the CEO's last session as Resume interrupted does, after the sweep of leftover processes, and records it.
2. Given a kept-awake CEO that is asleep when the server starts, When the server starts, Then the office wakes it as the person's wake does.
3. Given a kept-awake CEO, When idle sleep is on and the CEO is idle past the idle time, Then the CEO does not go to sleep.
4. Given a CEO that the person stopped, When the server starts, Then the CEO stays `stopped`.

### US2: A crash does not leave the office without a CEO, and a broken command does not loop (Priority: P1)

**Why this priority:** "Always awake" also means after the CLI ends by itself; a bound keeps a broken command from starting again and again.

**Independent test:** The person sets the kept-awake CEO's command to a program that runs for 1 minute and then ends with an error. The office starts the CEO again after 10 seconds, then after 60 seconds, then after 5 minutes, and after the third short run it stops trying, puts the CEO on hold with the reason, and notifies the person once. A program that ends at once is held after its first keep-awake start by the resume hold of 0013/FR-005.

1. Given a kept-awake CEO whose CLI ends by itself, When the office starts it again, Then it continues the last session where the CLI can and else starts a new session with the reason.
2. Given three short runs in a row, When the third ends, Then the office makes no further keep-awake start until the person acts.
3. Given a keep-awake start that runs for more than 10 minutes, When it ends by itself later, Then the count of short runs starts again from zero.

### US3: The person stays in control (Priority: P1)

**Why this priority:** The office starts an agent without the person; the person must be able to say no at any time.

**Independent test:** The person stops the kept-awake CEO. Nothing starts it during 15 minutes, also not after a server restart. The person starts it again and it is kept awake again. The person turns the switch off, restarts the server, and the CEO shows `interrupted` as today.

1. Given a kept-awake CEO, When the person stops it, Then the office makes no keep-awake start until the person starts, continues, or wakes it again.
2. Given the office hold or a hold on the CEO, When a keep-awake start is due, Then the office does not start the CEO and shows the reason, and it starts the CEO when the hold is released.
3. Given the keep-awake switch off, Then the CEO behaves as today.

### US4: The CEO decides which agents continue after a restart (Priority: P2)

**Why this priority:** After the CEO is awake, the owner wants the work of the team to continue without a start by hand for each agent. The CEO knows the work; the office does not.

**Independent test:** A CEO, a lead, and two members run; one member is asleep. The server restarts. Within 2 minutes the CEO gets one startup report that lists the lead and the running member as interrupted and the other member as asleep, each with its last task and whether its session can be continued. The CEO continues the lead and wakes nobody else, and the window shows the lead continued with the CEO as actor.

1. Given a server start and a CEO whose subtree holds interrupted or asleep agents, When the CEO's first session after that start is running, Then it gets one startup report.
2. Given the report, When the CEO continues an interrupted agent (0074/FR-009) or wakes an asleep agent (FR-008), Then each runs under the rules of the person's resume and wake and is recorded with the CEO as actor.
3. Given the report, Then the office itself starts none of the listed agents.

### US5: The CEO puts idle agents to sleep and wakes them (Priority: P2)

**Why this priority:** The owner wants the CEO to save resources by itself. Today only idle sleep puts an agent to sleep, after a fixed time, and only a directive wakes one from inside the office.

**Independent test:** A member waits for input with no queued work. The CEO asks to put it to sleep: the member shows `asleep` with the CEO as actor. Later the CEO asks to wake it: the member continues its last session with no directive text.

1. Given an idle descendant, When its CEO or team lead asks to put it to sleep, Then it sleeps as idle sleep puts it to sleep, with the asking agent as actor.
2. Given a descendant that works, or has queued work, an open question, or a running child, When the CEO asks to put it to sleep, Then the request is refused with the reason.
3. Given an asleep descendant, When its CEO or team lead asks to wake it, Then it wakes as the person's wake does, with the asking agent as actor.
4. Given the office hold, a hold on the asker or the target, or the rate limit reached, Then a sleep or a wake is refused with the reason and recorded.

## Requirements

### ADDED

- **FR-001** (US1, US3): THE SYSTEM SHALL offer, in the Settings tab of each CEO, the switch "Keep this CEO awake" with its state as text and one line that says what it does; SHALL keep its state across server and machine restarts; SHALL apply a change at once, without a restart; SHALL set it on for each CEO that the person creates and for each CEO of an office that upgrades (A1); SHALL offer it for no agent other than a CEO; and SHALL let only the person change it, refusing and recording a request of an agent to change it (0074/FR-008).
- **FR-002** (US1): WHEN the server starts, after the sweep of leftover processes (0017/FR-003) has ended, THE SYSTEM SHALL make one keep-awake start for each kept-awake CEO that is `interrupted` or `asleep`, or that is `exited` or `failed` because a keep-awake start of FR-003 still waited when the server stopped (its count of short runs is kept): it SHALL continue the CEO's last session as 0013/FR-003 continues it, with the sign-in check of 0019/FR-001 and the fallback of 0013/FR-004, or wake an asleep CEO as 0018/FR-007 wakes it, and add one action record entry with the office as actor and the reason "kept awake: server start"; IF the sweep cannot rule out a process of the CEO's last session (the mark of 0013/FR-008), THEN THE SYSTEM SHALL make no keep-awake start, SHALL set the keep-awake state to "waiting for you: a process of the last session may still run", and SHALL notify the person once, naming the CEO; and WHEN the person turns the keep-awake switch on for a CEO that is `interrupted`, `asleep`, `exited`, or `failed` and that the person did not stop (FR-004), THE SYSTEM SHALL make the same keep-awake start within 10 seconds.
- **FR-003** (US2): WHEN a kept-awake CEO has an unexpected end, THE SYSTEM SHALL make a keep-awake start after a wait of 10 seconds when no short run came before it, 60 seconds after one short run, and 5 minutes after two short runs in a row, continuing the last session where its CLI can (0001/FR-025) and else starting a new session with the reason as 0013/FR-004 does, and SHALL record each start with the office as actor and the reason "kept awake: the CLI ended by itself"; WHEN a keep-awake start runs longer than 10 minutes, THE SYSTEM SHALL set the count of short runs to zero; WHEN the third short run in a row ends, or the resume hold of 0013/FR-005 holds the CEO, THE SYSTEM SHALL make no further keep-awake start, SHALL put the CEO on hold (0007/FR-003) with the office as actor and the reason that names the 3 short runs, if no hold covers it yet, and SHALL notify the person once, naming the CEO, unless the resume hold already notified the person; IF a server stop ended the third short run, THEN THE SYSTEM SHALL do so at the next server start, in place of the keep-awake start of FR-002; and WHEN the person releases that hold or starts, continues, or wakes the CEO, THE SYSTEM SHALL set the count to zero and keep the CEO awake again.
- **FR-004** (US3): WHEN the person stops a kept-awake CEO, THE SYSTEM SHALL make no keep-awake start of it, across server and machine restarts, until the person starts, continues, wakes, or gives a new task to that CEO; WHILE the office hold (0007/FR-002) or a hold on the CEO (0007/FR-004) is on, THE SYSTEM SHALL make no keep-awake start, SHALL keep the start that is due, and SHALL make it within 10 seconds after the last such hold is released; WHILE a kept-awake CEO is archived, THE SYSTEM SHALL make no keep-awake start of it; and THE SYSTEM SHALL NOT put a kept-awake CEO to sleep, by idle sleep (MODIFIED 0018/FR-002) or by any request.
- **FR-005** (US1, US2, US3): WHILE a CEO is kept awake, THE SYSTEM SHALL show its keep-awake state as text in its Details tab and in its row of the Organization view, within 2 seconds of each change and without a reload: "awake", "starting", "starting again in N seconds (short run K of 3)", "stopped by you", "waiting: office on hold" or "waiting: on hold" with the hold's reason, "stopped trying after 3 short runs", or "waiting for you: a process of the last session may still run"; SHALL give each keep-awake start the result text of 0013/FR-006; and SHALL notify the person only for the cases that FR-002 and FR-003 name, never for a keep-awake start that succeeds.
- **FR-006** (US4): WHEN a CEO's first session after a server start is running and the check period of that start has passed, and at least one agent of its own subtree is `interrupted` or `asleep`, THE SYSTEM SHALL put one startup report as office text into the CEO's queue (0012), whatever started that session; the report SHALL list, at most 50 agents and "and <k> more" after them, each such agent with its name, role, status, the name of its last task (0052) or "no task", the start time of its last session, whether its CLI can continue that session, whether a hold covers it, and the number of directives and reports that wait in its queue (0063); SHALL say that the office continues none of them by itself and name the requests to continue (0074/FR-009) and to wake (FR-008); SHALL carry no terminal text and no secret value; and THE SYSTEM SHALL put no second startup report for the same server start.
- **FR-007** (US5): WHEN a CEO or a team lead asks to put an agent of its own subtree to sleep, THE SYSTEM SHALL put it to sleep as 0018/FR-003 does, with the asking agent as actor, only WHILE the target shows `waiting for input` and none of the blocking conditions (b) to (g) of 0018/FR-002 holds, the idle time excepted, and SHALL check them again right before it ends the CLI; IF the target does not show `waiting for input` or a blocking condition holds, THEN THE SYSTEM SHALL refuse the request with the reason that names the condition, record the refusal, and change nothing; and THE SYSTEM SHALL refuse a sleep of the asking agent itself, of an agent outside its own subtree, and of a kept-awake CEO, and record each refusal.
- **FR-008** (US4, US5): WHEN a CEO or a team lead asks to wake an asleep agent of its own subtree, THE SYSTEM SHALL wake it as 0018/FR-007 wakes it for the person, with the fallback of 0013/FR-004, the resume hold of 0013/FR-005, the sign-in check of 0019/FR-001, and the result texts of 0018/FR-008, SHALL record the wake with the asking agent as actor, and SHALL tell the asking agent the result; IF the target is not asleep, THEN THE SYSTEM SHALL refuse the request with the reason that the agent is not asleep and start nothing.
- **FR-009** (US4, US5): THE SYSTEM SHALL apply to each sleep and each wake that an agent asks for the rules of the agent's other lifecycle requests: the subtree and role rules of 0002/FR-008, the refusal of 0002/FR-009, the holds of 0007/FR-002 and 0007/FR-004 (also when the person's own wake would run under a hold, 0018/FR-006), the limit "Starts, stops, new tasks, sleeps, and wakes by one agent" of 0007 (MODIFIED), the automatic hold of 0007/FR-008, the action record with the agent as actor, and a refusal of a request that names an actor field; and SHALL show each sleep and wake that an agent made in the Organization view and the Office view within 2 seconds, without a reload, with no notification for the person.

### MODIFIED

- **0002/FR-008** (US4, US5), in the text that 0074 gives it, with this change's addition marked by "by 0088": THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office ([0030/FR-001](../../../living/task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../../../living/scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../../../living/agent-definition/SPEC.md)), and, by 0088, put an idle agent of its own subtree to sleep and wake an asleep agent of its own subtree (0088/FR-007, 0088/FR-008), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO every project and team, the fields of the agents of its own subtree, and only the id, name, role, and place of other agents; a team lead its own team, its project, and its own subtree, 0074/FR-001), continue the last session of an interrupted descendant and read its earlier sessions, ask the person to confirm a delete, an archive, a restore, a permanent delete, a grant of a secret, or a change of its own command or working folder (0074/FR-004, 0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team) under 0074/FR-002 and 0074/FR-003. (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088)
- **0018/FR-002** (US1): WHILE idle sleep is on, THE SYSTEM SHALL begin to put an agent to sleep within 60 seconds of the first moment at which the agent shows `waiting for input`, the idle time has passed since its idle-since moment, and none of these blocking conditions holds: (a) the agent does not show `waiting for input`; (b) it has an item in Needs you that is not a plain waiting item, that is, an item that recorded a bell, a failure, an exit, an automatic hold, a resume hold, a kept leftover, or a permission ask (0024), an item that holds a report for the person, or a waiting item whose agent's screen shows an open question under the question check of 0012/FR-002; (c) a hold covers it (0007/FR-004); (d) a directive, a report, or an answer waits in its queue (0012, 0015, 0055); (e) pending office text or unsent person text waits at its input line (0012); (f) one of its children runs; (g) the agent's session is exact and a permission ask is open, also when the agent has no item (0024/FR-017); (h) the agent is a CEO whose keep-awake switch is on (0088/FR-001). The idle-since moment is the latest of the agent's last prompted change to `waiting for input`, the last person input that reached its terminal, and the last time the person turned idle sleep on or changed the idle time; an unprompted change does not move it. THE SYSTEM SHALL check all eight conditions again right before it ends the CLI, and SHALL NOT end it when one of them holds. (modified by 0022, 0024, 0055, 0088)
- **0018/FR-003** (US1): WHEN the system puts an agent to sleep, THE SYSTEM SHALL end the agent's CLI as the person's stop does (0001 A3), SHALL show the agent as `asleep` once the CLI has ended, SHALL keep the last session as the session that a wake continues, SHALL keep the recent output of that session with the lines that the CLI printed while it ended, SHALL add one action record entry for the sleep, and no separate stop entry, with the office as actor and the reason "idle for N minutes", or, for a sleep that an agent asked for (0088/FR-007), with that agent as actor and the reason "put to sleep by <agent name>", and SHALL NOT notify the person or add a Needs you item for the sleep or for the end of the CLI that the sleep caused. (modified by 0088)
- **0018/FR-004** (US1, US2): WHILE an agent is asleep, THE SYSTEM SHALL keep it `asleep` across server and machine restarts and after idle sleep is turned off, until the person wakes it, a run of a schedule wakes it (0025/FR-010), a directive or a report wakes it (0059/FR-001), its CEO or team lead wakes it (0088/FR-008), the office wakes a kept-awake CEO (0088/FR-002), the person or an agent-made action stops it (it then shows `stopped`), deletes it, starts a new task on it (0001/FR-024), or continues one of its sessions (0001/FR-025), or an agent-made action starts it as 0002/FR-008 allows for an agent that is not running; and SHALL NOT list it in "Resume interrupted" (0013/FR-001). (modified by 0025, 0059, 0088)
- **0007/A3, table of rate limits, row "Starts, stops, and new tasks by one agent" (no ID):** `| Starts, stops, new tasks, sleeps, and wakes by one agent (sleeps and wakes added by 0088) | 10 | One restart round of a 5-member team fits twice, and a CEO that puts 5 idle members to sleep and wakes them fits. |`

### PRESERVED

- **PB-1:** The office starts no agent other than a kept-awake CEO by itself. Every other interrupted agent stays `interrupted` until the person resumes it or its CEO or team lead continues it (0013, 0074/FR-009); every other asleep agent stays `asleep` as 0018/FR-004 says.
- **PB-2:** "Resume interrupted" keeps its rules (0013/FR-001 to FR-008); a kept-awake CEO that the office already continued, and an agent that its CEO or team lead already continued, are skipped there as "no longer interrupted" (0013/FR-003).
- **PB-3:** The person's own start, stop, wake, and resume keep their behavior, and the person's wake still runs under a hold (0018/FR-006); an agent's wake does not (FR-009).
- **PB-4:** The sweep of leftover processes runs before any start (0017/FR-003), a keep-awake start included.
- **PB-5:** Idle sleep keeps its rules for every agent that is not a kept-awake CEO.
- **PB-6:** A server stop still ends every running agent and marks it `interrupted` (0013).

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

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The CEO's CLI cannot continue its last session. | Boundary | A new session with the reason (FR-002, 0013/FR-004). |
| The command ends at once at each start. | Failure | The continue and its one new session both end in the check period; the resume hold of 0013/FR-005 holds the CEO after the first keep-awake start, and the person gets 1 notification (FR-003). |
| The CLI is not signed in at a keep-awake start. | Failure | The start does not run; it counts as a short run (FR-003, 0019/FR-001). |
| The person types the CLI's own exit command in the CEO's terminal. | Boundary | The office cannot tell it from a crash; it counts as an unexpected end and the CEO starts again after the wait. The person uses Stop or the switch to keep it down (A2, Q2). |
| The server is stopped within 10 minutes of each of 3 keep-awake starts in a row. | Failure | Each counts as a short run; the next server start makes no start, holds the CEO, and notifies the person once (FR-003, SC-012). |
| The person turns the switch off while a keep-awake start waits. | Concurrent | The waiting start is dropped; the CEO stays as it is (FR-001). |
| The person opens "Resume interrupted" while the office continues the CEO. | Concurrent | The CEO is skipped as no longer interrupted (PB-2). |
| The person changes the CEO's command after 3 short runs. | Boundary | Nothing starts until the person releases the hold or starts the CEO (FR-003). |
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

- **A1:** The keep-awake switch is on by default, also for existing CEOs on upgrade, because the owner said that the CEO must always be awake. A CEO that is `stopped` at the upgrade stays stopped (Q1).
- **A2:** Any end that the office did not cause counts as unexpected, also an end with exit code 0, because the office cannot tell the person's exit command from a crash. The person's Stop and the switch are the ways to keep the CEO down (Q2).
- **A3:** The retry bound is 3 short runs in a row, with waits of 10 seconds, 60 seconds, and 5 minutes, and a run longer than 10 minutes counts as healthy. A run that a server stop ends within 10 minutes counts as short too, so that a server that is stopped and started again and again starts the CEO at most 3 times in a row. The check period of 0013 still holds the CEO at once when a new session ends within 20 seconds (Q3).
- **A4:** A sleep and a wake by an agent need no switch, as a start and a stop by an agent need none; the continue of 0074/FR-009 keeps the structure switch (Q4).
- **A5:** No budget or quota pause exists on `main`. Every hold, automatic holds included, stops keep-awake starts, wakes, and continues by agents. A later change that pauses agents for spend or plan limits is expected to use a hold, so these rules apply to it with no change here (Q5).
- **A6:** The office continues only CEOs by itself. The CEO decides which agents of its subtree continue (PB-1, Q6).
- **A7:** A CEO may put to sleep only an agent that waits for input with no queued or open work, so a sleep never ends running work (Q7).

## Out of scope

- Keeping a team lead, a member, or a temp awake.
- A start of interrupted agents by the office without a request of the CEO or the person.
- A budget, a quota, or a spend limit of its own.
- Teaching the CEO in its guide when to sleep and wake agents; the startup report names the requests, and a later change can add advice.
- Changes to the server's start at login.

## Clarifications

Decided by gate on the owner's behalf, 2026-12-20. No question is open.

- **Q1:** The keep-awake switch is on by default, also for existing CEOs on upgrade; a stopped CEO stays stopped (A1).
- **Q2:** Any end that the office did not cause starts the CEO again, a normal exit of the CLI included; Stop and the switch keep it down (A2).
- **Q3:** The bound is 3 short runs with waits of 10 seconds, 60 seconds, and 5 minutes, and a run longer than 10 minutes is healthy (A3).
- **Q4:** A sleep and a wake by an agent need no switch; they are lifecycle requests under the same holds and limits as a start and a stop (A4).
- **Q5:** A later spend or plan limit change pauses keep-awake starts through a hold, not through a pause of its own (A5).
- **Q6:** The office never continues agents other than a kept-awake CEO by itself; the CEO decides (A6).
- **Q7:** Only an idle agent may be put to sleep; a CEO cannot put a working agent to sleep (A7).

## Deviations

- **DV-1 (0074/FR-009, 0074 US4 scenario 1, 0074/SC-007, 0002/FR-008), found in planning, 2026-12-20; the plan gate confirmed it.** The first text of this spec said that 0074 lets a CEO continue a stopped descendant only, and modified 0074/FR-009, 0074 US4 scenario 1, 0074/SC-007, and the continue in 0002/FR-008 to add the interrupted one. Before it shipped, 0074 was changed to say interrupted (0074 DV-3, the owner's decision of 2026-12-18: a stopped agent is started with `agent.start`), and the agent continue takes only that status. The startup report lists interrupted agents, so 0074 already covers what US4 needs. This change therefore makes no change to 0074/FR-009, to 0074 US4 scenario 1, or to 0074/SC-007, and adds only the sleep and the wake to 0002/FR-008; the Context, the MODIFIED block, US4 scenario 2, and FR-006 now say so. A CEO does not continue a stopped descendant.
- **DV-2 (capability), found in planning, 2026-12-20; the plan gate confirms it.** The capability `agent-hierarchy` already holds 31 requirements, so the requirements of this change go to a new living spec, `ceo-keep-awake`. The modified requirements stay in their own living specs.
- **DV-3 (FR-002, edge case "The server stops while a keep-awake start waits"), found by the plan gate, 2026-12-20.** A CEO whose keep-awake start waits is `exited` or `failed`, not running, so a server stop does not mark it `interrupted`, and the start of FR-002 (interrupted or asleep only) skipped it. FR-002 now also makes the start for such a CEO, with the reason "kept awake: server start", and keeps its count of short runs.
- **DV-4 (FR-002), found in the T3 review, 2026-12-20; plan decision D3 carries it, the PR review confirms it.** At the server start the office makes a keep-awake start for every kept-awake CEO that is `exited` or `failed`, not only for one whose keep-awake start still waited when the server stopped. The office does not store that a start waits, and a CLI ends with the server, so an `exited` or `failed` CEO at the server start is one whose start waited, except a CEO that ended before this change existed. That CEO is started once at the first server start after the update. The person's stop (`stopped`), a hold, and the give-up of FR-003 still prevent the start.
- **DV-5 (FR-007), found in the T6 review, 2026-12-20; the PR review confirms it.** The route has no check of its own for "a kept-awake CEO". Only one CEO exists and a CEO has no parent, so a CEO is never in the subtree of the asking agent; the subtree rule refuses the sleep of any CEO and records it, and the idle-sleep condition (h) refuses it again in the use case. The refusal of FR-007 for a kept-awake CEO and for another CEO is therefore the subtree refusal.
