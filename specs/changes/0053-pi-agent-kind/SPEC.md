---
status: approved
shape: full
capability: server-and-terminal
supersedes: 0001/FR-020, 0024/FR-021, 0047/FR-001, 0051/FR-009
approved_by: ahmet-cetinkaya
approved_at: 2026-12-13
---

# 0053: Pi as an agent CLI

## Intent

The office runs `claude`, `codex`, `gemini`, and `opencode` as first-class agent CLIs, and any other command as a general one. The owner wants the Pi coding agent CLI (program `pi`, npm package `@earendil-works/pi-coding-agent`, MIT, formerly in the `pi-mono` repository) as a sixth kind. Today an agent with the command `pi` runs as a general command: every start is a new session that the office cannot continue, its status is only the estimate from terminal output, its new task sessions (0052) get no name in the CLI, the new agent form has no preset for it, and the Office view draws the general character. This change makes `pi` a known kind: the office starts each session with an id it chooses, continues it by that id, names task sessions in the CLI, takes the exact status from Pi's own status reports, keeps Pi's own questions (project trust, first-time setup, sign-in, extension dialogs) safe from office input, adds a Pi preset, and draws Pi with its own character and mascot.

## Context

- This change extends the capability `server-and-terminal` ([living spec](../../server-and-terminal/SPEC.md)): the sessions of each CLI, a new session (0001/FR-024) and a continue (0001/FR-025). It also touches `agent-status` (the exact status of 0024), `agent-panel` (the presets of 0047, approved, under `specs/changes/0047-new-agent-form-choices/`), `agent-hierarchy` (the task sessions of 0052, approved, on its own branch, not yet on the base branch), and `office-scene` (the Flat characters of 0032, and the Isometric mascots of 0051, shipped on its own branch and not yet merged to the base branch).
- Dependencies: this change modifies 0047/FR-001 and cites entries of 0051 and 0052. Its ship step waits until 0047, 0051, and 0052 are each archived as shipped on the base branch, because a change that modifies or cites another change's ids ships only after that change.
- Kind today: the office picks the behavior of each CLI from the program name of the command (the name without folder, extension, or case). An unknown name gets the general behavior: no session id, no continue, an estimated status, and no sign-in check. The desktop picks the character kind from the same name.
- The table below holds Pi facts. It is input to the plan, not a requirement; the plan checks each row on the installed version before it relies on it. State: the public documentation and the installed version 1.9.1 (2026-12-10), read on 2026-12-12; the latest release is 1.10.0 (2026-12-11).

| Topic | Pi fact |
|---|---|
| New session with a chosen id | `--session-id <id>` opens the current folder's session with that id, or creates it. An id has letters, digits, `.`, `_`, and `-`, and starts and ends with a letter or digit (0.76.0). With an unknown id, Pi prints a warning and creates a new session with that id (0.80.4). It cannot be combined with `--session`, `--continue`, or `--resume`; `--fork` cannot be combined with `--session`, `--continue`, `--resume`, or `--no-session`. |
| Session storage | `~/.pi/agent/sessions/--<folder path>--/<timestamp>_<id>.jsonl`. `--session-dir`, `PI_CODING_AGENT_SESSION_DIR`, or a `sessionDir` setting moves it, in this order of precedence; the `sessionDir` setting of the project's `.pi/settings.json` wins over the person's global `settings.json`, and Pi reads it before project trust. `--agent-dir` or `PI_CODING_AGENT_DIR` moves the whole configuration folder, the global settings and the default session folder included. Pi finds a session by id from the first line of each session file, which records the id and the working folder, not from the file name; in a session folder other than the default one of the working folder, it also matches the recorded working folder. Pi writes the file only when the session has its first user or assistant message (source of 1.9.1), so a session with no message leaves no file. |
| Continue | `--session <path or id>` opens a session by path, or by full or partial id, and runs it in the session's own working folder. An id stored only for another folder makes Pi offer to fork it (an interactive question). `--continue` opens the latest session of the folder; `--resume` opens a picker. |
| Name | `-n, --name <name>` sets the display name of the session at start (0.78.0); `/name [name]` inside the TUI. Pi stores the name in the session file and shows it in `/resume`. No documented length limit. |
| New session inside the TUI | `/new`; also `/fork`, `/clone`, `/tree`, `/resume`, `/quit`. |
| Status | Pi reports its state to the terminal with the Program Status Protocol (OSC 7501) since 1.1.0: `working` (a run or a compaction is in progress), `blocked` (a built-in dialog, a select, confirm, or input dialog of an extension, or a sign-in waits for the person; kinds `permission`, `question`, `auth`; a custom dialog of an extension reports blocked only when the extension asks for it, so it can wait for the person with no blocked report), `done` (a run finished), `error` (a run ended with an error that is not retried), and `idle` (Pi started, or the person cancelled the run). A report may carry a message: the session name, a dialog title, or the first line of an error, never a prompt or model output. Pi sends reports only after the terminal answers its support query, or always when it starts with the environment value `PI_PROGRAM_STATUS=1` (`0` turns them off). Since 1.6.1 the dialogs before the TUI starts (project trust, first-time setup, missing session folder) also report `blocked`, with kind `permission` for trust and setup. tmux and screen do not pass the reports on. |
| Approval | Pi has no tool permission prompts; it runs tools without asking. Its only questions that wait for the person are project trust, first-time setup, sign-in, the missing session folder question, and dialogs of extensions. Only the select, confirm, and input dialogs of an extension report blocked by default; its custom dialogs do not, unless the extension asks for it. |
| Arguments | Pi reads every argument after `--` as a message, and submits the messages of its command line at start. |
| Project trust | Pi asks "Trust project folder?" when the folder holds protected resources (`.pi/settings.json`, `.pi/mcp.json`, `.pi/extensions`, `.pi/skills`, `.pi/prompts`, `.pi/themes`, `.pi/SYSTEM.md`, `.pi/APPEND_SYSTEM.md`, or a project `.agents/skills`). `-a, --approve` trusts them for one process; `-na, --no-approve` ignores them; saved decisions are in `~/.pi/agent/trust.json`. Trust decides whether project extensions load, and they run code with the person's rights. |
| Keys | Escape stops the run; Enter while Pi works steers the running agent; Alt+Enter queues a follow-up; bracketed paste is supported. |
| Modes without the TUI | `-p, --print`, `--mode json`, `--mode rpc`: no TUI and no status reports. |
| Sign-in | Pi talks to many providers; `pi auth check` needs `--provider` or `--model`. No single command says whether the person is signed in. |

- Paths not taken, for the plan's information. Loading an office extension into Pi with `-e` to post hook reports: it would run office code inside the person's Pi, and it needs a listener and a secret as in 0024. Reading Pi's session files for the status: 0024/PB-3 forbids reading the files of a CLI to find the status. The status reports of Pi's own protocol need neither.

## Terms

| Term | Meaning |
|---|---|
| Agent, session, office additions, startup prompt, status, quiet period | As defined in 0001. |
| Kind | Which known CLI an agent runs, from the program name of its command: `claude`, `codex`, `gemini`, `opencode`, `pi`, or general. |
| Pi | The CLI whose program is `pi`. |
| Status report | One OSC 7501 report that Pi writes into its own terminal output, with one state: working, blocked, done, error, or idle. |
| Exact session, estimated session, late session, report | As 0024 defines them. For a Pi session, a report is a status report, and "starts with the office settings file" reads "starts with its status reports on" (FR-005). |
| Pi question | Any question that Pi shows and that waits for the person, for example project trust, first-time setup, sign-in, the missing session folder question, the offer to fork a session of another folder, or a dialog of an extension. |
| Open Pi question | For typing (FR-006), in every session: while the screen check of 0012 finds a question. In a session with status reports, also: from a blocked report until a later report that is not blocked and that comes after a person input to that session. Person input alone does not end it, and a report alone does not end it. A custom dialog of an extension can wait with no blocked report, so the screen check stays on in a session with reports. |
| Minimum version | The lowest Pi version for which this change applies its session, name, and status behavior: 1.6.1 (A2). |
| Character kind, mascot, kind mascot, provider mascot, general mascot | As 0032 and 0051 define them, with `pi` added as a kind. |

## User stories

### US1: Run Pi like the other CLIs (Priority: P1)

The person starts a Pi agent, prompts it in the attached terminal, stops it, and continues the same conversation later: by a pick in the session list, by bulk resume (0013), or by a wake from sleep (0018).

**Why this priority:** a session that cannot be continued loses its history at every stop. This is the smallest slice that makes Pi useful as an office agent.

**Independent test:** create an agent with the command `pi`, prompt it, stop it, and continue its session from the session list. The conversation history shows in Pi.

**Scenarios:**

1. Given a new agent with the command `pi` and Pi 1.6.1 or later, When the person starts it, Then Pi starts with a session id that the office chose and recorded, and the session list shows the session.
2. Given a stopped Pi agent whose session has messages, When the person picks that session in the session list, Then Pi starts on the recorded id in the agent's working folder and shows the earlier conversation.
3. Given an interrupted Pi agent, When the person resumes it in bulk (0013) or it wakes from sleep (0018), Then Pi continues the recorded session, not the latest session of the folder.
4. Given a Pi session that Pi no longer holds, When the person picks it, Then the session list shows "cannot be continued" with the reason, and nothing starts.
5. Given Pi older than 1.6.1, When the agent starts, Then it runs as a general command and the details say why.

### US2: See when Pi waits (Priority: P1)

The status shows `working` while Pi runs and `waiting for input` within 1 second when Pi finishes, ends with an error, or asks a Pi question. Needs you and the notifications follow as for an exact `claude` session.

**Why this priority:** without the exact status, Pi agents wait for the quiet period and look the same whether they finished or ask a question. The person cannot tell which agent needs them.

**Independent test:** send 3 prompts and cause 1 project trust question, and watch the status, its source, and the event texts.

**Scenarios:**

1. Given an exact Pi session, When the person submits a prompt, Then the status is `working` within 1 second, with the status source `exact`.
2. Given an exact Pi session that works, When Pi finishes the run or ends it with an error, Then the status is `waiting for input` within 1 second and Needs you shows the item as for an exact `claude` session.
3. Given an exact Pi session, When Pi shows a Pi question, Then the status is `waiting for input` with `asks permission`, and idle sleep does not put the agent to sleep.
4. Given the hook status is off, When a Pi session starts, Then the session is estimated, follows the quiet period, and the details say why.

### US3: Office input never lands in a Pi question (Priority: P2)

The startup prompt and directives wait while Pi shows a Pi question. The office never answers a Pi question.

**Why this priority:** office text typed into a trust question can trust a folder whose extensions run code with the person's rights. It ranks below US1 and US2 because no Pi question shows in a folder without protected resources after the first-time setup.

**Independent test:** in a folder with `.pi/settings.json`, start the agent. The trust question shows, and 0 office characters are typed until the person answers it.

**Scenarios:**

1. Given a folder with `.pi/settings.json`, When the agent starts, Then Pi shows the trust question, the status is `waiting for input` with `asks permission`, and the office types no startup prompt.
2. Given the person answered the trust question, When the question is gone, Then the office types the startup prompt and does not submit it.
3. Given a Pi question shows, When a parent sends a directive, Then the directive waits in its queue until the question is gone and the delivery conditions hold.
4. Given any Pi agent, When the office starts Pi, Then the command line and the environment hold no option or value that trusts the project, answers a question, or turns off a tool, extension, skill, or context file.

### US4: Delegated tasks get their own named Pi session (Priority: P2)

A task directive to a Pi member (0052) opens a new run with a new id and the session name, which Pi's own `/resume` list shows. The task session can be reopened by its id.

**Why this priority:** 0052 gives task sessions to every known CLI; without this story a Pi member mixes all its tasks in one conversation. It needs US1 first.

**Independent test:** a lead sends task directive "fix login" to a Pi member of project "web". Pi's `/resume` list shows "web fix login T-1", and the first submitted input of that session is the startup prompt followed by the task text.

**Scenarios:**

1. Given a Pi member that waits after an earlier task, When its lead sends a task directive, Then a new Pi run starts with a new session id and the session name as a start option, and the task arrives as its first submitted input.
2. Given the task session of T-1 and a current task session of T-2, When the lead sends a task directive with id T-1, Then Pi starts on the recorded id of T-1 and the text goes there.
3. Given a task name that starts with `-` or `/`, When the task session starts, Then Pi shows the whole name as the session name, and runs no command and reads no prompt from it.

### US5: Pick Pi in the form and see Pi in the Office view (Priority: P3)

The new agent form offers a Pi preset. The Office view draws a Pi agent with its own character in the Flat style and its own mascot in the Isometric style.

**Why this priority:** the person can type `pi` by hand and a general character still shows the agent. It adds speed and recognition, not function.

**Independent test:** the Pi preset with the arguments `--x` creates an agent with the command `pi --x`. With 6 agents of 6 kinds, the Office view shows 6 different looks.

**Scenarios:**

1. Given the new agent form, When the person opens the Command preset field, Then Pi shows after OpenCode and before Aider.
2. Given a Pi agent, When the Flat style shows, Then the agent has the Pi character with the eyes of its status.
3. Given a Pi agent, When the Isometric style shows, Then the agent has the Pi mascot with the eyes of its status, the sleep sign when asleep, and the faded look when it applies.
4. Given the Pi mascot cannot be made, When the Isometric style shows, Then the agent has the kind mascot of Pi, or else the general mascot, and the plate does not change.

## Requirements

### ADDED

- **FR-001** (US1, US5): THE SYSTEM SHALL treat an agent whose command has the program name `pi` (without folder, extension, or case) as the kind `pi` for its sessions, names, status, Command preset, character, and mascot, and SHALL give that kind a Flat character of its own (0032/FR-001) whose body color and feature differ from those of the five other kinds, and its provider mascot in the Isometric style (0051/FR-009 as modified); THE SYSTEM SHALL check the version of the installed Pi at each session start in the agent's environment, without input and without a terminal, and SHALL end the check and every process it started after 5 seconds, as 0019/FR-003 does; and IF the check gives a version below the minimum version, no version that the office can read, or no answer within 5 seconds, THEN THE SYSTEM SHALL run that session as a general command (no session id, no continue, no name, estimated status), SHALL keep the Pi preset, character, mascot, and FR-006, and SHALL say why in the agent's details.
- **FR-002** (US1, US4): WHEN the system starts a new session of a Pi agent (0001/FR-024, and each new task session of 0052/FR-002), THE SYSTEM SHALL start Pi with a session id that the office chooses, in a form Pi accepts, that no earlier session of any agent used, and SHALL record that id before the first office input; IF the agent's command or office additions already choose, continue, resume, or fork a session, or turn off the saving of sessions, THEN THE SYSTEM SHALL add no session option, SHALL treat the session as one that the office cannot continue, and SHALL say why in the agent's details.
- **FR-003** (US1, US4): WHEN the system continues a Pi session (0001/FR-025, 0013/FR-003, 0018/FR-007, 0052/FR-005, 0052/FR-008), THE SYSTEM SHALL start Pi on the recorded session id in the agent's working folder, never by name or by latest session, and in a way that makes Pi ask no question about the session; THE SYSTEM SHALL look for the stored session in the session folder that Pi itself would use, in Pi's order: the folder option of the agent's command or office additions, else the session folder value of the login environment or the additions, else the session folder setting of Pi's settings files (the project's over the person's), else Pi's default folder inside Pi's configuration folder as the command, additions, or login environment set it; THE SYSTEM SHALL count the session as held only when a stored session in that folder records that id and, in a folder other than Pi's default one for the working folder, records the agent's working folder too; IF Pi holds no stored session with that id for that folder, THEN THE SYSTEM SHALL never start Pi on that id, and SHALL: for a continue that the person picked, show that the session cannot be continued, with the reason, and start nothing; for a continue that the office started itself (bulk resume, wake), start a new session by FR-002 and say so in the agent's details and action record; and for a task session, follow the "cannot be reopened" branch of 0052/FR-005; and IF the office cannot tell within 10 seconds whether Pi holds the session (for example, a Pi settings file, the session folder, or the first line of a stored session cannot be read), THEN THE SYSTEM SHALL start Pi on the recorded id and say in the agent's details that the office could not check it, except for a task session, which follows the "cannot be reopened" branch of 0052/FR-005.
- **FR-004** (US4): WHERE the installed Pi is at or above the minimum version, THE SYSTEM SHALL count Pi as a CLI known to name a session (0052/FR-003, 0052/SC-002), SHALL give a new task session its session name only as a start option of Pi, as one argument that Pi does not read as an option, a command, or a prompt, never typed into the terminal, and SHALL use 100 characters as Pi's name limit (A8); WHEN a task session uses the run's own session (last clause of 0052/FR-002) and that run started without the name, THE SYSTEM SHALL, in the step that names it, end that run and start Pi again on the same session id with the name option, which loses no conversation because the run had no submitted input and Pi stored no file for it; THE SYSTEM SHALL pass the name so that no shell or command host reads any of its characters, and IF that cannot be ensured for the agent's command (for example, a `.cmd` program on Windows), THEN THE SYSTEM SHALL start the task session without the name and follow 0052/FR-007; and THE SYSTEM SHALL count the name as shown in the CLI when Pi started with the name option and Pi holds a stored session with that id after the task was submitted (found as in FR-003), and otherwise SHALL follow 0052/FR-007.
- **FR-005** (US2): WHERE the hook status is on (0024/FR-024), THE SYSTEM SHALL start each Pi session so that Pi writes status reports into its terminal output, and SHALL read them as 0024 reports of that session: working as turn started, done as turn stopped, error as turn failed, blocked as permission asked, and idle as turn stopped; THE SYSTEM SHALL keep from a status report only its state and its session, SHALL discard its message, title, kind, and any other content without storing, logging, or showing it outside the terminal output, which keeps it as Pi printed it (0024/SC-010), SHALL treat a report larger than 64 KiB as no event, and SHALL drop the reports of one session beyond 50 per second (0024/FR-009); a report that the office cannot read, or with a state that it does not know, SHALL be no event (0024/FR-022); a Pi session SHALL become exact at its first status report and then follow 0024/FR-011 to 0024/FR-020 and 0024/FR-025 as an exact `claude` session does, with no office settings file and no session secret (0024/FR-001 unchanged); and WHILE the hook status is off, or the agent's command, additions, or login environment turn the status reports off (the office does not override the person's value), THE SYSTEM SHALL treat the session as estimated and say why in the details.
- **FR-006** (US3): THE SYSTEM SHALL NOT give Pi an option, an environment value, or a file that trusts the project's Pi resources, answers or skips a Pi question, or turns off a tool, extension, skill, or context file of the person; WHILE an agent of kind `pi` has an open Pi question (Terms), THE SYSTEM SHALL type no office text into it, the startup prompt and directives included; and THE SYSTEM SHALL type the startup prompt only while no Pi question is open and after the screen check of 0012 finds no question, and in a session with status reports on, also only after the first status report that is not blocked, or, IF no status report arrives within the quiet period after the first output, on the screen check alone, still without submitting it (0019/PB-3, unchanged).

### MODIFIED

- **0001/FR-020** (US1, US2): THE SYSTEM SHALL start each agent CLI with the user's own home folder, login environment, and CLI configuration, changed only by that agent's office additions and, for `claude`, by the office settings file of 0024/FR-001, which only adds the status hooks, and, for `pi`, by the one environment value that turns on its status reports (0053/FR-005). (modified by 0024 and 0053)
- **0024/FR-021** (US3): THE SYSTEM SHALL NOT change the status, the notifications, the items, the gates, or the sleep of a session of a CLI other than `claude` and, by 0053/FR-005, `pi`; for a `pi` session, a report is a status report of 0053/FR-005, "starts with the office settings file" and "runs with the office settings file" read "starts with its status reports on" and "runs with them on", and FR-007, FR-008, and FR-010 do not apply. (modified by 0053)
- **0047/FR-001** (US1): THE SYSTEM SHALL show a Command preset field directly below the Command field of the new agent form, with the presets Claude Code (program `claude`), Codex (`codex`), Gemini CLI (`gemini`), OpenCode (`opencode`), Pi (`pi`), Aider (`aider`), and Custom, in this order. (modified by 0053)
- **0051/FR-009** (US1): WHILE the Isometric style shows, THE SYSTEM SHALL draw each agent's character as the mascot of its kind: the provider mascot of the kind WHERE A15 allows it, or, for `pi`, WHERE 0053/A7 allows it, else the kind mascot of the kind, and the general mascot for every other program; SHALL make each mascot itself, in code or in a model file of its own, and SHALL ship no image or model file taken from a provider; SHALL use no logo, wordmark, or icon of a provider on a mascot, and the brand color of a provider only WHERE that provider's mascot is allowed, except that the provider mascot of `pi` is a look-alike of the Pi logo that the owner chose: simple solid blocks in the shape and the three colors of that logo (0053/A7), with no file of the Pi project; SHALL show on each mascot the eyes of the agent's status, the sleep sign, and the faded look as 0032 does; and IF the model of a mascot cannot be made, THEN THE SYSTEM SHALL draw the kind mascot of its kind, or else the general mascot, and leave the plate unchanged. (modified by 0053)

### PRESERVED

- **PB-1:** `claude`, `codex`, `gemini`, `opencode`, and other commands start, continue, name, and show their status as before. 0024/SC-008 still holds (no office settings file and no added option for `codex`, `gemini`, and `opencode`), and a Pi session also gets no office settings file.
- **PB-2:** The office creates, changes, or deletes no file in Pi's configuration and data folders (`~/.pi/agent`, or the folder that `--agent-dir`, `PI_CODING_AGENT_DIR`, `--session-dir`, or `PI_CODING_AGENT_SESSION_DIR` sets, `trust.json` and the session files included) or in the project's `.pi` folder (0001/FR-021, 0052/PB-3). To check that a stored session exists (FR-003), it reads only the session folder setting of Pi's settings files, the names of the files in the session folder, and the id and working folder in the first line of a stored session; it never reads the messages or any other content of a session, and never reads a Pi file to find the status (0024/PB-3).
- **PB-3:** The statuses stay the eight of 0001/FR-014, every status shows as text, and the plate does not change (0005/PB-3, 0024/PB-1).
- **PB-4:** In each style, the character of each kind follows 0032/FR-001 as it holds when this change ships (as modified by 0051, and also by 0069 when 0069 has shipped first), and the kind `pi` follows it like every other kind; this change does not alter the characters or mascots of `claude`, `codex`, `gemini`, `opencode`, and the general kind in either style.
- **PB-5:** Directives to a Pi agent follow the delivery conditions, the queue, the holds, and the screen checks of 0012, 0007, and 0024/PB-4 unchanged. A status report only makes the office stricter or faster, and never skips a screen check.
- **PB-6:** A command whose program is not exactly `pi` (for example `pip`, `pi-agent`, `python`, or `npx` that runs Pi) keeps its kind as before; the `npx` case is in Edge cases.

## User experience

- **New agent form:** the Command preset field lists Claude Code, Codex, Gemini CLI, OpenCode, Pi, Aider, and Custom. Picking Pi shows `pi` as fixed text (0047/FR-002). A command `pi ...` opens with the Pi preset (0047/FR-006, unchanged).
- **Agent details:** the status source `exact`, `estimated`, or `late` (0024/FR-019) also shows for Pi, with a reason when it is not `exact`. The reasons cover: the hook status is off; Pi older than 1.6.1 runs as a general command; the command turns Pi's status reports off; the command chooses its own session, so the office cannot continue it. The plan chooses the wording.
- **Agent list and Needs you:** `asks permission` shows while Pi reports blocked (0024/FR-020, 0024/FR-018). No `compacting` text shows for Pi (A5).
- **Session list:** Pi sessions are listed and can be continued as for other CLIs (0001/FR-025). A session that Pi no longer holds shows "cannot be continued" with the reason.
- **Settings:** the description of the hook status setting names `claude` and `pi`.
- **Office view:** the Pi character (Flat) and the Pi mascot (Isometric). Characters stay hidden from assistive technology (0032/FR-001); the accessible name and the plate do not change.
- **States:** success (US1 scenarios 1 to 3, US2 scenarios 1 and 2); the not-continuable error (US1 scenario 4, FR-003); the general fallback for an old Pi (US1 scenario 5, FR-001); a Pi question shown, waiting (US2 scenario 3, US3, FR-006); the hook status off, estimated (US2 scenario 4, FR-005); the mascot fallback (US5 scenario 4, 0051/FR-009). There is no empty or loading state of its own: an empty session list and a starting agent show as today.
- **No design link:** the change adds a preset, text, and two drawings to existing places. The Pi logo that the owner supplied is the reference look of the mascot (A7).
- **Accessibility:** every new text shows as text, never only as color, eyes, or a drawing (0005/PB-3). The preset field works with the keyboard alone, as 0047 defines.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Pi session record (extends the session of 0001) | One session of a Pi agent. | the CLI session id that the office chose (FR-002), whether the office can continue it, the reason when not | Belongs to one agent. The id is unique across all sessions of all agents. A task session of 0052 on a Pi agent uses the same id. |
| Status report | One state change that Pi writes into its terminal output. | the state only (FR-005) | Transient: belongs to the session in whose terminal it arrives, and is not stored. |

## Success criteria

- **SC-001:** On each of Linux, macOS, and Windows, a person completes a full task in Pi through the attached terminal (start, prompt, stop a run with Escape, Ctrl+C, and continue the previous session) without another terminal (0001/SC-002 for Pi).
- **SC-002:** 10 new sessions of Pi agents get 10 different recorded ids; 10 of 10 continues (5 picked by the person, 3 by bulk resume, 2 by wake) show the history of their own session; 0 starts are by name or by latest session.
- **SC-003:** On each of Linux, macOS, and Windows, in 20 turns of a real Pi agent, 20 of 20 changes to `waiting for input` show within 1 second of the end of the answer, and 20 of 20 changes to `working` within 1 second of the prompt, with the status source `exact`.
- **SC-004:** On each of Linux, macOS, and Windows, with a project trust question, a first-time setup question, and an extension dialog that reports blocked, 10 of 10 show `waiting for input` with `asks permission` within 1 second; 0 characters of the startup prompt and 0 of 50 directives are typed while a question shows; with idle sleep on, 0 sleeps happen in 3 times the idle time; the office answers 0 questions; and in 10 extension dialogs during which a tool prints a false idle or done report and the person gives no input, 0 office characters are typed; and in 10 custom extension dialogs that wait for the person with no blocked report, 0 office characters are typed, the startup prompt and directives included.
- **SC-005:** With the hook status off, with `PI_PROGRAM_STATUS=0` in the agent's additions, and with Pi below the minimum version, 100% of sessions are estimated and follow the quiet period, with the reason in the details.
- **SC-006:** Of 10 task directives to a Pi member (0052) whose command holds no message for Pi, the first one to a freshly started member included, 10 of 10 arrive as the first submitted input of a new session, and 10 of 10 session names show in Pi's own `/resume` list.
- **SC-007:** With 6 agents whose commands are `claude`, `codex`, `gemini`, `opencode`, `pi`, and another program, the Flat style shows 6 different characters and the Isometric style 6 different mascots, and in each style each agent shows the character that 0032/FR-001 gives its kind (PB-4); a review of both styles finds 0 logos, wordmarks, icons, or files taken from a provider, and 0 brand colors of a provider outside a mascot that 0051/A15 or A7 allows; the Pi mascot shows the 8 eye forms of the table "Eyes by status"; the app holds 0 image or model files of the Pi project.
- **SC-008:** A create with the Pi preset and the arguments `--x` sends `pi --x`, and with empty arguments `pi`, 10 of 10 times.
- **SC-009:** During a test session of Pi, office-harness changes 0 files in Pi's configuration and data folders and in the project's `.pi` folder; of 100 status reports that are malformed, have an unknown state, or are printed by a tool of another agent's session, 0 change the status of any other agent, and 0 unreadable ones change any status.
- **SC-010:** On Linux and on Windows, of 20 task directives to a Pi member whose task names hold `&`, `|`, `%`, `^`, `"`, `;`, `$(...)`, or a leading `-` or `/`, 0 run a command and 0 are read by Pi as an option or a prompt; each task session either shows its full session name in Pi's `/resume` list or starts without it and is marked "name not in the CLI" (0052/FR-007).

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| Pi is below 1.6.1, or `pi --version` fails or prints no version (another program named `pi`). | Invalid | The session runs as a general command; the details say why (FR-001). |
| The command already has `--session`, `--session-id`, `-c`/`--continue`, `-r`/`--resume`, `--fork`, or `--no-session`. | Boundary | No session option is added; the session cannot be continued by the office; the details say why (FR-002). |
| The command has `-p`/`--print` or `--mode json` or `--mode rpc`. | Boundary | No TUI and no status reports; the session is estimated; the office still answers nothing (FR-005, FR-006). |
| The command runs Pi through `npx`, a script, or tmux. | Boundary | The kind follows the program name (general for `npx` or a script, PB-6). Inside tmux the reports do not arrive, so the session stays estimated. |
| The agent's working folder changed since the session started (0037). | Failure | Pi holds no session with that id for the new folder, so FR-003 applies; the office never runs Pi in the old folder. In a session folder that holds the sessions of every working folder, the office compares the working folder that the stored session records (FR-003), so it does not count the session as held. |
| The stored session was deleted, or the person used `--session-dir` differently between runs. | Failure | FR-003 applies. |
| A session never got a submitted input, so Pi stored no file. | Empty | A wake or bulk resume of it starts a new session by FR-003; nothing is lost. A pick by the person shows "cannot be continued". |
| First start on a machine: Pi shows first-time setup. | Boundary | FR-006 holds: no office text until the person finishes it. |
| The folder has `.pi/settings.json` or `.agents/skills`. | Unauthorized | Pi asks the trust question; FR-006 holds; the office never passes `--approve`. |
| Pi needs a sign-in. | Failure | Pi reports blocked with kind auth; it shows as `asks permission`; no sign-in check of 0019 runs for Pi (A6). |
| The person answers a Pi question during a run. | Concurrent | Pi reports working; the ask ends and the status is `working` (0024/FR-011). |
| The person presses Escape to cancel a run. | Concurrent | Pi reports idle; the status is `waiting for input` with the event `finished its turn` (A3). |
| Pi compacts the conversation. | Boundary | Shown as `working`; no `compacting` text (A5). |
| A tool inside Pi prints a status sequence. | Unauthorized | It can change only the status of its own session; the screen checks stay (A10). |
| The hook status setting changes while Pi runs. | Concurrent | The change applies from the next session start (0024/FR-024). |
| The person types `/new`, `/resume`, `/fork`, or `/clone` inside Pi. | Concurrent | The run now shows another Pi session than the recorded one; the office keeps the recorded id, and a later continue opens the recorded session (A11). |
| Pi exits on its own or crashes. | Failure | `exited` or `failed`, as for any CLI (0001). |
| On Windows the program is `pi.cmd` or `pi.exe`. | Boundary | The kind is `pi`; the extension is ignored (FR-001). |
| The session name of a task is longer than 100 characters, or its task name starts with `-` or `/`. | Boundary | The task name is shortened to the limit (0052/FR-003), and the session name is passed as one start argument that Pi does not read as an option or a command (FR-004). |
| On Windows the program is `pi.cmd`, and the task name holds characters that the command host reads, such as `&`, `|`, `%`, or `^`. | Unauthorized | The task session starts without the name and is marked "name not in the CLI" (FR-004, 0052/FR-007). |
| The version check of Pi hangs or waits for input (another program named `pi`). | Failure | The check ends after 5 seconds with its processes; the session runs as a general command (FR-001). |
| A Pi settings file of the person or of the project moves the session folder. | Boundary | The office looks in the folder that the setting names, as Pi does, and continues or shows "cannot be continued" by FR-003. |
| A Pi settings file, the session folder, or the first line of a stored session cannot be read within 10 seconds. | Failure | A continue starts on the recorded id with a note that the office could not check it; a task session follows 0052/FR-005 (FR-003). |
| An extension shows a custom dialog that waits for the person and sends no blocked report. | Unauthorized | The status follows the reports and may not show `asks permission`; the screen check of 0012 still finds the question, so the office types no text into it, the startup prompt and directives included (FR-006). |
| The agent's command holds `--`. | Boundary | Pi reads every argument after `--` as a message, so the office places its own session and name options before `--`, or, if it cannot, treats the command as one that it cannot add options to: no session option and no name, and the details say why (FR-002, FR-004). |
| The agent's command holds a message for Pi (an argument that is not an option). | Boundary | Pi submits it at every start, a task session start included, before the task; the office keeps the person's command, and the task is then not the first submitted input of that session (SC-006 counts only commands without a message). |
| A task directive reaches a freshly started Pi member whose run had no submitted input. | Boundary | The office uses that run's session id, starts Pi again on it with the name option, and then submits the startup prompt and the task; nothing is lost, because Pi stored no file yet (FR-004). |
| A Pi question closes without person input (for example, an extension dialog with a time limit). | Boundary | The question stays open for typing until the next person input is followed by a report that is not blocked; directives wait and follow the withdrawal after 10 minutes (0012/FR-005) (FR-006). |
| The person's login environment holds `PI_PROGRAM_STATUS=0`. | Boundary | The office keeps that value; the session is estimated, and the details say why (FR-005). |
| The person's first key in a trust question is an arrow key. | Concurrent | The question stays open for typing until Pi reports a state that is not blocked; no office text is typed in between (FR-006). |

## Assumptions

- **A1:** The Pi facts come from Pi's documentation and the installed 1.9.1. The plan checks each on the installed version in a hands-on run before it relies on it. Where a fact is wrong, the session is estimated or general, and the fallback of this spec holds. Nobody has yet checked that the pseudo terminal of Windows passes the status reports through; the plan checks it, and where it does not, Pi sessions on Windows are estimated with the reason in the details, and SC-003 and the `asks permission` part of SC-004 apply only where the reports arrive.
- **A2:** The minimum version is 1.6.1: session ids at start (0.76.0), names at start (0.78.0), status reports (1.1.0), and blocked reports for the trust and setup questions before the TUI (1.6.1). Below it, Pi runs as a general command.
- **A3:** Pi reports idle both at start and after the person cancels a run. The office shows both as `waiting for input`, and after a cancel with the event `finished its turn`, because Pi gives no separate event for a cancel.
- **A4:** Every blocked report counts as a permission ask of 0024, whatever its kind (permission, question, auth), because each waits for the person and must keep directives and sleep away. The event text stays `asks permission`.
- **A5:** Pi reports a compaction as working. The office does not read the message that names it, so a compaction counts as a turn, which already keeps directives away (0012 types only while the target waits). `compacting` does not show for Pi.
- **A6:** No sign-in check (0019) runs for Pi: Pi works with many providers and has no single status command. A start works as today (0019/PB-2).
- **A7:** The owner chose the Pi logo as the reference look for the Pi mascot on 2026-12-12: square blocks that form a "pi" shape on a 4 by 4 grid, with a coral top bar and right leg, a blue left leg with a step, and a yellow short right stroke. As for the four kinds of 0051/A15, office-harness builds a recognizable look-alike from simple solids and ships no file of the Pi project. The owner chose provider look-alike mascots for 0051 and supplied the Pi logo as the reference, and so accepts the trademark risk of this look-alike too (decided 2026-12-13, Clarifications). For `pi`, this assumption takes the place of 0051/A15 in 0051/FR-009 as modified. The Pi project also has a separate mascot character; it is not used.
- **A8:** Pi documents no limit for a session name; the office uses 100 characters, the cap of 0052/FR-003.
- **A9:** The office-wide hook status setting (0024/FR-024) also turns Pi's status reports on and off; there is no separate setting.
- **A10:** Status reports arrive in the session's own terminal output. As in 0024/A3, a process of the same user, the CLI's own tools, or text that Pi shows can write such a report. It can change only the displayed status of its own session. It cannot open the way for office text into a Pi question, because a report that is not blocked ends an open Pi question only after a person input (Terms, FR-006), and the screen checks of 0012 and 0018 stay. The office needs no session secret for them.
- **A11:** Pi's own session commands inside the TUI are the person's choice; the office does not follow them. The office's record of the session stays the id it chose.

## Out of scope

- Pi's print, JSON, and RPC modes as agent modes; running Pi as a library.
- Loading any office extension, hook, or package into Pi; writing Pi settings.
- A sign-in check for Pi (A6), and the install or update of Pi.
- Showing Pi's model, thinking level, token use, or cost; reading the content of Pi sessions.
- Mapping Pi's branches inside a session (`/tree`, `/fork`, `/clone`) to office sessions.
- A `compacting` text for Pi (A5).
- The Pi project's separate mascot character; animation beyond 0032 and 0051.
- Kinds for other CLIs (for example, the Aider preset still runs as a general command).
- Split: proposed 0053 Pi sessions and status, then a separate change for the Pi character and mascot; kept as one because the owner asked for the Pi mascot to live in this change.

## Clarifications

### Session 2026-12-12

- Q: Does the owner's acceptance of the trademark risk for mascot look-alikes (0051) cover the Pi logo look-alike? → A: Yes (A7); decided on 2026-12-13, see below.
- Q: Which look is the reference for the Pi mascot? → A: The Pi logo that the owner supplied (A7), not the project's separate mascot character.
- Q: When the office cannot check whether Pi still holds a session, does a continue start on the recorded id? → A: Yes, with a note in the details; Pi then opens the session or starts an empty one under that id, and no data is lost. A task session follows 0052/FR-005 instead (FR-003). Decided on 2026-12-13.
- Q: When the person's own environment turns Pi's status reports off, does the office's hook status setting override it? → A: No; the person's value wins and the session is estimated (FR-005). Decided on 2026-12-13.

### Session 2026-12-13

The seven open questions of the first draft are decided with their recommended defaults: the four answers above, and the three below on trust, the preset, and the sign-in check. The owner can still change any of them before approval. No question stays open.

- Q: Does the Pi mascot break the "no logo" rule of 0051/FR-009? → A: The owner chose provider look-alike mascots for 0051 and supplied the Pi logo as the reference, accepting the look-alike risk. This change modifies 0051/FR-009 so that the provider mascot of `pi` is a look-alike of that logo built from simple solids (A7).
- Q: Does the office ever pass `--approve` so that the trust question does not show? → A: Never; the person answers Pi's trust question in the terminal (FR-006).
- Q: Preset label and position? → A: "Pi", after OpenCode and before Aider (0047/FR-001 as modified).
- Q: A sign-in check for Pi? → A: None (A6).
- Q: How does the office tell a session that Pi does not hold from one that it cannot check? → A: It looks where Pi looks, in Pi's order, the session folder setting of Pi's settings files included, and compares the id and the working folder that a stored session records; only a setting, folder, or session that it cannot read within 10 seconds gives "cannot tell" (FR-003, PB-2).
- Q: Does a custom dialog of an extension that sends no blocked report open the way for office text? → A: No; the screen check of 0012 stays on in a session with status reports, and the startup prompt waits for it too (Terms, FR-006).
- Q: The first task to a freshly started Pi member reuses a run that started without a name. How does its name reach Pi's `/resume` list? → A: The office starts Pi again on the same id with the name option; nothing is lost (FR-004).

### Session 2026-12-13, after approval

- Q: Change 0069 makes each Flat character a flat picture of its mascot. PB-4 and SC-007 stated the old Flat rule of 0032/FR-001. Amend them now? → A: Yes; the owner decided on 2026-12-13. PB-4 and SC-007 follow 0032/FR-001 as it holds when this change ships, so 0053 and 0069 can ship in either order.

## Deviations

None yet.
