---
status: draft
shape: full
capability: agent-confinement
supersedes:
approved_by:
approved_at:
---

# 0080: The office's private files stay out of the agents' reach

## Intent

The office keeps its token, its database, its secret store key file, and the stored output of every terminal in its data folder, readable only by the OS user who owns the office (0001/FR-009). An agent session runs as that same OS user, so every process that a session starts has the same right to read those files. The office's rules about who may do what (the token proof of 0001/FR-007, the limits of the agent connection of 0002, the confirmations of 0074) assume that only the person's own programs hold the token. This change hardens that assumption: the private files move into one private folder, and, on Linux and macOS, the processes of an agent session cannot reach that folder. Where the OS cannot hide it (Windows, or a system that refuses), the office says so in the app and in its documentation, so that the person knows what the boundary is.

## Context

- 0001/FR-009 makes the office token and the stored terminal output readable only by the OS user who owns the office. It does not say who else runs as that user. 0001/FR-020 starts each agent CLI with the user's own home folder, login environment, and CLI configuration, and 0001/FR-021 forbids any change to a CLI's own files; neither limits what an agent session can read elsewhere.
- The data folder today holds `office.db` (with its write log and shared-memory files), `token`, `secrets.key` (only when the OS keyring does not keep the store key, 0026/FR-003), `secret-office-id`, `server.json`, `server.lock`, `server.log`, `output/`, `hooks/`, `worktrees/`, and `bin/` (docs/operations.md).
- An agent session needs some of those files: the call helper reads the port from `server.json` at the path in `OFFICE_HARNESS_SERVER_FILE` (0002, docs/agent-api.md), a `claude` session reads its own settings file from `hooks/` (0024), the agent works in its own git worktree under `worktrees/` (0010), and the helper program is a copy under `bin/` (0001, login start). It does not need the token, the database, the store key file, or the output of other sessions. The call helper is the only feature that reads `OFFICE_HARNESS_SERVER_FILE`, and `server.json` holds the port, the protocol and version, the build id (0048/FR-004), and a start nonce, and no secret; so the variable stays, and what it names stays outside the private folder (FR-001, FR-007).
- The OS keyring is not changed by this change (A5). The status hook files in `hooks/` stay readable to the sessions that use them (A6).
- A temp, a general command (a shell or a script), and every agent of every CLI kind run as agent sessions; so all of them are covered.
- The requirements describe behavior only. The plan decides how the OS hides the folder.

## Terms

| Term                                                | Meaning                                                                                                                                                                   |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Office, background server, agent, CLI, office token | As defined in 0001.                                                                                                                                                       |
| Agent session                                       | The CLI process that the office starts for an agent, and every process that it starts, for as long as the session lasts (0001/FR-001).                                    |
| Private folder                                      | The one folder inside the data folder that holds the private files of FR-001.                                                                                             |
| Private files                                       | The token, the database with its write log and shared-memory files, the store key file and its name file, the server log and lock, and the stored terminal output.        |
| Hidden                                              | A private folder that an agent session cannot read, list, create in, change, or delete in, by any path, and cannot reach through the files or entries of another process. |
| Protection state                                    | One of "hidden from agents" or "agents can read the private files on this machine", with the reason in the second case.                                                   |

## User stories

### US1: An agent session cannot reach the private files (Priority: P1)

On Linux and macOS, nothing that runs in an agent session can read, list, or change the private folder.

**Why this priority:** it is the whole point of the change: the token and the other private files stay with the programs of the office and the person.

**Independent test:** the person starts agents whose commands are `claude`, `codex`, `gemini`, `opencode`, and a shell, on Linux and on macOS. In the terminal of the shell agent, the person tries to read the token file, list the private folder, read the database file, and create a file in the private folder, also from a program that the shell started in the background. Every attempt fails. The call helper, git in the agent's worktree, and each CLI start as before.

**Scenarios:**

1. Given an agent session on Linux or macOS, When a process in it reads the token file or the database file, Then the read fails.
2. Given the same session, When a process lists the private folder or creates, changes, or deletes a file in it, Then the action fails.
3. Given a process of the session that detaches from its parent and keeps running, When it makes the same attempts, Then they fail too.
4. Given the same session, When a process tries to reach the private folder through the files or entries of another process (the server's, for example), Then the attempt fails.
5. Given a general command (a shell or a script) and a temp, When the office starts them, Then each is covered as every other agent.
6. Given the session's needs of 0001/FR-020, When the CLI starts, Then it finds its home folder, its login environment, and its CLI configuration as before, and the call helper, the hook settings file of its own session, and its worktree work.

### US2: An existing office keeps working after the update (Priority: P1)

The first start of a version with this change moves the private files and breaks nothing.

**Why this priority:** every existing office has its files in the old place; a move that loses the token or the database breaks the whole office.

**Independent test:** the person updates an office that has 5 agents, 3 projects, 2 secrets, and a token, and starts the server. The app connects with the token that it had. The agents, projects, secrets, and stored output are all there, and no private file stays in the old place.

**Scenarios:**

1. Given an office in the old layout, When the new server starts for the first time, Then it moves each private file into the private folder before it serves, and the token and every record are unchanged.
2. Given a move that cannot finish (a read-only folder, for example), When the server starts, Then every file stays where it was, the office works as before, the protection state says "agents can read the private files on this machine" with the reason, and the next start tries again.
3. Given an office that already has the new layout, When the server starts, Then nothing moves.
4. Given a data folder that the person chose with `--data-folder` (0001), When the server starts, Then the private folder is inside it.

### US3: The person knows where the protection applies (Priority: P2)

The app and the documentation say what is hidden and what is not.

**Why this priority:** a person who believes the files are hidden when they are not decides wrongly about which agents to trust.

**Independent test:** on Windows, and on a Linux system that does not allow the hiding, the person opens Settings and reads that agents can read the private files, with the reason. On a Linux or macOS system that allows it, the person reads "hidden from agents".

**Scenarios:**

1. Given the hiding is on, When the person opens the Office token card, Then it shows "Private files: hidden from agents".
2. Given the hiding is not available, When the person opens the card, Then it shows "Private files: agents on this machine can read them" and the reason in words, and agents still start.
3. Given the documentation shipped with the app, When the person reads the pages about the data folder, the token, and agents, Then they name the private folder, say what an agent session can and cannot read, and say that on Windows an agent session can read the private files.

## Requirements

### ADDED

- **FR-001** (US1, US2): THE SYSTEM SHALL keep the private files in one private folder inside the data folder, and SHALL keep outside it only the files that an agent session needs: `server.json`, the hook settings files of the running sessions, the agents' worktrees, and the login copies of the program.
- **FR-002** (US1): WHILE an agent session runs on Linux or macOS and the OS lets the office hide the private folder, THE SYSTEM SHALL start the session hidden (Terms), for every agent, every CLI kind, every general command, and every temp, and for each process that the session starts, whether it stays attached or not; the private folder SHALL stay hidden for the whole session.
- **FR-003** (US1): THE SYSTEM SHALL start each hidden session with the home folder, login environment, and CLI configuration of 0001/FR-020 unchanged, and SHALL keep the call helper, the status hook files of the session, the worktree of the agent, and the CLI's own start working; IF the office cannot hide the folder for a session, THEN THE SYSTEM SHALL start the session unhidden and keep the protection state of FR-005 true.
- **FR-004** (US2): WHEN the server starts and finds a private file in the old place, THE SYSTEM SHALL move it into the private folder before the server serves any client, SHALL keep the token and every record as they were, and SHALL leave no private file in the old place; IF a move cannot finish, THEN THE SYSTEM SHALL leave every private file where it was, serve with the old layout, show the protection state "agents can read the private files on this machine" with the reason "the move did not finish", and try again at the next start.
- **FR-005** (US3): THE SYSTEM SHALL show the protection state as text in the Office token card of the Settings view, "Private files: hidden from agents" while sessions start hidden, and "Private files: agents on this machine can read them" with the reason in words (this system does not allow it, Windows, the move did not finish) otherwise; and THE SYSTEM SHALL NOT show "hidden from agents" for a session that started unhidden.
- **FR-006** (US2): THE SYSTEM SHALL let the app, the call helper, the export and import of the office (0061), the login start, the regeneration of the token (0001/FR-010), and the choice of another data folder work with the private folder, with the same results as before.
- **FR-007** (US1): THE SYSTEM SHALL NOT put the path of the private folder, the path of a private file, or any value from a private file into an agent's environment, command line, briefing, or terminal replay.
- **FR-008** (US3): THE SYSTEM SHALL state in the documentation shipped with the app what the private folder holds, that an agent session on Linux and macOS cannot read it, that an agent session on Windows and on a system that does not allow the hiding can read it, and where the token file is for the steps that regenerate it.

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
  - Hidden: "Private files: hidden from agents" (FR-005; US3 scenario 1).
  - Not hidden: "Private files: agents on this machine can read them", then the reason, for example "Windows does not offer this yet." or "This system does not allow it." (FR-005; US3 scenario 2).
  - Move did not finish: the not-hidden line with the reason "the move did not finish" (FR-004; US2 scenario 2).
  - Loading and error: "Loading the protection state", and "The protection state could not be read" with Retry.
- **Accessibility:** the line is text in the card, read by a screen reader with the card (0001/FR-028, 0049/PB-7).
- **No design link:** the change adds one line of text to an existing card.

## Key entities

| Entity           | Represents                                                         | Key attributes                               | Identity and relationships                                          |
| ---------------- | ------------------------------------------------------------------ | -------------------------------------------- | ------------------------------------------------------------------- |
| Private folder   | The folder of the private files.                                   | place inside the data folder, files it holds | One per office, inside the data folder (0001).                      |
| Protection state | Whether the sessions that the office starts can reach that folder. | hidden or not hidden, reason when not hidden | One for the office, as of the last session start and the last move. |

## Success criteria

- **SC-001:** On Linux and on macOS, in 10 agent sessions (the 5 CLI kinds `claude`, `codex`, `gemini`, `opencode`, and a shell, each twice), each of 4 attempts (read the token file, read the database file, list the private folder, create a file in it) fails, from the session's own process and from a detached process of the session (80 of 80 attempts fail); an attempt through the files or entries of the server's process fails in 10 of 10 sessions; 0 of 10 sessions fail to start because of the hiding.
- **SC-002:** In the same 10 sessions, the call helper answers "who am I" (10 of 10), a commit in the agent's worktree works (10 of 10), and the CLI shows its home folder, login environment, and CLI configuration as without the hiding (10 of 10).
- **SC-003:** An office in the old layout with 5 agents, 3 projects, 2 secrets, and a token is started once with the new version: the app connects with the same token value (1 of 1), the counts of agents, projects, secrets, and stored outputs are equal (4 of 4), 0 private files remain in the old place, and a second start moves 0 files.
- **SC-004:** A move that cannot finish (the folder is read-only) leaves 100% of the files in the old place, the office serves (1 of 1), the card shows the not-hidden state with the reason "the move did not finish" (1 of 1), and the next start after the folder is writable moves all files (1 of 1).
- **SC-005:** On Windows and on a Linux system that does not allow the hiding, 10 of 10 agents start, the card shows the not-hidden state with its reason (2 of 2), and 0 of 10 sessions that started unhidden are called hidden; on Linux and macOS with the hiding on, the card shows "hidden from agents" (2 of 2).
- **SC-006:** A scan of the environment, command line, briefing, and terminal replay of 10 sessions finds 0 paths into the private folder and 0 values from a private file.
- **SC-007:** The regeneration of the token, an export and an import of the office, the login start, and the start with another data folder each give the same result as before the change (4 of 4 results, 1 of 1 for the data folder).
- **SC-008:** A read of the documentation finds, on the pages about the data folder, the token, and agents, the 4 statements of FR-008 (4 of 4), and finds that the steps to regenerate the token name the private folder.

## Edge cases

| Case                                                                                    | Kind         | Required behavior                                                                                                                                                                         |
| --------------------------------------------------------------------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The data folder has no private files yet (a new office).                                | Empty        | The server creates the private folder and the files in it; nothing moves (FR-001, FR-004).                                                                                                |
| Only some private files are in the old place.                                           | Boundary     | The server moves those and leaves the rest where they are; none stays in the old place (FR-004).                                                                                          |
| The server stops during the move.                                                       | Failure      | The next start finishes the move; the token and the database are never lost or doubled (FR-004).                                                                                          |
| A process of an agent session tries to reach the folder through a link or another path. | Unauthorized | The attempt fails as a direct one does (FR-002).                                                                                                                                          |
| A process of an agent session reaches the server through its own connection.            | Unauthorized | Unchanged: it is an agent connection and answers only what 0002 allows (PB-1).                                                                                                            |
| An agent starts a container or another program that gets the data folder as a mount.    | Boundary     | The private folder is hidden inside the session by the OS where it can be; a mount that an agent makes of a path it cannot reach shows nothing (FR-002). The plan checks this on each OS. |
| The agent session was started before the update.                                        | Boundary     | Sessions end with the server's restart as today; a session that starts after the update starts hidden (FR-002).                                                                           |
| The person's own program (the app, the server, a script of the person) reads the files. | Boundary     | Allowed as before; only agent sessions are hidden (PB-1).                                                                                                                                 |
| The hiding works at one start and not at the next (a system setting changed).           | Boundary     | The protection state follows the last session start, and shows the reason when it is not hidden (FR-005).                                                                                 |
| The protection state cannot be read.                                                    | Failure      | The card says "The protection state could not be read" with Retry; no claim of protection (FR-005).                                                                                       |

## Assumptions

- **A1:** "Hidden" is a property that the OS gives without administrator rights. On Linux it needs a feature that some systems switch off for programs of an ordinary user; on macOS it needs the tool that the OS gives for limiting a program's files, which the plan checks on the supported macOS versions. Where the plan finds no such way, the state is not hidden (FR-003).
- **A2:** An agent still starts when the hiding is not available: a person without it would otherwise not be able to use the office at all. The state is shown instead (FR-003, FR-005). A setting that refuses to start agents without the protection is out of scope; the owner may ask for it.
- **A3:** Windows is a recorded gap: a way that needs no administrator rights is not part of this change, and a later change may close it. The state and the documentation say so (FR-005, FR-008).
- **A4:** The private folder holds the files of FR-001 and nothing that an agent session needs; the plan checks the list against the files that the office writes and reads, and a file that a session needs stays outside.
- **A5:** The OS keyring is not changed. A process of the same user can ask it for the store key on systems whose keyring is open to the user's processes. This change does not make the keyring custody safer; it keeps the key file, the database, and the token out of the reach of agent sessions (Out of scope).
- **A6:** The status hook files of running sessions stay readable by agent sessions, because a session reads its own file. A session can read the file of another session. What it can do with it is limited to the displayed status of that session (0053/A10, 0024/A3).
- **A7:** The hiding stops the reading of files; it does not stop a process of the same user from reaching a running program by other means that the OS allows (for example attaching to it as a debugger). Where the OS limits that by default, this change relies on it (Out of scope).
- **A8:** The move of FR-004 is one-way: a later version does not move the files back. The person who goes back to an older version moves them by hand (the documentation names the files, FR-008).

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
- Q: Does an agent start when the hiding is not available? Answer: yes, unhidden, with the state shown in the Office token card and a statement in the documentation (A2, FR-003, FR-005). Decided on the owner's behalf, owner may overturn.
- Q: Which systems does it cover? Answer: Linux and macOS; Windows is a recorded gap (A3). The owner's order.
- Q: Which other ways were considered? Answer: a check of the process behind each connection, and a separate OS user for agents; both recorded under Out of scope with the reason. The owner's order.

## Deviations

None.
