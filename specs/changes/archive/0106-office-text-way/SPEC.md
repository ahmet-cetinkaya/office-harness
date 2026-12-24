---
status: shipped
shape: full
capability: agent-briefing
supersedes:
approved_by: Ahmet Çetinkaya
approved_at: 2026-12-23
---

# 0106: A quiet start, and only the change typed

## Intent

The office tells each agent about itself and the office. Where the agent's program has a setting for added instructions, the text goes there, and the person reads it in the Details tab. When something changes, the person sees in the terminal a short note with only what changed, not the whole text again. This holds for every program that can take such a setting.

## Context

This is how it was on 2026-12-23, when this change was written. Since 2026-12-24 the briefing of a new `opencode` session is typed (0068, Deviation 7).

| Program         | New session today | Continued session today                           | Change while it runs today |
| --------------- | ----------------- | ------------------------------------------------- | -------------------------- |
| `claude`        | setting           | setting, and the whole text typed when it changed | whole text typed           |
| `codex`         | setting           | as `claude`                                       | whole text typed           |
| `opencode`      | first prompt      | first prompt when it changed                      | whole text typed           |
| `gemini`, `agy` | first prompt      | first prompt when it changed                      | whole text typed           |
| `pi`            | nothing           | nothing                                           | nothing                    |

A test in a closed box with a stand-in model on 2026-12-23 showed: `claude` 2.1.354, `codex` 0.177.4, `opencode` 2.5.1, and `pi` 1.10.0 have a setting that adds to their own instructions. A continued `claude` session takes the new text only with `--system-prompt-snapshot off`, from version 2.1.257 on. `codex` keeps the old text. `opencode` and `pi` take the new text. Two `opencode` agents that share the program's background service both got the text of the first one; with a server of its own each got its own. `gemini` and `agy` have no such setting.

A second run in the closed box, with `opencode` 2.5.1 on Linux, showed: the title command of the program still gives a session with a server of its own its name. An entry of `instructions` is read as the one file that it names, also with `[`, `*`, `{`, `?`, or a space in its path, and a file that is missing is left out in silence. The program keeps the text of the file in its own data in the home folder.

## Terms

| Term                                                                   | Meaning                                                                                                                                                                                                                                                 |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Briefing, briefing way, briefing update, given briefing, session start | As defined in 0068.                                                                                                                                                                                                                                     |
| Known kind                                                             | As defined in 0068, with `pi` added.                                                                                                                                                                                                                    |
| Part                                                                   | One of: the system prompt; the agent's name, role, team, and project; its lead; its direct members; the office channel rules with the names of the environment variables; the request names with their examples; the language line (0099); the persona. |
| Change note                                                            | The text that tells an agent what changed in its briefing (FR-001).                                                                                                                                                                                     |

## User stories

### US1: The person sees only what changed (Priority: P1)

P1: it is what the person notices every day, and it holds for every program on its own.

Independent test: move a running member under a new lead and read its terminal.

1. **S1** Given a running member that waits for input, When its lead changes, Then one note is typed that names the lead as changed, gives the new lead, says that this replaces what was said before, and holds no system prompt and no persona.
2. **S2** Given a member with a persona, When the person removes the persona, Then the note says that there is no persona any more.
3. **S3** Given that note, When the person opens the Details tab, Then it shows the whole text that holds now, and below it the note with its time.

### US2: A quiet start in `opencode` and `pi` (Priority: P2)

P2: the two programs gain what `claude` and `codex` have.

Independent test: start one agent of each and read its terminal and Details tab.

1. **S1** Given an `opencode` agent, When it starts, Then nothing of the briefing shows in its chat, and the Details tab says that the office passed the text to the program.
2. **S2** Given two `opencode` agents in the same project folder, When both run, Then each one's requests hold its own briefing and nothing of the other.
3. **S3** Given a `pi` agent, When it starts, Then it gets its briefing, which it did not before.

### US3: The app does not claim more than it knows (Priority: P1)

P1: a text that did not arrive and shows as given is worse than a typed one.

Independent test: start each program with a stand-in that refuses the setting.

1. **S1** Given a program that ends with an error that names the setting, When the office starts it, Then it is started once more without the setting, the text is typed, and no record says that the refused text was given.
2. **S2** Given an `opencode` version older than the checked one, When the agent starts, Then the briefing is typed after the start, and the Details tab says why.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the office gives an agent a change of its briefing, by a briefing update (0068/FR-004) or at the start of a continued session, THE SYSTEM SHALL give a change note: it says that it comes from the office, names the parts that changed, says that their new text replaces what was said before, holds the new text of each changed part and of no other part, and names a removed part as removed; SHALL give it in visible form (0015/FR-003). IF the note would not be shorter than the whole briefing, or the office does not know the parts of the given briefing, THEN THE SYSTEM SHALL give the whole briefing, with the sentence that it replaces what was said before. WHEN a continued session starts with the way `start instructions` and the briefing changed, THE SYSTEM SHALL give a note only WHERE that session keeps the instructions of an earlier start, or a change note was typed into that session before. WHEN the session that continues is not the latest of the agent, THE SYSTEM SHALL give the whole briefing with that sentence WHERE the session keeps its earlier instructions, and nothing WHERE it takes the new ones.
- **FR-002** (US2): WHERE `opencode` takes start instructions, THE SYSTEM SHALL give them from a file of that one agent in the office's own storage, outside the program's configuration and the project, readable only by the OS user who owns the office; SHALL name the file in the inline configuration of that run and keep what the person's own configuration and inline configuration hold; and SHALL run the program with a server of its own, so that no other session's program loads the text; SHALL write the file anew at each start and remove it when the session ends and when the background server starts; SHALL change it while the session runs only to replace secret values, in the same step as 0096/FR-002 and before the secret changes; WHERE a session is hidden (0080), SHALL let it read the file of its own session and no other, and list none; and SHALL give the name of a session to that run through the program's title command, as to a run without its own server (0052/FR-007, 0102/FR-003). IF the run cannot have a server of its own (the command names a server, switches the own server off, or starts a subcommand), its inline configuration cannot be read as a configuration object, or the file cannot be written, THEN THE SYSTEM SHALL use the next briefing way and say why in the briefing section.
- **FR-003** (US3): THE SYSTEM SHALL use a setting of `opencode` only WHERE the program answers version 2.5.1 or later, of `pi` only for 1.10.0 or later, and the option of `claude` for continued sessions only for 2.1.257 or later; ELSE it SHALL use the next briefing way, or for `claude` the start instructions without that option, and say why. IF a program that was started with a setting of the briefing ends with an error within 5 seconds and names that setting on its last screen, THEN THE SYSTEM SHALL start it once more without it, give the briefing by the way `typed`, keep no record that the refused text was given, and use `typed` for that agent until the background server restarts.

### MODIFIED

- **0068/FR-002** (US1): WHEN the office starts a session of an agent, THE SYSTEM SHALL give the current briefing in the first briefing way, in this order, that the agent's CLI kind takes: `start instructions` WHERE the CLI is a known kind that takes, at its start, added instructions that add to and do not replace its own instructions and the project's instruction files, and that need no file in the CLI's configuration, and SHALL pass at every start, WHERE the CLI has one, the start option that makes a continued session take the new instructions; `first prompt` WHERE the CLI is a known kind that takes a first prompt at its start and then waits for input in the same session, by passing the briefing in visible form (0015/FR-003) as that prompt, as one argument of the CLI's start and never through a shell, before a temp's objective; `typed` WHERE the CLI is a known kind that takes neither, by putting the briefing in visible form into the agent's queue as its first entry, before a temp's objective, typed under the rules of 0012; and `none` WHERE the program is not a known kind, with nothing added to the session at its start, while directives and other office text in its queue still reach it under 0012; IF the agent's command or office additions already pass the option that the office would use for a way, THEN THE SYSTEM SHALL use the next way in this order and say why in the briefing section; and for the way `first prompt` or `typed` at the start of a continued session, THE SYSTEM SHALL skip the briefing WHEN the given briefing equals the current one, and otherwise SHALL give the change note of 0106/FR-001 in its place. (modified by Deviations 1 and 2, and by 0106)
- **0068/FR-004** (US3, US1): WHEN, while an agent runs with a briefing way other than `none`, a change makes its current briefing differ from its given briefing (its name, role, team, project, persona, or system prompt (its custom text, or the default text of its role); its lead, or its lead's name or role; a direct member added, moved out, archived, restored, deleted, or renamed, or a direct member's role; or the agent language of 0099), THE SYSTEM SHALL put one briefing update into its queue within 2 seconds, or keep the one that waits there, so that at most one briefing update waits per agent; SHALL type as its text the change note of 0106/FR-001, made from the briefing as it is when the typing begins; SHALL type no briefing update when that briefing equals the given one; SHALL put no briefing update into the queue of an agent that does not run, is asleep, or has the way `none`; and SHALL treat a change of a member's status as no change. (modified by 0073, 0079, 0099, 0106)
- **0068/FR-005** (US4): WHILE an agent is selected and its Details tab shows (0031/FR-005), THE SYSTEM SHALL show a briefing section with the given briefing in full, the time it reached the agent, and its way, where the given briefing is the text that holds for the agent now, and its way and time are those of the last time the whole text was given; below it the last change note of that session with its time, WHILE there is one; WHERE the way is `start instructions`, that the office passed the text to the program at its start, and not that the agent read it; WHILE the agent has no given briefing, the text that it gets at its next start; WHILE the given briefing is a shortened briefing, that it was shortened and the cut parts; WHILE the current briefing differs from the given one, the words "The briefing changed after the agent got it" and when the agent gets the new one ("with the next briefing update" or "at its next start"); and for the way `none`, "This agent gets no briefing" with the reason; THE SYSTEM SHALL keep the given briefing across restarts of the background server, and SHALL add one action record entry, with the office as actor, for each briefing and briefing update that reaches the agent, with its way. (modified by 0106)
- **0068/A1:** The briefing way of each CLI kind: `claude`, `codex`, `opencode`, and `pi` take `start instructions`; `gemini` and `agy` take `first prompt`, because neither has a setting that adds to its own instructions; a program that the office does not know takes `none`. `claude` also has messaging of its own between sessions, which no start option of the office turns off (0068/FR-003). (modified by 0106)
- **0068/SC-004:** For 10 agents across the known kinds, with no change since their start, the briefing section shows a text equal, character for character, to the briefing that reached the CLI (10 of 10), with the right way and a time within 2 seconds of the start. (modified by 0106)
- **0080/FR-001** (US1, US2): THE SYSTEM SHALL keep the private files in one private folder inside the data folder, and SHALL keep outside it only the files that an agent session needs: `server.json`, `server.lock` (it holds no value and keeps the single-server lock of the data folder where an older server also takes it), the hook settings files and the instructions files (0106/FR-002) of the running sessions, the agents' worktrees, and the login copies of the program. (modified by 0106)
- **0080/FR-002** (US1): WHEN an agent session starts on Linux, or on macOS while its switch is on (A9), and the OS lets the office hide the private folder, THE SYSTEM SHALL start the session hidden (Terms), for every agent, every CLI kind, every general command, and every temp, and for each process that the session starts, whether it stays attached or not; and THE SYSTEM SHALL keep the private folder hidden for the whole session, also through the entries that the OS shows for another process (its open files, its root and working-folder links, its environment) of the server, the app, and another session; and THE SYSTEM SHALL keep `server.json`, the login copies of the program, and the hook settings files, which stay outside the private folder, readable but unchangeable by the session, as a further barrier (A7 names what it does not cover), and SHALL let the session read of the instructions files of 0106/FR-002 its own, unchangeable, and no other. An `opencode` session SHALL have a server of its own inside the session: the office adds `--standalone` to every start and continue, on all systems, unless the command or the additions name a server, switch the own server off, or already hold the option. (modified by 0106)
- ~~**0103/FR-009**~~ → done on the main line by 0080 (every `opencode` run has its own server, and the title command reaches it)
- ~~**0103/SC-010**~~ → done on the main line by 0080 (every `opencode` run has its own server, and the title command reaches it)
- ~~**0103/A13**~~ → done on the main line by 0080 (every `opencode` run has its own server, and the title command reaches it)

### PRESERVED

- **PB-1:** The office writes nothing in a CLI's configuration files or folders and nothing in a project folder for the briefing (0068/PB-1), and no hook adds text to a session (0024/FR-005).
- **PB-2:** `gemini` and `agy` get no new start option, and their new sessions get the whole briefing as their first prompt.
- **PB-3:** The queue rules, one waiting briefing update for each agent, the conditions for typing, and its place before a temp's objective stay (0068/PB-2, 0099/PB-1).
- **PB-4:** The stored command of an agent does not change, and the model of an `opencode` command is passed as 0103 says, also together with the briefing.
- **PB-5:** `agent.whoami` answers with the whole current briefing (0068/FR-008), and the limit of 8,192 characters and the cut order stay (0068/FR-009).

## User experience

- **Flow:** no new view. The Briefing section of the Details tab shows the whole text that holds now. Its line reads "Passed to the program at its start on <time>" for start instructions, and as today for the other ways. When a note was typed in the session, a "Last change note" line with its time and the note follow, read-only, with a Copy action.
- **States:** as 0068/FR-005 has them, and for the first seconds of a start the state from before it (FR-003); added: with a note, without a note, and the reason when a later way is used (version, refused setting, own server not possible).
- **Accessibility:** the note is a text region with its own heading, reached with the keyboard, and a screen reader reads its time before its text. The terminal shows the note as normal typed text.

## Success criteria

- **SC-001:** With a stand-in for each program, the first session of an agent passes the briefing as a setting for `claude`, `codex`, `opencode`, and `pi` (4 of 4) and as the first prompt for `gemini` and `agy` (2 of 2), with 0 typed entries.
- **SC-002:** A change of the lead of a running agent of each of the 6 programs gives exactly 1 typed note that holds the new lead and the replace sentence and holds no system prompt, persona, or member list (6 of 6).
- **SC-003:** With the installed `opencode` in a closed box and two agents in one folder at the same time, 10 of 10 requests of each hold its own marker word and 0 hold the other's.
- **SC-004:** For a continued session with a changed briefing and no earlier note, `claude` from 2.1.257, `opencode`, and `pi` get 0 notes and the new text in the setting; `codex`, an older `claude`, `gemini`, and `agy` get 1 note.
- **SC-005:** With a stand-in that refuses each of the 4 settings, 4 of 4 starts run again without it, type the text, and leave no record of the refused one. With `opencode` 2.4.0, `pi` 1.9.0, and `claude` 2.1.250, 0 of 3 starts pass the setting or option of FR-003.
- **SC-006:** With the installed `claude`, `codex`, `opencode`, and `pi` in a closed box, in their normal window, a marker word of the briefing is in the first request of a new session (4 of 4) and, after a changed text, in the continued session of `claude`, `opencode`, and `pi` (3 of 3).
- **SC-007:** On Linux, a hidden session reads its own instructions file (1 of 1) and can neither read nor list the file of a second running session (0 of 2).
- **SC-008:** After a value that stands in the persona of a running `opencode` agent is saved as a secret, 0 instructions files hold it.

## Edge cases

| Case                                                                                           | Kind         | Required behavior                                                                                                                                                             |
| ---------------------------------------------------------------------------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The change is taken back before the note is typed.                                             | Concurrent   | Nothing is typed (0068/FR-004).                                                                                                                                               |
| Several parts change while the agent works.                                                    | Concurrent   | One note holds all of them (FR-001).                                                                                                                                          |
| A text given before this change is the last one.                                               | Boundary     | The next change types the whole briefing once, then notes (FR-001).                                                                                                           |
| The system prompt and the persona both change and are most of the text.                        | Boundary     | The note if it is shorter than the briefing, else the whole briefing (FR-001).                                                                                                |
| The command already passes the setting's option.                                               | Boundary     | The next way, and the section says why (0068/FR-002).                                                                                                                         |
| The command already passes `--system-prompt-snapshot`.                                         | Boundary     | The office adds none and treats the session as one that keeps its earlier instructions (FR-001).                                                                              |
| The command of `opencode` already has `--standalone`.                                          | Boundary     | It is passed once.                                                                                                                                                            |
| The command of `opencode` names a server, switches the own server off, or starts a subcommand. | Boundary     | The next way (FR-002).                                                                                                                                                        |
| The person's inline configuration of `opencode` is not a configuration object.                 | Invalid      | The next way for the briefing; what 0103 says for the model stays (FR-002, PB-4).                                                                                             |
| The instructions file cannot be written.                                                       | Failure      | The next way, and the section says why (FR-002).                                                                                                                              |
| A task session or a rename of an `opencode` agent whose run has a server of its own.           | Boundary     | The title command gives the name, whether the office or the person's command added that server (FR-002, 0102).                                                                |
| The program starts through a batch file on Windows.                                            | Boundary     | A text passed as an argument is typed (0068, Deviation 2). `opencode` takes a file, so it keeps the setting.                                                                  |
| A secret is saved, replaced, or deleted while a session runs.                                  | Concurrent   | Its file is rewritten before the secret changes (FR-002).                                                                                                                     |
| A hidden session looks for the file of another session.                                        | Unauthorized | It can neither read nor list it (FR-002).                                                                                                                                     |
| A session ends, however it ends.                                                               | Boundary     | Its instructions file is removed (FR-002).                                                                                                                                    |
| A run that a task delivery waits for refuses the setting.                                      | Failure      | It is not started again, as today (0068, Deviation 6): its directive goes back, the next start types the briefing, and nothing says that the refused text was given (FR-003). |
| An older session of the agent is continued.                                                    | Boundary     | The whole briefing where the session keeps its earlier instructions, else nothing typed (FR-001).                                                                             |
| The program's version cannot be read.                                                          | Failure      | As an older version (FR-003).                                                                                                                                                 |

## Assumptions

- **A1:** A setting that a program ignores without an error cannot be seen by the office. The version bounds of FR-003, the wording of the Details tab, and a check in the closed box before the office raises a checked version cover it.
- **A2:** A compaction can shorten the change note, and the agent then falls back to the instructions of its last start, as today (0068/A3). Asking the office who it is still answers the current text.
- **A3:** A server of its own costs one more process for each `opencode` agent. It is what keeps one agent's text out of another's requests. Since 0080 every `opencode` session has one, and the title command reaches it. Decided on the owner's behalf; the owner may overturn, and then the briefing of `opencode` is typed after its start.
- **A4:** The program of the session must read its instructions file, so the file lies outside the private folder. A hidden session reads its own file and no other (FR-002). Where sessions are not hidden (0080/A7), another agent can read and change the files. A file holds no call credential, and a stored secret value is replaced in it as in every briefing text (0096). The program also keeps the text in its own data in the home folder, as it keeps a first prompt today, where the office does not hide it.
- **A5:** `claude` and `codex` keep no new version bound for their start option: a version that refuses it ends with an error, which FR-003 covers.
- **A6:** This change ships after 0103, because FR-002 shares the inline configuration and the own server with it.

## Out of scope

- A setting for `gemini` and `agy`: they have none.
- Hooks that add text, and a change of the text of a running session without typed text.
- What the briefing says, its limit, and its cut order.
- Sending the text again after a compaction.

## Clarifications

### Session 2026-12-23

- Q: How does an agent get the text? A: as a setting at the start wherever the program has one; the full text stays readable in the Details tab; a change types only what changed. The owner's choice, "for every agent harness that supports it".
- Q: What is "the changed part"? A: whole parts, not changed lines: a part that changed is given in full, so the agent never has to patch a text (FR-001). Decided on the owner's behalf.
- Q: How does `opencode` keep one agent's text from another? A: a server of its own for each agent (FR-002, A3). Decided on the owner's behalf.
- Q: How does the office know that a program takes the setting? A: a lowest checked version, and one more start without the setting when the program refuses it (FR-003). Decided on the owner's behalf.
- Q: Is a note needed when a continued session takes the new setting? A: no, unless an earlier note in that session would then contradict the setting (FR-001). Decided on the owner's behalf.

## Deviations

- 2026-12-24: 0103/FR-009, 0103/SC-010, 0103/A13: changed here so that session names keep reaching `opencode` → moved: the fix of 0080 made the same change on the main line. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0080/FR-002: the copied text now starts from the living text of this day. The clause of this change is the same.
- 2026-12-24: 0068/FR-009: a briefing has at most 8,192 characters → the limit holds for the whole text that an agent gets, so a briefing keeps the 92 characters of the sentence that it replaces what was said before free, and its cuts begin that much earlier. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0106/FR-002: (the command names a server or starts a subcommand) → amended: the main line now also knows a command that switches the own server off. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0106/US3: (the section claims no more than the office knows) → amended: what a session got is not stored, so after a restart of the background server a stopped agent whose start text was never typed shows the earlier briefing as given until its next start. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0068/FR-002: `pi` takes the briefing as start instructions → amended: `pi` 1.10.0 reads the person's own `APPEND_SYSTEM.md` only when no option passes such instructions, so with that file, or when the office cannot tell, the briefing is typed and the section says why. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0106/FR-002: (the inline configuration cannot be read, the command names a server) → amended: the next way is also taken when the command holds `--`, because the own server is then not certain, and when the person's `instructions` are not a list. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0106/FR-002, 0106/US3 (S2), 0068/A1: the next way of `opencode` is the first prompt → amended: the next way is `typed`, and the briefing is never passed as `--prompt`, because `opencode` 2.5.1 can send the prompt of its start to a model of another provider (0068, Deviation 7). `typed` waits until the start screen names the model. Decided on the owner's behalf.
