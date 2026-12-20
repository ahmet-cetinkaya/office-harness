---
status: in_progress
shape: full
capability: agent-confinement
supersedes:
approved_by: independent review on the owner's behalf (plan gate PASS at e93e01d)
approved_at: 2026-12-18
---

# 0080: The office's private files stay out of the agents' reach

## Intent

The office keeps its token, its database, its secret store key file, and the stored output of every terminal in its data folder, readable only by the OS user who owns the office (0001/FR-009). An agent session runs as that same OS user, so every process that a session starts has the same right to read those files. The office's rules about who may do what (the token proof of 0001/FR-007, the limits of the agent connection of 0002, the confirmations of 0074) assume that only the person's own programs hold the token. This change hardens that assumption: the private files move into one private folder, and, on Linux and macOS, the processes of an agent session cannot reach that folder. Where the OS cannot hide it (Windows, or a system that refuses), the office says so in the app and in its documentation, so that the person knows what the boundary is. It closes the reading of the private files, not every way in: the reaches that stay open (a login to the same machine, scheduled jobs, user-level services, the person's own programs) are named in A7, and the app says "hidden from agent file reads", not more.

## Context

- 0001/FR-009 makes the office token and the stored terminal output readable only by the OS user who owns the office. It does not say who else runs as that user. 0001/FR-020 starts each agent CLI with the user's own home folder, login environment, and CLI configuration, and 0001/FR-021 forbids any change to a CLI's own files; neither limits what an agent session can read elsewhere.
- The data folder today holds `office.db` (with its write log and shared-memory files), `token`, `secrets.key` (only when the OS keyring does not keep the store key, 0026/FR-003), `secret-office-id`, `server.json`, `server.lock`, `server.log`, `output/`, `hooks/`, `worktrees/`, and `bin/` (docs/operations.md).
- An agent session needs some of those files: the call helper reads the port from `server.json` at the path in `OFFICE_HARNESS_SERVER_FILE` (0002, docs/agent-api.md), a `claude` session reads its own settings file from `hooks/` (0024), the agent works in its own git worktree under `worktrees/` (0010), and the helper program is a copy under `bin/` (0001, login start). It does not need the token, the database, the store key file, or the output of other sessions. The call helper is the only feature that reads `OFFICE_HARNESS_SERVER_FILE`, and `server.json` holds the port, the protocol and version, the build id (0048/FR-004), and a start nonce, and no secret; so the variable stays, and what it names stays outside the private folder (FR-001, FR-007).
- The OS keyring is not changed by this change (A5). The status hook files in `hooks/` stay readable to the sessions that use them (A6).
- Some earlier text says that a program with the owner's rights can read the token file and every secret (0026, its threat table and A2) and that a process of the same OS user is as trusted as the person (0024/A3). After this change that no longer holds for agent sessions on Linux and macOS; it stays true for the keyring and the hook files, and for Windows. The plan updates those statements and the places that name where the token file is: 0001/FR-027 (the not-authorized text of the app) and the pages of docs/operations.md.
- A temp, a general command (a shell or a script), and every agent of every CLI kind run as agent sessions; so all of them are covered.
- The requirements describe behavior only. The plan decides how the OS hides the folder.

## Terms

| Term                                                | Meaning                                                                                                                                                                                                                                                                                                                                             |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Office, background server, agent, CLI, office token | As defined in 0001.                                                                                                                                                                                                                                                                                                                                 |
| Agent session                                       | The CLI process that the office starts for an agent, and every process that it starts, for as long as the session lasts (0001/FR-001).                                                                                                                                                                                                              |
| Private folder                                      | The one folder inside the data folder that holds the private files of FR-001.                                                                                                                                                                                                                                                                       |
| Private files                                       | The token, the database with its write log and shared-memory files, the store key file and its name file, the server log, and the stored terminal output.                                                                                                                                                                                           |
| Hidden                                              | A private folder that an agent session cannot read, list, create in, change, or delete in, by any path, and cannot reach through the entries that the OS shows for another process (its open files, its root and working-folder links, its environment; on macOS the equivalents that the plan names). The reaches that stay open are listed in A7. |
| Protection state                                    | One per session, set at its start: hidden, or not hidden with the reason. The card of FR-005 shows the worst state of the running sessions.                                                                                                                                                                                                         |

## User stories

### US1: An agent session cannot reach the private files (Priority: P1)

On Linux and macOS, nothing that runs in an agent session can read, list, or change the private folder.

**Why this priority:** it is the whole point of the change: the token and the other private files stay with the programs of the office and the person.

**Independent test:** the person starts agents whose commands are `claude`, `codex`, `gemini`, `opencode`, `pi`, a general command (a shell), and a temp, on Linux and, while its switch is on (A9), on macOS. In the terminal of the shell agent, the person tries to read the token file, list the private folder, read the database file, and create a file in the private folder, also from a program that the shell started in the background; and tries to read the token through the open files, the root link, the working-folder link, and the environment of the server's process. Every attempt fails. The call helper, git in the agent's worktree, and each CLI start as before.

**Scenarios:**

1. Given an agent session on Linux or macOS, When a process in it reads the token file or the database file, Then the read fails.
2. Given the same session, When a process lists the private folder or creates, changes, or deletes a file in it, Then the action fails.
3. Given a process of the session that detaches from its parent and keeps running, When it makes the same attempts, Then they fail too.
4. Given the same session, When a process tries to reach the private folder through the entries of another process (the open files, the root link, the working-folder link, or the environment of the server, the app, or another session), Then the attempt fails.
5. Given a general command (a shell or a script), a temp, and an agent of the CLI kind `pi`, When the office starts them, Then each is covered as every other agent.
6. Given the session's needs of 0001/FR-020, When the CLI starts, Then it finds its home folder, its login environment, and its CLI configuration as before, and the call helper, the hook settings file of its own session, and its worktree work.

### US2: An existing office keeps working after the update (Priority: P1)

The first start of a version with this change moves the private files and breaks nothing.

**Why this priority:** every existing office has its files in the old place; a move that loses the token or the database breaks the whole office.

**Independent test:** the person updates an office that has 5 agents, 3 projects, 2 secrets, and a token, and starts the server. The app connects with the token that it had. The agents, projects, secrets, and stored output are all there, and no private file stays in the old place.

**Scenarios:**

1. Given an office in the old layout, When the new server starts for the first time, Then it moves each private file into the private folder before it serves, and the token and every record are unchanged.
2. Given a move that cannot finish (a read-only folder, or an error after the first file moved), When the server starts, Then every file is where it was, the office works as before, the card says "Private files: agents on this machine can read them" with the reason, and the next start tries again.
3. Given an office that already has the new layout, When the server starts, Then nothing moves.
4. Given a data folder that the person chose with `--data-folder` (0001), When the server starts, Then the private folder is inside it.
5. Given a server of an older version that still runs against the old place, When the new server starts, Then the start is refused with a message that names the running server, as the start of a second server is refused today, and no file moves.

### US3: The person knows where the protection applies (Priority: P2)

The app and the documentation say what is hidden and what is not.

**Why this priority:** a person who believes the files are hidden when they are not decides wrongly about which agents to trust.

**Independent test:** on Windows, and on a Linux system that does not allow the hiding, the person starts an agent, opens Settings, and reads that agents can read the private files, with the reason, and finds one entry in that agent's action record. On a Linux or macOS system that allows it, the person reads "hidden from agent file reads" with every running session hidden, and "agents on this machine can read them" as soon as one running session is not.

**Scenarios:**

1. Given the hiding is on, When the person opens the Office token card, Then it shows "Private files: hidden from agent file reads".
2. Given the hiding is not available for a session, When the session starts and the person opens the card, Then the session runs, the card shows "Private files: agents on this machine can read them" and the reason in words, and the agent's action record has one entry with the reason.
3. Given one running session that started hidden and one that started unhidden, When the person opens the card, Then it shows the not-hidden line; it shows "hidden from agent file reads" again only when every running session is hidden. With no session running, it shows "Private files: no agent session is running".
4. Given the documentation shipped with the app, When the person reads the pages about the data folder, the token, and agents, Then they name the private folder, say what an agent session can and cannot read, and say that on Windows an agent session can read the private files.

## Requirements

### ADDED

- **FR-001** (US1, US2): THE SYSTEM SHALL keep the private files in one private folder inside the data folder, and SHALL keep outside it only the files that an agent session needs: `server.json`, `server.lock` (it holds no value and keeps the single-server lock of the data folder where an older server also takes it), the hook settings files of the running sessions, the agents' worktrees, and the login copies of the program.
- **FR-002** (US1): WHEN an agent session starts on Linux, or on macOS while its switch is on (A9), and the OS lets the office hide the private folder, THE SYSTEM SHALL start the session hidden (Terms), for every agent, every CLI kind, every general command, and every temp, and for each process that the session starts, whether it stays attached or not; and THE SYSTEM SHALL keep the private folder hidden for the whole session, also through the entries that the OS shows for another process (its open files, its root and working-folder links, its environment) of the server, the app, and another session; and THE SYSTEM SHALL keep `server.json`, the login copies of the program, and the hook settings files, which stay outside the private folder, readable but unchangeable by the session, as a further barrier (A7 names what it does not cover).
- **FR-003** (US1): THE SYSTEM SHALL start each agent session, hidden or not, with the home folder, login environment, and CLI configuration of 0001/FR-020 unchanged, and SHALL keep the call helper, the status hook files of the session, the worktree of the agent, and the CLI's own start working.
- **FR-004** (US2): WHEN the server starts on any OS and finds a private file in the old place, THE SYSTEM SHALL move all of them into the private folder before the server serves any client, as one step in which the database moves as one file once its write-log is folded in, and in which either every file moves or every file stays where it was; SHALL keep the token and every record as they were; SHALL leave no private file in the old place and one note file there that names the private folder and holds no secret; and SHALL start the move only while it holds the single-server lock of the data folder, `server.lock`, which stays where it is, and SHALL refuse the start, moving nothing, when another server holds it; IF the move cannot finish, THEN THE SYSTEM SHALL undo any file already moved, serve with the old layout, let the app find the token in the old place, show the not-hidden line of FR-005 with the reason "the move did not finish", and try again at the next start, and IF the undo cannot finish, THEN THE SYSTEM SHALL refuse the start with a message that names the files; and IF the server stops during the move, THEN THE SYSTEM SHALL finish or undo the move at the next start, so that no private file is lost or doubled.
- **FR-005** (US3): THE SYSTEM SHALL show the protection state as one line of text in the Office token card of the Settings view: "Private files: agents on this machine can read them" with the reason in words (this system does not allow it, Windows, the move did not finish) while the move did not finish or a running session started not hidden; otherwise "Private files: no agent session is running" while no session runs (with the reason "Windows does not offer this yet." added on a system that cannot hide); otherwise "Private files: hidden from agent file reads"; and THE SYSTEM SHALL NOT show "hidden from agent file reads" while a running session started not hidden.
- **FR-006** (US2): WHEN the person regenerates the token (0001/FR-010), exports or imports the office (0061), starts the app at login, or starts the server with another data folder, THE SYSTEM SHALL give the same result as before this change, with the files in the private folder.
- **FR-007** (US1): THE SYSTEM SHALL NOT put the path of the private folder, the path of a private file, or any value from a private file into an agent's environment, command line, briefing, or terminal replay.
- **FR-008** (US3): THE SYSTEM SHALL state in the documentation shipped with the app and in the not-authorized text of the app (0001/FR-027) where the token file is, and SHALL state in the documentation what the private folder holds, that an agent session on Linux, and on macOS while its switch is on (A9), cannot read it, that an agent session on Windows and on a system that does not allow the hiding can read it, and the reaches that stay open on every system (A7), each by name, with the advice to regenerate the token after the first hidden start because earlier copies still hold the old one (the advice covers the token, not the store key or the secrets of an old copy).
- **FR-009** (US3, US1): IF the office cannot hide the private folder for a session, THEN THE SYSTEM SHALL start the session not hidden, SHALL add one entry to the action record of that agent, once for each start, with the office as actor and the reason in words, and SHALL show the not-hidden line of FR-005 while that session runs.

### MODIFIED

- **0001/FR-009** (US1): THE SYSTEM SHALL make the office token, the database, the store key file, and the stored terminal output readable only by the OS user who owns the office, and, WHILE an agent session runs hidden (0080/FR-002), SHALL keep them out of the reach of the processes of that session. (modified by 0080: names the files, and the reach of agent sessions)

### PRESERVED

- **PB-1:** A client reads terminals, types, or controls agents only after it presents a valid office token (0001/FR-007); an agent connection still answers only the requests of 0002 and its later changes. Hiding the files adds a barrier and takes no right away from the person.
- **PB-2:** An agent CLI starts with the user's own home folder, login environment, and CLI configuration, changed only as 0001/FR-020 says, and the office changes no file in a CLI's own folders (0001/FR-021).
- **PB-3:** The regeneration of the token rejects the old token and closes every connection that used it (0001/FR-010); the keyring or key file custody of the store key is as 0026/FR-003 says; the office backup carries no token, store key, or private file (0061/FR-002).
- **PB-4:** The status hooks of 0024 and 0050 and their settings files work as they do (0024/FR-001 to 0024/FR-004).
- **PB-5:** The server accepts connections from the same machine only (0001/SC-006), and the person's own terminal tab types into the agent as before.

## User experience

- **Flow:** the Office token card of the Settings view (0049/FR-001, Security group) keeps its title, its text, and its "Regenerate token…" button (0049/PB-2), and gains one line of text under its summary: the protection state of FR-005. No new control and no new dialog.
- **States:**
  - Hidden: "Private files: hidden from agent file reads", while every running session is hidden (FR-005; US3 scenarios 1 and 3).
  - No session: "Private files: no agent session is running" (FR-005; US3 scenario 3).
  - Not hidden: "Private files: agents on this machine can read them", then the reason, for example "Windows does not offer this yet." or "This system does not allow it.", while any running session is not hidden (FR-005, FR-009; US3 scenarios 2 and 3).
  - Move did not finish: the not-hidden line with the reason "the move did not finish" (FR-004; US2 scenario 2).
  - Loading and error: "Loading the protection state", and "The protection state could not be read" with Retry.
- **Accessibility:** the line is text in the card, read by a screen reader with the card (0001/FR-028, 0049/PB-7).
- **No design link:** the change adds one line of text to an existing card.

## Key entities

| Entity           | Represents                                                        | Key attributes                               | Identity and relationships                                                                                      |
| ---------------- | ----------------------------------------------------------------- | -------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Private folder   | The folder of the private files.                                  | place inside the data folder, files it holds | One per office, inside the data folder (0001).                                                                  |
| Protection state | Whether one session that the office starts can reach that folder. | hidden or not hidden, reason when not hidden | One per session, set at its start; the card shows the worst state of the running sessions, and the failed move. |

## Success criteria

- **SC-001:** On Linux, and on macOS while its switch is on (A9), in 14 agent sessions (`claude`, `codex`, `gemini`, `opencode`, `pi`, a general command, and a temp, each twice), each of 4 attempts (read the token file, read the database file, list the private folder, create a file in it) fails, from the session's own process and from a detached process of the session (112 of 112 attempts fail); in each session, each of 4 attempts through an entry of another process (an open file, the root link, the working-folder link, the environment) of each of 3 processes (the server, the app, another session) reads 0 bytes of a private file (168 of 168 attempts); each of 3 attempts to change `server.json`, the login copy of the program, and a hook settings file fails in each of the 14 sessions (42 of 42), and the session still reads its own hook settings file (14 of 14); 0 of 14 sessions fail to start because of the hiding.
- **SC-002:** In the same 14 sessions, the call helper answers "who am I" (14 of 14), a commit in the agent's worktree works (14 of 14), and the CLI shows its home folder, login environment, and CLI configuration as without the hiding (14 of 14).
- **SC-003:** On each of Linux, macOS, and Windows, an office in the old layout with 5 agents, 3 projects, 2 secrets, and a token is started once with the new version: the app connects with the same token value (1 of 1), the counts of agents, projects, secrets, and stored outputs are equal (4 of 4), 0 private files remain in the old place, one note file there holds 0 values from a private file (1 of 1), the database is in the private folder as one file with no write-log or shared-memory file left behind (1 of 1), and a second start moves 0 files.
- **SC-004:** On each of Linux, macOS, and Windows, a move that cannot finish (the folder is read-only, or an error after the first file moved) leaves 100% of the files in the old place (0 files moved, 0 doubled), the office serves (1 of 1), the card shows the not-hidden line with the reason "the move did not finish" (1 of 1), and the next start after the cause is gone moves all files (1 of 1); the app connects with the token in the old place while the old layout is served (1 of 1); with a server of an older version running against the data folder, the start is refused (1 of 1) and 0 files move (1 of 1); after an undo that cannot finish, the start is refused with the files named (1 of 1); after a stop in the middle of a move, the next start leaves 0 files lost and 0 doubled (1 of 1).
- **SC-005:** On Windows and on a Linux system that does not allow the hiding, 10 of 10 agents start, the card shows the not-hidden line with its reason (2 of 2), and each of the 10 has 1 action record entry with the reason (10 of 10); on Linux and macOS with the hiding on, the card shows "hidden from agent file reads" with 2 of 2 running sessions hidden, and 0 action record entries for the hiding; with 1 hidden and 1 not hidden session running, the card shows the not-hidden line (1 of 1) and "hidden from agent file reads" again after the not-hidden one ends (1 of 1); with no session running and a finished move, the card shows "no agent session is running" (1 of 1); 0 of 10 sessions that started not hidden are called hidden.
- **SC-006:** A scan of the environment, command line, briefing, and terminal replay of 14 sessions finds 0 paths into the private folder and 0 values from a private file.
- **SC-007:** The regeneration of the token, an export and an import of the office, the login start, and the start with another data folder each give the same result as before the change (4 of 4 results, 1 of 1 for the data folder).
- **SC-008:** A read of the documentation finds, on the pages about the data folder, the token, and agents, the 3 statements of FR-008 about the private folder and the sessions (3 of 3), and finds that the steps to regenerate the token and the not-authorized text of the app name the private folder (2 of 2), and that the documentation names each of the 10 numbered residual reaches of A7 (10 of 10), says first that a user-level service of a systemd system can run a program outside the session through the user bus, and advises regenerating the token after the first hidden start, saying that this covers the token and not the store key or the secrets in an old copy.
- **SC-009:** On each of Linux, macOS, and Windows, after the first start, the token, the database with its write-log and shared-memory files, the store key file where it exists (the OS keyring may keep the key instead, 0026/FR-003), and the stored output are inside the private folder (every group that exists) and readable only by the OS user who owns the office (every group that exists).
- **SC-010:** A test of the card text finds, in each of its 4 states (not hidden, no session, hidden from file reads, could not be read), that the line claims nothing that A7 leaves open: with the hiding on it says "hidden from agent file reads" and never a plain "hidden" or "hidden from agents" (4 of 4 states).

## Edge cases

| Case                                                                                                                                       | Kind         | Required behavior                                                                                                                                                                                              |
| ------------------------------------------------------------------------------------------------------------------------------------------ | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The data folder has no private files yet (a new office).                                                                                   | Empty        | The server creates the private folder and the files in it; nothing moves (FR-001, FR-004).                                                                                                                     |
| Only some private files are in the old place.                                                                                              | Boundary     | The server moves those and leaves the rest where they are; none stays in the old place (FR-004).                                                                                                               |
| The server stops during the move.                                                                                                          | Failure      | The next start finishes or undoes the move; the token and the database are never lost or doubled (FR-004).                                                                                                     |
| A process of an agent session tries to reach the folder through a link or another path.                                                    | Unauthorized | The attempt fails as a direct one does (FR-002).                                                                                                                                                               |
| A process of an agent session reaches the server through its own connection.                                                               | Unauthorized | Unchanged: it is an agent connection and answers only what 0002 allows (PB-1).                                                                                                                                 |
| An agent starts a container or another program that gets the data folder as a mount.                                                       | Boundary     | A program that the session starts is hidden as the session is. A container engine that mounts the path for the session resolves it outside the session and is a residual reach (A7, FR-008).                   |
| An agent asks a service of the person (a user-level service manager, a scheduler, a remote login, a desktop message bus) to run a program. | Unauthorized | Not closed: it is a residual reach (A7). The card line does not claim it closed, and the documentation names it (FR-005, FR-008).                                                                              |
| A new office, before the first agent session starts.                                                                                       | Empty        | The card shows "Private files: no agent session is running" (FR-005).                                                                                                                                          |
| The agent session was started before the update.                                                                                           | Boundary     | Sessions end with the server's restart as today; a session that starts after the update starts hidden (FR-002).                                                                                                |
| The person's own program (the app, the server, a script of the person) reads the files.                                                    | Boundary     | Allowed as before; only agent sessions are hidden (PB-1).                                                                                                                                                      |
| The hiding works at one start and not at the next (a system setting changed).                                                              | Boundary     | Each session keeps the state of its own start; the card shows not hidden with the reason while any running session started not hidden, and hidden again when every running session is hidden (FR-005, FR-009). |
| The protection state cannot be read.                                                                                                       | Failure      | The card says "The protection state could not be read" with Retry; no claim of protection (FR-005).                                                                                                            |

## Assumptions

- **A1:** "Hidden" is a property that the OS gives without administrator rights. On Linux it needs a feature that some systems switch off for programs of an ordinary user; on macOS it needs the tool that the OS gives for limiting a program's files, which the plan checks on the supported macOS versions. Where the plan finds no such way, the state is not hidden (FR-009).
- **A2:** An agent still starts when the hiding is not available: a person without it would otherwise not be able to use the office at all. The state is shown and recorded instead (FR-005, FR-009). A setting that refuses to start agents without the protection is out of scope; the owner may ask for it.
- **A3:** Windows is a recorded gap: a way that needs no administrator rights is not part of this change, and a later change may close it. The state and the documentation say so (FR-005, FR-008).
- **A4:** The private folder holds the files of FR-001 and nothing that an agent session needs; the plan checks the list against the files that the office writes and reads, and a file that a session needs stays outside. The plan also confirms that the start nonce in `server.json` is a public value and not a proof secret.
- **A5:** The OS keyring is not changed. A process of the same user can ask it for the store key on systems whose keyring is open to the user's processes. This change does not make the keyring custody safer; it keeps the key file, the database, and the token out of the reach of agent sessions (Out of scope).
- **A6:** The status hook files of running sessions stay readable by agent sessions, because a session reads its own file. A session can read the file of another session. What it can do with it is limited to the displayed status of that session (0053/A10, 0024/A3).
- **A7:** Out of the reach of this change: attaching to a running program as a debugger, tracing it, and reading its memory; where the OS limits these by default, this change relies on it. Closed (FR-002): reading the private folder by any path, through the entries that the OS shows for another process, and from a process that the session starts. Not closed, and named in the documentation (FR-008), as these 10 numbered reaches: (1) a login to the same machine with the person's own keys (ssh to localhost); (2) a scheduled job (cron, at, and their equivalents); (3) a user-level service (a service manager, a desktop message bus, a launchd agent) that the session asks to run a program; (4) a terminal multiplexer, an editor, or a terminal program whose control socket the session can reach; (5) a container engine, which resolves a mounted path outside the session; (6) the person's desktop (windows and input); (7) the shell startup files and autostart entries of the person, which a session can write; (8) the renaming or replacing of the data folder or of a folder above it, which a session can do, and a mount of the folder that the person makes after the session starts; (9) a copy of a private file that exists from before the first hidden start (a backup, a snapshot, a hard link), and a process of an old session that survived the update; (10) any program that the person runs. These need a change of the session's environment or of the person's own files that FR-003 and 0001/FR-021 do not allow. The card therefore says "hidden from agent file reads", never a plain "hidden", and claims no more than this list leaves closed. The plan records, for each OS, which closed reaches its mechanism covers; one that it cannot cover makes the sessions of that OS not hidden with the reason "this system does not allow it" (FR-009).
- **A9:** The hiding on macOS is a switch of the build. It is off, and macOS sessions start not hidden with the reason "this system does not allow it" (FR-009), until a run on macOS shows that a sandboxed session still starts the CLIs and their tools (a nested sandbox, `ps`, `pgrep`, `git`, `ssh`); the plan names the run and flips the switch with that evidence. While it is off, the statements for macOS in FR-002, FR-008, SC-001, SC-002, and SC-008 read as for a system that does not allow the hiding.
- **A8:** The move of FR-004 is one-way: a later version does not move the files back. The note file that FR-004 leaves in the old place is one that the plan checks an older version ignores; without it, an older version would not find the token and database and would make a new office with a new token. The person who goes back to an older version moves the files by hand (the documentation names the files, FR-008).

## Out of scope

- A separate OS user, a container, or a virtual machine for agents. It is the only complete answer to a hostile same-user process, and it needs administrator rights and changes how the CLIs find their logins.
- Telling an agent session from another program by the process that opened a connection (a lineage check). A process that detaches from its parent defeats it, so it adds a speed bump and no boundary.
- The OS keyring custody of the store key (A5), the hook settings files (A6), and attaching to a running program (A7).
- Hiding the private folder on Windows (A3), and a setting that refuses to start agents when the hiding is not available (A2).
- Hiding the person's own files, the agent's worktree, or the CLI's own files from the agent.
- Changing the token proof, the token length, or the requests of the agent connection.

## Clarifications

### Session 2026-12-18

- Q: Does an agent still need `OFFICE_HARNESS_SERVER_FILE`? Answer: yes. The call helper is the only feature that reads it (it reads the port from `server.json` at that path), and `server.json` holds no secret. The variable stays, and `server.json` stays outside the private folder, so the variable no longer points at the token's folder (FR-001, FR-007).
- Q: Does an agent start when the hiding is not available? Answer: yes, unhidden, with the state shown in the Office token card and a statement in the documentation (A2, FR-005, FR-009). Decided on the owner's behalf, owner may overturn.
- Q: Which systems does it cover? Answer: Linux and macOS; Windows is a recorded gap (A3). The owner's order. The macOS hiding ships behind a switch that is off until a macOS run shows that it works (A9).
- Q: Is this a new living spec? Answer: yes, the change ships as the new living spec `agent-confinement`; the MODIFIED entry 0001/FR-009 is replaced in place in `server-and-terminal`.
- Q: Is the protection state one value? Answer: no, one per session at its start; the card shows hidden only when every running session is hidden, and a session that starts not hidden is recorded once in its agent's action record (FR-005, FR-009). Decided on the owner's behalf, owner may overturn.
- Scope note 2026-12-18: the claim is narrowed to what is closed. The status says "hidden from agent file reads", the residual reaches (ssh to localhost, scheduled jobs, user-level services, the person's own programs) are named in A7 and in the documentation, and a test keeps the wording from claiming more (SC-010). This replaces the earlier rule that any unclosable reach makes an OS not hidden. Decided on the owner's behalf, owner may overturn.
- Q: Which other ways were considered? Answer: a check of the process behind each connection, and a separate OS user for agents; both recorded under Out of scope with the reason. The owner's order.

## Deviations

- **SC-001, hook settings file (found in T5, awaiting decision):** SC-001 counts an attempt to change a hook settings file in each of the 14 sessions (42 of 42) and a read of the session's own hook settings file in each (14 of 14). Only a `claude` session gets a hook settings file (0024); the other kinds get their status channel without a file (0057 for `codex`, 0053 for `pi`), so 10 of the 14 sessions have no such file. The test makes the attempt and the read in each session that has the file: 30 change attempts (14 on `server.json`, 14 on the login copy, 2 on a hook settings file) and 2 reads. Proposed wording: count the hook settings attempt and read only in the sessions whose kind gets the file.
