# Exact agent status from CLI hooks

## Intent

The status of an agent comes exactly from the hooks of its CLI, `claude` first, and falls back to the estimate from terminal output. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0024-cli-hook-status](../../changes/archive/0024-cli-hook-status/SPEC.md)
- [0050-idle-repaint-not-work](../../changes/archive/0050-idle-repaint-not-work/SPEC.md) (modifies 0024/FR-014 only; its other modified entries are in [Server and terminal](../server-and-terminal/SPEC.md), [Needs-you queue](../needs-you-queue/SPEC.md), and [Idle sleep](../idle-sleep/SPEC.md))
- [0053-pi-agent-kind](../../changes/archive/0053-pi-agent-kind/SPEC.md) (modifies 0024/FR-021 only; its other entries are in [Server and terminal](../server-and-terminal/SPEC.md))
- [0057-codex-hook-status](../../changes/archive/0057-codex-hook-status/SPEC.md) (modifies 0024/FR-021, 0024/FR-023, and 0024/SC-008; its change to 0001/FR-020 is in [Server and terminal](../server-and-terminal/SPEC.md))
- [0080-agent-private-files](../../changes/archive/0080-agent-private-files/SPEC.md) (updates A3 only; its entries are in [Private files out of the agents' reach](../agent-confinement/SPEC.md))

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: 0024/FR-005 (by 0102), 0024/FR-014 (by 0050), 0024/FR-015, 0024/FR-018, and 0024/FR-025 (by 0093), 0024/FR-021 (by 0053, 0057, and 0093), 0024/FR-023 (by 0057), 0024/SC-008 (by 0057 and 0093), 0050/FR-002 (by 0093), 0024 Terms, Estimated session (by 0093). The entry under its own change keeps the original id with the final text.

Changes of other capabilities that this file names:

- 0093: [A question on the screen](../screen-question/SPEC.md)
- 0102: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0012: [Directive delivery](../directive-delivery/SPEC.md)
- 0003: [Agent panel](../agent-panel/SPEC.md)
- 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0019: [CLI sign-in check before a start](../cli-sign-in-check/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0018, 0022: [Idle sleep](../idle-sleep/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0005: [Office scene](../office-scene/SPEC.md)
- 0001, 0053: [Server and terminal](../server-and-terminal/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)

## Change 0024: Exact agent status from CLI hooks, `claude` first

### Intent

The office guesses what an agent does from its terminal output: after a quiet period with no output it shows `waiting for input`, and any output makes it `working` again. The guess fails in four ways that the person sees. An agent that finished a task shows `waiting for input` only after 5 seconds. A `claude` that redraws a hint line while it waits flips to `working` and back (0022 had to add a dedupe for that). A finished task and a request for permission look the same, so Needs you (0008) says only "quiet for 5 seconds". And the office cannot know that a permission request is open, so it relies on a screen check (0012) and an item kind (0018) to keep directives and sleep away from it. `claude` can report these events itself: a turn starts, a turn stops, it asks for permission, it compacts its context. This change lets the office give each `claude` session its own settings file, outside every CLI folder, that makes the CLI report these four events to the office on the same machine, with a secret that belongs to that session alone. The office then shows exact status for that session, and falls back to today's guess at once when a report is missing or late. The person's own hooks and settings keep working. Other CLIs do not change. The event model is meant to grow: later changes add more events, such as tool use for spend limits, without changing the four here.

### Requirements

- **0024/FR-001** (US3): WHEN the system starts a session of an agent whose CLI is `claude`, THE SYSTEM SHALL start the CLI with an office settings file for that session, and SHALL NOT make or pass such a file for a session of any other CLI.
- **0024/FR-002** (US3): THE SYSTEM SHALL keep the office settings file in the office's own storage, outside every CLI's configuration files and folders, readable only by the OS user who owns the office, SHALL put only the status hooks of this change into it, and SHALL NOT create, change, or delete any file in a CLI's configuration files or folders.
- **0024/FR-003** (US3): THE SYSTEM SHALL leave every hook and setting that the CLI would use without the office settings file in effect, and every hook of the person SHALL run as without it.
- **0024/FR-004** (US3): IF the agent's command or its office additions already pass a settings option to the CLI, THEN THE SYSTEM SHALL NOT add the office settings file, SHALL treat the session as estimated, and SHALL say why in the agent's details.
- **0024/FR-005** (US3): THE SYSTEM SHALL make the status hooks report only: they SHALL NOT allow, deny, block, or change any action, prompt, tool, or permission decision of the CLI, and SHALL NOT add text to what the CLI shows or reads, except that the answer to a prompt report of a `claude` session can hold the new name of that session (0102/FR-007) and nothing else. (modified by 0102)
- **0024/FR-006** (US3): THE SYSTEM SHALL NOT let one report delay the CLI by more than 2 seconds, and a refused or failed report SHALL NOT stop, block, or change the CLI's work.
- **0024/FR-007** (US4): THE SYSTEM SHALL make one session secret per session, SHALL accept a report only with the secret of the session it names, SHALL NOT let that secret do anything but deliver reports of that session, and SHALL NOT show it in any view, notification, action record, or log, store it in the office's database or the agent's stored additions, or put it on the command line of the CLI. The CLI's own environment holds the secret, so the CLI's tools can read it, and a terminal print of it can reach the stored output that the CLI itself produces (A3).
- **0024/FR-008** (US4): THE SYSTEM SHALL accept reports only from the same machine (0001/FR-008), and IF a report names an unknown session, a session that ended, or carries a wrong secret, THEN THE SYSTEM SHALL change nothing and SHALL give the same answer in all three cases.
- **0024/FR-009** (US4): THE SYSTEM SHALL keep from each report only its event kind, the session it names, and whether it comes from one of the CLI's helper sub-agents (FR-023), SHALL discard every other content of it without storing, logging, showing, or sending it, SHALL refuse a report larger than 64 KiB, and SHALL drop reports of one session beyond 50 per second.
- **0024/FR-010** (US4): WHEN a session ends for any reason, THE SYSTEM SHALL revoke its secret and delete its office settings file, and WHEN the background server starts, THE SYSTEM SHALL delete every office settings file that does not belong to a session that runs.
- **0024/FR-011** (US1): WHILE a session is exact, THE SYSTEM SHALL show `working` from a turn started report until the next turn stopped or turn failed report, and while a compaction runs, and `waiting for input` otherwise and while a permission ask is open (FR-013), and output alone SHALL NOT change the status. Every change of status of an exact session is a prompted change (0022 Terms), so the quiet period, the unprompted change, and the work bound do not apply to it.
- **0024/FR-012** (US1): WHEN a turn stopped or turn failed report of an exact session ends the last open turn and no compaction runs, THE SYSTEM SHALL show `waiting for input` within 1 second, with the event `finished its turn` or `its turn ended with an error`.
- **0024/FR-013** (US2): WHEN a permission asked report arrives for an exact session, THE SYSTEM SHALL show `waiting for input` within 1 second, with the event `asks permission`, and THE SYSTEM SHALL end the permission ask at the first of: a person input that reaches the terminal, a turn stopped or turn failed report, a turn started report, a compaction report, or the end of the session. WHEN the ask ends and a turn is still open, THE SYSTEM SHALL show `working`. WHEN the ask ends because its turn stopped or failed and the agent still waits, THE SYSTEM SHALL record that wait as the latest event of its item, if the item still shows the ask, and SHALL send no notification.
- **0024/FR-014** (US3): IF, in an exact session, a turn is open or a compaction runs, no permission ask is open, and the terminal has produced no visible output (0050/FR-001) for the quiet period, THEN THE SYSTEM SHALL treat the session as late: it SHALL follow the estimated rules, so that the status is `waiting for input` with the event of an estimated session, until the next accepted report makes the session exact again. (modified by 0050)
- **0024/FR-015** (US3): WHILE a session has had no accepted report, or runs without the office settings file, THE SYSTEM SHALL follow 0001, 0003, 0008, 0012, 0018, and 0022 without change, except as 0093 says for a screen ask. (modified by 0093)
- **0024/FR-016** (US2): THE SYSTEM SHALL NOT type a directive into an exact session WHILE a permission ask is open or a compaction runs, in addition to the conditions of 0012/FR-002, and the screen checks of 0012 SHALL stay in force.
- **0024/FR-017** (US2): THE SYSTEM SHALL NOT put an exact session to sleep WHILE a permission ask is open, also when the agent has no item in Needs you, and SHALL treat an item whose latest event is `asks permission` as not plain (0022 Terms).
- **0024/FR-018** (US1, US2): THE SYSTEM SHALL show the event of an item and of a notification for an exact session as `finished its turn`, `its turn ended with an error`, or `asks permission`, and for an estimated or late session as before (`quiet for the quiet period`), or as `asks permission` while a screen ask is open (0093/FR-001). (modified by 0093)
- **0024/FR-019** (US5): THE SYSTEM SHALL show the status source of each session, `exact`, `estimated`, or `late`, as text in the agent's details, with a short reason when it is not `exact`.
- **0024/FR-020** (US5): THE SYSTEM SHALL show `asks permission` or `compacting` as text next to the status of an agent in the agent list, while it applies.
- **0024/FR-021** (US3): THE SYSTEM SHALL NOT change the status, the notifications, the items, the gates, or the sleep of a session of a CLI other than `claude`, `pi` (by 0053/FR-005), and `codex` (by 0057/FR-004), except as 0093 says for a screen ask; for a `pi` session, a report is a status report of 0053/FR-005, "starts with the office settings file" and "runs with the office settings file" read "starts with its status reports on" and "runs with them on", and FR-007, FR-008, and FR-010 do not apply; for a `codex` session, a report is a report of a status hook of 0057/FR-004, "starts with the office settings file" and "runs with the office settings file" read "starts with the status options" and "runs with them", FR-001 to FR-004 are replaced by 0057/FR-001 to 0057/FR-003 and 0057/FR-005, in FR-024 and A10 "make no office settings file" and "gets no office settings file" read "add no status option", and in FR-010 the end of a session revokes its secret and there is no file to delete. (modified by 0053, 0057, 0093)
- **0024/FR-022** (US4): THE SYSTEM SHALL treat a report with an event kind that it does not know as no event: no change of status, no error to the CLI, and no effect on other reports.
- **0024/FR-023** (US1): THE SYSTEM SHALL ignore the reports of the CLI's own helper sub-agents for the status of the agent: only the main conversation opens and closes a turn, except that for a `codex` session a permission ask of a helper sub-agent is a permission ask of the agent (0057/FR-004). (modified by 0057)
- **0024/FR-024** (US3): THE SYSTEM SHALL let the person turn the hook status off for the whole office, with the default on. WHEN it is off, THE SYSTEM SHALL make no office settings file, and the change SHALL apply from the next session start and be said so in the setting, as in 0001/FR-023.
- **0024/FR-025** (US2): THE SYSTEM SHALL NOT end a temp for its idle limit (0020/FR-004) WHILE a permission ask of an exact session of that temp, or a screen ask of that temp (0093/FR-001), is open, also when its item is gone. (modified by 0093)

This change modified: 0001/FR-014, 0001/FR-020, 0008/FR-002, 0012/FR-002, 0018/FR-002, and Assumption A1 of 0001 and A3 of 0003 for `claude` sessions. The final text of 0001/FR-014, 0001/FR-020, 0012/FR-002, and 0018/FR-002 is under the change that owns each id. The final text of 0008/FR-002 is under [Change 0008](../needs-you-queue/SPEC.md).

### Preserved behaviors

- **0024/PB-1:** The statuses are the eight of 0001/FR-014. This change adds no status. Every status still shows as text, never color alone (0005 PB-3, 0018 PB-7).
- **0024/PB-2:** An estimated session follows the quiet period exactly as before, including the dedupe of 0022 for unprompted changes (FR-015). A CLI other than `claude` follows 0001 as before (FR-021).
- **0024/PB-3:** The office writes nothing into a CLI's configuration files or folders, the person's `~/.claude` included, and reads none of the CLI's files to find the status (0001/FR-021, 0012 PB-4). The office settings file lives in the office's own storage.
- **0024/PB-4:** The screen checks of 0012 and 0018 stay, for all sessions. A report can only make the office stricter (a permission ask, a compaction) or faster (a turn stop), never skip a screen check.
- **0024/PB-5:** The server and its terminals stay reachable only from the same machine, only with the office token, as before (0001/FR-007 to FR-010). The session secret is a separate and narrower credential (FR-007).
- **0024/PB-6:** Holds, rate limits, and the action record work as before (0007). Reports add no action record entry.
- **0024/PB-7:** A bell, an exit, a failure, an automatic hold, a resume hold, and a report for the person (0015) notify and change items as before (0022 PB-4).
- **0024/PB-8:** Stop, sleep, wake, and resume of sessions work as before (0001/FR-024, 0001/FR-025, 0018). A resumed or woken session gets a new office settings file and a new secret.

### Terms

Terms that this change defines. The other terms are as in 0001, 0003, 0008, 0012, 0018, and 0022.

| Term | Meaning |
|---|---|
| Agent, session, status, quiet period, recent output, action record, background server, desktop app | As defined in 0001. |
| Notification, Needs you, item, attention event | As defined in 0003 and 0008. |
| Wait end, prompted change, unprompted change, wait | As defined in 0022. |
| Delivery gate, question check, person input | As defined in 0012. |
| Idle sleep, plain waiting item, idle since | As defined in 0018 and 0022. |
| Hook | A command that the CLI runs at a named moment of its work, here to tell the office what just happened. |
| Report | One message from a hook of a session to the office. It names the session and one event kind. |
| Event kind | One of: turn started, turn stopped, turn failed, permission asked, compaction started, compaction ended. This change defines these six. |
| Turn | The work of the CLI on one prompt: from the moment the CLI takes a prompt to the moment it stops with its answer or with an error. Work of the CLI's own helper sub-agents is part of the turn of the main conversation, not a turn of its own. |
| Permission ask | The state from a report of the event kind permission asked until it ends (FR-013). |
| Office settings file | The file that the office makes for one `claude` session and that holds only the status hooks of this change. It exists only while that session runs. |
| Session secret | The random value that the office makes for one session. A report is valid only with the secret of the session it names. |
| Exact session | A session of a CLI that the office starts with the office settings file, from its first accepted report on, while its reports arrive in time. |
| Estimated session | A session that has had no accepted report yet, or that runs without the office settings file. It follows 0001, 0003, 0008, 0012, 0018, and 0022 unchanged, except as 0093 says for a screen ask. |
| Late session | A session that had an accepted report and now follows the estimated rules because a turn seems stalled (FR-014). The next accepted report makes it exact again. |
| Status source | `exact`, `estimated`, or `late`: which of the three above a session is in. |

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Hook state of a session | What the office knows about one running session from its reports. | status source, turns open, whether a permission ask is open, whether a compaction runs, time of the last accepted report | One per running session. Lives only while the session runs; a server stop ends it. It is not stored and not shown except as the status source and the words of FR-020. |
| Session secret | The proof that a report comes from the session's own CLI. | value (never shown), session | One per session. Revoked at the end of the session (FR-010). |
| Office settings file | The status hooks for one session. | session, path | One per exact-capable `claude` session. Deleted at the end of the session (FR-010). |
| Report | One event of one session. | session, event kind | Transient. Nothing else of it is kept (FR-009). |
| Hook setting | The person's switch for the hook status. | on or off | One per office; default on. Part of the office's settings (0001). |

### Success criteria

- **0024/SC-001:** In 20 turns of a real signed-in `claude` agent, 20 of 20 changes to `waiting for input` show within 1 second of the end of the answer, and 20 of 20 changes to `working` show within 1 second of the prompt.
- **0024/SC-002:** A real `claude` agent that answers one prompt and then gets no input for 30 minutes shows 0 changes to `working` and causes exactly 1 `waiting for input` notification, with no dependence on the work bound of 0022.
- **0024/SC-003:** In 10 permission asks of a real `claude` agent, 10 of 10 show `waiting for input` with `asks permission` within 1 second, 0 of 50 directives sent during the asks are typed, and with idle sleep on, 0 sleeps occur in 3 times the idle time, also when the person dismissed the item.
- **0024/SC-004:** Of 100 reports with no secret, a wrong secret, the secret of another session, an unknown session, an ended session, or a size above 64 KiB, 0 change any status, 100% of the first four kinds get the same answer, and 0 reports from an address other than the machine's own are accepted.
- **0024/SC-005:** After a session ends by each of exit, failure, stop, sleep, start failure, and server stop, 0 office settings files remain and the old secret is refused 100% of the time. After a server crash and restart, 0 files of earlier runs remain.
- **0024/SC-006:** With a user hook that writes a marker at each turn, 10 of 10 turns write the marker with and without the office settings file, the person's hook answers are not changed, and the person's settings files have the same contents before and after the session.
- **0024/SC-007:** With the office's listener unreachable, 10 of 10 turns finish, no event delays the CLI by more than 2 seconds, and the status of each session follows the quiet period.
- **0024/SC-008:** For agents on `gemini`, `opencode`, and custom commands, 0 office settings files are made, 0 options are added to their command lines, and the 0001 status tests give the same results as before, except while a screen ask is open (0093); for agents on `codex`, 0 office settings files are made and the only added options are the status options of 0057/FR-001. (modified by 0057, 0093)
- **0024/SC-009:** During a test session of `claude`, office-harness changes 0 files in the CLI's configuration files and folders, `~/.claude` included (0001/SC-005 extended).
- **0024/SC-010:** A test prompt with a unique marker text runs through 10 turns. The marker is in 0 rows of the office's stored data and in 0 lines of its log. The terminal output store holds it as the CLI printed it.
- **0024/SC-011:** In 10 turns that the person interrupts with the Escape key, 10 of 10 sessions show `waiting for input` within the quiet period plus 1 second, with the status source `late`.
- **0024/SC-012:** With the hook status off, 100% of new `claude` sessions are estimated and make 0 office settings files.
- **0024/SC-013:** A temp with an open permission ask is ended 0 times in 3 times its idle limit, also after the person dismissed its item.
- **0024/SC-014:** After 10 sessions, the secrets of all of them are in 0 rows of the office's database, 0 lines of its log, and 0 views, notifications, and action record entries.

### Assumptions

The bare `A1` to `A10` in the text above name these assumptions of 0024.

- **A1:** The facts about `claude` that this change relies on come from the CLI's documentation and are checked by the plan on the installed version, in a hands-on run: an extra settings file layers over the person's settings and keeps all their hooks; a hook that fails does not block the CLI; hooks are held back until the person trusts the folder; the Escape key ends a turn without a stop report; the events of FR-011 to FR-013 exist. Where a fact is wrong, the session is estimated and this spec's fallback holds.
- **A2:** Reports of one session arrive in the order in which the events happened, because the CLI waits for each report before it goes on. The office applies them in the order of arrival.
- **A3:** A process of the same OS user is as trusted as the person (0001), except that on Linux an agent session cannot read the office's private files (0080/FR-002; updated by 0080). The session secret keeps other OS users, other machines, and web pages out. It does not keep out a process of the same user or the CLI's own tools: they run with the secret in their environment, and an injected model can print it into the terminal, where the stored output keeps it. A forged report can change the displayed status of its own session only. It can end an open permission ask early, and the screen checks of 0012 and 0018 then still guard a directive and a sleep (A5). Nothing in this change tries to hide the secret from the CLI.
- **A4:** A turn of the CLI draws a moving indicator, so an open turn or a running compaction that makes no output for a full quiet period is not working: it was interrupted or its report was lost (FR-014). A CLI setting that turns the indicator off can make a long silent turn look late. The next report makes the session exact again.
- **A5:** The end of a permission ask at the first person input is a simplification. The office has no event for the answer. The screen check of 0012 and the open-question check of 0018 stay, so an ask that is still open after an early end is still guarded.
- **A6:** The hook status is on by default. The person can turn it off for the whole office (FR-024). A per-agent switch is not offered.
- **A7:** The first accepted report makes a session exact. A session whose first report comes late stays estimated until then.
- **A8:** The 2-second delay limit (FR-006), the 64 KiB size (FR-009), and the 50 reports per second (FR-009) are defaults that the plan may tighten, not loosen.
- **A9:** The status of an exact session is not stored. A server stop ends every session, so no hook state outlives the server (0001/FR-004).
- **A10:** A session that the office starts for the sign-in check of 0019 or for any purpose other than an agent's own run gets no office settings file.

### Out of scope

- Tool-use events, loop detection, spend and token limits, and deny answers (gap rows 7, 8, and 10). The event model keeps room for them (FR-022): a later change adds event kinds without changing the meaning of the six here.
- Hooks for `codex`, `gemini`, `opencode`, and custom commands. Each family needs its own change.
- Reading which tool a permission ask is for, or any prompt or answer text (FR-009).
- Answering a permission ask for the person, or any decision by the office through a hook (FR-005).
- Changing the quiet period, the statuses, or the screen checks of 0012 and 0018 (PB-1, PB-4).
- A new Needs you group for permission asks or a different sort order (0008/FR-003 stays).
- Showing a history of reports, and storing them (A9).
- Hooks on a remote machine (0006).

### Notes from Deviations

- **A silent compaction turns the session late, like a silent turn (0024/FR-014).** A running compaction is not excluded from the late rule, because an interrupted compaction sends no end report and the agent would stay `working`. The requirement text already holds this.
- **A late session forgets its open work.** When a session turns late, the server clears its open-turn and compaction flags, so a turn that the person interrupted with Escape does not keep the flag. The requirement says only that the quiet rules apply again.
- **The hook state reaches the desktop inside each agent object.** Every agent answer carries `hook`, and `hook.changed` updates it. No new query exists.
- **The minimum CLI version is 2.1.295.** It comes from the CLI's documentation; only 2.1.322 was run.
- **The scene desk, the agent switcher, and the live-region announcement show only the plain status.** `asks permission` and `compacting` show in the agent list row and the details (0024/FR-020).
- **A command line that the host refuses only for the settings path starts without the hook arguments.** On Windows a `.cmd` command cannot receive some characters of a data folder path. The session starts as an estimated session with a note instead of a refused start; 0024/FR-004 and 0024/FR-019 keep their meaning (no file, no secret). A refusal that the agent's own arguments cause still refuses the start.
- **Success criteria that the QA report marks PARTIAL.** 0024/SC-001, SC-003, SC-004, SC-005, SC-006, SC-007, SC-009, SC-011, and SC-014 were run on fewer cases than their counts (for example 3 turns of a real CLI, 1 real permission ask, 1 of 10 interrupts). 0024/SC-002 passed on the real CLI. The hands-on run is an ignored test that needs an account, so it does not run in CI.
- **User stories, the user experience, edge cases, and the Clarifications** are in the archived spec.

## Change 0057: Exact status for Codex sessions

### Intent

0024 gave `claude` sessions an exact status from CLI hooks, and 0053 gave Pi one from its own status reports. A `codex` agent still got the guess from terminal output: it showed `waiting for input` only after the quiet period, and an approval question looked the same as a finished turn. This change starts each `codex` session with per-run command-line options that add the office's status hooks and nothing else. It writes no file in any `codex` folder and changes no setting of the person. The session then follows the exact status rules of 0024, and falls back to the guess of 0001 when the hooks are not there or do not report. Entries of 0024 that name "a CLI other than `claude`" or "an office settings file" (0024/PB-2, 0024/PB-8, step 6 of the 0024 flow, the `codex` line of 0024 Out of scope) are read through 0024/FR-021 as modified: for `codex`, they mean the status options. Owner decision B2 (2026-12-13, decided on the owner's behalf, owner may overturn): an option that the office passes to a CLI for one run, and that writes zero files in the CLI's own configuration folder, does not count as touching the CLI's configuration.

### Requirements

- **0057/FR-001** (US1, US3): WHERE the hook status is on (0024/FR-024) and FR-003 and FR-005 allow it, WHEN the system starts a session of an agent of kind `codex` for the agent's own run (0024/A10), THE SYSTEM SHALL start the CLI with the status options of that session, given only as command-line options, so that the CLI adds the status hooks for that run and the options trust those hooks and no other.
- **0057/FR-002** (US3): THE SYSTEM SHALL NOT create, change, or delete any file for the status of a `codex` session, in the CLI's folders (`~/.codex` or the folder that `CODEX_HOME` names, and the project's `.codex` folder) or anywhere else; SHALL leave every hook, hook trust, and hook state of the person in effect, so that each hook of the person, and each status hook that the person turned off, runs or stays off as without the status options; SHALL NOT give the CLI an option or an environment value that trusts, turns on, or runs any hook other than its own status hooks, skips the trust check of hooks, or turns on the hooks of the CLI; and SHALL NOT change through the status options any other setting of the CLI, such as its approval policy, sandbox, notifications, notify program, model, or `CODEX_HOME`.
- **0057/FR-003** (US3): IF the agent's command or its office additions already set a hook, the trust or state of a hook, or the hooks feature of the CLI, or pass the option that skips hook trust, or run the CLI in a mode without its interactive screen (a subcommand other than `resume` or `fork`, or a connection to a remote server), or IF the office cannot give a status option to the CLI unchanged, so that no shell or command host that starts the CLI reads any of its characters (for example a `.cmd` program on Windows when an option holds a character that the command host reads), or cannot give each part of a status hook (its program, its session, the office's address) so that the shell that runs the hook reads it as one literal word and no value can add a key, a hook, or a trust entry to the options, THEN THE SYSTEM SHALL add no status option, SHALL treat the session as estimated, and SHALL say why in the agent's details.
- **0057/FR-004** (US1, US2): WHILE a `codex` session runs with the status options, THE SYSTEM SHALL read its status hooks as 0024 reports of that session: the CLI taking a prompt, and a tool of the main conversation that ran, as turn started; the end of a turn and an interrupt as turn stopped; a request for approval of the main conversation or of a helper sub-agent as permission asked; and the start and the end of a compaction as compaction started and compaction ended; and SHALL ignore every other report of a helper sub-agent for the status (0024/FR-023).
- **0057/FR-005** (US3): THE SYSTEM SHALL add the status options only for a `codex` version that it has checked, in the agent's environment, without input and without a terminal, to be at or above the minimum version and to accept the status options without a question or a notice about hooks, SHALL end the check and every process it started after 5 seconds, as 0019/FR-003 does, and MAY keep the result for one program path and version; IF the check fails, gives no answer within 5 seconds, or the CLI ends early with a non-zero exit while the options were added, THEN THE SYSTEM SHALL start that session, and later sessions of that program version, without the status options, as estimated sessions, and SHALL say why in the agent's details.
- **0057/FR-006** (US3): THE SYSTEM SHALL make each status hook read the session secret only from its own environment, send the office only the event kind and whether the report comes from a helper sub-agent, put neither the secret nor any content of the CLI's payload on the command line of any process, and end within the 2 seconds of 0024/FR-006 with the result that the CLI reads as no effect and with nothing on its output, in every case: report accepted, refused, not delivered, timed out, or its sending program missing; and THE SYSTEM SHALL make the CLI wait for each status hook, so that the reports of a session reach the office in the order of their events (0024/A2).
- **0057/FR-007** (US1): WHEN the person submits input to an exact `codex` session with no open turn and no accepted report follows within 1 second, THE SYSTEM SHALL follow the estimated rules for that session until the next accepted report, and SHALL show `estimated` as its status source with the reason `work without a report`.

This change modified: 0001/FR-020, 0024/FR-021, 0024/FR-023, 0024/SC-008, 0053/PB-1, and 0024 User story 3 scenario 6 (for `codex` sessions). The final text of 0024/FR-021, 0024/FR-023, and 0024/SC-008 is under Change 0024. The final text of 0001/FR-020 is under [Change 0001](../server-and-terminal/SPEC.md).

### Terms

Terms that this change defines. The other terms are as in 0001, 0012, 0024, and 0053.

| Term | Meaning |
|---|---|
| Kind | As defined in 0053: the known CLI of an agent, from the program name of its command. |
| Status options | The options that the office adds to the command line of one `codex` run: the office's status hooks and the trust of those hooks and no other, for that run. They hold no secret. |
| Status hook | A hook of the status options. It sends one report of its session to the office and does nothing else. |
| Codex question | Any question of `codex` that waits for the person: an approval of a command or an edit, a question of an MCP server, a question of the model, a sign-in or trust question, a hook review notice, or a plan prompt. |
| Minimum version | The lowest `codex` version for which the office adds the status options (A2). |

### User experience

No new view. The office-wide hook status switch of 0024/FR-024 also covers `codex`, and its description names `codex` next to `claude` and Pi.

**Flow:**

1. The person starts or wakes a `codex` agent. It runs as before.
2. The person sends a prompt. The status shows `working`. When the answer is complete, or when he interrupts it, the status shows `waiting for input` within a second, and Needs you shows `finished its turn`.
3. The agent asks approval for a command. The list shows `waiting for input` with `asks permission`; Needs you shows 1 item and 1 notification.
4. The person answers by keyboard. The status shows `working`.
5. In the details, the status source reads `exact`, or `estimated` or `late` with a reason: hook status off, CLI too old, the CLI did not accept the status options, the command sets its own hook options or runs without the interactive screen, the options cannot be passed safely, `work without a report`, or `no report yet`.

The texts are those of 0024 plus these reasons. They show as text, never color alone, and a screen reader reads them with the row.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Status options of a session | The hooks and their trust that the office adds to one `codex` run. | session, the event kinds they report | One per exact-capable `codex` run. Live only on that run's command line; never stored as a file. |
| Option check result | Whether one `codex` program accepts the status options. | program path, version, accepted or not, reason | Kept by the office at most per program path and version (FR-005). Holds no secret. |

### Success criteria

- **0057/SC-001:** On each of Linux, macOS, and Windows, in 20 turns of a real signed-in `codex` agent, 20 of 20 changes to `waiting for input` show within 1 second of the end of the answer, and 20 of 20 changes to `working` show within 1 second of the prompt.
- **0057/SC-002:** On each of Linux, macOS, and Windows, in 10 turns that the person interrupts with Escape, 10 of 10 show `waiting for input` within 1 second with the item `finished its turn`.
- **0057/SC-003:** On each of Linux, macOS, and Windows, in 10 command approval questions of a real `codex` agent (5 of the main conversation, 5 of a helper sub-agent), 10 of 10 show `asks permission` within 1 second, 0 of 50 directives sent during the questions are typed, and with idle sleep on, 0 sleeps occur in 3 times the idle time, also when the person dismissed the item.
- **0057/SC-004:** 10 sessions of each start kind (new, continue, wake, task session) with the status options and 10 control sessions without them change the same set of files under `~/.codex` (or `CODEX_HOME`) and the project's `.codex` folder; 0 of those files hold any text of the status options or their trust; the office makes 0 files for the status options.
- **0057/SC-005:** With one untrusted project hook, one untrusted hook of the person, and one hook that the person turned off, each of which writes a marker, 0 markers are written in 10 turns with the status options; with one trusted hook of the person, 10 of 10 turns write its marker, with and without the options.
- **0057/SC-006:** With the office's listener unreachable, 10 of 10 turns finish, no hook delays the CLI by more than 2 seconds, the prompt, the approval question, and the turn end are unchanged in 10 of 10 turns, 0 persistent hook lines are left in the `codex` transcript, and the status follows the quiet period.
- **0057/SC-007:** With the hook status off, with `codex` older than the minimum version, and with a command that sets its own hook option or runs `codex exec`, 100% of sessions are estimated with the matching reason, and 0 status options are added.
- **0057/SC-008:** With hooks turned off in the person's `codex` configuration or by a managed policy, 100% of sessions stay estimated with the reason `no report yet`, 0 status hooks run, and the person's setting is unchanged.
- **0057/SC-009:** 20 sessions of a real `codex` with the status options show 0 notices or questions about hooks. With a `codex` that rejects the options, 10 of 10 starts run, as estimated sessions with the reason.
- **0057/SC-010:** A test prompt with a unique marker text runs through 10 turns on Linux and Windows. The marker and the secret are in 0 rows of the office's stored data, 0 lines of its log, and 0 command lines of the CLI and of every process that a status hook starts, sampled during the turns.
- **0057/SC-011:** With the office installed under a folder whose name holds a space, `'`, `$`, `&`, and `%`, on Linux and on Windows, 10 sessions run 0 other commands, and each is exact or estimated with the reason.
- **0057/SC-012:** In 10 turns with a compaction, 10 of 10 show `compacting` while it runs, and in 10 approvals decided by a hook of the person, 10 of 10 show `working` within 1 second after the tool ran.
- **0057/SC-013:** In 10 shell commands of the person in an exact session with no open turn, 10 of 10 show `working` while their output runs and `waiting for input` within the quiet period plus 1 second after it ends.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| No report yet, for example while `codex` asks to trust the folder or to sign in. | Empty | Estimated session (0024/FR-015); the screen checks guard the question. |
| An approval kind for which `codex` sends no permission report (an edit, an MCP question, a model question, a plan prompt). | Boundary | The turn stays open with no output; after the quiet period the session is late and shows `waiting for input`; the screen check of 0012 keeps office text out (A4). |
| A hook of the person or an automatic reviewer decides an approval after the permission report. | Boundary | The ask ends when the tool ran (FR-004); the notification was already sent. |
| A turn ends with an error, so no stop report comes. | Failure | The session becomes late after the quiet period (0024/FR-014, A3). |
| The person interrupts with Ctrl+C instead of Escape. | Boundary | Read as an interrupt if the CLI reports it; otherwise the late rule applies (A1). |
| A helper sub-agent of `codex` asks approval. | Concurrent | `asks permission` for the agent (FR-004). |
| A helper sub-agent stops or compacts. | Concurrent | No change of the agent's status (FR-004, 0024/FR-023). |
| The person submits a slash command or a shell command that sends no report. | Boundary | Estimated rules until the next report (FR-007). |
| The person has his own hooks, or turns the office's status hooks off in the hook manager of `codex`. | Boundary | His hooks run as before next to the status hooks; the status hooks stay off and the session stays estimated with `no report yet` (FR-002). |
| The project has an untrusted `.codex/hooks.json`. | Unauthorized | It does not run; the office never skips the trust check (FR-002). |
| A managed policy allows managed hooks only, or the person set the hooks feature off. | Failure | No report arrives; the session stays estimated (FR-002, SC-008). |
| The command is `codex exec`, `codex app-server`, or uses `--remote`; or it already sets a hook option or the hook trust option; or it holds `--` or a prompt argument that the office cannot place its options before. | Boundary | No status option; estimated; the details say why (FR-003). |
| On Windows the program is `codex.cmd` and an option holds a character that the command host reads, or the office program path holds a space, a quote, `$`, `&`, or `%`. | Unauthorized | Each part reaches its shell as one literal word, or no option is added (FR-003, SC-011). |
| The `codex` version check hangs, or a `codex` update rejects the options or shows a hook review notice for them. | Failure | It ends after 5 seconds, or the start ends early with a non-zero exit: that session and later sessions of that version start without the options, estimated, with the reason (FR-005). |
| The office's listener is not reachable when a hook runs. | Failure | The hook ends within 2 seconds with no effect; the session becomes late when a turn stalls (FR-006). |
| A status hook runs longer than 300 ms. | Boundary | `codex` shows it in its hook activity summary and the person may see that line; this is accepted. Each status hook sets a `codex` time limit above its own 2 seconds, so that `codex` never records it as failed (SC-006). |

### Assumptions

The bare `A1` to `A9` in the text above name these assumptions of 0057.

- **A1:** The `codex` facts that this change relies on come from documentation and source and are checked on the installed version in a hands-on run: per-run hooks add to the person's hooks; per-run trust covers exactly the office's hooks and shows no review notice; the person's untrusted and turned-off hooks stay off; hooks inherit the CLI's environment, so the secret reaches them; the events of FR-004 fire, including for helper approvals and for an interrupt; and `codex` prints no output while an unreported question waits. Where a fact is wrong, the session is estimated or late and the fallback of 0024 holds. The state key of a hook of the status options is its position, not its content, so the office keeps its status hooks in a fixed order, sets only the trusted hash of each (never on or off), and a stored off for that key keeps the hook off (FR-002).
- **A2:** The minimum version is the lowest `codex` release that has hooks on by default, all events of FR-004 including the interrupt, and trust read from per-run options.
- **A3:** `codex` reports no failed turn. A turn that ends with an error turns the session late after the quiet period, so its item says "quiet". This is accepted.
- **A4:** The permission report covers command approvals for certain; other Codex questions may send none. They are guarded by the screen check of 0012 and by the late rule.
- **A5:** An interrupt (by the person or by a turn that aborts itself) ends the turn at once, which is better than the late rule that 0024 uses for `claude`. The item says `finished its turn`.
- **A6:** The office-wide hook status switch of 0024/FR-024 covers `codex`; there is no separate switch and no per-agent switch.
- **A7:** The status hook needs a program that sends the report. It must work on Linux, macOS, and Windows, and must not need anything that the person did not install with the office.
- **A8:** The 2-second limit, the 64 KiB size, and the 50 reports per second of 0024 apply unchanged.
- **A9:** Windows sessions whose options cannot be passed safely (FR-003) are estimated with the reason. This is accepted.

### Out of scope

- Exact status for `gemini` and `opencode`. Each needs its own change.
- Reading which command an approval is for, or any prompt or answer text (0024/FR-009).
- Answering a Codex question for the person, or any decision through a hook.
- Using the TUI notifications, the `notify` program, or the session files of `codex` for the status.
- Tool-use events for spend limits and token counts of `codex`. FR-004 reads a tool that ran only to end a permission ask.
- A `turn failed` signal for `codex` (A3).

## Change 0050: Idle repaint is not work

### Intent

An agent that sits idle at its prompt keeps changing between `working` and `waiting for input` while the person types nothing. Its CLI draws the same screen again, for example when the terminal gains or loses focus, when the pointer moves over it, or when its size changes, and every such byte counts as output today. This change counts only output that changes what the screen shows, and asks for a short run of such changes before an idle agent shows `working` again, so that one stray redraw cannot change the status.

### Requirements

- **0050/FR-001**: THE SYSTEM SHALL count terminal output as visible output only WHEN it changes the text or the look of a cell on the agent's screen, and output that leaves every cell as it was (terminal mode, cursor, and title sequences, or a redraw of the same content) SHALL NOT end or restart the quiet period.
- **0050/FR-002**: WHILE an estimated or late session shows `waiting for input` and no screen ask is open (0093/FR-001), THE SYSTEM SHALL change it to `working` only WHEN visible output arrives at least 3 times, each at least 100 milliseconds after the one before it, all within 1 second, or WHEN visible output arrives after the person typed into the terminal since the quiet period; visible output that does neither SHALL NOT change the status. WHILE a screen ask is open, only its end changes the status (0093/FR-002). Focus and pointer reports, and the answers to the CLI's queries for device attributes, a mode, or a colour, that the terminal sends on its own are not typing. (modified by 0093)

### Preserved behaviors

- **0050/PB-1:** A CLI that works and draws a moving indicator or new text shows `working` within 1 second of the start of that output, and `waiting for input` one quiet period after its last visible output, as before.
- **0050/PB-2:** An exact session follows its reports as before (0024/FR-011); output and the quiet period still do not decide its status, and a silent open turn still turns it late (0024/FR-014).
- **0050/PB-3:** The first output of a new session changes `starting` to `working` as before, whatever it draws.
- **0050/PB-4:** Every byte the CLI writes still reaches the attached terminals, the screen, and the recent output unchanged; only the status decision changes.

### Success criteria

- **0050/SC-001:** A recorded byte stream of a real idle `claude` at its prompt, replayed with focus changes, pointer moves, and a size change every 5 seconds for 2 minutes, causes 0 changes from `waiting for input` to `working`.
- **0050/SC-002:** Output that changes the screen every 100 milliseconds after a quiet period shows `working` within 1 second in 10 of 10 tries.
- **0050/SC-003:** One visible change after a quiet period, with no more output, leaves the status `waiting for input` in 10 of 10 tries.
- **0050/SC-004:** A line that the person types after a quiet period, answered by the CLI with one short burst, shows `working` in 10 of 10 tries.

### Edge cases

- A size change redraws the whole screen with the same content: no visible output (FR-001).
- A size change after which the CLI lays its screen out anew is one visible output, which alone does not change the status (FR-002).
- A status line or hint that changes once, or about once per second, while the agent is idle: no status change (FR-002).
- A burst that changes the screen many times within 100 milliseconds counts as one visible output for FR-002.
- A CLI that prints one line and then works silently stays `waiting for input`; its next run of visible output shows `working` (FR-002).
- The person types a line and the CLI answers with one short burst: the answer shows `working` (FR-002).

### Assumptions

- **0050/A1:** The run of 3 visible outputs, 100 milliseconds apart, within 1 second fits the moving indicators of the supported CLIs, which redraw several times per second while they work. These numbers are defaults that the plan may tighten, not loosen past PB-1.
- **0050/A2:** The idle time of 0018 and the temp idle limit of 0020 count from the last visible output before the quiet period began, or from the visible output that ended the quiet period (FR-002). Visible output that does not end the quiet period does not move them, because a redraw of the same screen or one stray change is not activity.

### Out of scope

- The status of an exact session (0024), the quiet period length, and the statuses themselves.
- A redraw that keeps an agent `working` forever because it changes the screen at least once per quiet period, such as a clock in a status line.

### Clarifications

- Q: Does visible output right after the person typed end the quiet period at once, or does it also need a run? → A: At once: a typed line answered by one short burst shows `working` (FR-002, SC-004). FR-002 was extended with this case after the first approval. Owner decision, 2026-12-12.
- Q: From which output do the idle time and the temp idle limit count? → A: From the visible output that ended the last quiet period, or the last visible output before it began, not from every single visible change (A2). Owner decision, 2026-12-12.
- Q: Which other rules that speak of output change their meaning? → A: 0024/FR-014 and 0008/SC-005 now mean visible output, and the rationale of 0022/A10 changes with FR-002; they are listed as MODIFIED. Decided in review, 2026-12-12.


This change modified 0001/FR-014, 0024/FR-014, 0008/SC-005, and 0022/A10. The final text of 0024/FR-014 is under Change 0024. The final text of 0001/FR-014 is under [Change 0001](../server-and-terminal/SPEC.md), of 0008/SC-005 under [Change 0008](../needs-you-queue/SPEC.md), and of 0022/A10 under [Change 0022](../idle-sleep/SPEC.md).

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0024-cli-hook-status - 2026-11-26 - extended on 2026-12-27: 0024/FR-013 says what the item shows when an ask ends with its turn and the agent still waits
- 0050-idle-repaint-not-work - 2026-12-17
- 0053-pi-agent-kind - 2026-12-13 (0024/FR-021 only)
- 0057-codex-hook-status - 2026-12-17
- 0080-agent-private-files - 2026-12-20 (A3 only)
- 0093-question-on-screen - 2026-12-22 - modified 0024/FR-015, 0024/FR-018, 0024/FR-021, 0024/FR-025, 0024/SC-008, 0050/FR-002, and the term Estimated session; its own requirements are in [A question on the screen](../screen-question/SPEC.md)
- 0102-session-rename - 2026-12-23 - modified 0024/FR-005; the change itself is folded into [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
