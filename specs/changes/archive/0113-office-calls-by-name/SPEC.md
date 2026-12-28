---
status: shipped
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-28
shape: small
capability: agent-briefing
---

# 0113: A Claude agent calls the office by a plain name

## Intent

An agent that runs `claude` calls the office with a command that starts with a variable. Claude Code cannot check a variable before the command runs, so it asks the person for permission at each of these calls. It never offers "don't ask again" for them, and a permission rule for the variable has no effect. A team therefore stands still until the person has answered each time. After this change a `claude` agent calls the office by the plain name of its program. Claude Code still asks the first time, and the person can then allow these calls for good. The office itself allows nothing.

## Terms

| Term | Meaning |
|---|---|
| Briefing, call helper, default text, custom text | As defined in 0068 and 0079. |
| Office call | A request that an agent sends to the office with the call helper. |
| Call folder | A folder in the data folder, beside the login copies, that holds one entry: the name `office-harnessd`, which leads to the program of the running server. On Windows the entry is the same file under this name, or a copy of it. |
| Permission rule | A setting of the person in Claude Code that lets a command run without a question. |

## User scenarios

**US1 (P1):** As the person, I allow the office calls of my `claude` agents once for a project, or once for all, so that a team works on without me.

- Independent test: a real `claude` in a closed box with a stand-in model.
1. **Given** a `claude` agent and no permission rule, **When** it sends its first office call, **Then** Claude Code asks, and one of its answers is "Yes, and don't ask again for: office-harnessd agent-call *".
2. **Given** the person chose that answer, **When** the agent sends a report, a directive, and a card, also in a later session, **Then** Claude Code asks nothing.
3. **Given** the same rule, **When** the agent asks for something that the person must approve, **Then** the request waits for the person as before.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the office builds the briefing of an agent whose program is `claude`, THE SYSTEM SHALL write each call of the call helper in the office facts, and in the default text of its role, as `office-harnessd agent-call`, with no variable in the command. The CEO guide counts as a default text, also after the person changed it. In a custom text THE SYSTEM SHALL change nothing. For every other program, and WHILE the call folder cannot be made, THE SYSTEM SHALL write the variable as before.
- **FR-002** (US1): WHEN the office starts a session whose program is `claude`, THE SYSTEM SHALL put the call folder first on the `PATH` of that session, so that the name leads to the program of the running server, also when another `office-harnessd` is installed. Before each such start THE SYSTEM SHALL make the call folder right again when its entry is missing, leads to another program, or has another entry beside it. IF the call folder cannot be made, or the program is gone, THEN THE SYSTEM SHALL leave the `PATH` as it is and log the reason. THE SYSTEM SHALL change no start file of a shell and no `PATH` outside that session.
- **FR-003** (US1): THE SYSTEM SHALL NOT set, change, or suggest to an agent a permission rule or a permission mode. Only the person allows the calls.
- **FR-004** (US1): WHILE the CEO of the setup would run `claude`, THE SYSTEM SHALL say in the CEO step that Claude Code asks before the first call to the office, that "Yes, and don't ask again" allows its calls in that folder, and that the agent can then also start other agents without a question.
- **FR-005** (US1): THE SYSTEM SHALL describe in the user documents what Claude Code asks, the permission rule for these calls only, for one project and for all projects, how to take it back; that the rule lets an agent send each request of its role without a question, so that a CEO or a team lead can create and start agents with any command, and an agent can read a secret that it was granted; that a `claude` which the person starts outside the office finds another program of that name, or none; that an agent in a session that is not hidden can change the entry of the call folder; and that the first answer of the trust question of Claude Code ends the session.

### MODIFIED

- **0001/FR-020:** after "which only adds the status hooks," add "and by the call folder of 0113/FR-002 at the front of its `PATH`,". The rest of the requirement stays.
- **0080/FR-001:** in the list of the files outside the private folder, "and the login copies of the program" becomes "the login copies of the program, and the call folder (0113)". The rest of the requirement stays.
- **0080/FR-002:** in the list of what a hidden session can read but not change, after "the login copies of the program," add "the call folder (0113),". The rest of the requirement stays.
- **0068/FR-001:** after "the call helper and the request names, with one example each," the words "written for `claude` as 0113/FR-001 says," are added. The rest of the requirement stays.

### PRESERVED

- **PB-1:** The office checks each request of an agent as before. What waits for the person, such as an archive of a team, a permanent delete, a grant of a secret, or a memory entry outside its own team, still waits (0002/FR-009, 0074). Creating and starting an agent, with any command, does not wait for the person, as before (0002/FR-008, 0037).
- **PB-2:** The variables `OFFICE_HARNESS_CLI`, `OFFICE_HARNESS_SERVER_FILE`, and `OFFICE_HARNESS_AGENT_TOKEN` keep their names and values, so a command with the variable still works.
- **PB-3:** The call helper talks only to the office that started the session: it takes the address and the credential from the environment of the session, whichever copy of the program runs (0002/FR-008).
- **PB-4:** The briefing of `codex`, `gemini`, `opencode`, `agy`, and `pi` stays the same, so no agent of these programs gets a change note because of this change (0106/FR-001).
- **PB-5:** The office writes nothing into the configuration of a CLI (0001/FR-021).

## User experience

- The CEO step shows one more line under "Start the CEO when setup ends", only for `claude`: "Claude Code asks before the CEO first calls the office. "Yes, and don't ask again" stops this question in its working folder, also for starting other agents." Beside it, "Read what it allows" opens the document of FR-005 in the browser of the system.
- The question itself is Claude Code's own, in the terminal of the agent. The agent shows "asks permission" and has its item in Needs you, as today.

## Success criteria

- **SC-001:** In the closed box, a real `claude` asks at its first office call and offers "don't ask again". After that answer, 3 of 3 further calls (a report, a directive, and a card) and 1 of 1 call in a new session run with 0 questions.
- **SC-002:** With that rule, 1 of 1 request that needs the person waits for the person.
- **SC-003:** With another `office-harnessd` in a folder of the `PATH`, and a start file of the shell that puts that folder first, 2 of 2 office calls of `claude` (with bash and with zsh) reach the program of the running server.
- **SC-004:** 0 commands with a variable are in the briefing of a `claude` agent with a default text, for each role. The briefings of the other 5 known kinds have 0 changed characters.

## Edge cases

- The call folder cannot be made: the briefing names the variable and the `PATH` stays, so Claude Code asks at each call as before this change, and nothing else changes.
- The program of the running server is removed while a session runs, for example a login copy that the person turned off: the entry leads nowhere, and the name finds the next `office-harnessd` on the `PATH`, or none. The call still reaches only the office of the session (PB-3), or fails with a reason. The next start sees that the program is gone and names the variable.
- A server from an AppImage starts again from another place: the entry in the call folder leads to the new place, and the name and the permission rule stay the same.
- An update: a session that still runs, or is continued, keeps the variable, which works on. A `claude` agent gets its briefing at each start as start instructions, so the new command comes with the next start and no text is typed for it. A `claude` agent whose own options block the start instructions gets one change note at its next start, as for any change of its briefing, and so does a continued session into which a change note was typed before (0106/FR-001).
- The person changes the program of an agent to `claude` or away from it: this is possible only while the agent does not run (0037), so the briefing and the `PATH` of a session always belong to the same program.
- A custom text of the person names the variable: Claude Code asks for that command as before. The documents say so.
- One command joins an office call with something else: Claude Code asked for a value of the session set in front of the call, a command inside its arguments, a file outside the project, `sh`, and `curl`. It did not ask for a plain variable such as `$HOME` inside the arguments, or for `head`. For a file or an `rm` in the project it asked in its default mode, but not in its mode "accept edits", which allows both anyway (seen with 2.1.358).
- An agent in its own worktree: the rule of the project reaches it, because Claude Code reads the project settings of the main folder of the repository (seen with 2.1.358).

## Assumptions

- **A1:** The plain name is better than the full path. The path differs between the installed program, the copy that starts at login, and an AppImage, where it is new at each start. Each new path would need a new permission and would change the briefing.
- **A2:** The call folder stands first, not last. With a permission rule for the name, a program of the same name in an earlier folder would run without a question. The folder holds one name only, so it hides no other program of the person. In a hidden session the agent cannot change it (0080/FR-002, as modified here). In a session that is not hidden, each program of the same OS user can change it until the next start of a `claude` agent makes it right again; such a program can already change much else of that user, and the documents name it.
- **A3:** The facts about Claude Code are from a run of version 2.1.358 with a stand-in model on Linux. Auto mode was not tested. macOS and Windows were not tested by hand.

## Out of scope

- A permission rule that the office sets, also behind a switch.
- The questions of Claude Code for other commands, and the questions of other programs.
- Answering the trust question for the person.
