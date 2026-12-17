---
status: shipped
shape: full
capability: agent-status
supersedes: 0001/FR-020, 0024/FR-021, 0024/FR-023, 0024/SC-008, 0053/PB-1, 0024 US3 scenario 6 (for `codex` sessions)
approved_by: ahmet-cetinkaya
approved_at: 2026-12-13
---

# 0057: Exact status for Codex sessions

## Intent

0024 gave `claude` sessions an exact status from CLI hooks, and 0053 gave Pi one from its own status reports, but a `codex` agent still gets the guess from terminal output: it shows `waiting for input` only after the quiet period, and an approval question of `codex` looks the same as a finished turn. So Needs you says only "quiet for 5 seconds", a directive waits on the screen check alone, and idle sleep relies on the item kind. The current `codex` runs hooks at named moments of its work, and it takes hooks and the trust of those hooks as options on its command line for one run. This change starts each `codex` session with such per-run options that add the office's status hooks and nothing else, writes no file in any `codex` folder, and changes no setting of the person. The session then follows the exact status rules of 0024, and falls back to the guess of 0001 whenever the hooks are not there or do not report.

## Context

- This change extends the capability `agent-status` (0024, archived as shipped under `specs/changes/archive/0024-cli-hook-status/`). It also touches `server-and-terminal` (0001/FR-020, the start of each CLI) and the kind behavior of 0053 (approved, on its own branch, not yet on the base branch).
- Dependencies: this change modifies 0024/FR-021 and 0001/FR-020 in the text that 0053 gives them, and modifies 0053/PB-1. It cites the task sessions of 0052 through 0053. Its ship step waits until 0053 and 0052 are archived as shipped on the base branch.
- Entries of 0024 that name "a CLI other than `claude`" or "an office settings file" (0024/PB-2, 0024/PB-8, step 6 of the 0024 flow, the `codex` line of 0024 Out of scope) are read through 0024/FR-021 as modified here: for `codex`, they mean the status options.
- Owner decision B (2026-11-23, recorded in 0024) allows an office-owned settings file for `claude` that lives outside every CLI folder and only layers over the person's settings for that session.
- Owner decision B2 (2026-12-13, decided on the owner's behalf, owner may overturn): an office-owned file or option that the office passes to a CLI for one run, and that writes zero files in the CLI's own configuration folder, does not count as touching the CLI's configuration. This is the same stance that 0024 took for `claude`. For `codex`, this change needs only command-line options and no file at all.
- The requirements describe behavior only. The plan decides how to build them, including the exact options, the sending program, the event names, and the minimum version.
- The table below holds `codex` facts. It is input to the plan, not a requirement; the plan checks each row on the installed version before it relies on it (A1). State: the public documentation and the source of the `codex` repository, read on 2026-12-13, and the installed version 0.166.0.

| Topic | `codex` fact |
|---|---|
| Hooks | `codex` runs hooks at the events `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`, `Stop`, `SubagentStart`, `SubagentStop`, `Interrupt`, `SessionEnd`, and others. Hooks are on by default (feature `hooks`, stable). A hook is a command that the CLI runs through a shell; it gets a JSON payload on its standard input with the session id, the turn id, the working folder, the event name, and event data (the prompt for `UserPromptSubmit`, the last answer for `Stop`, the tool name and input for `PermissionRequest`). There is no hook type that posts to a web address. The exit code of a hook can block a prompt or a tool. |
| Hook sources | `codex` reads hooks from the system folder, `$CODEX_HOME/hooks.json`, `[hooks]` in `config.toml`, a trusted project's `.codex` folder, plugins, managed requirements, and the per-run options (`-c` / `--config key=value`, a "session flags" layer). It discovers hooks layer by layer, so hooks of a per-run option add to the person's hooks and do not replace them. A managed policy can allow managed hooks only. |
| Hook trust | A hook that is not managed runs only when it is trusted and not turned off: its state (trusted hash, on or off) is stored in `[hooks.state]`. The state is read from the person's `config.toml` and from the per-run options, so a per-run option can carry the trust of the hooks that the same run adds. An untrusted hook makes `codex` show a review notice. `--dangerously-bypass-hook-trust` runs every enabled hook without trust, the person's untrusted project and plugin hooks included. |
| Hook timing | The default time limit of a hook is 600 seconds; a hook can set its own limit and can run asynchronously. A hook that prints nothing and ends with exit code 0 changes nothing. A `PermissionRequest` hook without a decision lets the normal approval question show. |
| Turn events | `UserPromptSubmit` fires when the CLI takes a prompt. `Stop` fires when a turn ends; it does not fire on the Escape key, on an error, or on an aborted turn. `Interrupt` fires when the person interrupts a turn, and also when a turn aborts itself (for example a hook that stops a compaction); both read as turn stopped. |
| Approval events | `PermissionRequest` fires when `codex` is about to ask for approval, for example a shell command that needs more rights. It is not documented whether it fires for a file edit approval, a question of an MCP server, or a question of the model. A hook of the person or an automatic reviewer can decide the approval before the question shows. There is no event when the person answers; `PostToolUse` fires after the tool ran. |
| Compaction | `PreCompact` and `PostCompact` fire around a compaction, with the trigger `manual` or `auto`. |
| Helper agents | Hooks of helper sub-agents carry the parent session id and an agent id. |
| Paths not taken | The `notify` option fires only at the end of a turn and replaces the person's own notify program. The TUI notifications (OSC 9 or OSC 777, type `approval-requested`) need the person's `tui.notifications` settings changed for the run. The session files under `~/.codex/sessions` hold turn events but no approval, and 0024/PB-3 forbids reading a CLI file to find the status. `CODEX_HOME` elsewhere would hide the person's configuration and sign-in. `codex app-server` and `codex exec --json` replace the interactive screen. |

## Terms

| Term | Meaning |
|---|---|
| Agent, session, office additions, status, quiet period, person input | As defined in 0001 and 0012. |
| Kind | As defined in 0053: the known CLI of an agent, from the program name of its command. |
| Exact session, estimated session, late session, report, event kind, session secret, status source, hook status | As defined in 0024. For a `codex` session, "starts with the office settings file" reads "starts with the status options". |
| Status options | The options that the office adds to the command line of one `codex` run: the office's status hooks and the trust of those hooks and no other, for that run. They hold no secret. |
| Status hook | A hook of the status options. It sends one report of its session to the office and does nothing else. |
| Codex question | Any question of `codex` that waits for the person: an approval of a command or an edit, a question of an MCP server, a question of the model, a sign-in or trust question, a hook review notice, or a plan prompt. |
| Minimum version | The lowest `codex` version for which the office adds the status options (A2). |

## User stories

### US1: The status of a `codex` agent follows its turns (Priority: P1)

The person gives a `codex` agent a prompt. When the answer is complete, the agent shows `waiting for input` within a second, and when the person interrupts the turn, too. While it waits, output alone does not move the status.

**Why this priority:** this is the core of the gap for the second CLI family of the office. Every other story builds on an exact status.

**Independent test:** start a `codex` agent. Send it a prompt. Measure the time from the end of its answer to `waiting for input`. Interrupt a second turn with Escape and measure again.

**Scenarios:**

1. Given a `codex` agent in an exact session, When the CLI takes a prompt, Then the status is `working` within 1 second, with the status source `exact`.
2. Given an open turn, When the turn ends, Then the status is `waiting for input` within 1 second, with 1 item `finished its turn` and 1 notification, as for any prompted change (0022).
3. Given an open turn, When the person interrupts it with Escape, Then the status is `waiting for input` within 1 second, with 1 item `finished its turn` and 1 notification.
4. Given an open turn, When the CLI compacts its context, Then the status stays `working` and the list shows `compacting`.
5. Given a turn that ends with an error and no stop report, When the terminal has no output for the quiet period, Then the session is late and shows `waiting for input` (0024/FR-014).
6. Given an exact session with no open turn, When the person submits work that sends no turn started report (for example a shell command of the person), Then the session follows the estimated rules until the next report, so that its output shows `working`.

### US2: Needs you and the gates know a `codex` approval (Priority: P1)

A `codex` agent asks for approval to run a command. The person sees `waiting for input` with `asks permission`, a directive is not typed into the question, and the agent does not go to sleep while it is open.

**Why this priority:** a typed directive can answer an approval question, and a sleep ends the CLI with a question open. Today only the screen check stands in the way.

**Independent test:** make a `codex` agent ask approval for a command. Check the status, the item, and the notification. Send 5 directives and wait 3 times the idle time with idle sleep on, after dismissing the item. Answer by keyboard.

**Scenarios:**

1. Given a `codex` agent working, When it or one of its helper sub-agents asks approval, Then within 1 second the status is `waiting for input`, and the item and the notification say `asks permission`.
2. Given an open permission ask, When a parent sends a directive, Then it waits in its queue and nothing is typed (0024/FR-016).
3. Given an open permission ask and idle sleep on, When the idle time has passed, Then the agent is not put to sleep, also when the person dismissed its item (0024/FR-017).
4. Given an open permission ask, When the approval was decided without the person (by a hook of the person or an automatic reviewer) and the tool ran, Then the ask ends and the status is `working`.
5. Given a Codex question that sends no permission report, When it shows, Then the screen check of 0012 still keeps office text out of it, and the session becomes late after the quiet period (0024/PB-4, 0024/FR-014).

### US3: The person's `codex` setup does not change (Priority: P1)

The person keeps his own `codex` configuration, hooks, trust decisions, notifications, approval policy, and sign-in. The office adds its hooks for one run only, and never trusts, turns on, or runs a hook of the person that would not run without it. When the hooks cannot report, or the CLI does not accept them, the agent works as before.

**Why this priority:** owner decision B2 allows per-run options only on this condition. An office that changed the person's setup, ran his untrusted project hooks, or broke the start of `codex` would cost more than it gives.

**Independent test:** add an untrusted project hook and a trusted hook of the person, both of which write a marker. Run 10 turns with and 10 without the status options. Compare the changed files and count the markers.

**Scenarios:**

1. Given a person with his own hooks and settings for `codex`, When the office starts a session, Then every hook of his runs or stays off exactly as without the office, and no file of his holds any text of the status options.
2. Given an untrusted or turned-off hook of the person or of the project, When the office starts a session, Then that hook does not run.
3. Given the person or a managed policy turned the hooks of `codex` off, or allows managed hooks only, When a session starts, Then the office does not turn them on, no report arrives, and the session stays estimated.
4. Given the office cannot be reached for a report, When a hook runs, Then the CLI's prompt, approval, and turn end are not changed, the CLI is delayed by at most 2 seconds, and the session becomes late when a turn stalls.
5. Given the agent's command already sets hooks, hook trust, or the hooks feature, or runs `codex` without its interactive screen, When a session starts, Then the office adds no option, the session is estimated, and the details say why.
6. Given a `codex` older than the minimum version, or one that does not accept the status options, When a session starts, Then the session starts without them, is estimated, and the details say why.

### US4: The person sees where the status comes from (Priority: P2)

The details of a `codex` agent show `exact`, `estimated`, or `late` with a reason, as for `claude` (0024/FR-019).

**Why this priority:** polish on top of US1 to US3.

**Independent test:** open the details of a `codex` agent with the hook status on, then off, then with a command that sets its own hooks.

**Scenarios:**

1. Given an exact `codex` session, When the person opens the details, Then they show `exact`.
2. Given an estimated `codex` session, When the person opens the details, Then they show `estimated` with the reason: hook status off, CLI too old, the CLI did not accept the status options, the command sets its own hook options or runs without the interactive screen, the options cannot be passed safely, or no report yet.

## Requirements

### ADDED

- **FR-001** (US1, US3): WHERE the hook status is on (0024/FR-024) and FR-003 and FR-005 allow it, WHEN the system starts a session of an agent of kind `codex` for the agent's own run (0024/A10), THE SYSTEM SHALL start the CLI with the status options of that session, given only as command-line options, so that the CLI adds the status hooks for that run and the options trust those hooks and no other.
- **FR-002** (US3): THE SYSTEM SHALL NOT create, change, or delete any file for the status of a `codex` session, in the CLI's folders (`~/.codex` or the folder that `CODEX_HOME` names, and the project's `.codex` folder) or anywhere else; SHALL leave every hook, hook trust, and hook state of the person in effect, so that each hook of the person, and each status hook that the person turned off, runs or stays off as without the status options; SHALL NOT give the CLI an option or an environment value that trusts, turns on, or runs any hook other than its own status hooks, skips the trust check of hooks, or turns on the hooks of the CLI; and SHALL NOT change through the status options any other setting of the CLI, such as its approval policy, sandbox, notifications, notify program, model, or `CODEX_HOME`.
- **FR-003** (US3): IF the agent's command or its office additions already set a hook, the trust or state of a hook, or the hooks feature of the CLI, or pass the option that skips hook trust, or run the CLI in a mode without its interactive screen (a subcommand other than `resume` or `fork`, or a connection to a remote server), or IF the office cannot give a status option to the CLI unchanged, so that no shell or command host that starts the CLI reads any of its characters (for example a `.cmd` program on Windows when an option holds a character that the command host reads), or cannot give each part of a status hook (its program, its session, the office's address) so that the shell that runs the hook reads it as one literal word and no value can add a key, a hook, or a trust entry to the options, THEN THE SYSTEM SHALL add no status option, SHALL treat the session as estimated, and SHALL say why in the agent's details.
- **FR-004** (US1, US2): WHILE a `codex` session runs with the status options, THE SYSTEM SHALL read its status hooks as 0024 reports of that session: the CLI taking a prompt, and a tool of the main conversation that ran, as turn started; the end of a turn and an interrupt as turn stopped; a request for approval of the main conversation or of a helper sub-agent as permission asked; and the start and the end of a compaction as compaction started and compaction ended; and SHALL ignore every other report of a helper sub-agent for the status (0024/FR-023).
- **FR-005** (US3): THE SYSTEM SHALL add the status options only for a `codex` version that it has checked, in the agent's environment, without input and without a terminal, to be at or above the minimum version and to accept the status options without a question or a notice about hooks, SHALL end the check and every process it started after 5 seconds, as 0019/FR-003 does, and MAY keep the result for one program path and version; IF the check fails, gives no answer within 5 seconds, or the CLI ends at start with a configuration error while the options were added, THEN THE SYSTEM SHALL start that session, and later sessions of that program version, without the status options, as estimated sessions, and SHALL say why in the agent's details.
- **FR-006** (US3): THE SYSTEM SHALL make each status hook read the session secret only from its own environment, send the office only the event kind and whether the report comes from a helper sub-agent, put neither the secret nor any content of the CLI's payload on the command line of any process, and end within the 2 seconds of 0024/FR-006 with the result that the CLI reads as no effect and with nothing on its output, in every case: report accepted, refused, not delivered, timed out, or its sending program missing; and THE SYSTEM SHALL make the CLI wait for each status hook, so that the reports of a session reach the office in the order of their events (0024/A2).
- **FR-007** (US1): WHEN the person submits input to an exact `codex` session with no open turn and no accepted report follows within 1 second, THE SYSTEM SHALL follow the estimated rules for that session until the next accepted report, and SHALL show `estimated` as its status source with the reason `work without a report`.

### MODIFIED

- **0001/FR-020** (US3): THE SYSTEM SHALL start each agent CLI with the user's own home folder, login environment, and CLI configuration, changed only by that agent's office additions and, for `claude`, by the office settings file of 0024/FR-001, which only adds the status hooks, for `pi`, by the one environment value that turns on its status reports (0053/FR-005), and, for `codex`, by the status options of 0057/FR-001, which only add the status hooks and their trust for that run. (modified by 0024, 0053, and 0057)
- **0024/FR-021** (US3): THE SYSTEM SHALL NOT change the status, the notifications, the items, the gates, or the sleep of a session of a CLI other than `claude`, `pi` (by 0053/FR-005), and `codex` (by 0057/FR-004); for a `pi` session, a report is a status report of 0053/FR-005, "starts with the office settings file" and "runs with the office settings file" read "starts with its status reports on" and "runs with them on", and FR-007, FR-008, and FR-010 do not apply; for a `codex` session, a report is a report of a status hook of 0057/FR-004, "starts with the office settings file" and "runs with the office settings file" read "starts with the status options" and "runs with them", FR-001 to FR-004 are replaced by 0057/FR-001 to 0057/FR-003 and 0057/FR-005, in FR-024 and A10 "make no office settings file" and "gets no office settings file" read "add no status option", and in FR-010 the end of a session revokes its secret and there is no file to delete. (modified by 0053 and 0057)
- **0024/FR-023** (US2): THE SYSTEM SHALL ignore the reports of the CLI's own helper sub-agents for the status of the agent: only the main conversation opens and closes a turn, except that for a `codex` session a permission ask of a helper sub-agent is a permission ask of the agent (0057/FR-004). (modified by 0057)
- **0024/SC-008:** For agents on `gemini`, `opencode`, and custom commands, 0 office settings files are made, 0 options are added to their command lines, and the 0001 status tests give the same results as before; for agents on `codex`, 0 office settings files are made and the only added options are the status options of 0057/FR-001. (modified by 0057)
- **0053/PB-1:** `claude`, `codex`, `gemini`, `opencode`, and other commands start, continue, name, and show their status as before, except that a `codex` session also gets the status options of 0057/FR-001. 0024/SC-008 as modified by 0057 still holds, and a Pi session also gets no office settings file. (modified by 0057)

### REMOVED

None.

### PRESERVED

- **PB-1:** The statuses stay the eight of 0001/FR-014. A permission ask of `codex` is `waiting for input` with `asks permission`, as in 0024. Every status shows as text (0024/PB-1).
- **PB-2:** The screen checks of 0012 and 0018 stay in force for every `codex` session, exact or not. A report only makes the office stricter (a permission ask, a compaction) or faster (a turn stop), never skips a screen check (0024/PB-4).
- **PB-3:** The office writes nothing in the CLI's configuration files and folders, and reads no file of the CLI to find the status, the person's `codex` configuration included (0001/FR-021, 0024/PB-3). The session files of `codex` are read only to find the CLI's session id, as before (0001).
- **PB-4:** Start, continue, stop, sleep, wake, and the session id of `codex` work as before (0001/FR-024, 0001/FR-025, 0018). A continued or woken session gets new status options and a new secret (0024/PB-8).
- **PB-5:** `gemini`, `opencode`, Pi, and other commands keep their status rules (0024/FR-021 as modified, 0053).
- **PB-6:** The session secret stays out of every command line, view, log, and the database (0024/FR-007). The status options hold no secret.

## User experience

No new view. The office-wide hook status switch of 0024/FR-024 also covers `codex`, and its description names `codex` next to `claude` and Pi.

**Flow:**

1. The person starts or wakes a `codex` agent. It runs as before.
2. The person sends a prompt. The status shows `working`. When the answer is complete, or when he interrupts it, the status shows `waiting for input` within a second, and Needs you shows `finished its turn`.
3. The agent asks approval for a command. The list shows `waiting for input` with `asks permission`; Needs you shows 1 item and 1 notification.
4. The person answers by keyboard. The status shows `working`.
5. In the details, the status source reads `exact`, or `estimated` or `late` with a reason.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Exact, working | `working`; status source `exact`. | FR-004, 0024/FR-011 |
| Exact, turn done or interrupted | `waiting for input` within 1 s; item `finished its turn`. | FR-004, 0024/FR-012 |
| Exact, permission ask | `waiting for input` with `asks permission`; no directive typed; no sleep. | FR-004, 0024/FR-013, 0024/FR-016, 0024/FR-017 |
| Exact, compacting | `working` with `compacting`. | FR-004, 0024/FR-020 |
| Late | Quiet-period status; source `late`, reason `no report for a stalled turn`. | 0024/FR-014 |
| Estimated | As today; source `estimated` with the reason. | FR-003, FR-005, FR-007, 0024/FR-019 |
| Empty, loading, server not reachable, unauthorized | As in 0001. | 0001/FR-026, 0001/FR-027 |

**Design:** no design is needed; the texts are those of 0024 plus the reasons of US4.

**Accessibility:** unchanged from 0024: status source, `asks permission`, and `compacting` are text, never color alone, and are read by a screen reader with the row.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Status options of a session | The hooks and their trust that the office adds to one `codex` run. | session, the event kinds they report | One per exact-capable `codex` run. Live only on that run's command line; never stored as a file. |
| Option check result | Whether one `codex` program accepts the status options. | program path, version, accepted or not, reason | Kept by the office at most per program path and version (FR-005). Holds no secret. |
| Hook state of a session, session secret, report | As in 0024. | As in 0024. | As in 0024. |

## Success criteria

- **SC-001:** On each of Linux, macOS, and Windows, in 20 turns of a real signed-in `codex` agent, 20 of 20 changes to `waiting for input` show within 1 second of the end of the answer, and 20 of 20 changes to `working` show within 1 second of the prompt.
- **SC-002:** On each of Linux, macOS, and Windows, in 10 turns that the person interrupts with Escape, 10 of 10 show `waiting for input` within 1 second with the item `finished its turn`.
- **SC-003:** On each of Linux, macOS, and Windows, in 10 command approval questions of a real `codex` agent (5 of the main conversation, 5 of a helper sub-agent), 10 of 10 show `asks permission` within 1 second, 0 of 50 directives sent during the questions are typed, and with idle sleep on, 0 sleeps occur in 3 times the idle time, also when the person dismissed the item.
- **SC-004:** 10 sessions of each start kind (new, continue, wake, task session) with the status options and 10 control sessions without them change the same set of files under `~/.codex` (or `CODEX_HOME`) and the project's `.codex` folder; 0 of those files hold any text of the status options or their trust; the office makes 0 files for the status options.
- **SC-005:** With one untrusted project hook, one untrusted hook of the person, and one hook that the person turned off, each of which writes a marker, 0 markers are written in 10 turns with the status options; with one trusted hook of the person, 10 of 10 turns write its marker, with and without the options.
- **SC-006:** With the office's listener unreachable, 10 of 10 turns finish, no hook delays the CLI by more than 2 seconds, the prompt, the approval question, and the turn end are unchanged in 10 of 10 turns, 0 persistent hook lines are left in the `codex` transcript, and the status follows the quiet period.
- **SC-007:** With the hook status off, with `codex` older than the minimum version, and with a command that sets its own hook option or runs `codex exec`, 100% of sessions are estimated with the matching reason, and 0 status options are added.
- **SC-008:** With hooks turned off in the person's `codex` configuration or by a managed policy, 100% of sessions stay estimated with the reason `no report yet`, 0 status hooks run, and the person's setting is unchanged.
- **SC-009:** 20 sessions of a real `codex` with the status options show 0 notices or questions about hooks. With a `codex` that rejects the options, 10 of 10 starts run, as estimated sessions with the reason.
- **SC-010:** A test prompt with a unique marker text runs through 10 turns on Linux and Windows. The marker and the secret are in 0 rows of the office's stored data, 0 lines of its log, and 0 command lines of the CLI and of every process that a status hook starts, sampled during the turns.
- **SC-011:** With the office installed under a folder whose name holds a space, `'`, `$`, `&`, and `%`, on Linux and on Windows, 10 sessions run 0 other commands, and each is exact or estimated with the reason.
- **SC-012:** In 10 turns with a compaction, 10 of 10 show `compacting` while it runs, and in 10 approvals decided by a hook of the person, 10 of 10 show `working` within 1 second after the tool ran.
- **SC-013:** In 10 shell commands of the person in an exact session with no open turn, 10 of 10 show `working` while their output runs and `waiting for input` within the quiet period plus 1 second after it ends.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| No report yet, for example while `codex` asks to trust the folder or to sign in. | Empty | Estimated session (0024/FR-015); the screen checks guard the question. |
| An approval kind for which `codex` sends no permission report (an edit, an MCP question, a model question, a plan prompt). | Boundary | The turn stays open with no output; after the quiet period the session is late and shows `waiting for input`; the screen check of 0012 keeps office text out (US2 scenario 5, A4). |
| A hook of the person or an automatic reviewer decides an approval after the permission report. | Boundary | The ask ends when the tool ran (FR-004); the notification was already sent. |
| A turn ends with an error, so no stop report comes. | Failure | The session becomes late after the quiet period (0024/FR-014, A3). |
| The person interrupts with Ctrl+C instead of Escape. | Boundary | Read as an interrupt if the CLI reports it; otherwise the late rule applies (A1). |
| The person answers an approval by keyboard. | Concurrent | The ask ends at the first person input (0024/FR-013, 0024/A5). |
| A helper sub-agent of `codex` asks approval. | Concurrent | `asks permission` for the agent (FR-004). |
| A helper sub-agent stops or compacts. | Concurrent | No change of the agent's status (FR-004, 0024/FR-023). |
| A compaction starts after the turn ended. | Boundary | As in 0024: `working` with `compacting`, then `waiting for input` with `finished its turn` (0024/FR-012). |
| The person submits a slash command or a shell command that sends no report. | Boundary | Estimated rules until the next report (FR-007). |
| The person has his own hooks in `~/.codex/hooks.json` or `config.toml`. | Boundary | They run as before, next to the status hooks (FR-002). |
| The person turns the office's status hooks off in the hook manager of `codex`. | Boundary | They stay off; the session stays estimated with `no report yet` (FR-002). |
| The project has an untrusted `.codex/hooks.json`. | Unauthorized | It does not run; the office never skips the trust check (FR-002). |
| A managed policy allows managed hooks only, or the person set the hooks feature off. | Failure | No report arrives; the session stays estimated (FR-002, SC-008). |
| The command is `codex exec`, `codex app-server`, or uses `--remote`. | Boundary | No status option; estimated; the details say why (FR-003). |
| The command already passes `-c hooks...`, `--enable hooks`, `--disable hooks`, or the option that skips hook trust. | Boundary | No status option; estimated; the details say why (FR-003). |
| The command holds `--` or a prompt argument. | Boundary | The office places its options where the CLI reads them as options, or, if it cannot, adds none and says why (FR-003). |
| On Windows the program is `codex.cmd` and an option holds a character that the command host reads. | Unauthorized | No status option; estimated; the details say why (FR-003). |
| The office program path holds a space, a quote, `$`, `&`, or `%`. | Unauthorized | Each part reaches the hook's shell as one literal word, or no option is added (FR-003, SC-011). |
| The `codex` version check hangs. | Failure | It ends after 5 seconds; no status option; estimated (FR-005). |
| A `codex` update rejects the options, or shows a hook review notice for them. | Failure | The check of FR-005 fails, or the start ends with a configuration error: that session and later sessions of that version start without the options, estimated, with the reason. |
| The office's listener is not reachable when a hook runs. | Failure | The hook ends within 2 seconds with no effect; the session becomes late when a turn stalls (FR-006). |
| A process of the same user, or a tool of the CLI, reads the secret from the CLI's environment and sends a false report. | Unauthorized | It changes only the displayed status of that session; the screen checks stay (0024/A3). |
| A status hook runs longer than 300 ms, for example while the listener is unreachable (up to 2 s, FR-006). | Boundary | `codex` shows it in its hook activity summary and the person may see that line; this is accepted. Each status hook sets a `codex` time limit above its own 2 seconds, so that `codex` never records it as failed and leaves no hook line in its transcript (SC-006). |
| The hook status setting changes while `codex` runs. | Concurrent | The change applies from the next session start (0024/FR-024). |

## Assumptions

- **A1:** The `codex` facts of the Context table come from documentation and source and are checked by the plan on the installed version, in a hands-on run on Linux, macOS, and Windows: per-run hooks add to the person's hooks; per-run trust covers exactly the office's hooks and shows no review notice; the person's untrusted and turned-off hooks stay off; hooks run outside the CLI's sandbox, inherit the CLI's environment (so the secret reaches them), and can reach the office on the same machine; the events of FR-004 fire, including for helper approvals and for an interrupt by Ctrl+C; every prompt fires a turn started report; and `codex` prints no output while an unreported question waits. Where a fact is wrong, the session is estimated or late and the fallback of 0024 holds. The plan may name the secret variable so that the CLI's tool environment rule leaves it out of the tools' environment, and checks that its name is not on the list of variables that `codex` does not pass on to hooks, and that the secret still reaches each status hook. The state key of a hook of the status options is its position (event, group, handler), not its content, so a stored choice of the person for that key applies to whatever hook sits there: the office keeps its status hooks in a fixed order across versions, sets only the trusted hash of each (never on or off), and a stored off for that key keeps the hook off, as FR-002 requires.
- **A2:** The minimum version is the lowest `codex` release that has hooks on by default, all events of FR-004 including the interrupt, and trust read from per-run options. The plan fixes the number from the release notes and checks it on the installed version (0.166.0 has them).
- **A3:** `codex` reports no failed turn. A turn that ends with an error turns the session late after the quiet period, so its item says "quiet" and not "its turn ended with an error". This is accepted.
- **A4:** The permission report covers command approvals for certain; other Codex questions may send none. They are guarded by the screen check of 0012 and by the late rule, as today.
- **A5:** An interrupt (by the person or by a turn that aborts itself) ends the turn at once, which is better than the late rule that 0024 uses for `claude`. The item says `finished its turn`.
- **A6:** The office-wide hook status switch of 0024/FR-024 covers `codex`; there is no separate switch and no per-agent switch.
- **A7:** The status hook needs a program that sends the report; the plan chooses it. It must work on Linux, macOS, and Windows, and must not need anything that the person did not install with the office.
- **A8:** The 2-second limit, the 64 KiB size, and the 50 reports per second of 0024 apply unchanged. A turn with many tools stays within 50 reports per second.
- **A9:** Windows sessions whose options cannot be passed safely (FR-003) are estimated with the reason. This is accepted.

## Out of scope

- Exact status for `gemini` and `opencode`. Each needs its own change.
- Reading which command an approval is for, or any prompt or answer text (0024/FR-009).
- Answering a Codex question for the person, or any decision through a hook.
- Using the TUI notifications, the `notify` program, or the session files of `codex` for the status (Context, paths not taken).
- Tool-use events for spend limits and token counts of `codex`. FR-004 reads a tool that ran only to end a permission ask.
- A `turn failed` signal for `codex` (A3).

## Clarifications

### Session 2026-12-13

- Q: Does an office-owned option that the office passes to `codex` for one run count as touching the CLI's configuration (owner decision B2)? Answer: No, when it writes zero files in the CLI's folders; the same stance as 0024 for `claude` (FR-001, FR-002). Decided on the owner's behalf, owner may overturn.
- Q: May the office pass the option that runs hooks without trust, so that its hooks need no trust entry? Answer: No. That option would also run the person's untrusted project and plugin hooks. The office passes the trust of its own hooks only, for that run (FR-002). Decided on the owner's behalf, owner may overturn.
- Q: When the person turned the hooks of `codex` off, or turned the office's hooks off in the hook manager, does the office turn them on? Answer: No; the person's setting wins and the session is estimated (FR-002, SC-008). Decided on the owner's behalf, owner may overturn.
- Q: Does an interrupt end the turn at once? Answer: Yes, it is read as turn stopped (FR-004, A5). Decided on the owner's behalf, owner may overturn.
- Q: Should the office use the TUI notifications or the `notify` program as an extra source for approvals? Answer: No; both change settings of the person for the run, and `notify` replaces his own program (Out of scope). Decided on the owner's behalf, owner may overturn.
- Q: Does an approval question of a helper sub-agent show `asks permission`? Answer: Yes; it waits for the person in the agent's own terminal, and a permission report only makes the office stricter (FR-004). This differs from 0024, where helper reports are ignored. Decided on the owner's behalf, owner may overturn.
- Q: Is there a separate switch for `codex`? Answer: No; the switch of 0024/FR-024 covers it (A6). Decided on the owner's behalf, owner may overturn.

## Deviations

- **Version range (A2, FR-005).** `codex` 0.178.0 passed the hands-on checks, but it adds the option `--env` and the flag `--cloud`, which the argument scan does not know. So the highest checked version, `CHECKED_UP_TO`, stays 0.166.0. A newer `codex` is estimated with a reason until an office release raises it. A release inside the range that no check ran on is trusted.
- **Generated commands.** The plan names 200 generated person commands for the whole-difference test. The test runs 40, because each command costs two real starts and 200 took 500 to 750 seconds on a CI runner, which pushed the job past its time limit. The generator and the checks are the same.
- **Open T1 checks.** The Windows check (g), the macOS runs, the managed requirements file of (f), and the office reader of (i) are open. They are not passed.
- **Windows (A9).** The check (g) is open, so the system rule R16 stays: every Windows `codex` session is estimated with a reason. The shell that `codex` uses for a hook on Windows is PowerShell or `%COMSPEC%`, and a test cannot tell which one. The npm `codex.cmd` case is estimated for the same reason.
- **Limit of SC-009 (A1).** The check of FR-005 runs offline and cannot see a hook review notice. SC-009 holds for the checked versions only. A `codex` release inside the range that no check ran on is trusted, and a notice there shows only at run time.
- **Task runs (FR-005).** A task run or reopen of 0052 that ends early with the status options is not restarted, because a restart gets a new run id that 0052 refuses. Its directive is withdrawn with "codex did not accept the status options, so send the task again". The next start of that agent runs without the options. A reopen gets one more try without options before 0052 marks the session as not reopenable. The office keeps "not accepted" for that release when that start without the options lives on for 5 seconds, as for a retried run.
- **DV-1.** No retry-window hold was built; a new `codex` task is already held until its first line, so the retried run keeps its session id.
- **DV-2.** The stop of a run whose retry waits uses a default method of the existing terminal host port, not a new port.
- **DV-3.** The retry sets the one-time mark of the option gate itself, and a failed retried start clears it again.
- **DV-4.** `agent.new_task` and `session.continue` take a waiting retry through the restart stop, which records `stopped` before their start.
- **DV-5.** The host tests cover a new start, a continue, the cache after the retried run lives on, and the client refusal. The owner and timing cases (a start, stop, sleep, delete, or server stop between the exit and the retry, a slow bridge, the order lock during the checks) have no host test. Unit tests cover the registry of pending retries, the check that the retry still belongs to the latest running run, the stop of a waiting retry by a delete, and the gate; the rest is open.
- **Wording (FR-005).** The text of FR-005 and of the failure row says "configuration error". The trigger is any non-zero exit of a run with the options inside 5 seconds that has no report and no input. The living spec and the README say "an early non-zero exit".
- **L5 (R6 and R12).** The argument scan matches the literal key `hooks`. A key that the person writes with a TOML escape gives the reason R12 and not R6. Only the reason is wrong.
- **L6 (late reports).** A late report of an earlier run can make a new run, whose hook session is not bound yet, exact. The window is milliseconds.
- **L7 (report time).** The time of a report is the time the bridge applied it, and it is compared with the time of the submit. The grace of 1 second equals the wait of the sender for its payload.
- **N3 (wake and retry).** A retried run that fails inside the check period of a wake that the person joined makes the fall back meet a changed agent (`Conflict`), so the wake reports "continued" while the agent is failed. Only the person's join and a second early failure together cause it.
- **N5 (store read error).** A store that cannot be read when the retry starts drops the pending retry and leaves the agent with a running status and no child. It needs a disk failure, which raises the storage alert.
- **Verdict timing (FR-005).** "Not accepted" for a release after a task run is kept when the start without the options ends or is replaced by another start, not at 5 seconds, so another agent of that release may get the options in between and retry once.
- SC-001, SC-002, SC-003 open on macOS and Windows, owner sign-off at ship.
