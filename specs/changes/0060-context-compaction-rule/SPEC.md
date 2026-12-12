---
status: draft
shape: full
capability: context-compaction
supersedes: 0024/FR-020
---

# 0060: Context compaction rule

## Intent

Long-lived lead sessions fill their context over a day of work. Most CLIs compact by themselves, but only when the context is almost full, often in the middle of a task, and the person then waits for a compaction at the worst moment. This change lets the person give each agent a compaction rule: compact when the context reaches a set share, where the office has a reading of it, or every day at a set time. The office sends the CLI's own compaction command only while the agent waits for input, through the same safe delivery as a directive, shows `compacting` until it is done, and records each run. The rule is off by default, and an agent without a context reading offers the daily time only.

## Context

- This change starts the capability `context-compaction`. It uses the context share of 0054 (usage and plan limits per agent), the safe delivery of 0012 ([living spec](../../agent-hierarchy/SPEC.md)), the compaction reports of 0024 ([living spec](../../agent-status/SPEC.md)), the holds of 0007 ([living spec](../../hold-and-limits/SPEC.md)), the pause of 0056 (loop and spend breaker), and the local due times of 0025 ([living spec](../../scheduled-directives/SPEC.md)). It depends on 0054 for the context share and on 0056 for the pause.
- It modifies 0024/FR-020 so that `compacting` also shows for a compaction that the office sent to a session that is not exact (MODIFIED below). `compacting` is text next to the status, not a status (0024/PB-1), so 0024/FR-021 keeps its text for other CLIs.
- For 0012, a compaction run is a directive whose sender is the office, as a scheduled directive is a directive whose sender is a schedule (0025). So it waits in the target's queue and counts in its 20 places (0012/FR-001, 0012/FR-004), is typed only when the delivery conditions hold (0012/FR-002, which for an exact session already waits while a permission ask is open or a compaction runs), is submitted only when the text shows at the input line (0012/FR-003), counts as pending office text while it is typed and not submitted (0012/FR-002), and is withdrawn after 10 minutes or when a hold would refuse it (0012/FR-005), or when the agent goes to sleep (0018/FR-005). The office is not an agent: it has no action record of its own and no place in the hierarchy, so each record of 0012 for a run is made once, in the target's action record, and the condition of 0012/FR-005 about the sender's descendants does not apply. 0012, 0018, and 0025 keep their text.
- A rule run is treated like a scheduled directive for the holds (0025/FR-007): an office hold, an agent hold that covers the agent, or a pause of 0056 skips it, because a compaction spends tokens on the whole context. Compact now is the person's own action and passes (0007/FR-005, 0007/PB-1).
- Office text is a wait end (0022 Terms). A run therefore ends the agent's item, and when the agent waits again it gets a new item and 1 notification (0022/PB-3), as for a directive.
- The office does not change when the CLI compacts by itself. `claude` has its own settings for that (an environment value and a setting for the auto-compact window, [model configuration](https://code.claude.com/docs/en/model-config), [environment variables](https://code.claude.com/docs/en/env-vars)); the office leaves them as the person set them.
- The compaction command of each CLI is input to the plan, not a requirement. `claude` documents `/compact [instructions]` ([commands](https://code.claude.com/docs/en/commands), read on 2026-12-13). This spec did not check the commands of `codex`, `gemini`, and `opencode`; the plan checks each on the installed version, and a CLI without a command that the office knows gets no rule (FR-001).
- The rule is set in the agent's Settings tab, and the results show in its Details tab (0031 Terms). No middle view is added.

## Terms

| Term | Meaning |
|---|---|
| Agent, session, CLI, background server, desktop app, action record | As defined in 0001. |
| Delivery conditions, queue, pending office text | As defined in 0012: the conditions of 0012/FR-002 under which the office may type into a target's terminal, and the target's queue of 0012/FR-001. |
| Exact session, compaction report, hook status | As defined in 0024. A compaction report is a report of the event kind compaction started or compaction ended. |
| Context share, no reading | As defined in 0054. |
| Office hold, agent hold | As defined in 0007. |
| Pause | As defined in 0056. |
| Asleep, going to sleep | As defined in 0018. |
| Compaction command | The CLI's own command that compacts the context of the session, typed with no other text. |
| Compaction rule | A per-agent setting: off, a share level, a daily time, or both. Off by default. |
| Share level | The context share, 50 to 95 percent, at which the rule asks for a compaction. |
| Daily time | A local time of day at which the rule asks for a compaction. |
| Compaction run | One request for a compaction, from the moment it is asked for to its result. A rule run comes from the share level or the daily time; a Compact now run comes from the person. |
| Run result | `done`, `sent`, `failed`, `unsubmitted`, `withdrawn`, or `skipped`, each other than `done` and `sent` with a reason. `sent` is the result for a session that was not exact at the submit, whose end the office cannot see. |
| Armed | The share level part of a rule is armed while it may ask for a compaction (FR-002). |

## User stories

### US1: Compact before the context is full (Priority: P1)

The person sets a share level on a lead. When the context reaches it, the office compacts the lead at the next moment it waits for input.

**Why this priority:** this is the case the owner has: a long lead session that the CLI compacts late, in the middle of work. It has value alone.

**Independent test:** a `claude` agent with the share level 60 percent runs until a reading says 62 percent. At its next wait for input, the office types `/compact`, the agent shows `compacting`, and after the compaction ended report its Details tab shows `done` with "62% before".

**Scenarios:**

1. Given a `claude` agent with share level 60 percent that is working, When a reading says 62 percent, Then the office asks for one compaction run, and types the command only when the delivery conditions hold.
2. Given the run ended `done`, When the next reading says 20 percent, Then the share level is armed again.
3. Given the run ended `done`, When the next reading still says 61 percent, Then the office asks for no more runs from the share level, and the Details tab says "rule waits: last compaction done, context still at or above 60%".
4. Given a `codex` agent, or a `claude` agent with the hook status off, When the person opens its compaction rule, Then the share level is not offered, the text gives the reason of 0054 for no reading, and a daily time is possible.
5. Given an agent with a permission ask open, When its reading passes the level, Then the command waits until the ask ends and the delivery conditions hold.
6. Given an agent on hold or paused, When its reading passes the level, Then the run is `skipped` with the hold or the pause as the reason.

### US2: Compact at a set time each day (Priority: P2)

The person sets a daily time, such as 03:00, on an agent. Each day at that time the office compacts it, if it runs.

**Why this priority:** it serves agents without a context reading and gives a quiet moment for the compaction. US1 already covers the main case.

**Independent test:** an agent with the daily time 03:00 runs over 3 nights. Each night one compaction run shows in its Details tab with its result; on a night it is asleep, the run is `skipped` with "asleep".

**Scenarios:**

1. Given an agent with the daily time 03:00 that runs, When 03:00 local time comes, Then the office asks for one compaction run, which waits for the delivery conditions.
2. Given the agent is asleep or not running at 03:00, When the time comes, Then the run is `skipped` with the reason, the agent is not woken or started, and no catch-up run follows.
3. Given the machine was off at 03:00, When it starts at 08:00, Then no run is made for 03:00.

### US3: Compact now (Priority: P2)

The person asks for a compaction of one agent at once from its Details tab.

**Why this priority:** a person who sees a full context wants it gone now; the terminal path already exists, so this is a convenience.

**Independent test:** the person presses Compact now on a waiting `claude` agent. Within 2 seconds the command is typed, and the run shows with the person as the actor.

**Scenarios:**

1. Given an agent that waits for input, When the person presses Compact now, Then the office types the compaction command under the delivery conditions, and records the run with the person as the actor.
2. Given an agent whose CLI has no compaction command that the office knows, When the person opens its Details tab, Then Compact now is not offered, and the text says why.
3. Given a compaction run already waits or runs for the agent, When the person presses Compact now, Then no second run is asked for, and the text says that one already waits.
4. Given an agent on hold, When the person presses Compact now, Then the run is delivered.

### US4: See compactions (Priority: P2)

The person sees when an agent compacts and the results of the recent runs.

**Why this priority:** the person must trust that the rule acts, and see why it did not.

**Independent test:** after 3 runs with results `done`, `skipped`, and `withdrawn`, the Details tab lists them newest first with time, trigger, result, reason, and the context share before and after where known.

**Scenarios:**

1. Given a session that is not exact, to which the office sent the command, When the command is submitted, Then the agent list shows `compacting` until the session first changes from `working` to `waiting for input`, and the run result is `sent`.
2. Given an exact session, When its compaction ended report arrives after the office submitted the command, Then `compacting` leaves, and the run result is `done`.
3. Given a run was submitted, When the session ends, or 10 minutes pass without its end, Then `compacting` leaves, and the run result is `failed` with the reason.
4. Given a run is waiting, When the person opens the Details tab, Then it says "compaction waits, place N in the queue".

## Requirements

### ADDED

- **FR-001** (US1, US2): THE SYSTEM SHALL let the person set, in an agent's Settings tab, a compaction rule of off (the default), a share level as a whole number from 50 to 95, a daily time in hours and minutes, or both; SHALL offer the rule only to an agent whose CLI has a compaction command that the office knows for that CLI, and the share level only WHERE the CLI is `claude`, the hook status is on, and the agent's command passes no settings option (0024/FR-004), saying why otherwise with the reason of 0054; SHALL refuse any other value with its rule and keep the previous one; SHALL apply a saved rule from the next reading or due time without a restart; and SHALL record each change of a rule in the agent's action record with the person as the actor.
- **FR-002** (US1): THE SYSTEM SHALL arm the share level when the rule is saved and at each start of a session of the agent; WHEN a reading of the agent's current session brings its context share to the share level or above while it is armed, THE SYSTEM SHALL ask for one compaction run and disarm the share level; and WHEN a run of any trigger has ended, THE SYSTEM SHALL let the first later reading decide: below the level, it arms the share level again; at or above it, the share level stays disarmed and the Details tab says "rule waits: last compaction <run result>, context still at or above <level>%" until a reading below the level or a Compact now.
- **FR-003** (US2): WHEN a daily time of an agent's rule is due, computed in local time as 0025/FR-004 computes due times, THE SYSTEM SHALL ask for one compaction run; IF the agent is not running or is asleep at that time, THEN THE SYSTEM SHALL record the run as `skipped` with the reason, SHALL NOT start or wake the agent, and SHALL make no catch-up run, also after the machine or the background server was off at that time.
- **FR-004** (US1, US2, US3): THE SYSTEM SHALL deliver each compaction run as a directive whose sender is the office (Context): it waits in the agent's queue, is typed only under the delivery conditions, is submitted under 0012/FR-003, and is withdrawn under 0012/FR-005 and 0018/FR-005, each record made once, in the agent's action record, with the office as the actor of a rule run and the person as the actor of a Compact now; IF the office is on hold, an agent hold covers the agent, or the agent is paused (0056), THEN THE SYSTEM SHALL record a rule run as `skipped` with that reason, checked when the run is asked for and again before the command is typed; and IF a compaction run of the agent already waits in its queue or runs, or its queue is full (0012/FR-004), THEN THE SYSTEM SHALL ask for no second run and record the new one as `skipped` with that reason.
- **FR-005** (US3): THE SYSTEM SHALL let the person ask for a compaction run of an agent at once with Compact now in its Details tab, for an agent that runs and whose CLI has a compaction command that the office knows, and SHALL deliver it by FR-004 with the person as the actor, also while a hold or a pause covers the agent.
- **FR-006** (US4): THE SYSTEM SHALL end each submitted compaction run with one run result: `done` at the first compaction ended report after the submit, for a session that was exact at the submit; `sent` at the session's first change from `working` to `waiting for input` after the submit, for a session that was not exact at the submit; and `failed` with the reason at a turn failed report of an exact session, when the session ends first, or when 10 minutes pass after the submit without one of these; and THE SYSTEM SHALL end a run that is not submitted as `unsubmitted`, `withdrawn`, or `skipped` as FR-003, FR-004, and 0012 say, each with the reason.
- **FR-007** (US4): THE SYSTEM SHALL record each compaction run in the agent's action record with its trigger (share level with the reading, daily time, or Compact now), its run result, and its reason, with the office as the actor of a rule run and the person as the actor of a Compact now, and SHALL show in the agent's Details tab the state of the share level (armed, waits, or not offered), a waiting run with its place in the queue, and the last 20 runs of the agent, newest first, each with its time, trigger, run result, reason, and the context share before and after where a reading exists.

### MODIFIED

- **0024/FR-020** (US5; 0060 US4): THE SYSTEM SHALL show `asks permission` or `compacting` as text next to the status of an agent in the agent list, while it applies; for a compaction command that the office submitted to a session that was not exact at the submit (0060/FR-004), `compacting` applies from the submit until the run ends (0060/FR-006). (modified by 0060)

### PRESERVED

- **PB-1:** Directives, reports, and scheduled directives keep the queue, the order, and the delivery conditions of 0012: one queue per target, typed in order, never while a question shows, a permission ask is open, or a person types, and withdrawn after 10 minutes (0012/FR-001, 0012/FR-002, 0012/FR-005).
- **PB-2:** The CLI's own automatic compaction, and the person's settings for it, work as before; the office changes no CLI setting and no file in a CLI's configuration files or folders (0001/FR-021, 0024/PB-3).
- **PB-3:** A compaction that the person types, that the CLI starts by itself, or whose command a parent agent sends as directive text (0002/FR-010) shows as in 0024 (`working` with `compacting` for an exact session) and is not a compaction run of this change.
- **PB-4:** Idle sleep, wake, and resume work as before (0018): nothing of this change wakes or starts an agent.
- **PB-5:** Office text is a wait end (0022 Terms): the end of an agent's item when office text is typed, and the new item and notification at its next wait (0022/PB-3), work as before, for a compaction run too.

## User experience

**Flow:**

1. In an agent's Settings tab, the person opens "Compaction rule", picks a share level, a daily time, or both, and saves. The rule shows as text, for example "compact at 70% context, and daily at 03:00".
2. When the rule asks for a run, the Details tab says "compaction waits, place N in the queue". When the command is typed and submitted, the agent list shows `compacting` next to the status.
3. In the Details tab, the section "Compaction" shows the rule, the state of the share level (armed, waits, or not offered), Compact now, and the last 20 runs.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Rule off | "Compaction rule: off". | FR-001 |
| Rule set | The rule as text in the Settings tab and the Details tab. | FR-001 |
| Not offered | "No compaction command known for this CLI", or the share level not offered with the 0054 reason and "a daily time is possible". | FR-001, FR-005 |
| Waiting | "compaction waits, place N in the queue". | FR-004, FR-007 |
| Compacting | `compacting` next to the status. | FR-006, MODIFIED 0024/FR-020 |
| Rule waits | "rule waits: last compaction <run result>, context still at or above <level>%". | FR-002 |
| Results | The last 20 runs with their results and reasons. | FR-006, FR-007 |
| Empty | "No compaction runs yet." | FR-007 |
| Invalid value | The value is refused with its rule; the old value stays. | FR-001 |
| Error, unauthorized | The states of 0001. | 0001/FR-026, 0001/FR-027 |

**Design:** no fixed design exists. The change adds a field group to the Settings tab, a section to the Details tab, and the `compacting` text for sessions that are not exact.

**Accessibility:** the rule fields and Compact now are reachable and operable by keyboard (0001/FR-028), and Compact now names the agent in its accessible name. `compacting`, the rule state, and the run results are text, never color alone. The runs are a list that a screen reader reads row by row.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Compaction rule | When the office compacts one agent. | share level or none, daily time or none, armed or not | One per agent; stored with the agent and removed with it. Off by default. |
| Compaction run | One request for a compaction. | agent, trigger, actor, context share before, time asked, time submitted, whether the session was exact at the submit, run result, reason, context share after | Many per agent; the last 20 show; each also has an action record entry. |

## Success criteria

- **SC-001:** In 10 tests of a `claude` agent with share level 60 percent, each rise of the context share to 60 percent or above while the share level is armed leads to exactly 1 compaction command, later readings at or above 60 percent lead to 0, and 0 commands are typed while the agent works, a permission ask is open, or the person typed in the last 30 seconds.
- **SC-002:** With a compaction that does not bring the context below the share level, the office types 0 further compaction commands from the share level over 2 hours of work.
- **SC-003:** Over 7 days, each day on which the background server runs at the daily time has exactly 1 run for the agent; a running agent gets the command; an asleep or stopped agent is woken or started 0 times.
- **SC-004:** For exact sessions, `compacting` shows within 1 second after the compaction started report and leaves within 1 second after the compaction ended report, in 10 of 10 runs; for sessions that are not exact, it leaves within the quiet period plus 1 second after the session waits again, in 10 of 10 runs.
- **SC-005:** Agents with the rule off get 0 compaction commands from the office in 24 hours of work.
- **SC-006:** 100% of compaction runs have one action record entry and one row in the Details tab with a run result, and every result other than `done` and `sent` has a reason.
- **SC-007:** During a test of the rule with `claude`, the office changes 0 files in the CLI's configuration files and folders, and the CLI's own automatic compaction still runs when its context fills.
- **SC-008:** With the agent on hold, 10 of 10 rule runs are `skipped` with the hold as the reason, and 10 of 10 Compact now runs are delivered.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A rule with neither a share level nor a daily time. | Empty | It is the same as off. |
| A share level below 50 or above 95, or a daily time that is not a time of day. | Invalid | Refused with the rule; the old value stays (FR-001). |
| A reading exactly at the share level. | Boundary | It asks for a run (FR-002). |
| A daily time that does not exist or occurs twice because of daylight saving time. | Boundary | As 0025/FR-004: the first minute after the skipped hour, and once only. |
| The share level and the daily time ask in the same minute. | Concurrent | One run; the second is `skipped` with "a compaction already waits" (FR-004). |
| The person types `/compact` while a run waits. | Concurrent | The run is typed after the person's compaction once the delivery conditions hold; its row shows the share before and after. |
| The command is typed but not submitted. | Failure | `unsubmitted` (0012/FR-003); the typed text is pending office text, so no later directive is typed after it until it is cleared (0012/FR-002). |
| The agent goes to sleep while a run waits. | Boundary | The run is withdrawn with the reason "asleep" (0018/FR-005); a waiting run does not keep the agent awake. |
| The agent stops, is deleted, or its session ends while a run waits or runs. | Failure | A waiting run is withdrawn as 0012/FR-005 says; a submitted run ends `failed` (FR-006); for a deleted agent, the rule and the runs go with it. |
| A session becomes exact during a run. | Boundary | The run keeps the result rule of the session's state at the submit (FR-006). |
| The CLI refuses the command or prints an error. | Failure | An exact session sends a turn failed report or no compaction ended report: `failed` (FR-006). A session that is not exact: `sent`; the office cannot tell. |
| The context share reading stops (for example a form that the office does not know, 0054/FR-003). | Failure | The share level asks for nothing; the daily time still works. |
| A hold or a pause starts after a rule run was asked for. | Boundary | The run is `skipped` before typing, or withdrawn from the queue (FR-004, 0012/FR-005). |
| A parent agent sends `/compact` as the text of a directive to its member. | Unauthorized | It is a directive under 0012 and 0007, not a compaction run (PB-3); agents have no action that asks for a compaction run. |

## Assumptions

- **A1:** The context share of 0054 is the share of the amount at which the CLI compacts by itself, so a share level below 100 percent asks before the CLI would compact.
- **A2:** A compaction command with no other text is enough; the office adds no instructions for the summary.
- **A3:** The 10-minute limit for the end of a run, the range 50 to 95 percent, and the 20 runs shown are defaults that the owner may change in a later change.
- **A4:** A daily time counts in the local time of the machine, as the schedules of 0025 do.
- **A5:** For a session that is not exact, the office cannot see whether the compaction worked; `sent` says only that the command was submitted and the session waited again.
- **A6:** Each run ends the agent's item and gives a new item and notification at its next wait (PB-5). A nightly run therefore sends one notification a night for that agent.

## Out of scope

- Changing when the CLI compacts by itself, or any of its settings for it (PB-2).
- Instructions for the summary, and other commands than the compaction command.
- A rule for the whole office or a template; the rule is per agent.
- Schedules other than one daily time, such as several times a day, weekdays, or intervals.
- Starting a new session in place of a compaction (0052 does that per task).
- Silent runs that keep the agent's item and send no notification; that would change the wait end of 0022.

## Clarifications

### Session 2026-12-13

- Q: Do the holds of 0007 and the pause of 0056 stop a compaction run? Answer: they skip a rule run, as they refuse a scheduled directive, because a compaction spends tokens; Compact now is the person's own action and is delivered (FR-004, FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens when a compaction does not lower the context below the share level? Answer: the share level waits until a reading below it or a Compact now, so the office never compacts in a loop (FR-002, SC-002). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a daily time wake an asleep agent or catch up after the machine was off? Answer: no to both; the run is `skipped` (FR-003). (decided on the owner's behalf; the owner may overturn it)
- Q: Where are the rule and the runs shown? Answer: the rule in the agent's Settings tab, the runs and Compact now in its Details tab; no new view (Context, User experience). (decided on the owner's behalf; the owner may overturn it)
- Q: Should the office change the CLI's own automatic compaction instead? Answer: no; it sends the compaction command only, and the CLI's settings stay as the person set them (PB-2). (decided on the owner's behalf; the owner may overturn it)
- Q: Is Compact now part of this change? Answer: yes, as a P2 story, because it uses the same delivery and records (US3, FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: Should a run end the agent's Needs you item and notify at the next wait, as a directive does? Answer: yes; it is office text and keeps the 0022 rule (PB-5, A6). (decided on the owner's behalf; the owner may overturn it)

## Deviations
