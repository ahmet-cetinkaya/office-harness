---
status: approved
shape: small
capability: agent-panel
supersedes: 0047/FR-001
approved_by: ahmet-cetinkaya (decided on his behalf on 2026-12-13; he may overturn it)
approved_at: 2026-12-13
---

# 0066: Antigravity CLI preset

## Intent

The owner wants the app to name the agent kind that follows Gemini CLI as Antigravity. Antigravity CLI follows Gemini CLI, and it is a separate program, `agy`; `gemini` still runs Gemini CLI. A preset that says Antigravity CLI must therefore start `agy`, and an agent that runs `agy` shows the same character as an agent that runs `gemini`. Agents that already run `gemini` keep working as before.

## Requirements

### MODIFIED

- **0047/FR-001** (US1): THE SYSTEM SHALL show a Command preset field directly below the Command field of the new agent form, with the presets Claude Code (program `claude`), Codex (`codex`), Antigravity CLI (`agy`), OpenCode (`opencode`), and Custom, in this order. _Was:_ Gemini CLI (`gemini`) in the place of Antigravity CLI. (modified by the removal of the Aider preset, owner decision: Aider removed, no release since 2025)

### ADDED

- **0066/FR-001**: THE SYSTEM SHALL show an agent whose command runs the program `agy` with the character kind of `gemini` (0032/FR-001), in every place that shows a character.
- **0066/FR-002**: WHEN a session of an agent that runs `agy` makes its conversation, THE SYSTEM SHALL record the id of that conversation as the session's CLI session id, so that the session can be continued.
- **0066/FR-003**: WHEN a person continues a session of an agent that runs `agy` that has a recorded conversation id, THE SYSTEM SHALL start `agy` on that same conversation, also after the server or the app was restarted.
- **0066/FR-004**: IF two agents that run `agy` start in the same folder at the same time, or no new conversation of the agent's folder appears in time, THEN THE SYSTEM SHALL record no conversation id and SHALL show the session as one that cannot be continued, with the reason; it never records the conversation of another agent.
- **0066/FR-005**: WHEN `agy` shows its sign-in screen in the first seconds of a session, THE SYSTEM SHALL end the session as not signed in with the line of the screen as the reason, as it does for the other CLIs (0019).
- **0066/FR-006**: IF the recorded conversation of an `agy` session no longer exists in the CLI's own data, THEN THE SYSTEM SHALL show that the session cannot be continued, with the reason (0052).

### PRESERVED

- **0066/PB-1:** An agent whose command runs `gemini` keeps its command, starts, continues its sessions, and is checked for the sign-in screen as before, and shows the character kind of `gemini`.
- **0066/PB-2:** The command of an existing agent is never changed by this change; the form only shows it under the preset that 0047/FR-006 picks.
- **0066/PB-3:** The kind of every other program, and the general kind for unknown programs, stays as before (0032/FR-001).

## Success criteria

- **0066/SC-001:** In the new agent form, the preset list shows the 6 presets of 0047/FR-001 in its order, and choosing Antigravity CLI with no arguments gives the command `agy` (1 of 1).
- **0066/SC-002:** Agents with the commands `agy`, `agy --flag`, `/home/user/.local/bin/agy`, `AGY`, and `gemini` show the character kind of `gemini` (5 of 5).
- **0066/SC-003:** The Command field of an agent with the command `gemini --model m1` shows the Custom preset with the whole command `gemini --model m1` (1 of 1).
- **0066/SC-004:** An `agy` agent whose session made a conversation shows that conversation's id on the session, and a continue of the session starts `agy` on the same id (1 of 1, with a stand-in `agy` that keeps its data as `agy` 1.4.8 does).
- **0066/SC-005:** An `agy` agent that shows the sign-in screen of `agy` 1.4.8 ("You are currently not signed in. Select login method:") ends as not signed in (1 of 1).

## Edge cases

- A command with arguments: the kind follows the program, which is the first word of the command, without its folder (this change reads 0032/FR-001 so; `agy --flag` is the kind of `gemini`; `codex --model m1` is the kind of `codex`).
- A folder named `agy` in the path of another program (`/opt/agy/run`) does not count; the program is `run`, so the kind is general.
- An existing agent with the command `gemini`: the form shows Custom, because no preset has the program `gemini` (0047/FR-006); the agent keeps working (PB-1, PB-2).
- `agy` makes a conversation only at the first submitted input. A session that is ended before its first input has no conversation, so it cannot be continued (FR-004). The office looks for the conversation from the first line sent into the session, so a conversation of the same folder made before that line is never taken.
- `agy --add-dir <folder>`: the conversation belongs to the folder that `agy` started in, not to an added folder.
- A person continues the conversation in `agy` itself with `/resume`, or in another `agy` outside the office: the session keeps its recorded id; the office reads only what `agy` stored.

## Assumptions

- **A1:** _Superseded by FR-002 to FR-006 on 2026-12-16._ Was: the server has no adapter of its own for `agy`, so an agent that runs `agy` starts as a generic command.
- **A2:** The program name `agy` comes from the install guide of Antigravity CLI, as 0047 A1 takes the other program names from each CLI's own install guide.
- **A3:** The stored kind key stays `gemini`; only the program `agy` maps to it. Decided on the owner's behalf on 2026-12-13; he may overturn it.
- **A4:** What `agy` 1.4.8 stores, read from its help, its release notes, and its data folder layout (no credential file was opened): each conversation is a file named by its UUID in `~/.gemini/antigravity-cli/conversations`, made at the first submitted input (its log writes "Created conversation <id>" right before the first user message); the CLI's index `conversation_summaries.db` holds each conversation's folders as `file://` addresses; `--conversation <id>` resumes a conversation by its id. `agy` has no option to choose the id of a new conversation, and no sign-in status command.
- **A5:** The sign-in screen words come from a run of `agy` 1.4.8 with an empty home folder (checked by hand on 2026-12-16).
- **A6:** Unverified with the real `agy`, because its quota was used up when this change was made: a continue with `--conversation <id>` of a conversation that the office recorded; the time between the conversation file and its row in the index (the office looks for 15 seconds); the order of the folders in the index when `--add-dir` is used; the form of a Windows folder in the index. The tests use a stand-in `agy` that keeps its data in the layout of A4.
- **A7:** `agy` has hooks, but it reads them only from its own settings files, which the office never writes (0001/FR-021), and it has no option that names a hooks file for one session. So the status of an `agy` agent still comes from its terminal.

## Out of scope

- Status hooks for `agy` (A7).
- A session name shown in `agy`: the office keeps the name of a task session in the office only.
- A Gemini CLI preset next to Antigravity CLI; an agent that runs `gemini` is edited under Custom.
- A change of the character art of the `gemini` kind.

## Clarifications

- Q: Is the change only the label, with the preset still starting `gemini`? → A: No. Antigravity CLI is the program `agy`, so a label alone would start the wrong program. The preset starts `agy`, `agy` shows the kind of `gemini`, and agents that run `gemini` stay as they are. Decided on the owner's behalf, 2026-12-13.
- Q: Does an `agy` agent get the session handling of the other CLIs? → A: Yes, as far as `agy` 1.4.8 shows it: the conversation id is recorded and continued, the sign-in screen ends the session as not signed in, and a missing conversation shows the session as one that cannot be continued (FR-002 to FR-006). Status hooks stay out (A7). Added on 2026-12-16.
