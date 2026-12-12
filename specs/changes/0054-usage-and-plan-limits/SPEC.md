---
status: draft
shape: full
capability: usage-limits
supersedes: 0024/FR-002, 0024/FR-003, 0024/FR-009, 0008/FR-003
---

# 0054: Usage and plan limits per agent

## Intent

All agents of the office share one or two CLI subscriptions. When a plan limit is reached, every agent on that plan stops, and today nothing in the office shows which agent used the plan, how close the plan is to its limit, or when the limit resets. The person learns of a limit only when the agents stop. This change lets the office read, for each `claude` session that already reports its status to the office (0024), the tokens that the session uses, how full its context is, and the plan readings that the CLI itself gets. The office shows the tokens per agent and for the whole office, keeps 30 days of them, shows each plan's used share and reset time, and puts one item in Needs you when a plan is near or at its limit. Nothing leaves the machine, the office writes no CLI file, and for every other CLI the office says "no reading" instead of a guess.

## Context

- This change starts the capability `usage-limits`. It builds on 0024 ([living spec](../../agent-status/SPEC.md)): the office settings file of each `claude` session, the reports, the session secret, and the rule that a new event kind changes nothing that the office does not know (0024/FR-022). It modifies 0024/FR-002 and 0024/FR-003 so that the office settings file may also hold the source of usage readings, a status line that shows the person's own one, 0024/FR-009 so that the office keeps the numbers of a usage reading, and 0008/FR-003 so that Needs you has a group for plan items (MODIFIED below).
- Owner decision B (2026-11-23, in 0024) allows an office-owned settings file that is passed to `claude` for one session. This change uses the same file and adds no file in any CLI folder.
- The office reads two kinds of CLI file, read only, and keeps only numbers from them (MODIFIED 0024/FR-009): the conversation record of a running session, and the status line value of the person's settings, so that the person's own status line still shows (FR-002). 0024/PB-3 ("reads none of the CLI's files to find the status") and 0008/PB-2 ("does not read CLI prompts") keep their text: no status and no prompt comes from these reads.
- Needs you holds at most one item per agent (0008 Terms). This change adds a second kind of item that belongs to a plan, not to an agent: at most one per plan. It counts in the number of items (0008/FR-009). 0008/FR-002, FR-004, and FR-005 apply to items of agents; plan items follow FR-006 of this change. In 0008/FR-007 and FR-008, "the agent at the top of Needs you" is the top item of an agent, so the jump shortcut skips plan items, and with only plan items it says that no agent needs the person; these entries keep their text.
- A plan item sends no notification, as Needs you adds no notification of its own (0008/PB-1). Notifications stay the events of agents (0003/FR-006).
- The usage list and the plan readings show in the Safety view, which already shows the hold and the limits of 0007 (0031 Terms). The numbers of one agent show in its Details tab. No middle view is added, so 0031/FR-001 keeps its text.
- 0056 (loop and spend breaker) and 0060 (context compaction rule) use the counted tokens and the context share of this change.
- The table names the data that `claude` gives, from its documentation as read on 2026-12-13. It is input to the plan, not a requirement; the plan checks each row against the installed version before it relies on it.

| Data | Where `claude` gives it | Notes | Source |
|---|---|---|---|
| Token counts of each model call: input, output, cache write, cache read | The conversation record of the session. Every hook input names its path. | No hook input carries token counts. | [hooks](https://code.claude.com/docs/en/hooks) |
| Context share | The data that the CLI gives its status line command. | Since version 2.1.336 it is a share of the amount at which the CLI compacts by itself. | [status line](https://code.claude.com/docs/en/statusline) |
| Plan readings | The same status line data: a five-hour and a seven-day window, each with a used share and a reset time. | Only for subscription plans, only after the first model answer of the session, and each window can be absent. | [status line](https://code.claude.com/docs/en/statusline) |
| Which status line shows | A settings file passed on the command line overrides the person's user and project settings for a single value such as the status line; managed settings override it. | So the office status line must show the person's own one (FR-002), and a managed status line leaves no plan reading. | [settings](https://code.claude.com/docs/en/settings) |

## Terms

| Term | Meaning |
|---|---|
| Agent, session, CLI, background server, desktop app, action record | As defined in 0001. A session is one run of the agent's CLI; its totals cover every conversation record that its reports name. |
| Notification, Needs you, item, jump shortcut, wait time | As defined in 0003 and 0008. |
| Safety view, Details tab, middle view | As defined in 0031. |
| Report, event kind, office settings file, exact session, hook status, session secret | As defined in 0024. |
| Usage reading | The numbers that the CLI of one session gives about that session: the token counts of its model calls, its context share, and its plan readings. |
| Conversation record | The file in which the CLI of a session keeps its conversation, as its reports name it. |
| Token kinds | Input, output, cache write, and cache read, as the CLI counts them. |
| Counted tokens | Input plus output plus cache write tokens. Cache reads show apart, because they are many and a plan weighs them less. |
| Context share | How full the context of a session is, in percent, as the CLI gives it. |
| Plan | The subscription behind the sign-in of one CLI. The office tells plans apart by the CLI and by the configuration folder of the CLI that a session uses, the default folder or the one that the agent's environment sets. Its name is the CLI and that folder. |
| Plan window | A period over which a plan counts its use, as the CLI names it: the five-hour window and the seven-day window. |
| Window period | One period of a plan window, from its start until its reset time passes. Readings whose reset times differ by at most 5 minutes belong to the same window period. |
| Plan reading | For one plan window: the used share (0 to 100 percent) and the reset time, with the time that the office got it and the agent whose session gave it. |
| Near level | An office setting: the used share at which a plan counts as near its limit. |
| Plan item | An item in Needs you that belongs to one plan, not to an agent. Its wait time counts from the moment it reached its level. |
| Usage history | Per agent, plan, and clock hour: the counted tokens and the cache reads. |
| No reading | The text that shows in place of a number when the office has no reading, always with its reason. |

## User stories

### US1: See which agent uses the plan (Priority: P1)

The person opens the Safety view and sees, for the last 5 hours, which agents used how many tokens, most first, and the office total.

**Why this priority:** a reached limit stops every agent on the plan, and the person can act only on the agent that uses the plan. This is the smallest slice with value on its own.

**Independent test:** 3 `claude` agents run 5 turns each. The usage list in the Safety view shows the office total and 3 rows, ordered by counted tokens, and each row equals the sum over the distinct model calls in that session's conversation records.

**Scenarios:**

1. Given 3 `claude` agents that ran turns in the last 5 hours, When the person opens the Safety view, Then the usage list shows the office total first, then one row per agent with its name, plan, counted tokens, cache reads, and share of the total, most counted tokens first.
2. Given the usage list, When the person picks the period "last 30 days", Then each row shows the totals of that period, deleted agents included with the mark "deleted".
3. Given a `codex` agent that ran in the period, When the person reads the usage list, Then its row has no number and says "no reading: this CLI gives no usage data to the office", and the total row says how many agents it does not count.
4. Given a `claude` agent whose command passes its own settings option (0024/FR-004), When it runs turns, Then its row says "no reading" with the reason of 0024/FR-019.

### US2: See how close each plan is to its limit (Priority: P1)

The person sees, for each plan, the used share of each plan window and when it resets.

**Why this priority:** without it, the person cannot plan the night's work or tell whether a stop is a limit.

**Independent test:** with a `claude` agent on a subscription plan, the Safety view shows the five-hour and the seven-day used share and reset time, the same as the CLI's own usage display within 1 percentage point.

**Scenarios:**

1. Given a `claude` agent on a subscription plan that answered once, When the person opens the Safety view, Then the plan shows each plan window with its used share, its reset time in local time with the date, the time of the reading, and the agent that gave it.
2. Given two `claude` agents with two different configuration folders, When both run, Then the Safety view shows two plans, each with its own readings, never mixed.
3. Given the reset time of a reading passed and no agent of the plan gave a newer one, When the person reads the plan, Then it says "reset since the last reading" in place of the used share.
4. Given a `claude` agent that signs in with an account that gives no plan readings, When it runs, Then its plan says "no reading: the CLI gives no plan readings for this sign-in".
5. Given a person whose own status line is set by managed settings, When a `claude` agent runs, Then its plan says "no reading: the status line is set by managed settings", and its tokens still count.

### US3: See in Needs you when a plan is near or at its limit (Priority: P1)

When a plan reaches the near level or its limit, Needs you shows one item for the plan.

**Why this priority:** the person watches Needs you, not the Safety view. One item gives time to stop or slow agents before all of them stop.

**Independent test:** with the near level at 50 percent, a plan reading of 55 percent adds 1 plan item; 10 more readings from 50 to 99 percent in the same window period add none.

**Scenarios:**

1. Given the near level is 80 percent, When a reading of the five-hour window says 82 percent, Then Needs you shows 1 plan item at the top with the plan, "five-hour window", "82% used", "near the limit", and the reset time.
2. Given the plan item exists, When a later reading of the same window says 100 percent, Then the same item changes to "limit reached".
3. Given the five-hour window is at 85 percent and the seven-day window at 100 percent, When the person reads the plan item, Then it shows the seven-day window, "limit reached".
4. Given the person dismissed the plan item at "near the limit", When later readings stay from 80 to 99 percent in the same window period, Then no item comes back.
5. Given the plan item exists, When the reset time of its window passes, Then the item leaves Needs you.
6. Given Needs you has a plan item at the top and one agent item, When the person presses the jump shortcut, Then the terminal of that agent opens, and the plan item stays.
7. Given Needs you holds only a plan item, When the person presses the jump shortcut, Then the current view stays and the app says that no agent needs the person (0008/FR-008).
8. Given a plan item, When the person activates it, Then the Safety view shows with focus on that plan's readings.

### US4: See the usage of one agent (Priority: P2)

The person opens an agent and reads the tokens of its current session, its context share, and its use per day.

**Why this priority:** US1 already names the agent. This story adds the detail that helps the person decide whether to stop or restart it.

**Independent test:** a `claude` agent runs 3 turns. Its Details tab shows the counted tokens and cache reads of the session, the context share with its time, and one row for today.

**Scenarios:**

1. Given a running `claude` agent, When it finishes a turn, Then its Details tab shows the new counted tokens of its session within 5 seconds.
2. Given an agent that ran on 4 of the last 30 days, When the person reads its Details tab, Then it lists those 4 days with their counted tokens and cache reads, newest first.
3. Given the conversation record of a running session holds a line of a form that the office does not know, When the next turn ends, Then the Details tab shows the last good numbers with their time and "no reading: the usage data has a form the office does not know", and the session's status follows 0024 as before.

## Requirements

### ADDED

- **FR-001** (US1, US2, US4): WHILE a `claude` session runs with the office settings file (0024/FR-001), THE SYSTEM SHALL take its usage readings only from that session's own CLI: from its reports, and, read only, from the conversation records that those reports name, and SHALL read such a record only when it is a regular file inside the configuration folder of the CLI that the session uses, reached through no link that leaves that folder, and at most 16 MiB of it per read; THE SYSTEM SHALL NOT create, change, or delete any CLI file to get them; WHILE a session has no such source (a CLI other than `claude`, a `claude` session without the office settings file, or the hook status off), THE SYSTEM SHALL show "no reading" with the reason wherever this change shows a number for it, and never an estimate.
- **FR-002** (US2): WHERE the office settings file gives the CLI a status line to take readings from, THE SYSTEM SHALL make the CLI show exactly the status line that it would show without the office settings file, the person's own one or none, and SHALL read the person's status line value from the CLI's settings files, read only, for that; IF managed settings set the status line, THEN THE SYSTEM SHALL add no status line and show "no reading" for the context share and the plan readings of that session with that reason.
- **FR-003** (US4): IF a usage reading of a session cannot be read, is missing, or has a form that the office does not know, THEN THE SYSTEM SHALL keep the last good numbers with their time, show "no reading" with a reason that quotes no content of the CLI's files, and SHALL NOT stop the CLI, delay it by more than 2 seconds, or change its work, its status, or its other readings.
- **FR-004** (US4): THE SYSTEM SHALL show in the Details tab of an agent, as text, the counted tokens and the cache reads of its current session, counting each model call once by the CLI's own id for it, its context share with the time of the reading, and its counted tokens and cache reads for each of the last 30 local days that has any, newest first; and WHEN a running session gives a new reading, THE SYSTEM SHALL show the new numbers within 5 seconds.
- **FR-005** (US1): THE SYSTEM SHALL keep the usage history for 30 days across restarts of the background server and of the machine, SHALL delete each hour of it that is older than 30 days within 1 hour after it ages out, and WHEN an agent is deleted, SHALL keep that agent's history under its last name with the mark "deleted" until it ages out; and THE SYSTEM SHALL show in the Safety view a usage list for a period that the person picks (last 5 hours as the current clock hour and the 5 before it, today, last 7 days, or last 30 days; last 5 hours at first), with the office total as the first row and the number of agents without a reading that it does not count, then one row per agent that ran in that period, each with the agent's name, its plan, its counted tokens, its cache reads, and its share of the office total in percent, or "no reading" with the reason, ordered by counted tokens, most first, and equal counts by name.
- **FR-006** (US2, US3): THE SYSTEM SHALL show in the Safety view, for each plan, the latest plan reading of each plan window, with its used share, its reset time in local time with the date, the time of the reading, and the agent that gave it, keeping within one window period the reading with the highest used share, telling plans apart by the CLI and the configuration folder of each session, and never mixing two plans; WHEN the reset time of a reading passes with no reading of a newer window period, THE SYSTEM SHALL show "reset since the last reading" in place of its used share; and WHEN the reading of a plan window reaches the near level or 100 percent, THE SYSTEM SHALL keep one plan item for that plan in Needs you that shows the plan, the plan window with the higher level (the seven-day window when both are equal), its used share, "near the limit" or "limit reached", the reset time, and the wait time, and that opens the Safety view at that plan when the person activates it.
- **FR-007** (US3): THE SYSTEM SHALL remove a plan item WHEN later readings of every plan window of that plan are below the near level, WHEN the reset time of every plan window at or above the near level has passed, or WHEN the person dismisses it; a dismissed plan item SHALL come back only at a higher level or in a new window period; and THE SYSTEM SHALL let the person set the near level in the office settings as a whole number from 50 to 99, 80 by default, SHALL refuse any other value with that rule and keep the previous value, and SHALL apply a changed value to the next plan reading.

### MODIFIED

- **0024/FR-002** (US3; 0054 US1): THE SYSTEM SHALL keep the office settings file in the office's own storage, outside every CLI's configuration files and folders, readable only by the OS user who owns the office, SHALL put into it only the status hooks of 0024 and the source of usage readings of 0054, and SHALL NOT create, change, or delete any file in a CLI's configuration files or folders. (modified by 0054)
- **0024/FR-003** (US3; 0054 US2): THE SYSTEM SHALL leave every hook and setting that the CLI would use without the office settings file in effect, and every hook of the person SHALL run as without it; the status line that the CLI shows SHALL be the one that it would show without the office settings file (0054/FR-002). (modified by 0054)
- **0024/FR-009** (US4; 0054 US1): THE SYSTEM SHALL keep from each report only its event kind, the session it names, whether it comes from one of the CLI's helper sub-agents (0024/FR-023), and, for a usage reading (0054), its token counts by token kind, its context share, and the used share and reset time of each plan window; SHALL keep from a conversation record (0054/FR-001) only the token counts by token kind of each model call with their times, and, only while the session runs and never shown or logged, the path of the record, the CLI's id of each counted call, and how far it has read; SHALL keep from the person's status line value (0054/FR-002) only what the CLI needs to show it, only while the session runs; SHALL discard every other content of a report, a record, or a settings file without storing, logging, showing, or sending it; SHALL refuse a report larger than 64 KiB; and SHALL drop reports of one session beyond 50 per second. (modified by 0054)
- **0008/FR-003** (US1; 0054 US3): THE SYSTEM SHALL order the items in groups by their latest event, plan items (0054) first, then `failed`, then `waiting for input`, bell, automatic hold (the resume hold of 0013 included), report, permission ask (`permission_asked`, 0024), and kept leftover (`leftover_kept`, 0017), then `exited`, and inside each group by wait time, longest first, and items with the same wait time by agent name, or plan items by plan name. (modified by 0015, 0054)

### PRESERVED

- **PB-1:** The office sends no usage data, no token count, and no plan reading to any service outside the machine (0001/FR-005, 0008/PB-5).
- **PB-2:** The office creates, changes, or deletes no file in a CLI's configuration files or folders, `~/.claude` included (0001/FR-021, 0024/PB-3).
- **PB-3:** The hooks only report and add no text to what the CLI shows or reads (0024/FR-005).
- **PB-4:** The status of every session, the status source, the gates, and the sleep rules work as in 0024. A usage reading changes no status, opens or ends no turn, and adds no action record entry.
- **PB-5:** Needs you keeps one item per agent, its agent groups in their order, the jump shortcut to the top agent, dismiss, and no notification of its own (0008, 0008/PB-1). Notifications of agents keep their rules (0003/FR-006).
- **PB-6:** Sessions of `codex`, `gemini`, `opencode`, and custom commands start as before: no office settings file and no added option (0024/FR-021).

## User experience

**Flow:**

1. The person runs `claude` agents as before. Nothing changes in their terminals, their status lines included.
2. In the Safety view, under the hold and the limits, the person sees the section "Usage": first the plans, then the usage list.
3. Each plan shows its name (the CLI and its configuration folder), then one line per plan window, for example "five-hour window: 62% used, resets Sat 13 Dec 14:30 (reading 13:05 from agent A)".
4. The usage list shows the period choice (last 5 hours, today, last 7 days, last 30 days), the office total, and one row per agent.
5. When a plan reaches the near level, Needs you shows the plan item at the top. The person activates it to open the Safety view at that plan, or dismisses it.
6. In an agent's Details tab, the section "Usage" shows the session's tokens, the context share, and the days.
7. In the office settings, the person sets the near level.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Readings present | Numbers with the time of the reading. | FR-004, FR-005, FR-006 |
| Empty | "No usage in this period." in the usage list; "No plan readings yet." under the plans; "No usage yet." in the Details tab. | FR-004, FR-005, FR-006 |
| Loading | The numbers of the last view until the new ones arrive, with the time of each reading. | FR-004 |
| No reading | "no reading" with the reason: this CLI gives no usage data to the office; the session runs without the office settings file (with the reason of 0024/FR-019); the hook status is off; no reading yet; the usage data has a form the office does not know; the CLI gives no plan readings for this sign-in; the status line is set by managed settings. | FR-001, FR-002, FR-003 |
| Reset since reading | "reset since the last reading" in place of the used share. | FR-006 |
| Near or reached | Plan item at the top of Needs you. | FR-006, FR-007 |
| Invalid setting | The near level is refused with its range; the old value stays. | FR-007 |
| Error, unauthorized | The server cannot be reached or the token is refused: the states of 0001. | 0001/FR-026, 0001/FR-027 |

**Design:** no fixed design exists. The change adds a section to the Safety view, a section to the Details tab, one setting, and one kind of Needs you item.

**Accessibility:** the period choice, the plan item, its dismiss, and the setting are reachable and operable by keyboard (0001/FR-028). The usage list is a table with column headers that a screen reader reads. Every number has its unit as text ("tokens", "%"), and "no reading", "near the limit", and "limit reached" are text, never color alone. A new plan item is announced as the count of Needs you is today, without moving focus (0008).

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Usage reading | What one session's CLI said about its use at one moment. | session, token counts by token kind, context share, plan readings, time | Transient. Only the numbers of 0024/FR-009 as modified are kept, in the entities below. |
| Session usage | The totals of the current session of an agent. | agent, session, counted tokens, cache reads, context share and its time, reason when there is no reading | One per running session. Ends with the session; its tokens stay in the usage history. |
| Usage history hour | The use of one agent in one clock hour. | agent (or its last name and "deleted"), hour, plan, counted tokens, cache reads | One per agent, plan, and hour with any use. Kept 30 days (FR-005). |
| Plan | The subscription behind one CLI sign-in. | CLI, configuration folder, name | Made at the first reading of a session that uses it. Has plan readings. |
| Plan reading | The latest state of one plan window. | plan, plan window, used share, reset time, time of reading, agent that gave it | At most one per plan and plan window (FR-006). |
| Plan item | One plan near or at its limit, in Needs you. | plan, plan window shown, level (near, reached), used share, reset time, time it reached its level, dismissed level and window period | At most one per plan. |
| Near level | When a plan counts as near its limit. | whole number 50 to 99 | One per office; default 80. Part of the office settings. |

## Success criteria

- **SC-001:** In 20 turns of 3 real signed-in `claude` agents, the counted tokens and cache reads that the office shows for each session equal the sums over the distinct model calls in that session's conversation records in 20 of 20 checks, and each new number shows within 5 seconds after the turn ends.
- **SC-002:** On a subscription plan, in 5 checks made within 1 minute of the CLI's own usage display, the used share of each plan window in the Safety view is within 1 percentage point of that display, and the reset time is the same to the minute.
- **SC-003:** With the near level at 50 percent, the first reading at or above 50 percent adds exactly 1 plan item; 10 more readings from 50 to 99 percent in the same window period add 0 items; after a dismiss, 0 items come back until a reading of 100 percent or a new window period.
- **SC-004:** For agents on `codex`, `gemini`, and `opencode`, for `claude` agents with the hook status off, and for `claude` agents whose command passes its own settings option, 100% of the places where this change shows a number say "no reading" with a reason, and 0 show a number.
- **SC-005:** With a person's status line that prints a marker text, 10 of 10 `claude` sessions show the same marker text with and without the office settings file; with no status line set, 0 sessions show one; the person's settings files have the same contents before and after the sessions.
- **SC-006:** A test prompt with a unique marker text, and a tool call that prints a stored secret value (0026), run through 10 turns. Neither is in any row of the office's stored data, any line of its log, or any "no reading" reason, and the office opens 0 connections to an address outside the machine during the test.
- **SC-007:** After a restart of the background server and of the machine, 100% of the per-day rows of the Details tabs and of the period totals of the usage list show the same numbers as before; a day that is older than 30 days is gone from them within 1 hour after it ages out.
- **SC-008:** With the conversation record moved away, replaced by a link to a file outside the configuration folder, or holding lines of a form that the office does not know, 10 of 10 turns finish, no turn is delayed by more than 2 seconds, the status follows 0024 in 10 of 10 turns, the office reads 0 bytes outside the configuration folder, and the agent shows "no reading" with the reason.
- **SC-009:** From any middle view, with the keyboard alone, a person finds the agent with the most counted tokens in the last 5 hours in under 30 seconds in 3 of 3 tries.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A session that has had no model answer yet. | Empty | "no reading: no reading yet" for the context share and the plan; 0 tokens for the session. |
| An account that gives no plan readings, or gives only one plan window. | Empty | The plan shows only the windows that it has; a plan with none says "no reading: the CLI gives no plan readings for this sign-in" (FR-006). |
| A used share above 100 or below 0, or a token count below 0. | Invalid | The reading counts as a form the office does not know (FR-003). |
| A reading whose reset time has passed. | Boundary | "reset since the last reading" (FR-006); it raises no plan item. |
| A conversation record that grows while the office reads it, or holds a cut last line. | Boundary | The office counts only whole lines and counts each model call once, also after a restart of the background server. |
| A model call that the CLI writes more than once in the record. | Boundary | Counted once, by the CLI's own id for the call (FR-004). |
| The CLI starts a new conversation record in the same session, for example after it clears the conversation. | Boundary | The session's totals add the new record; nothing counts twice. |
| The near level is changed while a plan item exists. | Boundary | The next reading follows the new level: an item below it leaves, one at or above it stays (FR-007). |
| Two sessions of one plan give readings at the same moment, or an idle session repeats an older reading. | Concurrent | Within one window period the higher used share stays; a reading of a newer window period replaces it (FR-006). |
| Two agents use two configuration folders that belong to one account. | Concurrent | They show as two plans; the office does not know they are one account (A3). |
| The background server stops while sessions run. | Failure | Sessions end as in 0001/FR-004; the usage history keeps every hour up to the last reading. |
| The CLI's helper sub-agents use tokens. | Boundary | Counted for the agent when the CLI's data names them for the session; otherwise not counted, and A4 says so. |
| Another OS user or another machine sends a forged usage reading. | Unauthorized | Refused as any report without the session secret (0024/FR-007, 0024/FR-008). |
| A process of the same OS user, or the agent's own tools, forge a usage reading or name another file with the session's secret. | Unauthorized | It can change the numbers of that one session, and raise or clear the plan item of that session's plan for every agent of the plan. It cannot make the office read a file outside the configuration folder, a device, or more than 16 MiB per read (FR-001), and it changes no status (0024 A3). |
| An agent is deleted while its session runs. | Boundary | Its history stays under its last name with "deleted" (FR-005). |

## Assumptions

- **A1:** `claude` names its conversation record in every hook input, and the record holds the token counts and an id of each model call; the status line data holds the context share and the plan readings (Context table). The plan checks each fact on the installed version. Where one is wrong, that number shows "no reading", and the rest of the change still works.
- **A2:** The office reads a conversation record only while its session runs. Reads are not changes of the CLI's configuration (0001/FR-021 forbids writes only).
- **A3:** One configuration folder is one plan. Two folders signed in to one account show as two plans, and their readings may then differ in time. The office cannot tell, because it reads no account data.
- **A4:** The tokens of the CLI's helper sub-agents count when the CLI's data for the session holds them. The plan states what the installed version gives.
- **A5:** The 5-hour list period, the 30-day history, the hour as the unit of the history, the near level of 80 percent, the 5-minute tolerance of a window period, the 16 MiB read, and the 5-second update are defaults that the owner may change in a later change.
- **A6:** Readings come only while a session runs. A plan with no running session keeps its last reading with its time, and its reset time still clears it (FR-006).
- **A7:** Counted tokens leave out cache reads, because plans weigh cache reads less; the list shows cache reads apart so the person sees both.
- **A8:** Within one window period, a plan's used share only grows, so the highest reading is the latest true one.

## Out of scope

- Usage readings for `codex`, `gemini`, `opencode`, Pi, and custom commands. Each needs its own source, and the office shows "no reading" for them (FR-001).
- Cost in money, prices, and spend limits of an API account. The office shows tokens and plan shares only.
- Stopping, slowing, or capping an agent because of its usage. That is 0056.
- Compacting a session because of its context share. That is 0060.
- A notification or an OS notification for a plan item.
- Reading any account data, the CLI's own usage command, or any file of the CLI other than the conversation records that a session's reports name and the status line value of its settings.
- A chart of the usage history; the history shows as text rows.
- Several machines (0006).
- Split: proposed "usage readings and history" first and "plan readings and the plan item" second; kept as one, with 7 ADDED and 4 MODIFIED entries, 11 in all, one over the limit of 10, because both parts share one source, one view, and one settings file change, and 0056 and 0060 wait for the whole (decided on the owner's behalf; the owner may overturn it).

## Clarifications

### Session 2026-12-13

- Q: May the office read the CLI's conversation record of a session to count its tokens? Answer: yes, read only, only the records that the session's own reports name, only inside the session's CLI configuration folder, and only while the session runs; no CLI file is ever written (FR-001, A2, PB-2). (decided on the owner's behalf; the owner may overturn it)
- Q: The office settings file needs a status line to get the plan readings, and a status line there would hide the person's own one. Which wins? Answer: the CLI shows the person's own status line unchanged; the office reads the person's status line value, read only, for that, and takes no reading where managed settings set it (FR-002, MODIFIED 0024/FR-003, SC-005). (decided on the owner's behalf; the owner may overturn it)
- Q: Where do the usage list and the plan readings show? Answer: in a "Usage" section of the Safety view and of an agent's Details tab; no new middle view (Context, User experience). (decided on the owner's behalf; the owner may overturn it)
- Q: Which tokens count? Answer: input, output, and cache write as counted tokens; cache reads show apart (Terms, A7). (decided on the owner's behalf; the owner may overturn it)
- Q: How does the office tell two subscriptions apart? Answer: by the CLI and the configuration folder that each session uses (Terms, FR-006, A3). (decided on the owner's behalf; the owner may overturn it)
- Q: When does a plan item show, and where in Needs you? Answer: at the near level, 80 percent by default and set from 50 to 99, and again at 100 percent; plan items are the first group; the jump shortcut skips them; they send no notification (FR-006, FR-007, MODIFIED 0008/FR-003, Context). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens to the history of a deleted agent, such as an ended temp? Answer: it stays under the agent's last name with "deleted" until it is 30 days old, so the office total stays true (FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: Should the change be split in two? Answer: no; it stays one change of 11 entries (Out of scope). (decided on the owner's behalf; the owner may overturn it)

## Deviations
