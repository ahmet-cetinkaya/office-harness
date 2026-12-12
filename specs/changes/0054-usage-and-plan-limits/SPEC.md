---
status: draft
shape: full
capability: usage-limits
supersedes: 0024/FR-002, 0024/FR-003, 0024/FR-009
---

# 0054: Usage per agent

## Intent

All agents of the office share one or two CLI subscriptions. When a plan limit is reached, every agent on that plan stops, and today nothing in the office shows which agent used the plan. The person learns of a limit only when the agents stop, and cannot tell which agent to slow down. This change lets the office read, for each `claude` session that already reports its status to the office (0024), the tokens that the session uses and how full its context is. The office shows the tokens per agent and for the whole office, and keeps 30 days of them. Nothing leaves the machine, the office writes no CLI file, and for every other CLI the office says "no reading" instead of a guess. The plan readings (used share and reset time of each plan window) follow in 0065, which builds on the source of this change.

## Context

- This change starts the capability `usage-limits`. It builds on 0024 ([living spec](../../agent-status/SPEC.md)): the office settings file of each `claude` session, the reports, the session secret, and the rule that a new event kind changes nothing that the office does not know (0024/FR-022). It modifies 0024/FR-002 and 0024/FR-003 so that the office settings file may also hold the source of usage readings, a status line that shows the person's own one, and 0024/FR-009 so that the office keeps the numbers of a usage reading (MODIFIED below).
- At merge, two texts of the 0024 living spec change with these entries: the Term "Office settings file" ("holds only the status hooks of this change") becomes "holds the status hooks of 0024 and the source of usage readings of 0054", and the entity "Report" ("Nothing else of it is kept") becomes "Only the numbers of 0024/FR-009 are kept".
- Owner decision B (2026-11-23, in 0024) allows an office-owned settings file that is passed to `claude` for one session. This change uses the same file and adds no file in any CLI folder.
- The office reads two kinds of CLI file, read only, and keeps only numbers from them (MODIFIED 0024/FR-009): the conversation record of a running session, which the session's own reports name, and the status line value of the person's settings, so that the person's own status line still shows (FR-002). It never reads a sign-in or account file of the CLI (FR-001). 0024/PB-3 ("reads none of the CLI's files to find the status") keeps its text: no status comes from these reads.
- 0008/PB-2 says that the office does not read CLI prompts. A conversation record holds the prompts, the answers, and the tool output of the session. FR-001 makes that rule explicit for this change: the office parses a record only for the token counts and times of model calls, and keeps, logs, and shows no prompt, answer, or tool text of it. With that rule, 0008/PB-2 keeps its text and its purpose.
- The usage list shows in the Safety view, which already shows the hold and the limits of 0007 (0031 Terms). The numbers of one agent show in its Details tab. No middle view and no Needs you item kind are added, so 0031/FR-001 and 0008 keep their text.
- 0056 (loop and spend breaker) and 0060 (context compaction rule) use the counted tokens and the context share of this change. 0065 (plan limits) uses its status line source and the plan of each session.
- The table names the data that `claude` gives, from its documentation as read on 2026-12-13. It is input to the plan, not a requirement; the plan checks each row against the installed version before it relies on it.

| Data | Where `claude` gives it | Notes | Source |
|---|---|---|---|
| Token counts of each model call: input, output, cache write, cache read | The conversation record of the session. Every hook input names its path and the session id. | No hook input carries token counts. The record format is internal and not documented, so it can change in any version. A model call can show in more than one entry with one id; the last entry for that id holds its final numbers. | [hooks](https://code.claude.com/docs/en/hooks) |
| Context share | The data that the CLI gives its status line command. | Whether the share is of the full context window or of the amount at which the CLI compacts by itself is not checked; the plan states it for the installed version. | [status line](https://code.claude.com/docs/en/statusline) |
| Which status line shows | A settings file passed on the command line overrides the person's user and project settings for a single value such as the status line; managed settings override it. Managed settings can come from a file, a server, or a device policy. | So the office status line must show the person's own one (FR-002), and a status line set by managed settings leaves no context share. The office cannot always read managed settings, so it cannot always name that reason. | [settings](https://code.claude.com/docs/en/settings) |

## Terms

| Term | Meaning |
|---|---|
| Agent, session, CLI, background server, desktop app, action record | As defined in 0001. A session is one run of the agent's CLI; its totals cover every conversation record that its reports name. |
| Safety view, Details tab, middle view | As defined in 0031. |
| Report, event kind, office settings file, exact session, hook status, session secret | As defined in 0024. |
| Usage reading | The numbers that the CLI of one session gives about that session: the token counts of its model calls and its context share. |
| Conversation record | The file in which the CLI of a session keeps its conversation. The office reads only the record in the CLI's conversation-record location whose name is the id of the session that sends the report (FR-001). |
| Token kinds | Input, output, cache write, and cache read, as the CLI counts them. |
| Counted tokens | Input plus output plus cache write tokens. Cache reads show apart, because they are many and a plan weighs them less. |
| Context share | How full the context of a session is, in percent, as the CLI gives it. |
| Plan | The subscription behind the sign-in of one CLI. The office tells plans apart by the CLI and by the configuration folder of the CLI that a session uses, the default folder or the one that the agent's environment sets. Its name is the CLI and that folder. |
| Usage history | Per agent, plan, and clock hour: the counted tokens and the cache reads, each model call in the hour of its own time. |
| No reading | The text that shows in place of a number when the office has no reading, always with its reason. |

## User stories

### US1: See which agent uses the plan (Priority: P1)

The person opens the Safety view and sees, for the last hours, which agents used how many tokens, most first, and the office total.

**Why this priority:** a reached limit stops every agent on the plan, and the person can act only on the agent that uses the plan. This is the smallest slice with value on its own.

**Independent test:** 3 `claude` agents run 5 turns each. The usage list in the Safety view shows the office total and 3 rows, ordered by counted tokens, and each row equals the sum over the distinct model calls of that session's conversation records that are timed at or after the session start.

**Scenarios:**

1. Given 3 `claude` agents that ran turns in the last 6 clock hours, When the person opens the Safety view, Then the usage list shows the office total first, then one row per agent with its name, plan, counted tokens, cache reads, and share of the total, most counted tokens first.
2. Given the usage list, When the person picks the period "last 30 days", Then each row shows the totals of that period, deleted agents included with the mark "deleted".
3. Given a `codex` agent that ran in the period, When the person reads the usage list, Then its row has no number and says "no reading: the office reads no usage data from this CLI yet", and the total row says how many agents it does not count.
4. Given a `claude` agent whose command passes its own settings option (0024/FR-004), When it runs turns, Then its row says "no reading" with the reason of 0024/FR-019.
5. Given an agent that is continued with its earlier conversation (0001/FR-025), When its new session runs 2 turns, Then only the calls of those 2 turns add to the current hour, and the earlier calls stay in the hours of their own times.

### US2: See the usage of one agent (Priority: P2)

The person opens an agent and reads the tokens of its current session, its context share, and its use per day.

**Why this priority:** US1 already names the agent. This story adds the detail that helps the person decide whether to stop or restart it.

**Independent test:** a `claude` agent runs 3 turns. Its Details tab shows the counted tokens and cache reads of the session, the context share with its time, and one row for today.

**Scenarios:**

1. Given a running `claude` agent, When it finishes a turn, Then its Details tab shows the new counted tokens of its session within 5 seconds.
2. Given an agent that ran on 4 of the last 30 days, When the person reads its Details tab, Then it lists those 4 days with their counted tokens and cache reads, newest first.
3. Given the conversation record of a running session holds a line of a form that the office does not know, When the next turn ends, Then the Details tab shows the last good numbers with their time and "no reading: the usage data has a form the office does not know", and the session's status follows 0024 as before.
4. Given a person whose own status line is set by managed settings, When a `claude` agent runs, Then its context share says "no reading" with a reason, and its tokens still count.

## Requirements

### ADDED

- **FR-001** (US1, US2): WHILE a `claude` session runs with the office settings file (0024/FR-001), THE SYSTEM SHALL take its usage readings only from that session's own CLI: from its reports, and, read only, from the one conversation record in the CLI's conversation-record location inside the configuration folder that the session uses whose name is the session id that the report carries, as a regular file reached through no link that leaves that location, and at most 16 MiB of it per read; THE SYSTEM SHALL NOT read any other file that a report names, any sign-in, credential, or account file of the CLI, or any file outside that location; THE SYSTEM SHALL parse a record only for the token counts, ids, and times of model calls, and SHALL NOT keep, log, or show any prompt, answer, or tool text of it; THE SYSTEM SHALL NOT create, change, or delete any CLI file to get the readings; and WHILE a session has no such source (a CLI other than `claude`, a `claude` session without the office settings file, or the hook status off), THE SYSTEM SHALL show "no reading" with the reason wherever this change shows a number for it, and never an estimate.
- **FR-002** (US2): WHERE the office settings file gives the CLI a status line to take readings from, THE SYSTEM SHALL make the CLI show the status line that it would show at the start of the session without the office settings file, the person's own one or none, and SHALL read the person's status line value from the CLI's user and project settings files, read only, for that; IF the office finds managed settings that set the status line, THEN THE SYSTEM SHALL add no status line and show "no reading: the status line is set by managed settings" for the context share of that session; and IF a session that has had a model answer sends no context share, THEN THE SYSTEM SHALL show "no reading: the CLI sends no status line data to the office, for example because managed settings set the status line".
- **FR-003** (US2): IF a usage reading of a session cannot be read, is missing, or has a form that the office does not know, THEN THE SYSTEM SHALL keep the last good numbers with their time, show "no reading" with a reason that quotes no content of the CLI's files, and SHALL NOT stop the CLI, delay it by more than 2 seconds, or change its work, its status, or its other readings.
- **FR-004** (US1, US2): THE SYSTEM SHALL count for a session only the model calls that its conversation record times at or after the start of that session, each once by the CLI's own id for it with the numbers of the last entry for that id, and SHALL put each counted call into the usage history hour of its own time; THE SYSTEM SHALL show in the Details tab of an agent, as text, the counted tokens and the cache reads of its current session, its context share with the time of the reading, and its counted tokens and cache reads for each of the last 30 local days that has any, newest first; and WHEN a running session gives a new reading, THE SYSTEM SHALL show the new numbers within 5 seconds.
- **FR-005** (US1): THE SYSTEM SHALL keep the usage history for 30 days across restarts of the background server and of the machine, SHALL delete each hour of it that is older than 30 days within 1 hour after it ages out, and WHEN an agent is deleted, SHALL keep that agent's history under its last name with the mark "deleted" until it ages out; and THE SYSTEM SHALL show in the Safety view a usage list for a period that the person picks (last 6 clock hours as the current clock hour and the 5 before it, which always covers the last 5 hours; today; last 7 days; or last 30 days; last 6 clock hours at first), with the office total as the first row and the number of agents without a reading that it does not count, then one row per agent that ran in that period, each with the agent's name, its plan, its counted tokens, its cache reads, and its share of the office total in percent, or "no reading" with the reason, ordered by counted tokens, most first, and equal counts by name.

### MODIFIED

- **0024/FR-002** (US3; 0054 US1): THE SYSTEM SHALL keep the office settings file in the office's own storage, outside every CLI's configuration files and folders, readable only by the OS user who owns the office, SHALL put into it only the status hooks of 0024 and the source of usage readings of 0054, and SHALL NOT create, change, or delete any file in a CLI's configuration files or folders. (modified by 0054)
- **0024/FR-003** (US3; 0054 US2): THE SYSTEM SHALL leave every hook and setting that the CLI would use without the office settings file in effect, and every hook of the person SHALL run as without it; the status line that the CLI shows SHALL be the one that it would show at the start of the session without the office settings file (0054/FR-002). (modified by 0054)
- **0024/FR-009** (US4; 0054 US1): THE SYSTEM SHALL keep from each report only its event kind, the session it names, whether it comes from one of the CLI's helper sub-agents (0024/FR-023), and, for a usage reading (0054), its token counts by token kind and its context share; SHALL keep from a conversation record (0054/FR-001) only the token counts by token kind of each model call with their times, and, only while the session runs and never shown or logged, the path of the record, the CLI's id of each counted call, and how far it has read; SHALL keep from the person's status line value (0054/FR-002) only what the CLI needs to show it, only while the session runs; SHALL discard every other content of a report, a record, or a settings file without storing, logging, showing, or sending it; SHALL refuse a report larger than 64 KiB; and SHALL drop reports of one session beyond 50 per second. (modified by 0054)

### PRESERVED

- **PB-1:** The office sends no usage data and no token count to any service outside the machine (0001/FR-005, 0008/PB-5).
- **PB-2:** The office creates, changes, or deletes no file in a CLI's configuration files or folders, `~/.claude` included (0001/FR-021, 0024/PB-3), and reads no sign-in or account file of a CLI.
- **PB-3:** The hooks only report and add no text to what the CLI shows or reads (0024/FR-005).
- **PB-4:** The status of every session, the status source, the gates, and the sleep rules work as in 0024. A usage reading changes no status, opens or ends no turn, and adds no action record entry.
- **PB-5:** Needs you, its items, its groups, the jump shortcut, and the notifications of agents keep their rules (0008, 0003/FR-006). This change adds no item kind and no notification.
- **PB-6:** Sessions of `codex`, `gemini`, `opencode`, and custom commands start as before: no office settings file and no added option (0024/FR-021).
- **PB-7:** The office keeps, logs, and shows no prompt, answer, or tool text of a session (0008/PB-2, 0054/FR-001).

## User experience

**Flow:**

1. The person runs `claude` agents as before. Nothing changes in their terminals, their status lines included.
2. In the Safety view, under the hold and the limits, the person sees the section "Usage" with the usage list.
3. The usage list shows the period choice (last 6 clock hours, today, last 7 days, last 30 days), the office total, and one row per agent.
4. In an agent's Details tab, the section "Usage" shows the session's tokens, the context share, and the days.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Readings present | Numbers with the time of the reading. | FR-004, FR-005 |
| Empty | "No usage in this period." in the usage list; "No usage yet." in the Details tab. | FR-004, FR-005 |
| Loading | The numbers of the last view until the new ones arrive, with the time of each reading. | FR-004 |
| No reading | "no reading" with the reason: the office reads no usage data from this CLI yet; the session runs without the office settings file (with the reason of 0024/FR-019); the hook status is off; no reading yet; the usage data has a form the office does not know; the status line is set by managed settings; the CLI sends no status line data to the office. | FR-001, FR-002, FR-003 |
| Error, unauthorized | The server cannot be reached or the token is refused: the states of 0001. | 0001/FR-026, 0001/FR-027 |

**Design:** no fixed design exists. The change adds a section to the Safety view and a section to the Details tab.

**Accessibility:** the period choice is reachable and operable by keyboard (0001/FR-028). The usage list is a table with column headers that a screen reader reads. Every number has its unit as text ("tokens", "%"), and "no reading" is text, never color alone.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Usage reading | What one session's CLI said about its use at one moment. | session, token counts by token kind, context share, time | Transient. Only the numbers of 0024/FR-009 as modified are kept, in the entities below. |
| Session usage | The totals of the current session of an agent. | agent, session, session start, counted tokens, cache reads, context share and its time, reason when there is no reading | One per running session. Ends with the session; its tokens stay in the usage history. |
| Usage history hour | The use of one agent in one clock hour. | agent (or its last name and "deleted"), hour, plan, counted tokens, cache reads | One per agent, plan, and hour with any use. Kept 30 days (FR-005). |
| Plan | The subscription behind one CLI sign-in. | CLI, configuration folder, name | Made at the first reading of a session that uses it. |

## Success criteria

- **SC-001:** In 20 turns of 3 real signed-in `claude` agents, the counted tokens and cache reads that the office shows for each session equal the sums over the distinct model calls, timed at or after the session start, in that session's conversation records in 20 of 20 checks, and each new number shows within 5 seconds after the turn ends.
- **SC-002:** For agents on `codex`, `gemini`, and `opencode`, for `claude` agents with the hook status off, and for `claude` agents whose command passes its own settings option, 100% of the places where this change shows a number say "no reading" with a reason, and 0 show a number.
- **SC-003:** With a person's status line that prints a marker text, 10 of 10 `claude` sessions show the same marker text with and without the office settings file; with no status line set, 0 sessions show one; the person's settings files have the same contents before and after the sessions.
- **SC-004:** A test prompt with a unique marker text, and a tool call that prints a stored secret value (0026), run through 10 turns. Neither is in any row of the office's stored data, any line of its log, or any "no reading" reason, and the office opens 0 connections to an address outside the machine during the test.
- **SC-005:** After a restart of the background server and of the machine, 100% of the per-day rows of the Details tabs and of the period totals of the usage list show the same numbers as before; a day that is older than 30 days is gone from them within 1 hour after it ages out.
- **SC-006:** With the conversation record moved away, replaced by a link to a file outside the conversation-record location, or holding lines of a form that the office does not know, and with forged reports that name the CLI's sign-in file, its account file, and a file whose name is another session's id, 10 of 10 turns finish, no turn is delayed by more than 2 seconds, the status follows 0024 in 10 of 10 turns, the office opens 0 of the named files and reads 0 bytes outside the conversation-record location, and the agent shows "no reading" with the reason.
- **SC-007:** An agent runs 10 turns, stops, and is continued with its earlier conversation for 3 more turns. The office total over the last 30 days equals the sum over the 13 turns' distinct model calls, 0 calls count twice, and each call sits in the hour of its own time.
- **SC-008:** From any middle view, with the keyboard alone, a person finds the agent with the most counted tokens in the last 6 clock hours in under 30 seconds in 3 of 3 tries.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A session that has had no model answer yet. | Empty | "no reading: no reading yet" for the context share; 0 tokens for the session. |
| A token count below 0, or a context share above 100 or below 0. | Invalid | The reading counts as a form the office does not know (FR-003). |
| A conversation record that grows while the office reads it, or holds a cut last line. | Boundary | The office counts only whole lines and counts each model call once (FR-004). |
| A model call that the CLI writes more than once in the record. | Boundary | Counted once, by the CLI's own id for the call, with the numbers of its last entry (FR-004). |
| A session that continues, resumes, or wakes with a record that already holds earlier calls (0001/FR-025, 0013, 0018). | Boundary | Only calls timed at or after the start of the new session count for it; earlier calls stay in the hours of their own times and count once (FR-004). |
| The background server restarts while sessions run. | Boundary | Sessions end as in 0001/FR-004; a new session counts only calls timed at or after its own start, so nothing counts twice. |
| The CLI starts a new conversation record in the same session, for example after it clears the conversation. | Boundary | The session's totals add the new record when a report names it; nothing counts twice. |
| The person changes their status line while a session runs. | Boundary | The CLI shows the status line of the session start until the session ends; the next session shows the new one (FR-002). |
| Managed settings that the office cannot read, for example from a server or a device policy, set the status line. | Boundary | The office cannot name that reason; the context share says "no reading: the CLI sends no status line data to the office" after the first model answer (FR-002). Tokens still count. |
| Two agents use two configuration folders that belong to one account. | Concurrent | They show as two plans; the office does not know they are one account (A3). |
| The background server stops while sessions run. | Failure | Sessions end as in 0001/FR-004; the usage history keeps every hour up to the last reading. |
| The CLI's helper sub-agents use tokens. | Boundary | Counted for the agent when the CLI's data names them for the session; otherwise not counted, and A4 says so. |
| Another OS user or another machine sends a forged usage reading. | Unauthorized | Refused as any report without the session secret (0024/FR-007, 0024/FR-008). |
| A process of the same OS user, or the agent's own tools, forge a usage reading or name another file with the session's secret. | Unauthorized | It can change the numbers of that one session. It cannot make the office read a sign-in or account file, a file of another session, a file outside the conversation-record location, a device, or more than 16 MiB per read (FR-001), and it changes no status (0024 A3). |
| An agent is deleted while its session runs. | Boundary | Its history stays under its last name with "deleted" (FR-005). |

## Assumptions

- **A1:** `claude` names its conversation record and the session id in every hook input, the record sits in one conversation-record location of the configuration folder and is named by the session id, and the record holds the token counts, an id, and a time of each model call; the status line data holds the context share (Context table). The plan checks each fact on the installed version. Where one is wrong, that number shows "no reading", and the rest of the change still works.
- **A2:** The office reads a conversation record only while its session runs. Reads are not changes of the CLI's configuration (0001/FR-021 forbids writes only).
- **A3:** One configuration folder is one plan. Two folders signed in to one account show as two plans. The office cannot tell, because it reads no account data.
- **A4:** The tokens of the CLI's helper sub-agents count when the CLI's data for the session holds them. The plan states what the installed version gives.
- **A5:** The 6-clock-hour list period, the 30-day history, the hour as the unit of the history, the 16 MiB read, and the 5-second update are defaults that the owner may change in a later change.
- **A6:** Counted tokens leave out cache reads, because plans weigh cache reads less; the list shows cache reads apart so the person sees both.
- **A7:** The clocks of the CLI and the office are the same machine clock, so a call's time in the record and the session start compare directly.

## Out of scope

- Plan readings, the plan state, and the near level. That is 0065 (plan limits).
- Usage readings for `codex`, `gemini`, `opencode`, custom commands, and every CLI kind that a later change adds. Each needs its own source, and the office shows "no reading" for them (FR-001).
- Cost in money, prices, and spend limits of an API account. The office shows tokens only.
- Stopping, slowing, or capping an agent because of its usage. That is 0056.
- Compacting a session because of its context share. That is 0060.
- A Needs you item, a notification, or an OS notification for usage.
- Reading any sign-in or account data, the CLI's own usage command, or any file of the CLI other than the conversation record that FR-001 names and the status line value of the person's settings.
- A chart of the usage history; the history shows as text rows.
- Several machines (0006).
- Split: proposed "usage per agent" (this change, 5 ADDED and 3 MODIFIED, 8 in all) and "plan limits" (0065); split as proposed, because with the plan items the change had more than 10 entries (decided on the owner's behalf; the owner may overturn it).

## Clarifications

### Session 2026-12-13

- Q: May the office read the CLI's conversation record of a session to count its tokens? Answer: yes, read only, only the record in the CLI's conversation-record location whose name is the id of the session that reports, and only while the session runs; never a sign-in or account file; no CLI file is ever written (FR-001, A2, PB-2). (decided on the owner's behalf; the owner may overturn it)
- Q: Does reading a record break the rule that the office does not read CLI prompts (0008/PB-2)? Answer: no; the office parses a record only for the token counts, ids, and times of model calls, and keeps, logs, and shows no prompt, answer, or tool text (FR-001, PB-7). (decided on the owner's behalf; the owner may overturn it)
- Q: The office settings file needs a status line to get the readings, and a status line there would hide the person's own one. Which wins? Answer: the CLI shows the person's own status line of the session start unchanged; the office reads the person's status line value, read only, for that, and takes no reading where managed settings set it (FR-002, MODIFIED 0024/FR-003, SC-003). (decided on the owner's behalf; the owner may overturn it)
- Q: A continued session points at a record that already holds earlier calls. Do they count again? Answer: no; a session counts only calls timed at or after its start, and each call sits in the hour of its own time (FR-004, SC-007). (decided on the owner's behalf; the owner may overturn it)
- Q: Where does the usage list show? Answer: in a "Usage" section of the Safety view and of an agent's Details tab; no new middle view and no Needs you item (Context, User experience). (decided on the owner's behalf; the owner may overturn it)
- Q: Which tokens count? Answer: input, output, and cache write as counted tokens; cache reads show apart (Terms, A6). (decided on the owner's behalf; the owner may overturn it)
- Q: How does the office tell two subscriptions apart? Answer: by the CLI and the configuration folder that each session uses (Terms, A3). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens to the history of a deleted agent, such as an ended temp? Answer: it stays under the agent's last name with "deleted" until it is 30 days old, so the office total stays true (FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: Should the change be split in two? Answer: yes; plan readings and the plan state move to 0065, shown in the status bar instead of a new Needs you item kind (Out of scope). (decided on the owner's behalf; the owner may overturn it)

## Deviations
