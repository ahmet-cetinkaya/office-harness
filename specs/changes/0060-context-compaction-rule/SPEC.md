---
status: approved
shape: full
capability: context-compaction
supersedes: 0024/FR-020, 0012/FR-003, 0012/FR-005, 0011/FR-002
approved_by: ahmet-cetinkaya
approved_at: 2026-12-13
---

# 0060: Context compaction rule

## Intent

Long-lived lead sessions fill their context over a day of work. Most CLIs compact by themselves, but only when the context is almost full, often in the middle of a task, and the person then waits for a compaction at the worst moment. This change lets the person give each agent a compaction rule: compact when the context reaches a set share, where the office has a reading of it, or every day at a set time. The office sends the CLI's own compaction command only while the agent waits for input, through the same safe delivery as a directive, checks again just before it types that no compaction happened in the meantime, shows `compacting` until it is done, and records each run. The rule is off by default, and an agent without a context reading offers the daily time only.

## Context

- This change starts the capability `context-compaction`. It uses the context share of 0054 (usage per agent), the safe delivery of 0012 ([living spec](../../agent-hierarchy/SPEC.md)), the compaction reports of 0024 ([living spec](../../agent-status/SPEC.md)), the holds of 0007 ([living spec](../../hold-and-limits/SPEC.md)), the pause of 0056 (loop and spend breaker), and the local due times of 0025 ([living spec](../../scheduled-directives/SPEC.md)). It depends on 0054 for the context share and on 0056 for the pause.
- It modifies 0024/FR-020 so that `compacting` also shows for a compaction that the office sent to a session that sends no compaction reports, 0012/FR-003 and 0012/FR-005 so that a compaction run, whose sender is the office, is recorded once and withdrawn under its own hold rule, and 0011/FR-002 so that a compaction run does not become the agent's task text (MODIFIED below). `compacting` is text next to the status, not a status (0024/PB-1), so 0024/FR-021 keeps its text for other CLIs. This reverses the text of 0053 that shows no `compacting` for `pi` (0053 User experience, edge cases, A5, and Out of scope) for one case only: a run that the office sent shows it for `pi`, and a compaction that the person types in a `pi` session still shows none.
- For 0012, a compaction run is a directive whose sender is the office, as a scheduled directive is a directive whose sender is a schedule (0025). So it waits in the target's queue and counts in its 20 places (0012/FR-001, 0012/FR-004), is typed only when the delivery conditions hold (0012/FR-002, which for an exact session already waits while a permission ask is open or a compaction runs), is submitted only when the text shows at the input line (0012/FR-003), counts as pending office text while it is typed and not submitted (0012/FR-002), and is withdrawn after 10 minutes or when a hold would refuse it (0012/FR-005 as modified), or when the agent goes to sleep (0018/FR-005). The office is not an agent: it has no action record of its own and no place in the hierarchy, so each record of 0012 for a run is made once, in the target's action record, and the condition of 0012/FR-005 about the sender's descendants does not apply (MODIFIED 0012/FR-003, 0012/FR-005).
- Merge order: change 0063 (waiting directives across a restart) also modifies 0012/FR-005, and its FR-001 to FR-004 build on 0012/FR-003 and 0012/FR-005. It removes "or the background server stops normally", which MODIFIED 0012/FR-005 here keeps, and adds the count, interrupted, and sleep clauses. Whichever change merges second carries the clauses of the other: the clauses of 0063, and the hold rule of a rule run and the compaction-run exception of 0060. A compaction run is not a kept entry of 0063: a run that waits or runs when the background server ends ends as `withdrawn` or `failed` (FR-005) and is never kept, so no daily-time run arrives after a restart as a catch-up (FR-003).
- A waiting run is a directive that waits in the agent's queue, so it keeps the agent awake under 0018/FR-002, at most until it is typed or withdrawn after 10 minutes. 0018 keeps its text.
- A rule run of the daily time is treated like a scheduled directive for the holds (0025/FR-007): an office hold, an agent hold that covers the agent, or a pause of 0056 skips it, because a compaction spends tokens on the whole context. A share-level run is delayed instead: the share level stays due until no hold or pause covers the agent (FR-002). Compact now is the person's own action and passes (0007/FR-005, 0007/PB-1). The pause of 0056 comes with an agent hold, refuses tool calls, and ends the turn; a compaction is not a tool call, and Compact now passes a hold, so it reaches a paused agent.
- Office text is a wait end (0022 Terms). A run therefore ends the agent's item, and when the agent waits again it gets a new item and 1 notification (0022/PB-3), as for a directive.
- The office does not change when the CLI compacts by itself. `claude` has its own settings for that (an environment value and a setting for the auto-compact window, [model configuration](https://code.claude.com/docs/en/model-config), [environment variables](https://code.claude.com/docs/en/env-vars)); the office leaves them as the person set them.
- The compaction command of each CLI is input to the plan, not a requirement. `claude` documents `/compact [instructions]` ([commands](https://code.claude.com/docs/en/commands), read on 2026-12-13); this spec did not check it on an installed version. It did not check the commands of `codex`, `gemini`, `opencode`, or `pi` (0053, where it is added). The plan checks each on the installed version. A CLI kind without a command that the office knows, custom commands included, gets no rule and no Compact now (FR-001). A CLI kind that sends no compaction reports, such as `pi` of 0053, has its runs end as `sent` (FR-005).
- The rule is set in the agent's Settings tab, and the results show in its Details tab (0031 Terms). No middle view is added. The rule is not part of the agent definition that agents may edit (0037).

## Terms

| Term | Meaning |
|---|---|
| Agent, session, CLI, background server, desktop app, action record | As defined in 0001. |
| Delivery conditions, queue, pending office text | As defined in 0012: the conditions of 0012/FR-002 under which the office may type into a target's terminal, and the target's queue of 0012/FR-001. |
| Exact session, compaction report, hook status | As defined in 0024. A compaction report is a report of the event kind compaction started or compaction ended. |
| Session that sends compaction reports | An exact session whose CLI kind sends compaction reports (0024). Every other session, a session that is not exact or one of a CLI kind that sends none, does not. |
| Context share, no reading | As defined in 0054. |
| Office hold, agent hold | As defined in 0007. |
| Pause | As defined in 0056. |
| Asleep, going to sleep | As defined in 0018. |
| Compaction command | The CLI's own command that compacts the context of the session, typed with no other text. |
| Compaction rule | A per-agent setting: off, a share level, a daily time, or both. Off by default. |
| Share level | The context share, 50 to 95 percent, at which the rule asks for a compaction. |
| Daily time | A local time of day at which the rule asks for a compaction. |
| Compaction run | One request for a compaction, from the moment it is asked for to its result. A rule run comes from the share level or the daily time; a Compact now run comes from the person. |
| Run result | `done`, `sent`, `failed`, `unsubmitted`, `withdrawn`, or `skipped`, each other than `done` and `sent` with a reason. `sent` is the result for a session that does not send compaction reports, whose end the office cannot see. |
| Share level state | `armed` (a reading at or above the level makes it due), `due` (a run is to be asked for at the next wait), `waits` (a compaction or a compaction run ended while it was due or waited; the first reading below the level arms it again), or `not offered`. |

## User stories

### US1: Compact before the context is full (Priority: P1)

The person sets a share level on a lead. When the context reaches it, the office compacts the lead at the next moment it waits for input.

**Why this priority:** this is the case the owner has: a long lead session that the CLI compacts late, in the middle of work. It has value alone.

**Independent test:** a `claude` agent with the share level 60 percent runs until a reading says 62 percent. At its next wait for input, the office types `/compact`, the agent shows `compacting`, and after the compaction ended report its Details tab shows `done` with "62% before".

**Scenarios:**

1. Given a `claude` agent with share level 60 percent that is working, When a reading says 62 percent, Then the share level is due, and the office asks for one compaction run at the agent's next wait for input and types the command only when the delivery conditions hold.
2. Given the run ended `done`, When the next reading says 20 percent, Then the share level is armed again.
3. Given the run ended `done`, When the next reading still says 61 percent, Then the office asks for no more runs from the share level, and the Details tab says "rule waits: last compaction done, armed again at a reading below 60%".
4. Given a `claude` agent with the hook status off, or one whose latest session showed "no reading" for the context share for a reason of 0054/FR-002, When the person opens its compaction rule, Then the share level is not offered, the text gives that reason, and a daily time is possible.
5. Given a `codex` agent, When the person opens its compaction rule, Then a daily time is offered only where the plan has confirmed the `codex` compaction command, and otherwise the rule is not offered with the reason.
6. Given an agent with a permission ask open, When its reading passes the level, Then the command waits until the ask ends and the delivery conditions hold.
7. Given an agent on hold or paused, When its reading passes the level, Then the share level stays due, and the run is asked for at the first wait for input after the hold or the pause ends.
8. Given a due run waits in the queue behind a long turn and is withdrawn after 10 minutes, When the agent next makes a prompted change to waiting for input, Then the share level is still due and the office asks for one new run.
9. Given a share-level run waits, When the person types `/compact`, or the CLI compacts by itself, before the office types the command, Then the office types nothing, records the run as `skipped` with "already compacted", and the share level is not due: a reading below the level arms it, and a reading at or above it makes it wait.
10. Given the share level is due and the person types `/compact` in a moment when no run waits, When the first later reading says 20 percent, Then the share level is armed, and the office asks for no run; and when it says 61 percent, the share level waits.
11. Given a share-level run ended `skipped`, `withdrawn`, or `unsubmitted` while the agent still waits for input, When no hold or pause delayed it, Then the office asks for no new run until the agent next makes a prompted change to waiting for input, and the Details tab does not fill with runs.

### US2: Compact at a set time each day (Priority: P2)

The person sets a daily time, such as 03:00, on an agent. Each day at that time the office compacts it, if it runs and worked since its last compaction.

**Why this priority:** it serves agents without a context reading and gives a quiet moment for the compaction. US1 already covers the main case.

**Independent test:** an agent with the daily time 03:00 runs over 3 nights and works on 2 of the days. Each night one compaction run shows in its Details tab with its result; on a night it is asleep, the run is `skipped` with "asleep"; after a day with no work, the run is `skipped` with "no work since the last compaction".

**Scenarios:**

1. Given an agent with the daily time 03:00 that runs and has shown `working` since its last compaction, When 03:00 local time comes, Then the office asks for one compaction run, which waits for the delivery conditions.
2. Given the agent is asleep or not running at 03:00, When the time comes, Then the run is `skipped` with the reason, the agent is not woken or started, and no catch-up run follows.
3. Given the machine was off at 03:00, When it starts at 08:00, Then no run is made for 03:00.
4. Given the agent has not shown `working` since its last compaction, When 03:00 comes, Then the run is `skipped` with "no work since the last compaction", and no command is typed.

### US3: Compact now (Priority: P2)

The person asks for a compaction of one agent at once from its Details tab.

**Why this priority:** a person who sees a full context wants it gone now; the terminal path already exists, so this is a convenience.

**Independent test:** the person presses Compact now on a waiting `claude` agent. Within 2 seconds the command is typed, and the run shows with the person as the actor.

**Scenarios:**

1. Given an agent that waits for input, When the person presses Compact now, Then the office types the compaction command under the delivery conditions, and records the run with the person as the actor.
2. Given an agent whose CLI has no compaction command that the office knows, When the person opens its Details tab, Then Compact now is not offered, and the text says why.
3. Given a compaction run already waits or runs for the agent, When the person presses Compact now, Then no second run is asked for, and the text says that one already waits.
4. Given an agent on hold or paused, When the person presses Compact now, Then the run is delivered.

### US4: See compactions (Priority: P2)

The person sees when an agent compacts and the results of the recent runs.

**Why this priority:** the person must trust that the rule acts, and see why it did not.

**Independent test:** after 3 runs with results `done`, `skipped`, and `withdrawn`, the Details tab lists them newest first with time, trigger, result, reason, and the context share before and after where known.

**Scenarios:**

1. Given a session that does not send compaction reports, to which the office sent the command, When the command is submitted, Then the agent list shows `compacting` until the session first changes from `working` to `waiting for input`, and the run result is `sent`.
2. Given a session that sends compaction reports, When its compaction ended report arrives after the office submitted the command, Then `compacting` leaves, and the run result is `done`.
3. Given a run was submitted, When the session ends, or 10 minutes pass without its end, Then `compacting` leaves, and the run result is `failed` with the reason.
4. Given a run is waiting, When the person opens the Details tab, Then it says "compaction waits, place N in the queue".
5. Given a lead whose task line shows its last directive, When a compaction run is submitted to it, Then its task line still shows that directive.

## Requirements

### ADDED

- **FR-001** (US1, US2): THE SYSTEM SHALL let only the person, in an agent's Settings tab, set a compaction rule of off (the default), a share level as a whole number from 50 to 95, a daily time in hours and minutes, or both; SHALL offer the rule only to an agent whose CLI has a compaction command that the office knows for that CLI, and the share level only WHERE the agent's sessions have a source of the context share (0054/FR-001) and its latest session did not show "no reading" for the context share for a reason of 0054/FR-002, saying why otherwise with the reason of 0054; SHALL refuse any other value with its rule and keep the previous one; SHALL apply a saved rule from the next reading or due time without a restart; SHALL record each change of a rule in the agent's action record with the person as the actor; and SHALL refuse and record, as 0002/FR-009 says, every agent-made request to set or change a compaction rule or to ask for a compaction run.
- **FR-002** (US1): THE SYSTEM SHALL arm the share level when the rule is saved, at each start of a session of the agent, and at each new or reopened task session of 0052; WHEN a reading of the agent's current session brings its context share to the share level or above while it is armed, THE SYSTEM SHALL make the share level due; WHILE it is due and no compaction run of the agent waits or runs, THE SYSTEM SHALL ask for one compaction run at a moment at which the agent waits for input and no office hold, agent hold, or pause covers it: the first such moment after it became due, and, after a run of it ended while it stays due, only the next prompted change of the agent to `waiting for input` (0022 Terms) or the end of a hold or a pause that delayed it; WHILE it is due, WHEN a share-level run ends `withdrawn`, `unsubmitted`, or `skipped` for a reason other than "already compacted", THE SYSTEM SHALL keep the share level due; WHILE it is due or waits, WHEN a compaction ended report arrives or a run of any trigger ends `done`, `sent`, `failed`, or `skipped` with "already compacted", THE SYSTEM SHALL make the share level wait, and the Details tab says "rule waits: last compaction <run result>, armed again at a reading below <level>%"; and WHILE it is due or waits, WHEN a reading is below the level, THE SYSTEM SHALL arm it again.
- **FR-003** (US2): WHEN a daily time of an agent's rule is due, computed in local time as 0025/FR-004 computes due times, THE SYSTEM SHALL ask for one compaction run; IF the agent is not running or is asleep at that time, or has not shown `working` since its last compaction run that ended `done` or `sent` or its last compaction report or, with none, since the current session started, or an office hold, an agent hold that covers it, or a pause covers it, THEN THE SYSTEM SHALL record the run as `skipped` with the reason, SHALL NOT start or wake the agent, and SHALL make no catch-up run, also after the machine or the background server was off at that time.
- **FR-004** (US1, US2, US3): THE SYSTEM SHALL deliver each compaction run as a directive whose sender is the office (Context): it waits in the agent's queue, is typed only under the delivery conditions, is submitted under 0012/FR-003, and is withdrawn under 0012/FR-005 as modified and 0018/FR-005, and withdrawn with "session ended" WHEN the agent's session ends or a task session of 0052 opens or is reopened while it waits; THE SYSTEM SHALL record each run once, in the agent's action record, with the office as the actor of a rule run and the person as the actor of a Compact now; just before it types the command, THE SYSTEM SHALL check again and record the run as `skipped` with "already compacted" IF a compaction ended (a compaction ended report, or a run that ended `done` or `sent`) after the run was asked for, or, for a share-level run, after the share level became due, or, for a share-level run, the latest reading is below the share level; IF a compaction run of the agent already waits in its queue or runs, or its queue is full (0012/FR-004), THEN THE SYSTEM SHALL ask for no second run and record the new one as `skipped` with that reason; and THE SYSTEM SHALL let the person ask for a run at once with Compact now in the agent's Details tab, for an agent that runs and whose CLI has a compaction command that the office knows, delivered as above, also while a hold or a pause covers the agent.
- **FR-005** (US4): THE SYSTEM SHALL end each submitted compaction run with one run result: `done` at the first compaction ended report after the submit, for a session that sent compaction reports at the submit; `sent` at the session's first change from `working` to `waiting for input` after the submit, for a session that did not; and `failed` with the reason at a turn failed report of a session that sends compaction reports, when the session ends first, or when 10 minutes pass after the submit without one of these; THE SYSTEM SHALL end a run that waits or runs when the background server ends as `withdrawn` (waiting) or `failed` (submitted) with "background server ended", which takes the place of "session ended" (FR-004) for a server stop, recorded at the stop or, after a crash, at the next start, and never keep it (0063); and THE SYSTEM SHALL end a run that is not submitted as `unsubmitted`, `withdrawn`, or `skipped` as FR-002, FR-003, FR-004, and 0012 say, each with the reason.
- **FR-006** (US4): THE SYSTEM SHALL record each compaction run in the agent's action record with its trigger (share level with the reading, daily time, or Compact now), its run result, and its reason, with the office as the actor of a rule run and the person as the actor of a Compact now, and SHALL show in the agent's Details tab the share level state, a waiting run with its place in the queue, and the last 20 runs of the agent, newest first, each with its time, trigger, run result, reason, and the context share before and after where a reading exists.

### MODIFIED

- **0024/FR-020** (US5; 0060 US4): THE SYSTEM SHALL show `asks permission` or `compacting` as text next to the status of an agent in the agent list, while it applies; for a compaction command that the office submitted to a session that did not send compaction reports at the submit (0060/FR-004), `compacting` applies from the submit until the run ends (0060/FR-005). (modified by 0060)
- **0012/FR-003** (US1; 0060 US4): WHEN the system has typed a directive, THE SYSTEM SHALL press Enter only IF the end of the directive's text, or a new paste placeholder, appears at the input line of the target's screen within 2 seconds, and otherwise SHALL press no Enter, leave the typed text in the terminal, and record the directive as unsubmitted with the reason in the sender's and the target's action records; for a scheduled directive (0025), THE SYSTEM SHALL record it once, in the target's action record, with the schedule as the actor, and as an `unsubmitted` run result in the schedule's history; for a compaction run (0060), THE SYSTEM SHALL record it once, in the target's action record, with the office as the actor of a rule run and the person as the actor of a Compact now, and as an `unsubmitted` run result in the agent's compaction runs. (modified by 0025, 0060)
- **0012/FR-005** (US2; 0060 US1): IF a waiting directive was not typed within 10 minutes, its target stopped running, the target is no longer the sender's descendant, a hold would now refuse the directive (0007/FR-002, 0007/FR-004, for a scheduled directive 0025/FR-007, and for a rule run of 0060 an office hold, an agent hold that covers the target, or a pause of 0056), or the background server stops normally, THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; for a scheduled directive (0025) and for a compaction run (0060), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor and as a `withdrawn` run result in the schedule's history, or, for a compaction run, with the office or the person as the actor (0060/FR-004) and as a `withdrawn` run result in the agent's compaction runs. (modified by 0025, 0060)
- **0011/FR-002** (US1; 0060 US4): WHEN an agent receives a directive, that is, when the office submits it (0012), other than a compaction run of 0060, THE SYSTEM SHALL set the agent's task text to the directive's text and its time to the time of the directive. (modified by 0060)

### PRESERVED

- **PB-1:** Directives, reports, and scheduled directives keep the queue, the order, and the delivery conditions of 0012: one queue per target, typed in order, never while a question shows, a permission ask is open, or a person types, and withdrawn after 10 minutes (0012/FR-001, 0012/FR-002, 0012/FR-005).
- **PB-2:** The CLI's own automatic compaction, and the person's settings for it, work as before; the office changes no CLI setting and no file in a CLI's configuration files or folders (0001/FR-021, 0024/PB-3).
- **PB-3:** A compaction that the person types, that the CLI starts by itself, or whose command a parent agent sends as directive text (0002/FR-010) shows as in 0024 (`working` with `compacting` for an exact session) and is not a compaction run of this change.
- **PB-4:** Idle sleep, wake, and resume work as before (0018): nothing of this change wakes or starts an agent.
- **PB-5:** Office text is a wait end (0022 Terms): the end of an agent's item when office text is typed, and the new item and notification at its next wait (0022/PB-3), work as before, for a compaction run too.
- **PB-6:** The task line and the task text show the last directive that was submitted (0012/PB-3), never a compaction command; where 0052 (task sessions) keeps and restores the last submitted directive text, a compaction run is not that text.

## User experience

**Flow:**

1. In an agent's Settings tab, the person opens "Compaction rule", picks a share level, a daily time, or both, and saves. The rule shows as text, for example "compact at 70% context, and daily at 03:00".
2. When the rule asks for a run, the Details tab says "compaction waits, place N in the queue". When the command is typed and submitted, the agent list shows `compacting` next to the status.
3. In the Details tab, the section "Compaction" shows the rule, the share level state (armed, due, waits, or not offered), Compact now, and the last 20 runs.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Rule off | "Compaction rule: off". | FR-001 |
| Rule set | The rule as text in the Settings tab and the Details tab. | FR-001 |
| Not offered | "No compaction command known for this CLI", or the share level not offered with the 0054 reason and "a daily time is possible". | FR-001, FR-004 |
| Due | "compaction due: asked for at the next change to waiting for input", with the hold or the pause when one delays it. | FR-002 |
| Waiting | "compaction waits, place N in the queue". | FR-004, FR-006 |
| Compacting | `compacting` next to the status. | FR-005, MODIFIED 0024/FR-020 |
| Rule waits | "rule waits: last compaction <run result>, armed again at a reading below <level>%". | FR-002 |
| Results | The last 20 runs with their results and reasons. | FR-005, FR-006 |
| Empty | "No compaction runs yet." | FR-006 |
| Invalid value | The value is refused with its rule; the old value stays. | FR-001 |
| Error, unauthorized | The states of 0001. | 0001/FR-026, 0001/FR-027 |

**Design:** no fixed design exists. The change adds a field group to the Settings tab, a section to the Details tab, and the `compacting` text for sessions that send no compaction reports.

**Accessibility:** the rule fields and Compact now are reachable and operable by keyboard (0001/FR-028), and Compact now names the agent in its accessible name. `compacting`, the rule state, and the run results are text, never color alone. The runs are a list that a screen reader reads row by row.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Compaction rule | When the office compacts one agent. | share level or none, daily time or none, share level state | One per agent; stored with the agent and removed with it. Off by default. Set by the person only. |
| Compaction run | One request for a compaction. | agent, trigger, actor, context share before, time asked, time submitted, whether the session sent compaction reports at the submit, run result, reason, context share after | Many per agent; the last 20 show; each has one action record entry. |

## Success criteria

- **SC-001:** In 10 tests of a `claude` agent with share level 60 percent, each rise of the context share to 60 percent or above while the share level is armed leads to exactly 1 compaction command, later readings at or above 60 percent lead to 0, and 0 commands are typed while the agent works, a permission ask is open, or the person typed in the last 30 seconds.
- **SC-002:** With a compaction that does not bring the context below the share level, the office types 0 further compaction commands from the share level over 2 hours of work.
- **SC-003:** Over 7 days, each day on which the background server runs at the daily time has exactly 1 run for the agent; a running agent that worked since its last compaction and waits for input within 10 minutes of the daily time gets the command; an asleep or stopped agent is woken or started 0 times; an agent that did not work since its last compaction gets 0 commands.
- **SC-004:** For sessions that send compaction reports, `compacting` shows within 1 second after the compaction started report and leaves within 1 second after the compaction ended report, in 10 of 10 runs; for other sessions, it leaves within the quiet period plus 1 second after the session waits again, in 10 of 10 runs.
- **SC-005:** Agents with the rule off get 0 compaction commands from the office in 24 hours of work.
- **SC-006:** 100% of compaction runs have exactly one action record entry, which for a withdrawn or unsubmitted run is the entry of 0012/FR-005 or 0012/FR-003 as modified, and for the skip of a run whose queue is full (0012/FR-004) is the one entry of that skip, and one row in the Details tab with a run result, and every result other than `done` and `sent` has a reason.
- **SC-007:** During a test of the rule with `claude`, the office changes 0 files in the CLI's configuration files and folders, and the CLI's own automatic compaction still runs when its context fills.
- **SC-008:** With the agent on hold, 10 of 10 daily-time runs are `skipped` with the hold as the reason, a share-level run is asked for 0 times while the hold lasts and once at the first wait after its release, and 10 of 10 Compact now runs are delivered.
- **SC-009:** In 10 tests where the person types `/compact`, or the CLI compacts by itself, while a share-level run waits, the office types 0 compaction commands for that run, and the run is `skipped` with "already compacted"; and the share level is not due after the run, so the office asks for 0 further runs until a reading at or above the level follows a reading below it.
- **SC-010:** In 5 tests where a share-level run is withdrawn after 10 minutes behind a long turn, the share level stays due, and exactly 1 compaction command is typed at the agent's next wait for input.
- **SC-011:** In 20 compaction runs on a lead, the task line shows the last directive before the runs 20 of 20 times.
- **SC-012:** In 10 tests where a share-level run ends `skipped`, `withdrawn`, or `unsubmitted` while the agent still waits for input and no hold or pause covers it, the office asks for 0 new runs until the agent next makes a prompted change to waiting for input.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A rule with neither a share level nor a daily time. | Empty | It is the same as off. |
| A share level below 50 or above 95, or a daily time that is not a time of day. | Invalid | Refused with the rule; the old value stays (FR-001). |
| A reading exactly at the share level. | Boundary | It makes the share level due (FR-002). |
| A daily time that does not exist or occurs twice because of daylight saving time. | Boundary | As 0025/FR-004: the first minute after the skipped hour, and once only. |
| The share level and the daily time ask in the same minute. | Concurrent | One run; the second is `skipped` with "a compaction already waits" (FR-004). |
| The person types `/compact`, or the CLI compacts by itself, while a run waits. | Concurrent | Just before typing, the office checks again and records the run as `skipped` with "already compacted" (FR-004). For a session that sends no compaction reports, the office sees only a share-level reading below the level; a daily-time run is then typed. |
| The command is typed but not submitted. | Failure | `unsubmitted` (0012/FR-003 as modified); the typed text is pending office text, so no later directive is typed after it until it is cleared (0012/FR-002). A share-level run stays due (FR-002), and the next run is asked for at the agent's next prompted change to waiting for input, not while the text stays unsubmitted. |
| A run waits when idle sleep would start. | Boundary | The waiting run keeps the agent awake (0018/FR-002) until it is typed or withdrawn after 10 minutes; a run that waits while the agent goes to sleep is withdrawn with "asleep" (0018/FR-005). |
| The agent stops or is deleted while a run waits or runs. | Failure | A waiting run is withdrawn (0012/FR-005, "target stopped running"); a submitted run ends `failed` (FR-005); for a deleted agent, the rule and the runs go with it. |
| The agent's session ends while a run waits, and a new session starts, or a task session of 0052 opens or is reopened inside the running CLI while a run waits behind a task directive. | Boundary | The waiting run is withdrawn with "session ended" (FR-004), so it does not compact the other conversation; the share level is armed at the new session's start and at each new or reopened task session (FR-002). |
| A session starts to send compaction reports during a run. | Boundary | The run keeps the result rule of the session's state at the submit (FR-005). |
| The CLI refuses the command or prints an error. | Failure | A session that sends compaction reports sends a turn failed report or no compaction ended report: `failed` (FR-005). Another session: `sent`; the office cannot tell. |
| The context share reading stops (for example a form that the office does not know, 0054/FR-003). | Failure | The share level asks for nothing; the daily time still works. |
| A hold or a pause starts after a rule run was asked for. | Boundary | The waiting run is withdrawn (0012/FR-005 as modified); a share-level run stays due until the hold or the pause ends (FR-002). |
| A parent agent sends `/compact` as the text of a directive to its member. | Unauthorized | It is a directive under 0012 and 0007, not a compaction run (PB-3). |
| An agent asks the office to set a compaction rule or to compact an agent, or edits its definition (0037). | Unauthorized | Refused and recorded (FR-001, 0002/FR-009); the rule is not part of the definition. |

## Assumptions

- **A1:** The context share of 0054 is a share of the amount at which the CLI compacts by itself, or of the full context; the plan states which for the installed version. A share level below 100 percent asks before the CLI would compact in either case.
- **A2:** A compaction command with no other text is enough; the office adds no instructions for the summary.
- **A3:** The 10-minute limit for the end of a run, the range 50 to 95 percent, and the 20 runs shown are defaults that the owner may change in a later change.
- **A4:** A daily time counts in the local time of the machine, as the schedules of 0025 do.
- **A5:** For a session that sends no compaction reports, the office cannot see whether the compaction worked; `sent` says only that the command was submitted and the session waited again.
- **A6:** Each run ends the agent's item and gives a new item and notification at its next wait (PB-5). A nightly run therefore sends at most one notification a night for that agent, and none after a day with no work (FR-003).

## Out of scope

- Changing when the CLI compacts by itself, or any of its settings for it (PB-2).
- Instructions for the summary, and other commands than the compaction command.
- A rule for the whole office or a template; the rule is per agent.
- Schedules other than one daily time, such as several times a day, weekdays, or intervals.
- Starting a new session in place of a compaction (0052 does that per task).
- Silent runs that keep the agent's item and send no notification; that would change the wait end of 0022.
- Split: none needed; 6 ADDED and 4 MODIFIED, 10 in all, after Compact now joined FR-004.

## Clarifications

### Session 2026-12-13

- Q: Do the holds of 0007 and the pause of 0056 stop a compaction run? Answer: they skip a daily-time run, as they refuse a scheduled directive, because a compaction spends tokens; they delay a share-level run until they end; Compact now is the person's own action and is delivered (FR-002, FR-003, FR-004). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens when a compaction does not lower the context below the share level? Answer: the share level waits until a reading below it, so the office never compacts in a loop (FR-002, SC-002). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens when a share-level run is withdrawn, skipped, or left unsubmitted? Answer: the share level stays due and a new run is asked for at the next change to waiting for input, so the level is never lost for good and no run is asked for in a loop; a compaction or a lower reading outside a run ends the due state (FR-002, SC-010, SC-012). (decided on the owner's behalf; the owner may overturn it)
- Q: How does the office avoid a second compaction right after the person's or the CLI's own one? Answer: it checks again just before it types, and skips the run as "already compacted" (FR-004, SC-009). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a daily time wake an asleep agent, catch up after the machine was off, or compact an agent that did no work? Answer: no to all three; the run is `skipped` (FR-003). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a compaction run change the task line? Answer: no; it is not task text (MODIFIED 0011/FR-002, PB-6, SC-011). (decided on the owner's behalf; the owner may overturn it)
- Q: How are CLI kinds without compaction reports, such as `pi`, handled? Answer: where the plan confirms their compaction command, their runs end `sent`, as for a session that is not exact; a CLI kind without a known command gets no rule (Context, FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: Where are the rule and the runs shown? Answer: the rule in the agent's Settings tab, the runs and Compact now in its Details tab; no new view (Context, User experience). (decided on the owner's behalf; the owner may overturn it)
- Q: Should the office change the CLI's own automatic compaction instead? Answer: no; it sends the compaction command only, and the CLI's settings stay as the person set them (PB-2). (decided on the owner's behalf; the owner may overturn it)
- Q: Is Compact now part of this change? Answer: yes, as a P2 story, because it uses the same delivery and records (US3, FR-004). (decided on the owner's behalf; the owner may overturn it)
- Q: Should a run end the agent's Needs you item and notify at the next wait, as a directive does? Answer: yes; it is office text and keeps the 0022 rule (PB-5, A6). (decided on the owner's behalf; the owner may overturn it)

## Deviations

- FR-003, `worked`: the office keeps in memory whether an agent showed `working` since its last compaction. Work shown before a background server restart is not stored, so after a restart a daily time skips with "no work since the last compaction" until the agent works again, even when it worked after its last compaction and before the restart. Within one server run FR-003 holds as written; with no stored run that ended `done` or `sent` and no compaction report, the count starts at the current session (plan OD-15).
- FR-004, FR-006, 0012/FR-005 as modified: these say a rule run is recorded with the office as the actor. When the person withdraws a compaction run of a rule from the waiting list, the record names the person as the actor, as 0058/FR-003 records a person's withdraw of an entry of any kind. Every other end of a rule run keeps the office as the actor, and SC-006 counts the one record of a withdrawn run with the person as its actor (plan OD-21).
- SC-005: a rule that is turned off, changed, or stripped of a level withdraws no run that already waits, so that run can still be typed up to 10 minutes after the switch-off. SC-005 counts its 24 hours from 10 minutes after the rule is switched off (plan OD-23).
