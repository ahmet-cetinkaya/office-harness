---
status: shipped
shape: small
capability: agent-hierarchy
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-25
---

# 0109: A rename by the person reaches claude at once

## Intent

The person renames the session of a `claude` agent that waits for input and expects the name in `claude` at once, as in `codex` and `pi`. Today `claude` gets it with its next message, and the line says only that the name is not there. This change gives the name of the person to a waiting `claude` at once, and each line says when a name that is not there yet will arrive.

## Terms

As in 0102: current session, session name, name in the CLI, name command. The name command of `claude` is `/rename <name>`, for a name of the person only.

## Requirements

### MODIFIED

- **0102/FR-006** (US2): THE SYSTEM SHALL show the session name on the line of each session that has one, and SHALL offer "Rename" on the line of the current session only, with a text field that holds the current name, Save, and Cancel. WHEN the person saves an empty field, THE SYSTEM SHALL clear the name of the person: a task session gets the name of 0052/FR-003 again, and any other session has none; a name that the CLI has already stays there, and a name that waits for the CLI is dropped. The list of an archived agent offers no rename. THE SYSTEM SHALL show a rename by an agent in an open list within 2 seconds, without a reload. WHILE the CLI does not show the name of the current session, THE SYSTEM SHALL say on its line when the CLI gets it, with one of the texts under Line texts, and SHALL change the text within 2 seconds after the case changed.
- **0102/FR-007** (US1, US2): WHEN the person renames a session of `claude` that runs, THE SYSTEM SHALL give the name with the name command `/rename <name>` under every rule that FR-003 has for `codex` and `pi`. THE SYSTEM SHALL type nothing into `claude` for a rename by an agent. For a rename by an agent, and for a name of the person that the command could not give (it was not typed, not sent, or the read back did not find the name), WHILE the session runs with the office settings file (0024/FR-001), THE SYSTEM SHALL give the name in the answer to the next prompt report of the main conversation, and in no other answer; a command that was withdrawn is not such a case. WHEN the office continues a session of `claude` or `pi` whose name the CLI does not show, THE SYSTEM SHALL give the name with the name option of the start, where the installed version has it. Until one of the two happened, the state is `waiting`; for a `claude` session without the office settings file that no command gave the name, the state is `office_only` until its next start.

### PRESERVED

- **PB-1:** A rename by an agent types nothing into `claude`, and no request of `claude` holds a text about that name (0102/A1).
- **PB-2:** The conditions for typing into a terminal stay the ones of 0012/FR-002: nothing is typed while the agent works, while a question is open, or while the person has text at the line (0102/PB-3).
- **PB-3:** `codex`, `pi`, and `opencode` get a name as before (0102/FR-003), with one difference for `codex` and `pi`: when the office looks whether the name command stands at the input line, it no longer counts the rows over a blank row or a border.
- **PB-4:** A name command is no work: no task text, no "finished" notification, no Needs you item (0102/FR-005).

## Line texts

The first case that fits counts. The texts are for the line of the current session; the line of an earlier session keeps "name not in the CLI". `session.list` names the case in the field `name_arrival` of a session whose name the CLI does not show.

| Case | Text | `name_arrival` |
|---|---|---|
| The name command waits in the queue. | "the CLI gets this name when the agent is free" | `when_free` |
| The name waits for the next prompt report. | "the CLI gets this name with the next message" | `with_next_message` |
| The CLI takes a name at a start, and the session can continue. | "the CLI gets this name when the session continues" | `at_next_continue` |
| Any other case. | "name not in the CLI" | no field |

## Success criteria

- **SC-001:** With the installed `claude` in a closed box with a stub model, a rename by the person of a session that waits shows in the data of `claude` and in its `/resume` list in the answer to the rename (5 of 5 names of 0102/SC-003, and 1 of 1 before the first message), with 0 model requests and 0 prompt reports.
- **SC-002:** In the same box, an open question and unsent text of the person at the line each stay unchanged while a rename waits, and the name arrives after the line is free (2 of 2). A rename while the agent works does not interrupt the turn and arrives after it (1 of 1).
- **SC-003:** A rename by an agent types 0 bytes into `claude`, and no request holds a text about the name (1 of 1). This and SC-001 replace 0102/SC-009, and the part about `claude` in 0102/SC-002 holds for a rename by an agent.
- **SC-004:** When `claude` has its paste mode off, or never shows the command, the name goes with the answer to the next prompt report (2 of 2). After the person withdraws the waiting command, the next answer holds no name (1 of 1).
- **SC-005:** The line shows the right text in each of the four cases (4 of 4), also to a screen reader.

## Edge cases

- The person renames while a name of an agent waits for the next message: the name of the person takes its place and is typed.
- The message comes before the command: the command is typed after that turn.
- `claude` runs without the settings file of the office: the command is typed all the same. When it fails, the name comes when the session continues.

## Assumptions

- **A1:** After its own `/rename`, `claude` tells its model with the next message "The user named this session ...". For a name of the person this is true, so it is accepted. It is the reason why the office still does not type the name of an agent (0102/A1). Seen in `claude` 2.1.354: the command makes no model request and no prompt report, and stores the name at once, also before the first message.

## Out of scope

- A first name for a task session, which `claude` gets at its start (0052).
- The line of an earlier session, and a new field in the session list that an agent reads.
