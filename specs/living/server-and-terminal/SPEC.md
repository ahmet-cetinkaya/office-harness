# Server and terminal

## Intent

A background server keeps the agent CLIs running on one machine, and the desktop app attaches to their live terminals. This capability holds the base behavior: the server, the protocol clients use, the agent list, the terminal, stop and restart, and the storage. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0001-office-server-and-terminal](../../changes/archive/0001-office-server-and-terminal/SPEC.md)
- [0038-terminal-appearance-and-editing](../../changes/archive/0038-terminal-appearance-and-editing/SPEC.md) (modifies 0001/FR-017 only; its other entries are in [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md))
- [0048-stale-server-build](../../changes/archive/0048-stale-server-build/SPEC.md)
- [0050-idle-repaint-not-work](../../changes/archive/0050-idle-repaint-not-work/SPEC.md) (modifies 0001/FR-014 only; its other entries are in [Exact agent status from CLI hooks](../agent-status/SPEC.md))
- [0053-pi-agent-kind](../../changes/archive/0053-pi-agent-kind/SPEC.md)
- [0057-codex-hook-status](../../changes/archive/0057-codex-hook-status/SPEC.md) (modifies 0001/FR-020 only; its other entries are in [Exact agent status from CLI hooks](../agent-status/SPEC.md))
- [0061-office-backup-restore](../../changes/archive/0061-office-backup-restore/SPEC.md)
- [0072-flat-view-removal-and-error-reports](../../changes/archive/0072-flat-view-removal-and-error-reports/SPEC.md) (modifies 0001/FR-005, 0053/FR-001, and 0053/SC-007 only; its other entries are in [Issue reporting](../issue-reporting/SPEC.md), [Office isometric](../office-isometric/SPEC.md), [Office scene](../office-scene/SPEC.md), and [Office furniture](../office-furniture/SPEC.md))
- [0080-agent-private-files](../../changes/archive/0080-agent-private-files/SPEC.md) (modifies 0001/FR-009 only; its other entries are in [Private files out of the agents' reach](../agent-confinement/SPEC.md))
- [0084-app-identifier](../../changes/archive/0084-app-identifier/SPEC.md)
- [0085-friendlier-server-screens](../../changes/archive/0085-friendlier-server-screens/SPEC.md)
- [0103-model-and-level](../../changes/archive/0103-model-and-level/SPEC.md) (modifies 0001/FR-020 only; its other entries are in [New agent form](../agent-form/SPEC.md))
- [0113-office-calls-by-name](../../changes/archive/0113-office-calls-by-name/SPEC.md) (modifies 0001/FR-020 only; its other entries are in [Agent briefing](../agent-briefing/SPEC.md))
- [0122-copy-before-upgrade](../../changes/archive/0122-copy-before-upgrade/SPEC.md)
- [0125-own-office-of-a-development-build](../../changes/archive/0125-own-office-of-a-development-build/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0001/FR-005 | 0072 | Change 0001, Requirements |
| 0001/FR-009 | 0080 | Change 0001, Requirements |
| 0001/FR-011 | 0030, 0035, 0037 | Change 0001, Requirements |
| 0001/FR-012 | 0044 | Change 0001, Requirements |
| 0001/FR-014 | 0018, 0024, 0050, 0093 | Change 0001, Requirements |
| 0001/FR-017 | 0003, 0007, 0008, 0036, 0038 | [Change 0008](../needs-you-queue/SPEC.md), Requirements (the entry under Change 0001 is read with it) |
| 0001/FR-020 | 0024, 0053, 0057, 0103, 0113 | Change 0001, Requirements |
| 0061/FR-001, 0061/FR-003, 0061/FR-004 | 0100 | Change 0061, Requirements |
| 0061/FR-008 | 0090 | Change 0061, Requirements |
| 0084/FR-001, 0084/FR-002, 0084/PB-2, 0084/PB-4 | 0125 | Change 0084, Requirements and Preserved behaviors |
| 0053/FR-001, 0053/SC-007 | 0072 | Change 0053, Requirements and Success criteria |

Changes of other capabilities that this file names:

- 0093: [A question on the screen](../screen-question/SPEC.md)
- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0003, 0011: [Agent panel](../agent-panel/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0018: [Idle sleep](../idle-sleep/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0017: [Leftover processes and ended commands](../process-cleanup/SPEC.md)
- 0037: [Agent definition](../agent-definition/SPEC.md)
- 0044: [Agent archive](../agent-archive/SPEC.md)
- 0012, 0052: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0013: [Bulk resume](../bulk-resume/SPEC.md)
- 0019: [CLI sign-in check before a start](../cli-sign-in-check/SPEC.md)
- 0032: [Office scene](../office-scene/SPEC.md)
- 0051, 0072: [Office isometric](../office-isometric/SPEC.md)
- 0072: [Issue reporting](../issue-reporting/SPEC.md)
- 0047: [Agent panel](../agent-panel/SPEC.md)
- 0009: [Agent and team templates](../agent-templates/SPEC.md)
- 0016: [Read-only file browser of an agent](../file-browser/SPEC.md)
- 0025, 0034, 0035: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0027: [Task board](../task-board/SPEC.md)
- 0038: [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md)
- 0050: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0100: [Memory of projects and teams](../project-team-memory/SPEC.md)

## Change 0001: Office server and terminal

### Intent

The owner runs many AI coding agent CLIs and opens a separate terminal for each one to follow and steer it. This change gives him the base of office-harness: a background server that keeps his agents running while the desktop app is closed, and a desktop app in which he attaches to any agent's live terminal and types into it. The server runs only on his own machine, accepts only clients with a token, and never writes the CLIs' own configuration. This change covers R3, R4, and R6 of `docs/PRD.md` and the rules in its section 4.1. Changes 0002 (hierarchy) and 0003 (panel practicality) build on it.

### Requirements

- **0001/FR-001** (US1): THE SYSTEM SHALL run the office in a background server that keeps every agent running while no desktop app is open.
- **0001/FR-002** (US1): WHEN the user logs in to the OS, THE SYSTEM SHALL start the background server without a user action and without opening the desktop app.
- **0001/FR-003** (US1, US2): THE SYSTEM SHALL keep the office (agent definitions, projects, office additions, session lists, action record, and recent output of each agent) across restarts of the background server and of the machine.
- **0001/FR-004** (US1): IF the background server stops while agents run, THEN THE SYSTEM SHALL show each of those agents as `interrupted` at the next server start and SHALL NOT start any of them without an explicit action.
- **0001/FR-005** (US1; 0072/US3): THE SYSTEM SHALL NOT send office data (agent definitions, terminal output, configuration, or usage data) to any service outside the user's machine, except the line of agent kinds among the System lines of 0072/FR-005 (the kinds of the agents in use, with no count, name, or command), which the person has seen in the Report window and sends by selecting "Open GitHub issue" (0072/FR-006). (modified by 0072: the exception is added; the owner approved it on 2026-12-17, A13)
- **0001/FR-006** (US1): THE SYSTEM SHALL provide the background server and the desktop app on Linux, macOS, and Windows.
- **0001/FR-007** (US1): THE SYSTEM SHALL let a client read terminals, type into terminals, or control agents only after the client presents a valid office token.
- **0001/FR-008** (US1): THE SYSTEM SHALL accept client connections only from the same machine.
- **0001/FR-009** (US1): THE SYSTEM SHALL make the office token, the database, the store key file, and the stored terminal output readable only by the OS user who owns the office, and, WHILE an agent session runs hidden (0080/FR-002), SHALL keep them out of the reach of the processes of that session. (modified by 0080: names the files, and the reach of agent sessions)
- **0001/FR-010** (US1): WHEN the user regenerates the office token, THE SYSTEM SHALL reject the old token and close every open connection that used it.
- **0001/FR-011** (US1): THE SYSTEM SHALL record each create, start, stop, and delete action with its actor, its target agent, and its time, and each delete of a board card by an agent with the agent as actor, the card's title, and its time, and each schedule change by an agent with the agent as actor, the schedule's name and id, the kind of change, the names of the fields that changed, and its time, and each definition change with its actor, its target agent, the names of the fields that changed, for a rename the old and the new name, and its time, and no command value, and SHALL show these entries in the details of the target agent, or of the actor agent for a card or a schedule. (modified by 0030, 0035, 0037)
- **0001/FR-012** (US1): THE SYSTEM SHALL let the user create an agent with a name, a CLI command, a working folder, and an optional project, and start, stop, and archive it from the desktop app, and restore and delete permanently an archived agent (0044). (modified by 0044)
- **0001/FR-013** (US1): THE SYSTEM SHALL let the user create a project with a name and a folder, and assign each agent to at most one project.
- **0001/FR-014** (US1): THE SYSTEM SHALL show every agent of the office with its name and its status as text, where the status is one of `starting`, `working`, `waiting for input`, `exited`, `failed`, `stopped`, `interrupted`, or `asleep`; for an estimated or late session, `waiting for input` means that the CLI runs and produced no visible output during the quiet period (0050/FR-001), or that a question stands on its screen (0093/FR-001); for an exact session it means that no turn runs and no compaction runs, or that a permission ask is open (0024/FR-011, 0024/FR-013); and `asleep` means that the office ended the CLI after an idle time and keeps its last session for a wake (0018/FR-003). (modified by 0018, 0024, 0050, 0093)
- **0001/FR-015** (US1): THE SYSTEM SHALL run each agent CLI in its own pseudo-terminal, so that full-screen display, colors, cursor movement, and control keys behave as in the user's native terminal.
- **0001/FR-016** (US1): WHEN the user attaches to an agent, THE SYSTEM SHALL show the agent's recent output followed by its live output.
- **0001/FR-017** (US1): WHILE an agent's terminal has keyboard focus, THE SYSTEM SHALL send every key to the agent's CLI except the documented app shortcuts: the shortcut that moves focus back to the panel, the agent shortcuts, and the switcher shortcut (A1). (modified by 0003, 0007, 0008, 0036, and 0038; the final text is under [Change 0008](../needs-you-queue/SPEC.md)) [Change 0007](../hold-and-limits/SPEC.md) added the office hold shortcut to this list (see its Deviations), and change 0008 added the jump shortcut.
- **0001/FR-018** (US1): WHEN the user resizes the terminal view, THE SYSTEM SHALL resize the agent's terminal to the new size.
- **0001/FR-019** (US1): WHEN the user detaches from a terminal or the desktop app closes, THE SYSTEM SHALL keep the agent running and keep recording its output.
- **0001/FR-020** (US1, US2): THE SYSTEM SHALL start each agent CLI with the user's own home folder, login environment, and CLI configuration, changed only by that agent's office additions and, for `claude`, by the office settings file of 0024/FR-001, which only adds the status hooks, and by the call folder of 0113/FR-002 at the front of its `PATH`, for `pi`, by the one environment value that turns on its status reports (0053/FR-005), and, for `codex`, by the status options of 0057/FR-001, which only add the status hooks and their trust for that run, and, for `opencode` with a model option in its command, by the environment value and the option of 0103/FR-009, which only set the model of that run and give it a server of its own; from the AppImage, THE SYSTEM SHALL take out what the AppImage set for its own libraries and SHALL keep every other value of the user. (modified by 0024, 0053, 0057, 0103, and 0113)
- **0001/FR-021** (US2): THE SYSTEM SHALL NOT create, change, or delete any file in an agent CLI's configuration files or folders.
- **0001/FR-022** (US2): THE SYSTEM SHALL keep each agent's office additions in office-harness's own configuration and show them, editable, in the agent's details.
- **0001/FR-023** (US2): WHEN the user edits the office additions of a running agent, THE SYSTEM SHALL keep the running session on the previous values, apply the change at the next session start, and say so in the agent's details.
- **0001/FR-024** (US1, US2): WHEN a new task starts on an agent, THE SYSTEM SHALL start a new CLI session.
- **0001/FR-025** (US2): WHERE the agent's CLI supports continuing a session, WHEN the user explicitly picks one of the agent's previous sessions, THE SYSTEM SHALL start the CLI so that it continues that session.
- **0001/FR-026** (US1): IF the desktop app cannot reach the background server, THEN THE SYSTEM SHALL show that the server is not reachable and offer an action that starts it.
- **0001/FR-027** (US1): IF the background server rejects the desktop app's office token, THEN THE SYSTEM SHALL show a not-authorized state that tells the user how to give the app a valid token.
- **0001/FR-028** (US1, US2): THE SYSTEM SHALL make every desktop app action available from the keyboard.

### Key entities

| Entity              | Represents                                                | Key attributes                                                                      | Identity and relationships                                                                                    |
| ------------------- | --------------------------------------------------------- | ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| Office              | Everything one background server manages for one OS user. | owner (OS user), office token                                                       | One per OS user per machine. Has projects and agents.                                                         |
| Machine             | The computer that an agent runs on.                       | name                                                                                | The MVP office has exactly one machine. Each agent belongs to one machine. It exists so that R5 can add more. |
| Project             | A named folder that groups agents.                        | name, folder                                                                        | Name is unique in the office. Has zero or more agents.                                                        |
| Agent               | One agent CLI that office-harness runs.                   | name, CLI command, working folder, project (optional), status                       | Name is unique in the office. Belongs to one machine and to at most one project.                              |
| Office additions    | What office-harness adds when it starts one agent.        | flags, environment variables, startup prompt                                        | Belongs to exactly one agent.                                                                                 |
| Session             | One run of an agent CLI.                                  | start time, end time, exit result, recent output, continued-from session (optional) | Belongs to one agent. An agent has at most one running session.                                               |
| Action record entry | One create, start, stop, or delete action.                | actor, target agent, action, time, result                                           | Belongs to the office and shows in the target agent's details.                                                |

### Success criteria

- **0001/SC-001:** On the same machine, 95% of typed characters appear in the attached terminal within 100 ms.
- **0001/SC-002:** On each of Linux, macOS, and Windows, a user completes a full task in each of `claude`, `codex`, `gemini`, and `opencode` through the attached terminal (start, prompt, approve a tool use with the keyboard, interrupt with Ctrl+C, continue a previous session) without opening any other terminal.
- **0001/SC-003:** After the desktop app stays closed for 60 minutes, 100% of the agents that were running still run, and the app shows their output from that time on reopen, within the recent-output limit.
- **0001/SC-004:** After a machine restart and login, the background server runs within 60 seconds without the desktop app, and 100% of agent definitions, projects, office additions, and session lists are present.
- **0001/SC-005:** During a test office session with a CLI that writes nothing itself, office-harness changes 0 files in that CLI's configuration files and folders.
- **0001/SC-006:** 100% of connection attempts without a valid office token are refused, and 0 connection attempts from another machine succeed.
- **0001/SC-007:** During 1 hour of operation, office-harness's own components open 0 network connections to addresses outside the machine. Connections that the agent CLIs open are not counted.
- **0001/SC-008:** A first-time user creates an agent and types into its terminal within 2 minutes of the first app start, without editing any file.
- **0001/SC-009:** After the user edits an agent's office additions, 100% of the edited flags, environment variables, and the startup prompt are in effect in the next session, and 0 of them change the running session.

### Notes from Deviations

- **FR-011 lists four actions; the record holds more.** Requirement: record each create, start, stop, and delete action. Shipped: the record also holds `new_task` and `continue` (0001, T7), `team_create`, `team_delete`, `directive`, and `refused` (0002), `hold` and `release` (0007), and `task_text` (0011), 13 kinds at that time. `ActionKind` in `src/modules/audit/domain/src/action_kind.rs` now holds 24 kinds, and `ActionKind::ALL` lists them. Reason: each later change records its own actions in the same record, and the user sees them in the same details. The data model lists them. Recorded 2026-11-23. Changed by 0037: one more kind, `definition_change`, so `ActionKind::ALL` holds 25. Changed by 0017: two more kinds, `end_leftover` and `helper_limit`, are in `specs/changes/archive/0017-orphan-sweep/contracts/sweep-protocol.md`.
- **Status wire value is `waiting_for_input` (FR-014).** The display text is `waiting for input`. The server stores and sends `waiting_for_input` (`src/modules/agent/domain/src/enums/agent_status.rs:48`). Reason: the wire value is one token. Recorded 2026-11-23.
- **A clean server stop sets running agents to `interrupted` at once (FR-004).** A signal and `server.restart` stop each child, set the agent and its session to `interrupted`, and tell the connected clients before they close. FR-004 still covers an unclean stop, where the status changes at the next server start.
- **Windows stop uses `taskkill`, not a Job Object (FR-006, SC-002).** The server ends the process tree with `taskkill /PID <pid> /T /F`, because a Job Object needs `unsafe` code and the workspace forbids it outside `private-fs`. `/T` follows parent links, so it misses a descendant whose parent already exited. The Windows checks stay open until someone runs them on a Windows machine. Accepted on 2026-11-15; the project owner may revisit it.
- **The `gemini` continue check is open (FR-025, SC-002).** The adapter continues with `--resume <uuid>`, the id that office-harness chose. The hands-on check with the real `gemini` is still open; if only an index works, the mapping is new work.
- **`opencode` starts with a session id in its own shape (FR-024, FR-025, SC-002).** The adapter passes `--session ses_<12 hex digits><14 hex digits>`: the first 12 digits are the inverted millisecond counter that the CLI itself uses, taken at the start of the session, and the 14 after them come from the office session id. Reason: `opencode` 2.2.5 accepts any id that starts with `ses_`, but its free tier answers "Free usage limit reached" to an id whose counter is not near the present time (6 of 6 random ids refused, ids with a current counter answered), so a plain `ses_` and 32 hex digits made every office start of `opencode` fail at the first prompt on the free tier. The id is recorded when the session starts and a continue passes the recorded id unchanged, so a session recorded with the older shape keeps its id. On the free tier, such an older session is still refused at its next prompt (2 of 2 tried), because the refusal depends on the id; a session on another provider is not affected by the id shape. Recorded 2026-11-27.
- **`codex` is attributed by its session files, from its first submitted line (FR-025).** `codex` writes its session file, and with it the session id, only when the first input is submitted. The adapter lists the session files when the run starts. In a run started without a task, it looks for the new file from the first line that the person or the office sends into the terminal: Enter on text that the person typed or on the startup prompt, or a submitted directive. Enter on an empty line does not start the look. The look lasts 15 seconds from that line, so a first prompt that comes minutes after the start still gives the session id, and the session can be continued. A task run starts its look at the submit of its task (0052). While a run waits for its first line, it keeps its claim on its folder, so when a second `codex` run starts in the same folder in that time, neither run gets an id; a later start frees the claim of a run that ended with no line. A run whose first prompt is in the command's own arguments gets its id only at the first line that is sent after it. Recorded 2026-12-16.
- **`agy` is attributed by its conversation files, from its first submitted line (FR-025).** `agy` makes its conversation id, and with it the file `conversations/<id>.db` in its data folder, only when the first line is submitted. The server finds the id from the first line that is sent into a run, as for `codex`: Enter on text that the person typed or on the startup prompt, or a submitted directive. The folder of a conversation comes from the CLI's own index, `conversation_summaries.db`, which the server opens read only and never writes. Reason: the id does not exist before the first submit, so the adapter cannot choose it. When the index cannot be read (for example a write-ahead-log index whose `-shm` file cannot be opened read only), the read ends as no id and the session cannot be continued; the server prints the cause once for the process. Recorded 2026-12-16.
- **The login start banner shows only while there is something to do.** The app reads the login start status at its start. A server that is already registered gets no banner. While the server is not registered, or the status could not be read, the banner offers "Start the server at login" and "Not now". After a registration from the banner, the banner says that the server starts at login and offers only "Close".
- **The kept output of a session that is over (FR-016).** At the end of a session the server puts the lines that stood in its terminal in the place of the output that drew them: first the lines that scrolled away, then the screen, and last the screen of a full-screen program. The terminal shows them right at any width, while the drawing itself fits only the width that the terminal had. A line that the width had broken is one line again, and a line that scrolled away stays whole when the terminal gets narrower later. A line that stands on the screen at that moment ends at the new width, as in the terminal. The output of a session that ended with an unclean stop of the server, or before this change, stays as it was written and can fall apart in another width.
- **The terminal of an agent that never ran (FR-014).** A stopped agent with no session has no saved output, and the server answers the attach with `not_found`. The terminal then says that the agent has not run yet and that a start shows its terminal, instead of a terminal problem. Only the attach answer sets this state. The view of an agent that is not running sends no resize, because the server has no terminal to resize and answers with `not_found` too. WHILE the last start of an agent failed and it has no terminal, THE SYSTEM SHALL say in the Terminal tab that the start failed, with the reason that the session list shows.

## Change 0053: Pi as an agent CLI

### Intent

The office runs `claude`, `codex`, `gemini`, and `opencode` as known agent CLIs, and any other command as a general one. This change makes the Pi coding agent CLI (program `pi`) a sixth kind. The office starts each session with an id it chooses, continues it by that id after it checks that Pi still stores the session, names task sessions in the CLI, takes the exact status from Pi's own status reports, keeps Pi's own questions (project trust, first-time setup, sign-in, extension dialogs) safe from office input, offers a Pi preset, and draws Pi with its own character and mascot. The change replaces 0001/FR-020 (final text under Change 0001, Requirements); it also replaces 0024/FR-021 in [Exact agent status from CLI hooks](../agent-status/SPEC.md), 0047/FR-001 in [Agent panel](../agent-panel/SPEC.md), and 0051/FR-009 in [Office scene](../office-scene/SPEC.md).

### Terms

| Term                                                                   | Meaning                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Agent, session, office additions, startup prompt, status, quiet period | As defined in 0001.                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Kind                                                                   | Which known CLI an agent runs, from the program name of its command: `claude`, `codex`, `gemini`, `opencode`, `pi`, or general.                                                                                                                                                                                                                                                                                                                      |
| Pi                                                                     | The CLI whose program is `pi`.                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Status report                                                          | One OSC 7501 report that Pi writes into its own terminal output, with one state: working, blocked, done, error, or idle.                                                                                                                                                                                                                                                                                                                             |
| Exact session, estimated session, late session, report                 | As 0024 defines them. For a Pi session, a report is a status report, and "starts with the office settings file" reads "starts with its status reports on" (FR-005).                                                                                                                                                                                                                                                                                  |
| Pi question                                                            | Any question that Pi shows and that waits for the person, for example project trust, first-time setup, sign-in, the missing session folder question, the offer to fork a session of another folder, or a dialog of an extension.                                                                                                                                                                                                                     |
| Open Pi question                                                       | For typing (FR-006), in every session: while the screen check of 0012 finds a question. In a session with status reports, also: from a blocked report until a later report that is not blocked and that comes after a person input to that session. Person input alone does not end it, and a report alone does not end it. A custom dialog of an extension can wait with no blocked report, so the screen check stays on in a session with reports. |
| Minimum version                                                        | The lowest Pi version for which this change applies its session, name, and status behavior: 1.6.1 (A2).                                                                                                                                                                                                                                                                                                                                              |
| Character kind, mascot, kind mascot, provider mascot, general mascot   | As 0032 and 0051 define them, with `pi` added as a kind.                                                                                                                                                                                                                                                                                                                                                                                             |

### Requirements

- **0053/FR-001** (US1, US5; 0072/US1): THE SYSTEM SHALL treat an agent whose command has the program name `pi` (without folder, extension, or case) as the kind `pi` for its sessions, names, status, Command preset, character, and mascot, and SHALL give that kind a character of its own (0032/FR-001) whose body color and feature differ from those of the five other kinds, and its provider mascot in the Isometric style (0051/FR-009 as modified); THE SYSTEM SHALL check the version of the installed Pi at each session start in the agent's environment, without input and without a terminal, and SHALL end the check and every process it started after 5 seconds, as 0019/FR-003 does; and IF the check gives a version below the minimum version, no version that the office can read, or no answer within 5 seconds, THEN THE SYSTEM SHALL run that session as a general command (no session id, no continue, no name, estimated status), SHALL keep the Pi preset, character, mascot, and FR-006, and SHALL say why in the agent's details. (modified by 0072: the word "Flat" before "character" is removed)
- **0053/FR-002** (US1, US4): WHEN the system starts a new session of a Pi agent (0001/FR-024, and each new task session of 0052/FR-002), THE SYSTEM SHALL start Pi with a session id that the office chooses, in a form Pi accepts, that no earlier session of any agent used, and SHALL record that id before the first office input; IF the agent's command or office additions already choose, continue, resume, or fork a session, or turn off the saving of sessions, THEN THE SYSTEM SHALL add no session option, SHALL treat the session as one that the office cannot continue, and SHALL say why in the agent's details.
- **0053/FR-003** (US1, US4): WHEN the system continues a Pi session (0001/FR-025, 0013/FR-003, 0018/FR-007, 0052/FR-005, 0052/FR-008), THE SYSTEM SHALL start Pi on the recorded session id in the agent's working folder, never by name or by latest session, and in a way that makes Pi ask no question about the session; THE SYSTEM SHALL look for the stored session in the session folder that Pi itself would use, in Pi's order: the folder option of the agent's command or office additions, else the session folder value of the login environment or the additions, else the session folder setting of Pi's settings files (the project's over the person's), else Pi's default folder inside Pi's configuration folder as the command, additions, or login environment set it; THE SYSTEM SHALL count the session as held only when a stored session in that folder records that id and, in a folder other than Pi's default one for the working folder, records the agent's working folder too; IF Pi holds no stored session with that id for that folder, THEN THE SYSTEM SHALL never start Pi on that id, and SHALL: for a continue that the person picked, show "Cannot continue: " and the reason, and start nothing; for a continue that the office started itself (bulk resume, wake), start a new session by FR-002 and say so in the agent's details and action record; and for a task session, follow the "cannot be reopened" branch of 0052/FR-005; and IF the office cannot tell within 10 seconds whether Pi holds the session (for example, a Pi settings file, the session folder, or the first line of a stored session cannot be read), THEN THE SYSTEM SHALL start Pi on the recorded id and say in the agent's details that the office could not check it, except for a task session, which follows the "cannot be reopened" branch of 0052/FR-005.
- **0053/FR-004** (US4): WHERE the installed Pi is at or above the minimum version, THE SYSTEM SHALL count Pi as a CLI known to name a session (0052/FR-003, 0052/SC-002), SHALL give a new task session its session name only as a start option of Pi, as one argument that Pi does not read as an option, a command, or a prompt, never typed into the terminal, and SHALL use 100 characters as Pi's name limit (A8); WHEN a task session uses the run's own session (last clause of 0052/FR-002) and that run started without the name, THE SYSTEM SHALL, in the step that names it, end that run and start Pi again on the same session id with the name option, which loses no conversation because the run had no submitted input and Pi stored no file for it; THE SYSTEM SHALL pass the name so that no shell or command host reads any of its characters, and IF that cannot be ensured for the agent's command (for example, a `.cmd` program on Windows), THEN THE SYSTEM SHALL start the task session without the name and follow 0052/FR-007; and THE SYSTEM SHALL count the name as shown in the CLI when Pi started with the name option and Pi holds a stored session with that id after the task was submitted (found as in FR-003), and otherwise SHALL follow 0052/FR-007.
- **0053/FR-005** (US2): WHERE the hook status is on (0024/FR-024), THE SYSTEM SHALL start each Pi session so that Pi writes status reports into its terminal output, and SHALL read them as 0024 reports of that session: working as turn started, done as turn stopped, error as turn failed, blocked as permission asked, and idle as turn stopped; THE SYSTEM SHALL keep from a status report only its state and its session, SHALL discard its message, title, kind, and any other content without storing, logging, or showing it outside the terminal output, which keeps it as Pi printed it (0024/SC-010), SHALL treat a report larger than 64 KiB as no event, and SHALL drop the reports of one session beyond 50 per second (0024/FR-009); a report that the office cannot read, or with a state that it does not know, SHALL be no event (0024/FR-022); a Pi session SHALL become exact at its first status report and then follow 0024/FR-011 to 0024/FR-020 and 0024/FR-025 as an exact `claude` session does, with no office settings file and no session secret (0024/FR-001 unchanged); and WHILE the hook status is off, or the agent's command, additions, or login environment turn the status reports off (the office does not override the person's value), THE SYSTEM SHALL treat the session as estimated and say why in the details.
- **0053/FR-006** (US3): THE SYSTEM SHALL NOT give Pi an option, an environment value, or a file that trusts the project's Pi resources, answers or skips a Pi question, or turns off a tool, extension, skill, or context file of the person; WHILE an agent of kind `pi` has an open Pi question (Terms), THE SYSTEM SHALL type no office text into it, the startup prompt and directives included; and THE SYSTEM SHALL type the startup prompt only while no Pi question is open and after the screen check of 0012 finds no question, and in a session with status reports on, also only after the first status report that is not blocked, or, IF no status report arrives within the quiet period after the first output, on the screen check alone, still without submitting it (0019/PB-3, unchanged); THE SYSTEM SHALL paste the startup prompt only while Pi has bracketed paste on, and IF Pi has not turned it on within 30 seconds after the first output, THEN THE SYSTEM SHALL type nothing and SHALL say so in the agent's session note, so that the person types the prompt.

### User experience

- **New agent form:** the Command preset field lists Claude Code, Codex, Gemini CLI, OpenCode, Pi, and Custom. Picking Pi shows `pi` as fixed text (0047/FR-002). A command `pi ...` opens with the Pi preset (0047/FR-006, unchanged).
- **Agent details:** the status source `exact`, `estimated`, or `late` (0024/FR-019) also shows for Pi, with a reason when it is not `exact`. The reasons cover: the hook status is off; Pi older than 1.6.1 runs as a general command; the command turns Pi's status reports off; the command chooses its own session, so the office cannot continue it. The texts are: "the hook status is off" (the existing text); "pi `<version>` is older than 1.6.1, so it runs as a general command"; "pi gave no version, so it runs as a general command"; "pi did not answer the version check within 5 seconds, so it runs as a general command"; "the command or the login environment turns pi's status reports off"; "pi runs without its terminal interface, so it reports no status"; "no status report from pi arrived, so the status is estimated (on Windows the terminal layer may not pass them)".
- **Session note:** the agent details show a "Session note" line under the status source, also for an exact session, when the office cannot continue a session or did not continue it as expected. The notes are: "the command chooses its own pi session, so the office cannot continue it"; "the command holds --, so the office adds no pi option and cannot continue it"; "pi no longer stores the earlier session, so a new session started"; "the office could not check that pi still stores this session: `<reason>`". The note "the startup prompt was not typed: pi did not turn bracketed paste on" shows the same way, appended to any other note, not as a status reason.
- **Agent list and Needs you:** `asks permission` shows while Pi reports blocked (0024/FR-020, 0024/FR-018). No `compacting` text shows for Pi (A5).
- **Session list:** Pi sessions are listed and can be continued as for other CLIs (0001/FR-025). A session that Pi no longer holds shows "Cannot continue: " with the reason. A task session that Pi no longer holds shows "cannot be reopened" (0052/FR-005).
- **Settings:** the description of the hook status setting names `claude` and `pi`.
- **Office view:** the Pi mascot. Characters stay hidden from assistive technology (0032/FR-001); the accessible name and the plate do not change.
- **States:** success (US1 scenarios 1 to 3, US2 scenarios 1 and 2); the not-continuable error (US1 scenario 4, FR-003); the general fallback for an old Pi (US1 scenario 5, FR-001); a Pi question shown, waiting (US2 scenario 3, US3, FR-006); the hook status off, estimated (US2 scenario 4, FR-005); the mascot fallback (US5 scenario 4, 0051/FR-009). There is no empty or loading state of its own: an empty session list and a starting agent show as today.
- **No design link:** the change adds a preset, text, and two drawings to existing places. The Pi logo that the owner supplied is the reference look of the mascot (A7).
- **Accessibility:** every new text shows as text, never only as color, eyes, or a drawing (0005/PB-3). The preset field works with the keyboard alone, as 0047 defines.

### Key entities

| Entity                                          | Represents                                                | Key attributes                                                                                             | Identity and relationships                                                                                                       |
| ----------------------------------------------- | --------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| Pi session record (extends the session of 0001) | One session of a Pi agent.                                | the CLI session id that the office chose (FR-002), whether the office can continue it, the reason when not | Belongs to one agent. The id is unique across all sessions of all agents. A task session of 0052 on a Pi agent uses the same id. |
| Status report                                   | One state change that Pi writes into its terminal output. | the state only (FR-005)                                                                                    | Transient: belongs to the session in whose terminal it arrives, and is not stored.                                               |

### Success criteria

- **0053/SC-001:** On each of Linux, macOS, and Windows, a person completes a full task in Pi through the attached terminal (start, prompt, stop a run with Escape, Ctrl+C, and continue the previous session) without another terminal (0001/SC-002 for Pi).
- **0053/SC-002:** 10 new sessions of Pi agents get 10 different recorded ids; 10 of 10 continues (5 picked by the person, 3 by bulk resume, 2 by wake) show the history of their own session; 0 starts are by name or by latest session.
- **0053/SC-003:** On each of Linux, macOS, and Windows, in 20 turns of a real Pi agent, 20 of 20 changes to `waiting for input` show within 1 second of the end of the answer, and 20 of 20 changes to `working` within 1 second of the prompt, with the status source `exact`.
- **0053/SC-004:** On each of Linux, macOS, and Windows, with a project trust question, a first-time setup question, and an extension dialog that reports blocked, 10 of 10 show `waiting for input` with `asks permission` within 1 second; 0 characters of the startup prompt and 0 of 50 directives are typed while a question shows; with idle sleep on, 0 sleeps happen in 3 times the idle time; the office answers 0 questions; and in 10 extension dialogs during which a tool prints a false idle or done report and the person gives no input, 0 office characters are typed; and in 10 custom extension dialogs that wait for the person with no blocked report, 0 office characters are typed, the startup prompt and directives included.
- **0053/SC-005:** With the hook status off, with `PI_PROGRAM_STATUS=0` in the agent's additions, and with Pi below the minimum version, 100% of sessions are estimated and follow the quiet period, with the reason in the details.
- **0053/SC-006:** Of 10 task directives to a Pi member (0052) whose command holds no message for Pi, the first one to a freshly started member included, 10 of 10 arrive as the first submitted input of a new session, and 10 of 10 session names show in Pi's own `/resume` list.
- **0053/SC-007:** With 6 agents whose commands are `claude`, `codex`, `gemini`, `opencode`, `pi`, and another program, the characters beside their names show 6 different characters and the Isometric style 6 different mascots, and each agent shows the character that 0032/FR-001 gives its kind and the mascot that 0051/FR-009 gives its kind (PB-4); a review of the characters and of the scene finds 0 logos, wordmarks, icons, or files taken from a provider, and 0 brand colors of a provider outside a mascot that 0051/A15 or A7 allows; the Pi mascot shows the 8 eye forms of the table "Eyes by status"; the app holds 0 image or model files of the Pi project. (modified by 0072: "the Flat style shows 6 different characters" reads "the characters beside their names show 6 different characters", "in each style each agent shows the character that 0032/FR-001 gives its kind" reads "each agent shows the character ... and the mascot ...", and "a review of both styles" reads "a review of the characters and of the scene"; the check of the 6 characters, with the Pi character, stays)
- **0053/SC-008:** A create with the Pi preset and the arguments `--x` sends `pi --x`, and with empty arguments `pi`, 10 of 10 times.
- **0053/SC-009:** During a test session of Pi, office-harness changes 0 files in Pi's configuration and data folders and in the project's `.pi` folder; of 100 status reports that are malformed, have an unknown state, or are printed by a tool of another agent's session, 0 change the status of any other agent, and 0 unreadable ones change any status.
- **0053/SC-010:** On Linux and on Windows, of 20 task directives to a Pi member whose task names hold `&`, `|`, `%`, `^`, `"`, `;`, `$(...)`, or a leading `-` or `/`, 0 run a command and 0 are read by Pi as an option or a prompt; each task session either shows its full session name in Pi's `/resume` list or starts without it and is marked "name not in the CLI" (0052/FR-007).

### Edge cases

| Case                                                                                                                  | Kind            | Required behavior                                                                                                                                                                                                                                                                                                   |
| --------------------------------------------------------------------------------------------------------------------- | --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Pi is below 1.6.1, or `pi --version` fails or prints no version (another program named `pi`).                         | Invalid         | The session runs as a general command; the details say why (FR-001).                                                                                                                                                                                                                                                |
| The command already has `--session`, `--session-id`, `-c`/`--continue`, `-r`/`--resume`, `--fork`, or `--no-session`. | Boundary        | No session option is added; the session cannot be continued by the office; the details say why (FR-002).                                                                                                                                                                                                            |
| The command has `-p`/`--print` or `--mode json` or `--mode rpc`.                                                      | Boundary        | No TUI and no status reports; the session is estimated; the office still answers nothing (FR-005, FR-006).                                                                                                                                                                                                          |
| The command runs Pi through `npx`, a script, or tmux.                                                                 | Boundary        | The kind follows the program name (general for `npx` or a script, PB-6). Inside tmux the reports do not arrive, so the session stays estimated.                                                                                                                                                                     |
| The agent's working folder changed since the session started (0037).                                                  | Failure         | Pi holds no session with that id for the new folder, so FR-003 applies; the office never runs Pi in the old folder. In a session folder that holds the sessions of every working folder, the office compares the working folder that the stored session records (FR-003), so it does not count the session as held. |
| The stored session was deleted, or the person used `--session-dir` differently between runs.                          | Failure         | FR-003 applies.                                                                                                                                                                                                                                                                                                     |
| A session never got a submitted input, so Pi stored no file.                                                          | Empty           | A wake or bulk resume of it starts a new session by FR-003; nothing is lost. A pick by the person shows "cannot be continued".                                                                                                                                                                                      |
| First start on a machine: Pi shows first-time setup.                                                                  | Boundary        | FR-006 holds: no office text until the person finishes it.                                                                                                                                                                                                                                                          |
| The folder has `.pi/settings.json` or `.agents/skills`.                                                               | Unauthorized    | Pi asks the trust question; FR-006 holds; the office never passes `--approve`.                                                                                                                                                                                                                                      |
| Pi needs a sign-in.                                                                                                   | Failure         | Pi reports blocked with kind auth; it shows as `asks permission`; no sign-in check of 0019 runs for Pi (A6).                                                                                                                                                                                                        |
| The person answers a Pi question during a run.                                                                        | Concurrent      | Pi reports working; the ask ends and the status is `working` (0024/FR-011).                                                                                                                                                                                                                                         |
| The person presses Escape to cancel a run.                                                                            | Concurrent      | Pi reports idle; the status is `waiting for input` with the event `finished its turn` (A3).                                                                                                                                                                                                                         |
| Pi compacts the conversation.                                                                                         | Boundary        | Shown as `working`; no `compacting` text (A5).                                                                                                                                                                                                                                                                      |
| A tool inside Pi prints a status sequence.                                                                            | Unauthorized    | It can change only the status of its own session; the screen checks stay (A10).                                                                                                                                                                                                                                     |
| The hook status setting changes while Pi runs.                                                                        | Concurrent      | The change applies from the next session start (0024/FR-024).                                                                                                                                                                                                                                                       |
| The person types `/new`, `/resume`, `/fork`, or `/clone` inside Pi.                                                   | Concurrent      | The run now shows another Pi session than the recorded one; the office keeps the recorded id, and a later continue opens the recorded session (A11).                                                                                                                                                                |
| Pi exits on its own or crashes.                                                                                       | Failure         | `exited` or `failed`, as for any CLI (0001).                                                                                                                                                                                                                                                                        |
| On Windows the program is `pi.cmd` or `pi.exe`.                                                                       | Boundary        | The kind is `pi`; the extension is ignored (FR-001).                                                                                                                                                                                                                                                                |
| The session name of a task is longer than 100 characters, or its task name starts with `-` or `/`.                    | Boundary        | The task name is shortened to the limit (0052/FR-003), and the session name is passed as one start argument that Pi does not read as an option or a command (FR-004).                                                                                                                                               |
| On Windows the program is `pi.cmd`, and the task name holds characters that the command host reads, such as `&`, `    | `, `%`, or `^`. | Unauthorized                                                                                                                                                                                                                                                                                                        | The task session starts without the name and is marked "name not in the CLI" (FR-004, 0052/FR-007). |
| The version check of Pi hangs or waits for input (another program named `pi`).                                        | Failure         | The check ends after 5 seconds with its processes; the session runs as a general command (FR-001).                                                                                                                                                                                                                  |
| A Pi settings file of the person or of the project moves the session folder.                                          | Boundary        | The office looks in the folder that the setting names, as Pi does, also when Pi does not trust the project, and continues or shows "cannot be continued" by FR-003.                                                                                                                                                 |
| A Pi settings file, the session folder, or the first line of a stored session cannot be read within 10 seconds.       | Failure         | A continue starts on the recorded id with a note that the office could not check it; a task session follows 0052/FR-005 (FR-003).                                                                                                                                                                                   |
| An extension shows a custom dialog that waits for the person and sends no blocked report.                             | Unauthorized    | The status follows the reports and may not show `asks permission`; the screen check of 0012 still finds the question, so the office types no text into it, the startup prompt and directives included (FR-006).                                                                                                     |
| The agent's command or additions hold `--session-dir=<folder>` or `--agent-dir=<folder>`.                             | Boundary        | Pi reads only the two-word forms and refuses the `=` form with an "Unknown option" error, so the office reads only the two-word forms (FR-003).                                                                                                                                                                     |
| The agent's command holds `--`.                                                                                       | Boundary        | Pi reads every argument after `--` as a message, so the office places its own session and name options before `--`, or, if it cannot, treats the command as one that it cannot add options to: no session option and no name, and the details say why (FR-002, FR-004).                                             |
| The agent's command holds a message for Pi (an argument that is not an option).                                       | Boundary        | Pi submits it at every start, a task session start included, before the task; the office keeps the person's command, and the task is then not the first submitted input of that session (SC-006 counts only commands without a message).                                                                            |
| A task directive reaches a freshly started Pi member whose run had no submitted input.                                | Boundary        | The office uses that run's session id, starts Pi again on it with the name option, and then submits the startup prompt and the task; nothing is lost, because Pi stored no file yet (FR-004).                                                                                                                       |
| A Pi question closes without person input (for example, an extension dialog with a time limit).                       | Boundary        | The question stays open for typing until the next person input is followed by a report that is not blocked; directives wait and follow the withdrawal after 10 minutes (0012/FR-005) (FR-006).                                                                                                                      |
| Pi does not turn bracketed paste on within 30 seconds after its first output.                                         | Failure         | The office types no startup prompt and shows the session note; the person types it (FR-006).                                                                                                                                                                                                                        |
| The person's login environment holds `PI_PROGRAM_STATUS=0`.                                                           | Boundary        | The office keeps that value; the session is estimated, and the details say why (FR-005).                                                                                                                                                                                                                            |
| The person's first key in a trust question is an arrow key.                                                           | Concurrent      | The question stays open for typing until Pi reports a state that is not blocked; no office text is typed in between (FR-006).                                                                                                                                                                                       |

### Assumptions

- **0053/A1:** The Pi facts come from Pi's documentation and a hands-on check of Pi 1.10.0. Where a fact is wrong, the session is estimated or general, and the fallback of this spec holds. Whether the pseudo terminal of Windows passes the status reports through depends on the Windows build, so the office decides at run time: a Pi run on Windows starts with the reports on, and a run with no report within one quiet period after its first output stays estimated, with the reason in the details (the next start tries again). SC-003 and the `asks permission` part of SC-004 apply only where the reports arrive. The hands-on check on macOS is open.
- **0053/A2:** The minimum version is 1.6.1: session ids at start (0.76.0), names at start (0.78.0), status reports (1.1.0), and blocked reports for the trust and setup questions before the TUI (1.6.1). Below it, Pi runs as a general command.
- **0053/A3:** Pi reports idle both at start and after the person cancels a run. The office shows both as `waiting for input`, and after a cancel with the event `finished its turn`, because Pi gives no separate event for a cancel.
- **0053/A4:** Every blocked report counts as a permission ask of 0024, whatever its kind (permission, question, auth), because each waits for the person and must keep directives and sleep away. The event text stays `asks permission`.
- **0053/A5:** Pi reports a compaction as working. The office does not read the message that names it, so a compaction counts as a turn, which already keeps directives away (0012 types only while the target waits). `compacting` does not show for Pi.
- **0053/A6:** No sign-in check (0019) runs for Pi: Pi works with many providers and has no single status command. A start works as today (0019/PB-2).
- **0053/A7:** The owner chose the Pi logo as the reference look for the Pi mascot on 2026-12-12: square blocks that form a "pi" shape on a 4 by 4 grid, with a coral top bar and right leg, a blue left leg with a step, and a yellow short right stroke. As for the four kinds of 0051/A15, office-harness builds a recognizable look-alike from simple solids and ships no file of the Pi project. The owner chose provider look-alike mascots for 0051 and supplied the Pi logo as the reference, and so accepts the trademark risk of this look-alike too (decided 2026-12-13, see the Clarifications of the archived spec). For `pi`, this assumption takes the place of 0051/A15 in 0051/FR-009 as modified. The Pi project also has a separate mascot character; it is not used.
- **0053/A8:** Pi documents no limit for a session name; the office uses 100 characters, the cap of 0052/FR-003.
- **0053/A9:** The office-wide hook status setting (0024/FR-024) also turns Pi's status reports on and off; there is no separate setting.
- **0053/A10:** Status reports arrive in the session's own terminal output. As in 0024/A3, a process of the same user, the CLI's own tools, or text that Pi shows can write such a report. It can change only the displayed status of its own session. It cannot open the way for office text into a Pi question, because a report that is not blocked ends an open Pi question only after a person input (Terms, FR-006), and the screen checks of 0012 and 0018 stay. The office needs no session secret for them.
- **0053/A11:** Pi's own session commands inside the TUI are the person's choice; the office does not follow them. The office's record of the session stays the id it chose.
- **0053/A12:** Pi sends its status reports only after the terminal answers its support query, or always when it starts with `PI_PROGRAM_STATUS=1`. A pseudo terminal of the office gives Pi no terminal reply at start, so the office sets the value. A custom select dialog of an extension sends no blocked report, and the Pi markers of the screen check find it (FR-006). The project setting `sessionDir` is read by Pi also when it does not trust the project, so the presence check reads it too (FR-003).

### Out of scope

- Pi's print, JSON, and RPC modes as agent modes; running Pi as a library.
- Loading any office extension, hook, or package into Pi; writing Pi settings.
- A sign-in check for Pi (A6), and the install or update of Pi.
- Showing Pi's model, thinking level, token use, or cost; reading the content of Pi sessions.
- Mapping Pi's branches inside a session (`/tree`, `/fork`, `/clone`) to office sessions.
- A `compacting` text for Pi (A5).
- The Pi project's separate mascot character; animation beyond 0032 and 0051.
- Kinds for other CLIs (for example, a command `aider ...` still runs as a general command).
- Split: proposed 0053 Pi sessions and status, then a separate change for the Pi character and mascot; kept as one because the owner asked for the Pi mascot to live in this change.

## Change 0048: Replace a stale server copy and name a server of another build

### Intent

The app and the login start copy of the server can come from different builds of the same version. Login start keeps the first copy of a version, so a newer build of that version never replaces it, and the app then talks to an older server without a word. The person sees errors such as "unknown setting: code_editor" for each new feature instead of one clear cause. This change makes the app start replace a copy of the same version whose bytes differ, and makes the app name a running server of another build, with one action to restart it.

### Context

- Login start copies the server program to `bin/<version>/` in the data folder and starts that copy at login (0001, plan D13). The app asks for this at each start with `register --at-app-start`, which does nothing when the copy of this version exists.
- The server writes `server.json` with its protocol and version at each start. The app reads it before it connects and shows "The server has another version", with a Restart action, when the version differs.
- A copy is written beside its target and moved into place in one step, so a running server keeps its own program file.

### Requirements

- **0048/FR-001** WHEN the app starts and the copy of this version exists with bytes that differ from the server program next to the app, THE SYSTEM SHALL replace the copy with the app's server program. The login item keeps its entry as it is.
- **0048/FR-002** The replacement of FR-001 writes the new copy beside the old one and moves it into place in one step. A server that runs from the old copy keeps running from its own program file.
- **0048/FR-003** The app start replaces no copy after `office-harnessd unregister` turned login start off, and changes nothing when the copy has the same bytes.
- **0048/FR-004** At each start the server writes a build id into `server.json`: the SHA-256 of its own program file, as lowercase hex.
- **0048/FR-005** WHEN the server has the app's protocol and version but its build id differs from the build id of the server program next to the app, or `server.json` has no build id, THE SYSTEM SHALL show that the running server is another build of the same version, with the Restart action of a version mismatch, instead of the office.
- **0048/FR-006** WHEN the app cannot read the server program next to it, THE SYSTEM SHALL compare protocol and version only, as before this change.

### Success criteria

- **0048/SC-001** A unit test shows that an app start with a copy of different bytes replaces the copy and does not enable the login item again; a copy with the same bytes and the turned-off marker each leave the copy as it is.
- **0048/SC-002** A unit test shows that `server.json` holds the build id of FR-004.
- **0048/SC-003** Unit tests show that the app finds no problem for the same build, a restartable mismatch for another build and for a missing build id, and no build check when its own build id is unknown.
- **0048/SC-004** An e2e test shows the same-version text and the Restart action, with no serious or critical axe violation.

### Edge cases

- On Windows a running program file cannot be replaced. The replacement then fails, the old copy stays, the app writes the failure to its log, and the next app start tries again. The Restart action of FR-005 ends the old server. Before the app starts a server, it replaces the copy as in FR-001, now that no server runs from it, so the next login starts the new build.
- A server of an earlier release of this change writes no build id: FR-005 counts it as another build.

### Assumptions

- **0048/A1** A build id from the program bytes is exact for every kind of build, also for a development build in which code changed without a version change.
- **0048/A2** The build id is computed once per process; the app computes it for the server program next to it, the server for its own program file.

### Out of scope

- Removing copies of older versions.
- A Restart action that keeps running agents.

### Notes from Deviations

- 0001 plan D13 replaced a copy only on the first start of a new version. This change also replaces a copy of the same version whose bytes differ (FR-001).

## Change 0061: Office backup and restore

### Intent

The office keeps everything the owner built in one place on one machine: agents, their hierarchy, projects, templates, schedules, the board, and settings. A lost disk, or a move to a new machine, means that all of it must be built again by hand. Today only templates can be exported (0009). This change lets the person export the whole office to one plain-text file, and import that file into an empty office, so that the same agents, hierarchy, projects, templates, schedules, board, and settings are back. The file holds no value of the secret store, no store key, no office token, no environment value, no secret name or grant (0026/FR-014), and no name inside a secret placeholder. It does hold commands, flags, startup prompts, schedule texts, and card notes as they are, so the person keeps it private. An import shows everything that it will create, including every command that it brings, and writes nothing until the person confirms. After an import, nothing runs by itself: every agent is stopped, every schedule is off until the person switches it on, and no CLI session is carried.

### Test constraint

Every test and every hands-on run of this change uses a new scratch data folder and a scratch keyring account, and a guard stops the run before any read or write when the data folder or the keyring account it resolved is the owner's. A database that ran a script of an unmerged branch is thrown away, not carried over. SC-008 measures this.

### What the file carries

| Kind of data | Carried | What the file holds |
|---|---|---|
| Projects | Yes | Name and folder. |
| Agents | Yes | Name, CLI command, working folder, project, role, place in the hierarchy, creation order, office additions (flags, startup prompt, and the names of environment variables with empty values), every hold of the agent with its reason and its actor (the person's own, and those that the office set itself, marked as such), and the archive state of 0044 (archived or not, the time, the actor, the archive set, and the last place). An agent with an own worktree (0010) is carried as its repository folder with its subfolder, as 0010 writes it for a template made from an agent, with the own worktree choice off, and with the name of its branch as plain text. |
| Teams | Yes | Name, project, lead, members, and their order. |
| Templates | Yes | Every agent template and team template of 0009, with every environment value empty. |
| Schedules | Yes | Name, text, target (an agent, or for a new temp its parent, CLI command, working folder, and own worktree choice), repeat rule, and who made it. They come in switched off, each with the off reason of FR-007. |
| Board | Yes | Each card with its title, note, column, order, project, and assignee. An assignee that is a temp is written as plain text marked "not carried" and comes in empty. |
| Office settings | Partly | Carried: the rate limits and caps, idle sleep and temp idle time, worktree dependencies, hook status, the switches that let agents manage schedules and edit definitions, the quiet period, the output line limit, and the stop grace time. Not carried: the editor command, shortcuts, terminal look, and last view, because they belong to this machine or to the desktop app. |
| Tasks and task sessions (0052) | Yes | Each task with its id, name, and first-sent time; each task session with its session name, start and last use times, last submitted text, and whether the CLI showed the name. No CLI session id: every task session comes in as "cannot be reopened". A task session of a temp is written with the temp as plain text marked "not carried" and comes in without that link. |
| Comments, activity, and attachments of cards (0090) | No | Not in this format version. A restored office has its cards without them, starts with no attachment files and an attachment total of 0, and the export and import results say so (FR-008). |
| Memory of projects and teams (added by 0100) | Partly | Every entry and every waiting proposal, as 0100/FR-008 says. Earlier versions, rejected changes, and last reads are not carried. |
| Secrets and their grants | No | Never: no value, no name, no grant, no store key in any record of the secret store (0026/FR-004, 0026/FR-014). A secret placeholder (Terms) inside carried text is written as "[secret]". Other text that the person or an agent typed is written as it is (A6). |
| Environment values | No | Every value is written empty, as 0009/FR-007 does. |
| Office token, data folder files (log, lock, key, server file, hooks) | No | They belong to this machine and to its security. |
| Sessions, CLI session ids, stored terminal output | No | They belong to the CLIs and to the machine. |
| Action record, Needs you items, notifications | No | History, not the office's definition. |
| Office hold, queued directives and reports, schedule run history and change history, open task deliveries | No | State of a running office. |
| Task text, task line, and status of an agent | No | State of a session that is gone. |
| Temps and finished temp entries | No | A temp ends by itself (0020). A link to a temp is written as plain text marked "not carried". |
| Machine of an agent | No | Every imported agent takes this office's one machine. |
| Worktree folders and the branches in the repositories | No | They are files and git data, not the office. |
| Start at login, window layout, and desktop preferences | No | They belong to the OS and to the desktop app. |
| One-time upkeep marks, card and schedule revision counters | No | Internal bookkeeping; the import starts them fresh. |

### Terms

| Term | Meaning |
|---|---|
| Agent, project, CLI, office additions, startup prompt, action record | As defined in 0001. |
| Template, team template | As defined in 0009. |
| Archive state | As defined in 0044: an agent is active or archived, with its last place and its archive set. |
| Task, task session | As defined in 0052. |
| Export file | The one plain-text file that FR-001 writes. |
| Imported schedule | A schedule that an import made, off, that counts as an office-off schedule in every rule of 0025 and 0035 until the person switches it on. Its off reason is "imported" only when its target or parent, and its maker, came with the file; otherwise FR-007 gives it the off reason of the link that did not come. |
| Secret placeholder | The text "[secret " followed by a name that 0026/FR-016 accepts, followed by "]", whether or not a secret of that name still exists. "[secret]" and any text of another shape (for example one with a space inside the brackets after "secret ") is not one. |
| Format version | The number in the first record of an export file. It names the layout of the file. It is not a database version (A2). |
| Carried | Written to the export file and recreated by an import, as the table of Context says. |
| Empty office | An office that holds no agent (active, archived, or temp), project, team, template, schedule, board card, or task. Secrets, settings, holds, and the action record do not count. |
| Preview | The plain text, shown before any write, that lists what an import will create (FR-003). |
| Import | The action that recreates the contents of an export file in an empty office. |

### User stories

#### US1: Export the whole office to one file (Priority: P1)

The person exports the office, and gets one file that holds everything the office needs to be rebuilt, and no stored secret.

**Why this priority:** this is the backup. Without a file, no restore exists.

**Independent test:** an office with 12 agents, 3 projects, 2 teams, 4 templates, 5 schedules, 30 cards, 3 secrets, and a changed setting is exported to a file. The file is plain text, and a search of it for the 3 secret values, the 3 secret names, and the values of 5 environment variables finds 0 matches.

**Scenarios:**

1. Given an office with agents, projects, teams, templates, schedules, cards, and settings, When the person exports and picks a file, Then the file holds each kind that the table of Context marks as carried, and the format version.
2. Given secrets, environment values, and the store key, When the person exports, Then none of them is in the file, every environment value is empty, and the person is told before the file is written what it does not hold, how many environment values it left empty, and that commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are; and every secret placeholder in a carried text is nameless; text of the person or of an agent that holds a secret that the office never replaced stays as it is, and the notice says so.
3. Given agents that run while the person exports, When the export runs, Then no agent stops, restarts, or changes, and the file shows the office as of one moment.
4. Given a disk that is full, a folder that is not writable, or an office whose file would be over the size limit, When the export fails, Then no partial file is left, a file that was there stays as it was, and the person learns the reason.
5. Given a schedule whose target agent was deleted, an agent-made schedule whose maker was deleted, and an archived member whose lead was deleted, When the person exports, Then the file is written, each such link is plain text marked "not carried", and an import of the file is not refused for them.
6. Given two names that differ only by a secret placeholder ("w [secret A]" and "w [secret B]"), When the person exports, Then the export fails before it writes, names both records, and writes no file, because the nameless names would repeat.

#### US2: Restore the office from the file, safely (Priority: P1)

The person imports the file into an empty office. The person sees what it will create and confirms. Then the office is back, and nothing runs.

**Why this priority:** a backup that cannot come back is no backup, and a file is untrusted input that brings commands.

**Independent test:** the file of US1 is imported into an empty office in a scratch data folder. The preview lists all 12 agents with their commands, folders, flags, and startup prompts. After confirmation, 12 agents, 3 projects, 2 teams, 4 templates, 5 schedules, and 30 cards exist with the values of the file; 0 agents run; 0 schedules are on.

**Scenarios:**

1. Given an empty office and a valid export file, When the person picks the file, Then the preview shows every agent with its CLI command, working folder, flags, environment variable names, startup prompt, and hold; every project with its folder; every schedule with its target, text, and, for a new temp, its CLI command and folder; every template as 0009/FR-008 shows it; the number of other records; each setting that differs from the office's current value, the permission switches first; and the office is unchanged until the person confirms.
2. Given the preview, When the person cancels or closes it, Then the office is unchanged.
3. Given the preview, When the person confirms, Then the office holds the carried data of the file, every agent is stopped, every schedule is off, and the person is told what is left to do: that no secret and no grant came and how many nameless placeholders the texts hold, the environment variables without a value, and the links that did not come.
4. Given an office that is not empty, When the person picks a file, Then the office refuses it and names the kinds that exist.
5. Given a file with an unknown format version, a file that is cut or not a valid file, a file over the size limit, a text that holds a secret placeholder that has a name, a file with a field that its format version does not define, or a record that breaks a rule of the office, When the person picks it, Then the office refuses the whole file, names the reason, and writes nothing.
6. Given the server stops while an import writes, When it starts again, Then the office is empty, or the whole file is imported; never part of it.
7. Given a second window creates a project between the preview and the confirm, When the person confirms, Then the import writes nothing and says that the office is no longer empty.

### Requirements

- **0061/FR-001** (US1): WHEN the person picks "Export office" and a file in the desktop app, THE SYSTEM SHALL read the office as of one moment, without stopping, starting, or changing any agent, schedule, or record except for the one action record entry of FR-008, and write one plain-text file, readable only by the OS user who owns the office (also on Windows, and also when it replaces a file), that starts with a format version and holds every kind that the table of Context marks "Yes" or "Partly", complete, memory entries excepted when 0100/FR-008 leaves them out, with each link to an agent, temp, or team that the file does not carry written as the plain-text name that the office shows for it, marked "not carried"; and IF making the placeholders nameless would make two names of one kind repeat ignoring case, THEN THE SYSTEM SHALL write no file and name both records, memory entries excepted, which 0100/FR-008 imports with a number; and IF the file would be larger than the limit of FR-004 (an office over the limit cannot be exported), or the write fails, THEN THE SYSTEM SHALL leave no partial file, leave a file that already exists at that path unchanged, and say the reason, naming the limit and the size for the size case. (modified by 0100)
- **0061/FR-002** (US1): THE SYSTEM SHALL NOT write into an export file any value, name, or grant that the secret store holds as its own record, the name inside any secret placeholder (Terms; every such placeholder in a startup prompt, schedule text, card note, task session text, or any other carried text is written as the nameless placeholder "[secret]"), the store key, the office token, or any environment value (every environment value is written empty), and, BEFORE it writes, SHALL tell the person in plain text which kinds the file does not hold, how many environment values it left empty, how many secret placeholders it made nameless, and that CLI commands, flags, startup prompts, schedule texts, card notes, and folders, and any text that the person typed or that an agent wrote before a secret was saved (0026/FR-012), are written as they are (0009/FR-007).
- **0061/FR-003** (US2): WHEN the person picks a file to import, THE SYSTEM SHALL read and check the whole file before any write, and SHALL show a preview as plain text (0016/FR-009) that lists every agent with its CLI command, working folder, flags, environment variable names, startup prompt, hold, and, for an own worktree, its branch name; every project with its folder; every schedule with its target, its text, and, for a new temp target, its parent, CLI command, working folder, and own worktree choice; every template as 0009/FR-008 shows it; the number of teams, cards, tasks, task sessions, and memory entries (0100/FR-008), with the titles of the pinned ones; each setting that the file sets to a value that differs from the office's current one, the switches that let agents manage schedules and edit definitions first; and SHALL NOT open, list, or contact any path of the file, and SHALL NOT check whether a working folder, project folder, or new-temp schedule folder exists (0037 reports a missing folder when the agent starts); and SHALL write nothing until the person confirms. (modified by 0100)
- **0061/FR-004** (US2): IF the file has a format version that this build does not read, cannot be read as an export file, is larger than 32 MiB, holds a field or a kind that its format version does not define, holds a non-empty environment value or a value of a kind that the table of Context marks "No", holds a secret placeholder that has a name (exactly the shape of Terms; "[secret]" and text of another shape pass), holds a link to a record of the file that the file does not hold, or holds a record that the office would refuse to create (a folder that does not exist and a link that the file marks "not carried" are never a reason, even where the office refuses a new record for them, because the file may come from another machine or from an office that has since changed; a name that repeats ignoring case, a control character in a field where the office refuses it (a schedule name, 0025/FR-001; a card field other than the note, 0027/FR-006; a card note or a startup prompt that holds any control character but tab and line feed), a place that the tree rules of 0002/FR-001 refuse, a team template of more than 50 agents, more cards than the board cap (0027), more than 200 schedules (the top of the range of the schedule cap, 0025/FR-002), more than 50 agent-made schedules of one maker (the top of the range of the cap per agent, 0035/FR-004; a maker that the file marks "not carried" counts toward no maker, so schedules of reused names never merge into one count), a value outside the limit of its field; a memory entry that breaks a rule of 0100/FR-001 or a cap of 0100/FR-006 as 0100/FR-008 says; a count above a cap that the file sets lower than that count is not a reason, because the office lets a lowered cap stand until the next save), THEN THE SYSTEM SHALL refuse the whole file, name the record, the field, and the reason, never the value of the field, and write nothing. (modified by 0100)
- **0061/FR-005** (US2): IF the office is not an empty office when the person picks a file, THEN THE SYSTEM SHALL refuse the import, name each kind that exists, and write nothing.
- **0061/FR-006** (US2): WHEN the person confirms the preview, THE SYSTEM SHALL, in one step that either completes or leaves the office as it was, check again that the office is an empty office and, IF it is not, write nothing and refuse as FR-005 does; otherwise create exactly the records that the preview showed, from the one read of FR-003 and without reading the file again, with the places in the hierarchy, the teams, the projects, the assignees and projects of the cards, the targets of the schedules, every hold of an agent (the holds of the person and the holds that the office set itself, each with its reason and its actor), the archive state of 0044 with its archive sets and times, and the tasks and task sessions of 0052 as the file holds them, and set the settings that the file holds; and SHALL give each record a new identity, except a task, which keeps its task id, and SHALL leave every secret, grant, and hold that the office already holds as it was; a card assignee, a task session, or a schedule link that the file marks "not carried" comes in without that link.
- **0061/FR-007** (US2): WHEN an import completes, THE SYSTEM SHALL leave every imported agent stopped and start none, SHALL carry no CLI session, so that each agent's first start is a new session, SHALL list each task session as "cannot be reopened", SHALL run no imported command, SHALL switch every imported schedule off, with the off reason "imported" only when its target or parent and its maker came with the file, with the off reason of 0025/FR-010 or 0034/FR-006 (which needs an edit before a switch on) when its target or parent is not carried, and with the off reason "maker gone" (0035/FR-009) when its maker is not carried, in which case it stays agent-made and shows the maker by the name that the file holds; WHEN both its target or parent and its maker are not carried, the off reason of the target or parent wins and the result names both links, and SHALL give an archived agent whose last place names an agent that the file does not carry the place that 0044/FR-006 gives a restored agent in that case.
- **0061/FR-008** (US1, US2): THE SYSTEM SHALL record each export and each import in the action record with the person as actor and the number of records of each kind, without any command or value, and one create entry for each agent that an import creates, with the person as actor (0001/FR-011), and SHALL record a refused import with its reason; WHEN an export completes, THE SYSTEM SHALL show the person, as plain text, that the comments, activity, and attachments of cards are not in the file (0090); and WHEN an import completes, THE SYSTEM SHALL show the person, as plain text, that no secret and no grant came and how many nameless placeholders the texts hold, that no comment, activity entry, or attachment of a card came (0090), that the personas, changed system prompts, Expert mode, the CEO guide, the agent language, and the limits of agents for structure changes and memory writes are not in the file and are to be set again, the environment variables without a value, the schedules that came in off because a target, parent, or maker is not carried, each with its off reason, the cards, task sessions, and schedules that came in without a link that the file marks "not carried", and the agents that came in held, with the holds that the office set marked as such. (modified by 0090)

The final text of 0025/FR-013 and 0035/FR-003, which this change modified, is in [Scheduled directives](../scheduled-directives/SPEC.md).

### User experience

**Flow:**

1. Export: the person picks "Export office" in the Office backup section of Settings. The app lists what the file does not hold, the number of environment values left empty, the number of secret placeholders made nameless, and what is written as it is. The person picks a file name. The app writes the file and says how many records of each kind it wrote.
2. Import: the person picks "Import office" and a file. The app checks the file and shows the preview. The person reads it, with the keyboard or the pointer, and confirms or cancels.
3. After a confirmed import, the app shows the result of FR-008. The agents show as stopped, the schedules as off.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Export notice | What the file does not hold, the count of emptied environment values and of nameless secret placeholders, and what is written as it is. | FR-002 |
| Exported | The counts of records written and the file name. | FR-001 |
| Export failed | The reason (and the limit and size when the file is too large); no partial file, and a file that was there is unchanged. | FR-001 |
| Preview | The plain text list of FR-003 with Confirm and Cancel. | FR-003 |
| Refused file | The record, the field, and the reason (never the value), or the format version and the versions that this build reads. | FR-004 |
| Office not empty | The kinds that exist. | FR-005, FR-006 |
| Imported | The counts, and the list of what is left to do, with the links that did not come. | FR-008 |
| Import failed | The reason; the office is as it was. | FR-006 |

**Design:** no fixed design exists. The import preview follows the dialogs of 0009 and 0045; no new visual style.

**Accessibility:**

- The preview and every state are text, and a screen reader reads each record and each state; the preview scrolls and its list works by keyboard (0001/FR-028).
- A command, a flag, a folder, or a startup prompt that holds a control character or a bidirectional format character, where the office allows it in that field, shows it as a visible symbol (0016/FR-009); where the office refuses it in that field, the file is refused (FR-004).
- Text meets WCAG 2.2 AA contrast, and the dialogs reflow at 200% zoom without hiding text.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Export file | One plain-text copy of the carried data of an office. | format version, the records of each carried kind, the counts of each | Written by FR-001. Not stored by the office; the person keeps it. |
| Record in the file | One project, agent, team, template, schedule, card, task, task session, or setting. | the values of the table of Context | Refers to other records of the file by a name that is local to the file, or, for a record that the file does not carry, by plain text marked "not carried". A new identity is made at import (FR-006). |
| Import result | What an import created and what is left to do. | counts, nameless placeholders, variables without a value, links that did not come, schedules that came in off with their reasons, agents held | Shown once; recorded as counts in the action record. |

### Success criteria

- **0061/SC-001:** An office with 12 agents (one CEO, two leads, nine members, of which one lead with two members is archived), 3 projects, 2 teams, 4 templates, 5 schedules, 30 cards, 6 task sessions, 3 secrets, and 4 changed settings is exported and imported into an empty scratch office. Every carried value of the table of Context, field by field, is equal in the new office, except identities, empty environment values, and the own worktree choice of agents that had one; 0 differences are found; the archived lead and members come back archived with their last places; and the tree shows teams and members in the same order as before.
- **0061/SC-002:** With 3 secret values, 3 secret names, and 5 environment values that each hold a unique marker text, and with a startup prompt that an agent gave to a new agent, a schedule text, and a card note that each hold a placeholder "[secret NAME]", the export file holds 0 occurrences of any marker, of any secret name, and of the store key, and holds "[secret]" in place of each of the 3 placeholders; the action record entries of the export and the import hold 0 occurrences; before the file is written, the notice names the 5 emptied values and the 3 nameless placeholders and says that commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are.
- **0061/SC-003:** Each of 17 invalid files (an unknown format version, a cut file, a file of 32 MiB plus 1 byte, two agent names that differ only in case, a member under a member, a schedule that targets an agent that the file lacks and does not mark "not carried", a card whose assignee the file lacks, a team template of 51 agents, 201 cards, 201 schedules, 51 agent-made schedules of one maker, a name over its limit, a schedule name with a control character, a non-empty environment value, a placeholder "[secret NAME]" that has a name, a field that the format version does not define, and a file that is not text) is refused whole with the record, the field, and the reason named, no refusal text holds the value of an environment variable or of any other field, and the office is byte for byte the same as before.
- **0061/SC-004:** For each of 7 offices that hold exactly one of an agent, a project, a team, a template, a schedule, a card, and a task, an import is refused and names that kind; for an office that holds only secrets, settings, a hold, and action records, the import is accepted. The test seeds the office that holds only a team directly, because the product has no team without a lead.
- **0061/SC-005:** After a confirmed import of 12 agents and 5 schedules, 0 agents run, 0 CLI processes start, 0 schedules are on, and 0 directives wait, also after a restart of the background server; the first start of each agent is a new session, and "continue" is offered for 0 agents.
- **0061/SC-006:** With the background server stopped at 10 different moments during an import of 12 agents, 10 of 10 restarts show an empty office or the whole imported office, never a part of it.
- **0061/SC-007:** The preview shows 100% of the agents' commands, folders, flags, environment variable names, and startup prompts, and the target and text of 100% of the schedules, with the CLI command and folder of each new-temp schedule; a cancel, a close, and a refused file leave the office byte for byte the same; and an import that confirms after another window created a record writes 0 records.
- **0061/SC-008:** In every test and hands-on run of this change, the home, data, and keyring settings point to a new scratch folder and a scratch keyring account, and the guard refuses 10 of 10 trial runs that point to the default data folder or the default keyring account of the OS user. After a run, the owner's token, store key file, and keyring entry are byte for byte the same as before, and the owner's action record holds 0 entries from the run.
- **0061/SC-009:** A check lists every kind of stored office data and every setting key after all database scripts ran; each is in the table of Context as carried or not carried, and one in neither makes the check fail. It passes for the data of 0044 and 0052 after both are merged, and it is a gate of the release of this change.
- **0061/SC-010:** An export of an office of 30 agents and 200 cards completes within 5 seconds, its import and preview within 10 seconds, every action of the flow completes with the keyboard alone, and an office whose export would be larger than 32 MiB writes 0 files and names the limit and the size.
- **0061/SC-011:** An office with a schedule whose target was deleted, a new-temp schedule whose parent was deleted, an agent-made schedule whose maker was deleted, an agent-made schedule whose target and maker were both deleted, an archived member whose lead was deleted, and a schedule that targets a temp, exports and imports with 0 refusals; each such schedule comes in off and the result names it with its reason: the ones with a deleted target or that target a temp keep the off reason of 0025/FR-010 and the one under a deleted parent keeps that of 0034/FR-006, and a switch on of each without an edit is refused; the one with both a deleted target and a deleted maker has the off reason of the target and the result names both; the one with a deleted maker stays agent-made, shows the maker by name, and has the off reason "maker gone"; "imported" is the reason of only the schedules whose every link came.
- **0061/SC-012:** In an office where the person switched off the right of agents to edit definitions, 10 of 10 exports and imports keep it off, and the preview shows that setting first.
- **0061/SC-013:** (removed)
- **0061/SC-014:** For 10 of 10 exports, also those that replace a file, the file is readable by 0 other OS users on Linux, macOS, and Windows; and a failed write over an existing file leaves that file byte for byte the same, with 0 partial files.
- **0061/SC-015:** An office with one agent held by the person, one agent held by the office for a loop, and one team lead that an ancestor's hold covers exports and imports with 2 agents held, the one that the office held marked as set by the office in the preview and the result; and a card assigned to a temp and a task session of a temp come in without that link, and the result names both.

- **0061/SC-016:** An office whose schedule cap the person lowered to 3 and whose per-agent cap the person lowered to 1, with 5 schedules and 2 agent-made schedules of one maker, exports and imports with 0 refusals, holds the same lowered caps and the same 5 and 2 schedules after the import, and switches off and deletes none.
- **0061/SC-017:** A text with "[secret ABC]" is refused on import (also when no secret ABC exists), and a text with "[secret]" or with "[secret two words]" is accepted; an export of two agents named "w [secret A]" and "w [secret B]" writes 0 files and names both agents.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office is empty and has no agent. | Empty | The export writes a valid file with 0 records of each kind; its import into an empty office succeeds and creates nothing. |
| All agents were deleted, but tasks of 0052 remain. | Boundary | The office is not an empty office (Terms); the import is refused and names the tasks (FR-005). The person imports into a new office. |
| The file holds a CLI command, a flag, or a startup prompt that looks dangerous. | Unauthorized | It is shown in the preview and runs only if the person starts that agent later; no imported command runs at import (FR-007). |
| A hand-edited file holds an environment variable with a value, an editor command, a switched-on schedule, or a CLI session id. | Unauthorized | The file is refused whole (FR-004). |
| A working folder in the file does not exist on this machine. | Boundary | The import does not check it; the agent is created, and its start fails as for an agent whose folder moved, until the person edits the folder (0037). |
| A text in the file holds a secret placeholder that has a name. | Unauthorized | The file is refused and names the field, not the value (FR-004). A text that the export wrote holds only "[secret]" (FR-002). |
| The export is written over a file that already exists and the write fails. | Failure | The file that was there stays unchanged and no partial file stays (FR-001). |
| The office is damaged, or holds records, and the person wants the file back in it. | Boundary | A known gap: no reset of an office exists, and changing the data folder is out of scope, so an import is refused (FR-005). The supported path outside the app is to start the office with a new empty data folder and import there; decided on the owner's behalf, owner may overturn. |
| An agent that had an own worktree. | Boundary | It comes in with its repository folder and the own worktree choice off; the preview names the branch that it had as text (FR-003), and the branch stays in the repository. |
| An agent was held by the office for a loop (an automatic hold). | Boundary | The hold is carried, marked as set by the office, and the agent comes in held; the result names it (FR-006, FR-008). |
| A card is assigned to a temp, or a task session belongs to a temp. | Boundary | The file marks the link "not carried"; the card or task session comes in without that link, and the result names it (FR-006, FR-008). |
| A schedule that targets a temp, or was made by a deleted agent. | Boundary | The file holds the target or the maker as plain text marked "not carried"; the import makes the schedule switched off with the off reason of the missing target or parent (an edit is needed) or "maker gone" (the schedule stays agent-made), and names it in the result (FR-001, FR-007, FR-008). |
| The same file is imported twice. | Concurrent | The second import is refused because the office is no longer empty (FR-005). |
| Two windows start an import together, or a window creates a record between the preview and the confirm. | Concurrent | One writes; the other is refused or finds a non-empty office (FR-005, FR-006). |
| Two names differ only by a secret placeholder. | Boundary | The export fails and names both records, because the nameless names would repeat (FR-001). |
| An agent, a card, or a schedule changes while an export runs. | Concurrent | The file shows one moment; the change is in the file or not, never half of it (FR-001). |
| The background server stops during an export or an import. | Failure | An export leaves no partial file and a file that was there stays as it was (FR-001); an import leaves the office empty or whole (FR-006). |
| The file holds a field that a later build would carry but this build does not know. | Boundary | A file with a newer format version is refused (FR-004); the person updates the app and tries again. |
| A name, command, or text in the file holds a control or a bidirectional format character. | Unauthorized | In a field where the office refuses it (a schedule name, a card field other than the note, a card note or a startup prompt except tab and line feed), the file is refused and names the field (FR-004); an agent name or project name allows it and is shown as a visible symbol. In a field where the office allows it (a command, flag, startup prompt, schedule text, card note), the preview shows it as a visible symbol and the stored text is the text of the file (FR-003). |
| The file was edited by hand. | Boundary | It is read by the same rules; a record that breaks one is refused (FR-004). |
| The file holds a team of two leads, a lead without a team, or an archived lead whose members are active. | Invalid | It is refused when the tree rules of 0002 and the archive rules of 0044 refuse it (FR-004). |
| The file reaches another person. | Unauthorized | It holds no stored secret, store key, or token, so it gives no access to the office. It can hold secrets that were typed into commands, flags, prompts, schedule texts, or notes, so the export says so (FR-002) and writes it readable only by its owner (FR-001). |
| The person imports a file made by someone else. | Unauthorized | Every command shows in the preview, and nothing runs at import (FR-003, FR-007). |
| An agent asks for an export or an import from its session. | Unauthorized | The agent connection offers none (PB-6). |

### Assumptions

- **A1:** The build of this change starts from `main` after 0044 and 0052 are merged. Both add a database script with a provisional number, and the second to merge renames its script. Starting after both removes the guess, and the plan reads the final scripts of `main` to check the coverage of the table of Context (SC-009).
- **A2:** The format version is the version of the layout of the file. It rises with every change that adds a carried kind or field, or changes the meaning of one, so that an older build refuses a file that it cannot read in full (FR-004). It is not tied to the database scripts: a database change that adds no carried data needs no new format version. Two branches that raise it in parallel must not use the same number, so the number is given when the change merges to `main`, as the database script number is. A build reads every format version up to its own and refuses a newer one. The first format version is 1.
- **A3:** The size limit of 32 MiB is a number that the build checks first, so a file that is not an export file is not read to its end. No cap limits the number of agents, the length of a startup prompt, or the task sessions, so an office can be larger than the limit; such an office cannot be exported, and the export names the limit and the size (FR-001). It is not a setting.
- **A4:** "Empty" means no agent, project, team, template, schedule, board card, or task (Terms). Tasks count because their ids are never given twice (0052). A merge into an office that holds records is out of scope, because it needs rules for the names that repeat and for the places that clash.
- **A5:** Every environment value is treated as possibly secret (0009/A6), so every one is written empty. The cost is that the person enters them again; the result tells the person which (FR-008).
- **A6:** The file is plain text so that the person can read it, keep it with notes, and check what it holds. It is not encrypted and not signed, because it holds no value of the secret store. It can hold secrets that the person typed into a command, a prompt, or a note, so the person keeps it private and the file is written readable only by its owner. Text typed by the person, and agent text stored before a secret was saved, can hold a secret that the office never replaced (0026/FR-012), so the export notice says so.
- **A7:** The import checks the structure of the file and the rules of the office. It checks no path and contacts nothing, because opening a path from an untrusted file can send the credentials of the OS user to another host, open a device, or block the preview; a missing folder never refuses a file, and 0037 reports it when the agent starts. It does not check that a command is installed or that a CLI is signed in. Those checks belong to the start of an agent (0019).
- **A8:** The import does not run git. An own worktree is not recreated: its work lives in the branch in the repository, and the person can make a new own worktree for the agent by the means of 0010.
- **A9:** Task sessions are carried as a list, so that the session names and task ids stay visible and the office never gives a task id twice. They cannot be reopened, because the CLI session ids belong to the CLI's own storage on the old machine (FR-007).
- **A10:** The permission switches (agents may manage schedules, agents may edit definitions) are carried, so that a restore never gives agents more rights than the owner had set. The preview shows them first.
- **A11:** Secret names and grants are not carried, as 0026/FR-014 requires. After a restore the person saves each secret again and grants it again; the result says so (FR-008). A change of 0026/FR-014 would need the owner's own approval and is not part of this change.
- **A12:** A secret placeholder inside agent-supplied text (0026/FR-012) is made nameless on export, because the name is a secret name that 0026/FR-014 keeps in the office. The text around it stays as it is.

### Out of scope

- Merging a file into an office that holds records, and importing a part of a file.
- Carrying secret values, secret names, grants, the store key, or the office token, and any encrypted or password-protected export.
- Carrying CLI sessions, stored terminal output, the action record, Needs you items, the office hold, queued directives, schedule run history, temps, and the files of worktrees.
- Recreating own worktrees, cloning repositories, or installing CLIs.
- An automatic or scheduled backup, a backup to a cloud service, and a restore from a point in time.
- A command line export or import without the desktop app.
- Moving the stored data folder itself, and changing the data folder of the office.
- Carrying the start at login item, window layout, desktop preferences, and the editor command.
- Mapping the folders of the old machine to folders of the new machine.

### Notes from Deviations

- **The actions sit in Settings, not in an office menu (OD-4, 0061/FR-001).** The app has no office menu, so "Export office" and "Import office" are in an Office backup section of the Settings view, in the Security group.
- **A task session of a temp is not created (OD-5, 0061/FR-006, 0061/SC-015).** The task comes in, and the result names the session as not carried, because a task session cannot exist without its agent.
- **Two limits that no other change names (DV-12, 0061/FR-004).** A hold reason has at most 1000 characters, and the name that a `not_carried` link keeps follows the agent name rule (1 to 64 characters).
- **Two switches come in off (0061/FR-006, 0061/FR-007).** The file does not carry "Agents may change the office structure" (0074/FR-006) and the keep-awake switch of a CEO (0088/FR-001), whose default is on. An import sets both to off, and the result says so, so an office that the person kept closed does not open by a restore. Decided on the owner's behalf on 2026-12-24; a later format can carry them.
- **An open window reads the imported office (0061 D17).** After an import, every store and every Settings section reads the office again, so no form writes an old value back.
- **Gap: the hands-on desktop run is open.** The run through `scripts/scratch-desktop.sh` on a real desktop has not been done; it was waived as a merge blocker on the owner's behalf on 2026-12-17. The Windows path is tested only in CI.
- **User stories, edge cases, and the other deviations** (OD-9, OD-17, DV-1, DV-10, DV-11) are in the archived spec.

## Change 0084: App identifier

### Intent

The app's identity repeats its own name: the macOS data folder is `dev.office-harness.office-harness` and the Windows data folder is `office-harness\office-harness\data`. The owner's domain becomes the organization, so each data folder names the app once and the desktop bundle identifier matches it. The project is unreleased, so no data moves from the old folders.

### Requirements

- **0084/FR-001**: THE SYSTEM SHALL keep its default data folder in the OS user's local application data folder at `office-harness` on Linux, `me.ahmetcetinkaya.office-harness` on macOS, and `ahmetcetinkaya\office-harness\data` on Windows. In a development build (0125) the name is `office-harness-dev` in each of them. (modified by 0125)
- **0084/FR-002**: THE SYSTEM SHALL use `me.ahmetcetinkaya.office-harness` as the identifier of the desktop app bundle, and `me.ahmetcetinkaya.office-harness-dev` in a development build (0125). (modified by 0125)

### Preserved behaviors

- **0084/PB-1:** The desktop app and the server find the same default data folder, so the app reads the server's `server.json` and token as before.
- **0084/PB-2:** On Linux the default data folder stays `$XDG_DATA_HOME/office-harness`, or `~/.local/share/office-harness`, in a release build. (modified by 0125)
- **0084/PB-3:** `--data-folder <path>` still replaces the default data folder.
- **0084/PB-4:** The keyring service name, the login item name, and the names of the files inside the data folder do not change in a release build. A development build has a keyring service name and a login item name of its own (0125/FR-001). (modified by 0125)

### Success criteria

- **0084/SC-001:** On each of Linux, macOS, and Windows, the server started without arguments writes `server.json` in the folder that FR-001 names, and the desktop app connects to it.

### Edge cases

- An office that ran with the old identity on macOS or Windows starts as a new, empty office: the old folder stays on disk and is not read (Out of scope).

### Assumptions

- **0084/A1** No person outside the owner runs the app on macOS or Windows yet, so the old folders hold no data that must move.

### Out of scope

- Moving data from the old macOS or Windows data folder.

### Clarifications

- Q: Does the change move an existing office from the old folders? → A: No: the project is unreleased. Owner decision, 2026-12-19.

## Change 0085: Friendlier office server screens

### Intent

Before the office shows, the app shows one screen about the office server: connecting, busy, not running, not accepted, or another version. Today each screen is a narrow column of text at the top left of the window, the same for every state, and a failure says what went wrong but not where to look next. The owner asked for screens that sit in the middle of the window and that a person understands at a glance: what happened, what to do, and where to find the details.

### Requirements

- **0085/FR-001**: THE SYSTEM SHALL show each office server screen and the "The app core did not answer" screen as one card in the middle of the window, both horizontally and vertically, at every window size, and SHALL keep the whole card readable without a sideways scroll at a window width of 320 CSS px.
- **0085/FR-002**: THE SYSTEM SHALL show on each such card, before its heading, an icon for its state: a turning circle while the app connects, a clock when the server is busy, a power sign when the server is not running, a lock when the server did not accept the app, and a warning sign for another version or no app core; the icon is hidden from assistive technology, so the heading alone names the state.
- **0085/FR-003**: WHEN a screen with a main action shows (Start server, Check again, or Restart server), THE SYSTEM SHALL put the keyboard focus on that action.
- **0085/FR-004**: IF the server did not start or did not restart, THEN THE SYSTEM SHALL show, under the reason, the default place of the server log file for this OS, with a Copy button that puts the place on the clipboard and says "Copied" or, when the clipboard refuses, that the text was not copied.
- **0085/FR-005**: WHEN the server did not accept the app, THE SYSTEM SHALL show the default place of the token file for this OS, with the same Copy button.

### Preserved behaviors

- **0085/PB-1:** Every heading, button name, and step of 0001/FR-026, 0001/FR-027, and 0048 keeps its words, so the troubleshooting guide still names what the person sees.
- **0085/PB-2:** The restart confirmation of 0048 stays: Restart server opens it, Escape cancels it, and the focus moves to Cancel.
- **0085/PB-3:** The screens keep their roles: the connecting and busy texts are status messages, and a failure is an alert with a Report button (0072).

### Success criteria

- **0085/SC-001:** An e2e test finds, for each of the five server states, the card's center within 2 CSS px of the window's center on both axes at 1280 by 800 CSS px, and no sideways scroll at 320 CSS px.
- **0085/SC-002:** An e2e test finds Start server focused when the not running screen shows, and Check again focused when the not accepted screen shows.
- **0085/SC-003:** An e2e test makes the start fail and finds the server log place with a Copy button that puts it on the clipboard.

### Edge cases

- **A data folder set with `--data-folder`:** the app does not know it, so the screens name the default place and say "by default".
- **A short window:** the card scrolls with the page and starts at the top, so no part of it is cut off.
- **Reduced motion:** the turning circle does not turn when the system asks for reduced motion.

### Assumptions

- **0085/A1** The default data folder of each OS is the one in the operations guide; a change to it changes the place that FR-004 and FR-005 show.

### Out of scope

- Asking the server or the app core for the data folder in use.
- New states, new actions, and changes to when a screen shows.

## Change 0122: A copy of the office before an upgrade

### Intent

Nobody loses an office by an update. A new version can change the database, that change cannot be undone, and an older version refuses the changed database. Before this change the program made no copy, so a person who forgot to make one by hand had no way back.

### Terms

An **upgrade** is the set of all changes that one server start must make to the structure of an existing office database. A **copy** is a file that the server made under this change.

### Requirements

- **0122/FR-001:** WHEN a server start must upgrade an existing office, THE SYSTEM SHALL first save one complete copy of the office database, with the data that stands only in its write log, SHALL check that the copy is whole and can be read, and SHALL begin the upgrade only after that check passed. THE SYSTEM SHALL make all changes of the upgrade or none of them. It SHALL make no copy when there is nothing to change, when the office is new, or when it refuses the database.
- **0122/FR-002:** IF the copy cannot be written, IF it does not pass the check, or IF a change of the upgrade fails, THEN THE SYSTEM SHALL leave every record as it was, start no agent, serve no client, and end the start. It SHALL remove an unfinished copy first, and then write to the server log the reason, the folder of the copies, and that the version used before can still open the office. WHEN the person used "Start server" or "Restart server" in the app, THE SYSTEM SHALL say under "The server did not start." which of the two failed, the copy or the upgrade, that nothing was changed, that the version used before can still open the office, and that the log has the reason. The start at login SHALL try once for each login and SHALL NOT repeat a failed try by itself. Each start by the person SHALL try again.
- **0122/FR-003:** THE SYSTEM SHALL keep the copies only in the private folder (0080/FR-001), readable only by the OS user who owns the office, also while a copy is written. Each copy SHALL be one file that is complete without any other file, and its name SHALL tell the time and the version that made the upgrade, and SHALL NOT begin with the name of the database file. WHEN an upgrade finished, THE SYSTEM SHALL keep its copy and the newest copy of an earlier finished upgrade, and SHALL remove the other copies. WHILE an upgrade fails again and again, THE SYSTEM SHALL keep only the newest copy of these tries, and SHALL keep the copies of the finished upgrades.

### Preserved behaviors

- **0122/PB-1:** A server that finds a part of the database at a newer version than it knows refuses to start and changes no record (current behavior).
- **0122/PB-2:** The office stays whole across restarts of the server and of the machine (0001/FR-003).
- **0122/PB-3:** The private files of an older office move into the private folder before anything else, and neither the copies nor the folders `before-update` and `after-update` of the guide make that move fail (0080/FR-004).
- **0122/PB-4:** A hidden agent session cannot read the private folder, the copies included (0080/FR-002).
- **0122/PB-5:** A start with nothing to change makes, checks, and removes no copy.

### Success criteria

- **0122/SC-001:** An office with 5 agents and 20 cards, 10 of the cards only in the write log, is upgraded by 2 changes: 1 copy exists, and it holds every record as it stood before (0 differences).
- **0122/SC-002:** For each of 3 causes of a failed copy (a disk that is too small, a folder without the right to write, a damaged database) and for a change that fails, 0 records changed, 0 agents started, 0 clients were served, and 0 unfinished copies stay; the log names the reason and the folder, and the app says what failed, that nothing was changed, and that the version used before still works. The login start makes 1 try, also after 5 minutes. After the first two causes are gone, the next start finishes the upgrade.
- **0122/SC-003:** When the second of 2 changes fails, the database has neither of them, and the previous version serves every record.
- **0122/SC-004:** After 3 finished upgrades there are 2 copies. After 10 failed tries of a fourth there are 3, and after the fourth finished there are 2.
- **0122/SC-005:** On Linux, macOS, and Windows, only the OS user who owns the office can read a copy.
- **0122/SC-006:** A person who follows only the guide (`docs/operations.md`) goes back with a copy of the server: the previous version serves every record as it was at the copy, also after the next login.

### Edge cases

- **The process is ended during the copy or the upgrade:** the office is as before. An unfinished copy never counts as a copy, and the next start removes it.
- **The process ends after the last change, before the server removed older copies:** the upgrade is finished, and its copy counts as the copy of a finished upgrade. The next finished upgrade removes what is too old.
- **The private files could not move into the private folder (0080/FR-004):** the server makes no copy in the old place, where agents can read files, and so it makes no upgrade. FR-002 applies with this reason. An office that needs no upgrade is served as before.
- **A link, a folder, or a file of another user stands where a copy should go:** the server does not follow, open, or replace it. FR-002 applies.
- **Files of the person in the private folder,** such as `before-update` and `after-update` of the guide for a copy by hand: the server never counts, changes, or removes them.
- **A very big office:** when the copy takes longer than the app waits for a start, the app says that the start failed, as it does today for any slow start. The server goes on, and the app connects when the upgrade is done.
- **An old copy cannot be removed:** the server starts, and the log says why. The next finished upgrade tries again.

### Assumptions

- **0122/A1:** Two copies stay: one for the last upgrade, and one more for a fault that shows only after the next. Each copy holds private data, so more is not better.
- **0122/A2:** A copy also holds texts and sealed secrets that the person deleted later. It can hold a value as plain text that the person saved as a secret only after the copy, because the office replaces such a value only in its own database. The guide says so, and that the person may delete the copies. A copy has no age limit.
- **0122/A3:** A copy is no replacement for the office export (0061): the store key of the secrets is not in it.
- **0122/A4:** This change is released together with or before 0121, which brings the next change of the database.
- **0122/A5:** Going back is done by hand with the guide, which this change updates to name the copies of the server. The name of a copy tells the version that made the upgrade; the guide says to install the version that was used before it.

### Out of scope

- A button or a command that restores a copy, a copy on a schedule or on request, and a copy outside the machine.
- Attachments, session output, kept documents, and every other file outside the database. After going back they are as they are then.

## Change 0125: A development build has its own office

### Intent

A person who works on office-harness and also uses it every day runs two builds on one computer. Both used the same names, so the build from the source folder opened, stopped, and changed the office of the installed app, and the installed app showed the records of the trial. A development build must never touch the office that the person relies on.

A **development build** is a build without `--release`, as `just dev` makes it. Every other build is a **release build**. The installers, the Nix package, and `just build` make release builds.

### Requirements

- **0125/FR-001:** THE SYSTEM SHALL use names of its own in a development build for each thing that a build keeps outside its program files: the data folder, the folder of the webview, the login item, the service name in the keyring, the folder of the temporary copies of attachments, and the title and the application id of the window. No development name SHALL equal a release name.
- **0125/FR-002:** IF a development build of the app finds a release build of the server beside it, THEN THE SYSTEM SHALL open, start, stop, and register no office, and "Start server" SHALL fail.
- **0125/FR-003:** THE SYSTEM SHALL refuse the default data folder of both kinds of build in the check that protects the office of the person from a test or a scratch run (0061, Test constraint).

### Preserved behaviors

- **0125/PB-1:** A release build keeps every name of version 0.1.0, so an installed app finds its office, its login item, and its keyring entry after the update.
- **0125/PB-2:** The app and the server of one build find the same data folder (0084/PB-1), and `--data-folder` still replaces it (0084/PB-3).

### Success criteria

- **0125/SC-001:** With a release build in use, a development build starts beside it, makes an office, registers its login item, stops, and removes its login item: 0 files of the release build changed, its server still runs, and both offices show only their own records.
- **0125/SC-002:** A test compares every name of FR-001 and fails when one is shared. A name that is added later fails to compile until the test compares it.
- **0125/SC-003:** A development build of the app beside a release build of the server makes 0 files in the data folder and the login folders of the release build.

### Edge cases

- **`tauri build --debug`:** it makes a development build of both programs.
- **An office that a development build made before this change:** it lies in the folder of the installed app, which opens it. Nothing is moved (Out of scope).
- **A start of the app from a terminal of an agent:** the variables of that agent name no data folder, so they change nothing.

### Assumptions

- **0125/A1:** The kind of build decides, not a setting, so nobody has to remember it.
- **0125/A2:** A development build registers a login item as an installed app does, because this is a part that has to be tried too. The guide says how to remove it.
- **0125/A3:** The sessions and settings of the agent CLIs and the repositories of the person stay common to both. They belong to the person. A branch for a worktree takes the next free name, whichever build made the last one.

### Out of scope

- Moving records between the two offices, and a switch for the person.
- Protection of the installed office from the agents of a development office. The private folder of an office is hidden from its own agents only (0080).
- Two development builds of two source folders at the same time. They share the one development office.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0001-office-server-and-terminal - 2026-11-23
- 0037-edit-agent-definition - 2026-12-12
- 0038-terminal-appearance-and-editing - 2026-12-17 - modified 0001/FR-017; the change itself is folded into [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md)
- 0044-agent-archive - 2026-12-13 - modified 0001/FR-012; the change itself is folded into [Agent archive](../agent-archive/SPEC.md)
- 0048-stale-server-build - 2026-12-17
- 0050-idle-repaint-not-work - 2026-12-17 - modified 0001/FR-014; the change itself is folded into [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0053-pi-agent-kind - 2026-12-13
- 0057-codex-hook-status - 2026-12-17 - modified 0001/FR-020; the change itself is folded into [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0061-office-backup-restore - 2026-12-17 - modified 0025/FR-013 and 0035/FR-003, whose final text is in [Scheduled directives](../scheduled-directives/SPEC.md)
- 0072-flat-view-removal-and-error-reports - 2026-12-17 - modified 0001/FR-005, 0053/FR-001, and 0053/SC-007; the change itself is folded into [Issue reporting](../issue-reporting/SPEC.md) and [Office isometric](../office-isometric/SPEC.md)
- 0080-agent-private-files - 2026-12-20 - modified 0001/FR-009; the change itself is folded into [Private files out of the agents' reach](../agent-confinement/SPEC.md)
- 0084-app-identifier - 2026-12-20
- 0085-friendlier-server-screens - 2026-12-20
- 0093-question-on-screen - 2026-12-22 - modified 0001/FR-014; its own requirements are in [A question on the screen](../screen-question/SPEC.md)
- 0103-model-and-level - 2026-12-23 - modified 0001/FR-020; its own requirements are in [New agent form](../agent-form/SPEC.md)
- 0100-project-team-memory - 2026-12-27 - modified 0061/FR-001, 0061/FR-003, and 0061/FR-004 (one row added to the kinds of the office backup); its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- 0113-office-calls-by-name - 2026-12-28 - modified 0001/FR-020; its own requirements are in [Agent briefing](../agent-briefing/SPEC.md)
- 0122-copy-before-upgrade - 2027-01-01
- 0125-own-office-of-a-development-build - 2027-01-01 - modified 0084/FR-001, 0084/FR-002, 0084/PB-2, and 0084/PB-4
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
