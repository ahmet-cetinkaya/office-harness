# Private files out of the agents' reach

## Intent

The office keeps its token, its database, its store key file, and the stored output of every terminal in one private folder, and the processes of an agent session cannot reach that folder where the OS allows it. The app and the documentation say where it applies and which reaches stay open. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0080-agent-private-files](../changes/archive/0080-agent-private-files/SPEC.md) (modifies 0001/FR-009, whose final text is in [Office server and terminal](server-and-terminal.md))

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: none.

Changes of other capabilities that this file names:

- 0001: [Office server and terminal](server-and-terminal.md)
- 0024: [Exact agent status from CLI hooks](agent-status.md)
- 0026: [Secrets that reach running agents](agent-secrets.md)

## Change 0080: The office's private files stay out of the agents' reach

### Intent

The office keeps its token, its database, its secret store key file, and the stored output of every terminal in its data folder, readable only by the OS user who owns the office (0001/FR-009). An agent session runs as that same OS user, so every process that a session starts has the same right to read those files. The office's rules about who may do what (the token proof of 0001/FR-007, the limits of the agent connection of 0002, the confirmations of 0074) assume that only the person's own programs hold the token. This change hardens that assumption: the private files move into one private folder, and, on Linux and macOS, the processes of an agent session cannot reach that folder. Where the OS cannot hide it (Windows, or a system that refuses), the office says so in the app and in its documentation, so that the person knows what the boundary is. It closes the reading of the private files, not every way in: the reaches that stay open (a login to the same machine, scheduled jobs, user-level services, the person's own programs) are named in A7, and the app says "hidden from agent file reads", not more.

### Requirements

- **0080/FR-001** (US1, US2): THE SYSTEM SHALL keep the private files in one private folder inside the data folder, and SHALL keep outside it only the files that an agent session needs: `server.json`, `server.lock` (it holds no value and keeps the single-server lock of the data folder where an older server also takes it), the hook settings files of the running sessions, the agents' worktrees, and the login copies of the program.
- **0080/FR-002** (US1): WHEN an agent session starts on Linux, or on macOS while its switch is on (A9), and the OS lets the office hide the private folder, THE SYSTEM SHALL start the session hidden (Terms), for every agent, every CLI kind, every general command, and every temp, and for each process that the session starts, whether it stays attached or not; and THE SYSTEM SHALL keep the private folder hidden for the whole session, also through the entries that the OS shows for another process (its open files, its root and working-folder links, its environment) of the server, the app, and another session; and THE SYSTEM SHALL keep `server.json`, the login copies of the program, and the hook settings files, which stay outside the private folder, readable but unchangeable by the session, as a further barrier (A7 names what it does not cover).
- **0080/FR-003** (US1): THE SYSTEM SHALL start each agent session, hidden or not, with the home folder, login environment, and CLI configuration of 0001/FR-020 unchanged, and SHALL keep the call helper, the status hook files of the session, the worktree of the agent, and the CLI's own start working.
- **0080/FR-004** (US2): WHEN the server starts on any OS and finds a private file in the old place, THE SYSTEM SHALL move all of them into the private folder before the server serves any client, as one step in which the database moves as one file once its write-log is folded in, and in which either every file moves or every file stays where it was; SHALL keep the token and every record as they were; SHALL leave no private file in the old place and one note file there that names the private folder and holds no secret; and SHALL start the move only while it holds the single-server lock of the data folder, `server.lock`, which stays where it is, and SHALL refuse the start, moving nothing, when another server holds it; IF the move cannot finish, THEN THE SYSTEM SHALL undo any file already moved, serve with the old layout, let the app find the token in the old place, show the not-hidden line of FR-005 with the reason "the move did not finish", and try again at the next start, and IF the undo cannot finish, THEN THE SYSTEM SHALL refuse the start with a message that names the files; and IF the server stops during the move, THEN THE SYSTEM SHALL finish or undo the move at the next start, so that no private file is lost or doubled.
- **0080/FR-005** (US3): THE SYSTEM SHALL show the protection state as one line of text in the Office token card of the Settings view: "Private files: agents on this machine can read them" with the reason in words (this system does not allow it, Windows, the move did not finish) while the move did not finish or a running session started not hidden; otherwise "Private files: no agent session is running" while no session runs (with the reason "Windows does not offer this yet." added on a system that cannot hide); otherwise "Private files: hidden from agent file reads"; and THE SYSTEM SHALL NOT show "hidden from agent file reads" while a running session started not hidden.
- **0080/FR-006** (US2): WHEN the person regenerates the token (0001/FR-010), exports or imports the office (0061), starts the app at login, or starts the server with another data folder, THE SYSTEM SHALL give the same result as before this change, with the files in the private folder.
- **0080/FR-007** (US1): THE SYSTEM SHALL NOT put the path of the private folder, the path of a private file, or any value from a private file into an agent's environment, command line, briefing, or terminal replay.
- **0080/FR-008** (US3): THE SYSTEM SHALL state in the documentation shipped with the app and in the not-authorized text of the app (0001/FR-027) where the token file is, and SHALL state in the documentation what the private folder holds, that an agent session on Linux, and on macOS while its switch is on (A9), cannot read it, that an agent session on Windows and on a system that does not allow the hiding can read it, and the reaches that stay open on every system (A7), each by name, with the advice to regenerate the token after the first hidden start because earlier copies still hold the old one (the advice covers the token, not the store key or the secrets of an old copy).
- **0080/FR-009** (US3, US1): IF the office cannot hide the private folder for a session, THEN THE SYSTEM SHALL start the session not hidden, SHALL add one entry to the action record of that agent, once for each start, with the office as actor and the reason in words, and SHALL show the not-hidden line of FR-005 while that session runs.

0080 also modifies 0001/FR-009; its final text is under Change 0001 in [Office server and terminal](server-and-terminal.md).

### Preserved behaviors

- **0080/PB-1:** A client reads terminals, types, or controls agents only after it presents a valid office token (0001/FR-007); an agent connection still answers only the requests of 0002 and its later changes. Hiding the files adds a barrier and takes no right away from the person.
- **0080/PB-2:** An agent CLI starts with the user's own home folder, login environment, and CLI configuration, changed only as 0001/FR-020 says, and the office changes no file in a CLI's own folders (0001/FR-021).
- **0080/PB-3:** The regeneration of the token rejects the old token and closes every connection that used it (0001/FR-010); the keyring or key file custody of the store key is as 0026/FR-003 says; the office backup carries no token, store key, or private file (0061/FR-002).
- **0080/PB-4:** The status hooks of 0024 and 0050 and their settings files work as they do (0024/FR-001 to 0024/FR-004).
- **0080/PB-5:** The server accepts connections from the same machine only (0001/SC-006), and the person's own terminal tab types into the agent as before.

### Terms

| Term                                                | Meaning                                                                                                                                                                                                                                                                                                                                             |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Office, background server, agent, CLI, office token | As defined in 0001.                                                                                                                                                                                                                                                                                                                                 |
| Agent session                                       | The CLI process that the office starts for an agent, and every process that it starts, for as long as the session lasts (0001/FR-001).                                                                                                                                                                                                              |
| Private folder                                      | The one folder inside the data folder that holds the private files of FR-001.                                                                                                                                                                                                                                                                       |
| Private files                                       | The token, the database with its write log and shared-memory files, the store key file and its name file, the server log, and the stored terminal output.                                                                                                                                                                                           |
| Hidden                                              | A private folder that an agent session cannot read, list, create in, change, or delete in, by any path, and cannot reach through the entries that the OS shows for another process (its open files, its root and working-folder links, its environment; on macOS the equivalents that the plan names). The reaches that stay open are listed in A7. |
| Protection state                                    | One per session, set at its start: hidden, or not hidden with the reason. The card of FR-005 shows the worst state of the running sessions.                                                                                                                                                                                                         |

### User experience

- **Flow:** the Office token card of the Settings view (0049/FR-001, Security group) keeps its title, its text, and its "Regenerate token…" button (0049/PB-2), and gains one line of text under its summary: the protection state of FR-005. No new control and no new dialog, except a Retry button that appears only while the protection state cannot be read (contract `protection.md`).
- **States:**
  - Hidden: "Private files: hidden from agent file reads", while every running session is hidden (FR-005; US3 scenarios 1 and 3).
  - No session: "Private files: no agent session is running" (FR-005; US3 scenario 3).
  - Not hidden: "Private files: agents on this machine can read them", then the reason, for example "Windows does not offer this yet." or "This system does not allow it.", while any running session is not hidden (FR-005, FR-009; US3 scenarios 2 and 3).
  - Move did not finish: the not-hidden line with the reason "the move did not finish" (FR-004; US2 scenario 2).
  - Loading and error: "Loading the protection state", and "The protection state could not be read" with Retry.
- **Accessibility:** the line is text in the card, read by a screen reader with the card (0001/FR-028, 0049/PB-7).
- **No design link:** the change adds one line of text to an existing card.

### Key entities

| Entity           | Represents                                                        | Key attributes                               | Identity and relationships                                                                                      |
| ---------------- | ----------------------------------------------------------------- | -------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Private folder   | The folder of the private files.                                  | place inside the data folder, files it holds | One per office, inside the data folder (0001).                                                                  |
| Protection state | Whether one session that the office starts can reach that folder. | hidden or not hidden, reason when not hidden | One per session, set at its start; the card shows the worst state of the running sessions, and the failed move. |

### Success criteria

- **0080/SC-001:** On Linux, and on macOS while its switch is on (A9), in 14 agent sessions (`claude`, `codex`, `gemini`, `opencode`, `pi`, a general command, and a temp, each twice), each of 4 attempts (read the token file, read the database file, list the private folder, create a file in it) fails, from the session's own process and from a detached process of the session (112 of 112 attempts fail); in each session, each of 4 attempts through an entry of another process (an open file, the root link, the working-folder link, the environment) of each of 3 processes (the server, the app, another session) reads 0 bytes of a private file (168 of 168 attempts); each of 2 attempts to change `server.json` and the login copy of the program fails in each of the 14 sessions (28 of 28), and in each session whose kind gets a hook settings file (0024) an attempt to change that file fails while the session still reads it (all such sessions); 0 of 14 sessions fail to start because of the hiding.
- **0080/SC-002:** In the same 14 sessions, the call helper answers "who am I" (14 of 14), a commit in the agent's worktree works (14 of 14), and the CLI shows its home folder, login environment, and CLI configuration as without the hiding (14 of 14).
- **0080/SC-003:** On each of Linux, macOS, and Windows, an office in the old layout with 5 agents, 3 projects, 2 secrets, and a token is started once with the new version: the app connects with the same token value (1 of 1), the counts of agents, projects, secrets, and stored outputs are equal (4 of 4), 0 private files remain in the old place, one note file there holds 0 values from a private file (1 of 1), the database is in the private folder as one file with no write-log or shared-memory file left behind (1 of 1), and a second start moves 0 files.
- **0080/SC-004:** On each of Linux, macOS, and Windows, a move that cannot finish (the folder is read-only, or an error after the first file moved) leaves 100% of the files in the old place (0 files moved, 0 doubled), the office serves (1 of 1), the card shows the not-hidden line with the reason "the move did not finish" (1 of 1), and the next start after the cause is gone moves all files (1 of 1); the app connects with the token in the old place while the old layout is served (1 of 1); with a server of an older version running against the data folder, the start is refused (1 of 1) and 0 files move (1 of 1); after an undo that cannot finish, the start is refused with the files named (1 of 1); after a stop in the middle of a move, the next start leaves 0 files lost and 0 doubled (1 of 1).
- **0080/SC-005:** On Windows and on a Linux system that does not allow the hiding, 10 of 10 agents start, the card shows the not-hidden line with its reason (2 of 2), and each of the 10 has 1 action record entry with the reason (10 of 10); on Linux and macOS with the hiding on, the card shows "hidden from agent file reads" with 2 of 2 running sessions hidden, and 0 action record entries for the hiding; with 1 hidden and 1 not hidden session running, the card shows the not-hidden line (1 of 1) and "hidden from agent file reads" again after the not-hidden one ends (1 of 1); with no session running and a finished move, the card shows "no agent session is running" (1 of 1); 0 of 10 sessions that started not hidden are called hidden.
- **0080/SC-006:** A scan of the environment, command line, briefing, and terminal replay of 14 sessions finds 0 paths into the private folder and 0 values from a private file.
- **0080/SC-007:** The regeneration of the token, an export and an import of the office, the login start, and the start with another data folder each give the same result as before the change (4 of 4 results, 1 of 1 for the data folder).
- **0080/SC-008:** A read of the documentation finds, on the pages about the data folder, the token, and agents, the 3 statements of FR-008 about the private folder and the sessions (3 of 3), and finds that the steps to regenerate the token and the not-authorized text of the app name the private folder (2 of 2), and that the documentation names each of the 10 numbered residual reaches of A7 (10 of 10), says first that a user-level service of a systemd system can run a program outside the session through the user bus, and advises regenerating the token after the first hidden start, saying that this covers the token and not the store key or the secrets in an old copy.
- **0080/SC-009:** On each of Linux, macOS, and Windows, after the first start, the token, the database with its write-log and shared-memory files, the store key file where it exists (the OS keyring may keep the key instead, 0026/FR-003), and the stored output are inside the private folder (every group that exists) and readable only by the OS user who owns the office (every group that exists).
- **0080/SC-010:** A test of the card text finds, in each of its 4 states (not hidden, no session, hidden from file reads, could not be read), that the line claims nothing that A7 leaves open: with the hiding on it says "hidden from agent file reads" and never a plain "hidden" or "hidden from agents" (4 of 4 states).

### Assumptions

- **0080/A1:** "Hidden" is a property that the OS gives without administrator rights. On Linux it needs a feature that some systems switch off for programs of an ordinary user; on macOS it needs the tool that the OS gives for limiting a program's files, which the plan checks on the supported macOS versions. Where the plan finds no such way, the state is not hidden (FR-009).
- **0080/A2:** An agent still starts when the hiding is not available: a person without it would otherwise not be able to use the office at all. The state is shown and recorded instead (FR-005, FR-009). A setting that refuses to start agents without the protection is out of scope; the owner may ask for it.
- **0080/A3:** Windows is a recorded gap: a way that needs no administrator rights is not part of this change, and a later change may close it. The state and the documentation say so (FR-005, FR-008).
- **0080/A4:** The private folder holds the files of FR-001 and nothing that an agent session needs; the plan checks the list against the files that the office writes and reads, and a file that a session needs stays outside. The plan also confirms that the start nonce in `server.json` is a public value and not a proof secret.
- **0080/A5:** The OS keyring is not changed. A process of the same user can ask it for the store key on systems whose keyring is open to the user's processes. This change does not make the keyring custody safer; it keeps the key file, the database, and the token out of the reach of agent sessions (Out of scope).
- **0080/A6:** The status hook files of running sessions stay readable by agent sessions, because a session reads its own file. A session can read the file of another session. What it can do with it is limited to the displayed status of that session (0053/A10, 0024/A3).
- **0080/A7:** Out of the reach of this change: attaching to a running program as a debugger, tracing it, and reading its memory; where the OS limits these by default, this change relies on it. Closed (FR-002): reading the private folder by any path, through the entries that the OS shows for another process, and from a process that the session starts. Not closed, and named in the documentation (FR-008), as these 10 numbered reaches: (1) a login to the same machine with the person's own keys (ssh to localhost); (2) a scheduled job (cron, at, and their equivalents); (3) a user-level service (a service manager, a desktop message bus, a launchd agent) that the session asks to run a program; (4) a terminal multiplexer, an editor, or a terminal program whose control socket the session can reach; (5) a container engine, which resolves a mounted path outside the session; (6) the person's desktop (windows and input); (7) the shell startup files and autostart entries of the person, which a session can write; (8) the renaming or replacing of the data folder or of a folder above it, which a session can do, and a mount of the folder that the person makes after the session starts; (9) a copy of a private file that exists from before the first hidden start (a backup, a snapshot, a hard link), and a process of an old session that survived the update; (10) any program that the person runs. These need a change of the session's environment or of the person's own files that FR-003 and 0001/FR-021 do not allow. The card therefore says "hidden from agent file reads", never a plain "hidden", and claims no more than this list leaves closed. The plan records, for each OS, which closed reaches its mechanism covers; one that it cannot cover makes the sessions of that OS not hidden with the reason "this system does not allow it" (FR-009).
- **0080/A9:** The hiding on macOS is a switch of the build. It is off, and macOS sessions start not hidden with the reason "this system does not allow it" (FR-009), until a run on macOS shows that a sandboxed session still starts the CLIs and their tools (a nested sandbox, `ps`, `pgrep`, `git`, `ssh`); the plan names the run and flips the switch with that evidence. While it is off, the statements for macOS in FR-002, FR-008, SC-001, SC-002, and SC-008 read as for a system that does not allow the hiding.
- **0080/A8:** The move of FR-004 is one-way: a later version does not move the files back. The note file that FR-004 leaves in the old place is one that the plan checks an older version ignores; without it, an older version would not find the token and database and would make a new office with a new token. The person who goes back to an older version moves the files by hand (the documentation names the files, FR-008).

### Out of scope

- A separate OS user, a container, or a virtual machine for agents. It is the only complete answer to a hostile same-user process, and it needs administrator rights and changes how the CLIs find their logins.
- Telling an agent session from another program by the process that opened a connection (a lineage check). A process that detaches from its parent defeats it, so it adds a speed bump and no boundary.
- The OS keyring custody of the store key (A5), the hook settings files (A6), and attaching to a running program (A7).
- Hiding the private folder on Windows (A3), and a setting that refuses to start agents when the hiding is not available (A2).
- Hiding the person's own files, the agent's worktree, or the CLI's own files from the agent.
- Changing the token proof, the token length, or the requests of the agent connection.

### Notes from Deviations

- **0080/SC-001, hook settings file.** SC-001 counts the change and the read of a hook settings file only in the sessions whose kind gets that file (today `claude`, 0024); the test takes that set from the office's rule for each kind. Decided by the owner on 2026-12-20.
- **0080/FR-005, Retry.** The Office token card shows a Retry button only while the protection state cannot be read (contract `protection.md`). Decided by the owner on 2026-12-20.
- **Evidence limits** of this change are in the archived plan.
- **Edge cases, user stories, and the clarifications** are in the archived spec.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0080-agent-private-files - 2026-12-20 - modified 0001/FR-009, whose final text is in [Office server and terminal](server-and-terminal.md)
