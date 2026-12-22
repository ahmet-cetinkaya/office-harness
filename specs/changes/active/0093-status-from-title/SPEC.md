---
status: draft
shape: full
capability: agent-status
supersedes: 0001/FR-014, 0008/FR-002, 0012/FR-002, 0012/SC-006, 0018/FR-002, 0024/FR-019, 0024/FR-021, 0024/FR-024, 0024/SC-008, 0053/PB-1 (for title sessions of `gemini`), 0055/A7
approved_by:
approved_at:
---

# 0093: Status from the window title for Gemini sessions

## Intent

The office guesses the state of a `gemini` agent from terminal silence. That guess has one real gap: when a command that `gemini` runs waits for typing, `gemini` keeps a sign moving on its screen, so the agent shows `working` for as long as nobody answers. The guess is also late and coarse: an approval shows only after the quiet period, and with the same words as a finished turn. `gemini` itself writes its state into the window title of its terminal, on by default: Ready, Working, or Action Required. This change lets the office read that title, so that the person sees sooner and more truly what the agent needs. Nothing proves who wrote a title, so the office names this source honestly and never uses it to skip a guard that keeps text out of an agent.

## Context

- This change extends the capability `agent-status` (0024, 0050, 0057). It also changes single entries of `server-and-terminal` (0001), `needs-you-queue` (0008, 0055), `directive-delivery` (0012), and `idle-sleep` (0018).
- 0053/PB-1 says that `gemini` shows its status as before. It is not in a living spec. This change replaces it for title sessions only.
- The requirements describe behavior only. The table below holds facts about `gemini` 0.74.1, seen on 2026-12-22 in 9 starts of the real program on Linux, in a closed box with no network, an empty home, and a stand-in for the model. It is input to the plan, not a requirement. What that run did not cover is in A4.
- Not a reason for this change: a silent tool does not look finished today. In a tool that printed nothing for 75 seconds the moving sign counted as visible output all the time, so the rules of today keep `working`. US1/S1 keeps that true.

| Topic | Fact about `gemini` 0.74.1 |
|---|---|
| Forms | A sign, two spaces, a word, and a name in round brackets, filled with spaces to 80 characters. The name is the folder, or a text that the person sets. |
| When | The title is written only when the state changes, within 0.1 seconds. A Ready title is written before the first screen shows. A normal end writes an empty title. A `gemini` that is killed leaves its last title. |
| After a turn | An answer, an interrupt (also at an approval), and an error of the model give Ready. |
| Action Required | It shows for the approval of a command and of a file change, and for a choice that the model offers. It also shows when a command that printed output has been silent for 30 seconds, because the command may wait for typing, and it ends when that command ends. |
| Questions under Ready | Folder trust and sign in show Ready. |
| Clock sign | The second Working form replaces the first when a command that printed nothing has run for 60 seconds. |
| Settings | The person can hide the title, turn the changing title off (it then holds the program name and the folder), or show the model's thoughts after the working sign. |
| Another writer | What a command prints does not reach the title, nor does a title that it writes to its own terminal. A program that writes on purpose to the terminal of `gemini` can set the title, and `gemini` does not write its own again until its state changes. |

## Terms

| Term | Meaning |
|---|---|
| Session, status, quiet period, visible output, permission ask, wait reason | As defined in 0001, 0024, 0050, and 0058. A session is one run of the CLI, so a wake and a continue start a new session. |
| Title | The window title that a program writes into its terminal. |
| Title state | What a known title says: Working, Ready, or Action Required. |
| Title table | The list of known titles of one kind of CLI, each with its title state. A later change can add a table for another kind. In this change only the program `gemini` has one. |
| Known title, unknown title | A title that matches one row of the title table as a whole, and any other title, an empty one included. A title counts only when it arrived complete. |
| Title session | A session whose status follows its title: from its first Working or Action Required title until FR-005 or FR-006 ends that, and again from the title that those requirements name. |
| Quiet rules | The rules that give an estimated session its status from visible output (0001/FR-014, 0050/FR-002). The office applies them from the start of every session whose title it reads, also while the title gives the status, to check the title. When a session changes from its title to the quiet rules, it takes the status that they show at that moment. |
| Silent limit | 5 minutes in which the quiet rules show `waiting for input` without a break (A6). |
| Minimum version, newest checked version | The lowest and the highest `gemini` release whose titles the office has checked (A7). |

**Title table of `gemini`.** The name in brackets can be any text and is never read. Spaces at the end do not count.

| Title | Title state |
|---|---|
| White diamond sign (U+25C7), two spaces, "Ready", the name in brackets | Ready |
| Four-pointed star sign (U+2726), two spaces, "Working" with an ellipsis, the name in brackets | Working |
| Four-pointed star sign (U+2726), two spaces, any other text (the thoughts of the model) | Working |
| Timer clock sign (U+23F2), two spaces, "Working" with an ellipsis, the name in brackets | Working |
| Raised hand sign (U+270B), two spaces, "Action Required", the name in brackets | Action Required |

## User stories

### US1: The status of a `gemini` agent follows its turns (Priority: P2)

The person gives a `gemini` agent a task. It shows `working` for the whole turn, also while a tool is silent, and `waiting for input` within 1 second after the turn ends.

**Why this priority:** the rules of today already show the turns, but only after the quiet period and only because a sign moves on the screen.

**Independent test:** let a `gemini` agent run a tool that prints nothing for 60 seconds, and watch the status until the turn ends.

- **S1:** Given a `gemini` agent in a turn, When a tool that has printed nothing runs for 60 seconds, Then the status stays `working` and no item or notification comes.
- **S2:** Given an open turn, When the title changes to Ready, Then the status is `waiting for input` within 1 second, with 1 item `finished its turn`.
- **S3:** Given an open turn, When the person interrupts it or it ends with an error, and the title changes to Ready, Then S2 holds in the same way.
- **S4:** Given a title that stays on Working, When the quiet rules show `waiting for input` for the silent limit, Then the status is `waiting for input`, the source is `late` with its reason, and waiting text can be typed under the rules of today.

### US2: An open question is told apart from a finished turn (Priority: P1)

A `gemini` agent asks for approval, or a command that it runs waits for typing. The person sees `asks permission`, the office types nothing into the question, and the agent does not go to sleep.

**Why this priority:** a command that waits for typing shows as `working` today, so nobody comes to answer it; and text typed into a question can answer it.

**Independent test:** make a `gemini` agent ask approval for a tool, send it 5 directives, and answer by keyboard.

- **S1:** Given an open turn, When the title changes to Action Required, Then within 1 second the status is `waiting for input`, and the list, the item, and the notification say `asks permission`.
- **S2:** Given an Action Required title, When a directive, a scheduled directive, a report, an answer, or a briefing waits for the agent, Then nothing is typed, and the wait reason names the open question or the permission ask (0058/FR-002).
- **S3:** Given an Action Required title and idle sleep on, When the idle time passes, Then the agent does not sleep, also when the person dismissed the item.
- **S4:** Given an Action Required title, When the person answers and the title changes to Working, Then the status is `working` and the item leaves.
- **S5:** Given a question that the title does not show, such as folder trust or sign in under a Ready title, When it is on the screen, Then the screen check of 0012 still keeps office text out.
- **S6:** Given a command that printed a question and waits for typing, When `gemini` changes its title to Action Required, Then within 1 second the agent shows `asks permission` in place of `working`, and it shows `working` again when the title says so.

### US3: A title never makes the office less careful (Priority: P1)

The title can be missing, old, wrong, or written by another program. In each case the agent is at least as safe as today, and the person's own setup stays as it is.

**Why this priority:** a title proves nothing, so it must not open a way to type into a question or over the person's draft.

**Independent test:** play the same terminal output to the office with and without false titles in it, with text waiting, and compare when text is typed.

- **S1:** Given a running turn, When another program writes a Ready title, Then no office text is typed before the rules of today would allow it.
- **S2:** Given a session that ended with a Working or an Action Required title, When a new session of the agent starts for any reason, Then the old title has no effect.
- **S3:** Given a person who hid the title or turned the changing title off, When a session runs, Then the status is that of today, the details say why, and the person's setting is unchanged.
- **S4:** Given a `gemini` release outside the checked versions, When a session starts, Then the status is that of today and the details say why.

### US4: The person sees where the status comes from (Priority: P2)

The details of the agent say that the status comes from the title and that the office cannot check it, or why the title is not used.

**Why this priority:** it explains US1 to US3 but does not change what the office does.

**Independent test:** open the details of a `gemini` agent in each state of the states table.

- **S1:** Given a title session, When the person opens the details, Then the source reads `from title` with its reason.
- **S2:** Given a `gemini` session that is not a title session, When the person opens the details, Then the source reads `estimated` or `late` with the reason of the states table.

## Requirements

### ADDED

- **FR-001** (US1, US3): WHERE the hook status is on (0024/FR-024) and the agent's CLI has a title table, WHEN the system starts a session for the agent's own run (0024/A10), THE SYSTEM SHALL check the version of the installed CLI in the agent's environment, without input and without a terminal, SHALL end the check and every process it started after 5 seconds, as 0019/FR-003 does, SHALL NOT let the check delay, stop, or change the start, and SHALL read the titles of that session only when the version is at or above the minimum version and not above the newest checked version; otherwise, and until the check has passed, the session is estimated.
- **FR-002** (US3): THE SYSTEM SHALL take a title state only from a known title that was written into the terminal of the current session after that session started; a title that came before the check of FR-001 passed counts once it has passed; and THE SYSTEM SHALL NOT use a title of an earlier session after an exit, a crash, a restart, a sleep, a wake, a continue, or an end of the background server, or a title in old output that is shown again.
- **FR-003** (US1): WHEN a Working or an Action Required title comes, THE SYSTEM SHALL treat the session as a title session, except as FR-005 and FR-006 say; WHILE it is one, THE SYSTEM SHALL show `working` within 1 second of a Working title and `waiting for input` with the event `finished its turn` within 1 second of a Ready title, SHALL NOT change the status for output or silence alone except as FR-005 and FR-006 say, and SHALL count each change of status by a title as a prompted change (0022 Terms). A Ready title in a session that had no Working or Action Required title yet changes nothing. WHILE a Ready title shows and only the quiet rules keep waiting text back (0012/FR-002), the wait reason is "the agent works on a turn".
- **FR-004** (US2): WHEN an Action Required title comes, THE SYSTEM SHALL show `waiting for input` with the event `asks permission` within 1 second and SHALL treat it as an open permission ask until a title comes that is not Action Required or the session ends; WHILE it is open, THE SYSTEM SHALL type no office text of any kind into the session, the startup prompt included. Input of the person alone does not end it.
- **FR-005** (US1, US3): IF the last title of a title session is Working, and the quiet rules show `waiting for input` either for the silent limit, or while the question check of 0012/FR-002 finds an open question on the screen, THEN THE SYSTEM SHALL treat the session as late: it SHALL follow the quiet rules until a known title with another title state comes.
- **FR-006** (US3): IF an unknown title comes in a title session, THEN THE SYSTEM SHALL treat the session as estimated until the next known title; and IF the last title is Ready while the quiet rules have shown `working` without a break for longer than the work bound (0022 Terms) with no person input in that time, THEN THE SYSTEM SHALL treat the session as estimated until a known title with another title state comes.
- **FR-007** (US3): THE SYSTEM SHALL keep from a title only its title state and its time, and SHALL NOT store, log, show, send, or record any text of a title, in a notification or an action record included. The stored terminal output keeps the title as the program printed it, as today.

### MODIFIED

Each entry is the full final text. For the entries of other capabilities, only the clauses that name 0093 are new.

- **0001/FR-014** (US1): THE SYSTEM SHALL show every agent of the office with its name and its status as text, where the status is one of `starting`, `working`, `waiting for input`, `exited`, `failed`, `stopped`, `interrupted`, or `asleep`; for an estimated or late session, `waiting for input` means that the CLI runs and produced no visible output during the quiet period (0050/FR-001); for an exact session it means that no turn runs and no compaction runs, or that a permission ask is open (0024/FR-011, 0024/FR-013); for a title session it means that the title says Ready or Action Required (0093/FR-003, 0093/FR-004); and `asleep` means that the office ended the CLI after an idle time and keeps its last session for a wake (0018/FR-003). (modified by 0018, 0024, 0050, 0093)
- **0008/FR-002** (US1): THE SYSTEM SHALL show each item with the agent's name, project, latest event as the office saw it (for an exact session `finished its turn`, `its turn ended with an error`, or `asks permission`; for a title session (0093) `finished its turn` or `asks permission`; otherwise quiet for the quiet period, bell, exit with its exit code, put on hold by the office with the limit it hit, or a report with its kind), and wait time, as text, and, while the item holds a report, the report's kind and its whole text in visible form. (modified by 0015, 0024, 0093)
- **0012/FR-002** (US1): THE SYSTEM SHALL type a directive only WHILE the target waits for input, no person input reached the target's terminal in the last 30 seconds, no unsent person text waits at its input line, no pending office text (a startup prompt or an unsubmitted directive) waits in the target's current session, the bottom lines of the target's screen show no open question (a yes-or-no choice, a choice list with a selection mark, or a request for permission or approval), and, WHILE the target's session is exact (0024), no permission ask is open and no compaction runs (0024/FR-016), and, WHILE the target's session is a title session (0093), the title says Ready and the quiet rules (0093 Terms) also show `waiting for input`; otherwise THE SYSTEM SHALL keep the directive in the queue. For a task directive that 0052/FR-002 delivers into a new task session, the startup prompt that the office typed at the start of that session is not pending office text, because 0052/FR-002 submits it with the task. (modified by 0024, 0052, 0093)
- **0012/SC-006:** A directive sent to an agent that waits for input and echoes input, with no open question and no person input in the last 30 seconds, is submitted within 2 seconds of sending, or, WHILE the agent's session is a title session (0093) and the quiet rules (0093 Terms) do not show `waiting for input` yet, within 2 seconds of the moment at which they do. (modified by 0093)
- **0018/FR-002** (US1): WHILE idle sleep is on, THE SYSTEM SHALL begin to put an agent to sleep within 60 seconds of the first moment at which the agent shows `waiting for input`, the idle time has passed since its idle-since moment, and none of these blocking conditions holds: (a) the agent does not show `waiting for input`; (b) it has an item in Needs you that is not a plain waiting item, that is, an item that recorded a bell, a failure, an exit, an automatic hold, a resume hold, a kept leftover, or a permission ask (0024), an item that holds a report for the person, or a waiting item whose agent's screen shows an open question under the question check of 0012/FR-002; (c) a hold covers it (0007/FR-004); (d) a directive, a report, or an answer waits in its queue (0012, 0015, 0055); (e) pending office text or unsent person text waits at its input line (0012); (f) one of its children runs; (g) the agent's session is exact or a title session and a permission ask is open, also when the agent has no item (0024/FR-017, 0093/FR-004), or its session is a title session and the quiet rules (0093 Terms) do not show `waiting for input`; (h) the agent is a CEO whose keep-awake switch is on (0088/FR-001). The idle-since moment is the latest of the agent's last prompted change to `waiting for input`, the last person input that reached its terminal, and the last time the person turned idle sleep on or changed the idle time; an unprompted change does not move it. THE SYSTEM SHALL check all eight conditions again right before it ends the CLI, and SHALL NOT end it when one of them holds. (modified by 0022, 0024, 0055, 0088, 0093)
- **0024/FR-019** (US5): THE SYSTEM SHALL show the status source of each session, `exact`, `from title`, `estimated`, or `late`, as text in the agent's details, with a short reason when it is not `exact`. (modified by 0093)
- **0024/FR-021** (US3): THE SYSTEM SHALL NOT change the status, the notifications, the items, the gates, or the sleep of a session of a CLI other than `claude`, `pi` (by 0053/FR-005), and `codex` (by 0057/FR-004), except as 0093 says for a session whose title the office reads (0093/FR-001); for a `pi` session, a report is a status report of 0053/FR-005, "starts with the office settings file" and "runs with the office settings file" read "starts with its status reports on" and "runs with them on", and FR-007, FR-008, and FR-010 do not apply; for a `codex` session, a report is a report of a status hook of 0057/FR-004, "starts with the office settings file" and "runs with the office settings file" read "starts with the status options" and "runs with them", FR-001 to FR-004 are replaced by 0057/FR-001 to 0057/FR-003 and 0057/FR-005, in FR-024 and A10 "make no office settings file" and "gets no office settings file" read "add no status option", and in FR-010 the end of a session revokes its secret and there is no file to delete; for a session whose title the office reads, there are no reports, FR-001 to FR-014, FR-022, and FR-023 do not apply, FR-015 applies only while the session is not a title session, and in FR-016, FR-017, FR-018, and FR-025 "exact session" also reads "title session" and "permission ask" is the one of 0093/FR-004. (modified by 0053, 0057, and 0093)
- **0024/FR-024** (US3): THE SYSTEM SHALL let the person turn the hook status off for the whole office, with the default on. WHEN it is off, THE SYSTEM SHALL make no office settings file and SHALL read no title state (0093/FR-001), and the change SHALL apply from the next session start and be said so in the setting, as in 0001/FR-023. (modified by 0093)
- **0024/SC-008:** For agents on `gemini`, `opencode`, and custom commands, 0 office settings files are made, 0 options are added to their command lines, and the 0001 status tests give the same results as before, except that a title session of `gemini` follows 0093; for agents on `codex`, 0 office settings files are made and the only added options are the status options of 0057/FR-001. (modified by 0057 and 0093)
- **0055/A7:** For CLIs that report no permission ask exactly (for example opencode, codex until 0057 ships, and gemini for a question that its title does not show, 0093/A2), a permission prompt shows only as quiet for the quiet period, so its item is answerable; only the question check of 0012/FR-002 keeps the answer from being typed into the prompt. That residual risk stays. (modified by 0093)
- **0024 Terms, Estimated session:** A session that has had no accepted report yet, or that runs without the office settings file, and that is not a title session (0093 Terms). It follows 0001, 0003, 0008, 0012, 0018, and 0022 unchanged. (modified by 0093)
- **0024 Terms, Late session:** A session that had an accepted report, or that was a title session, and now follows the estimated rules because a turn seems stalled (0024/FR-014, 0093/FR-005). The next accepted report makes it exact again; for a title, 0093/FR-005 says when the title counts again. (modified by 0093)
- **0024 Terms, Status source:** `exact`, `from title`, `estimated`, or `late`: whether a session is an exact session, a title session (0093 Terms), an estimated session, or a late session. (modified by 0093)

### REMOVED

None.

### PRESERVED

- **PB-1:** The office starts `gemini` exactly as before: it adds no option, environment value, or file for the title, and changes no setting of the person or of `gemini` (0001/FR-020, 0001/FR-021, 0024/PB-3).
- **PB-2:** In every session whose title the office reads, before, during, and after the time in which it is a title session, office text is typed only at a moment at which the rules without titles would also type it. The screen check, the 30 seconds after person input, the unsent person text, the pending office text, and the check before Enter stay in force (0012/FR-002, 0012/FR-003, 0024/PB-4).
- **PB-3:** The statuses stay the eight of 0001/FR-014, and every status and event shows as text (0024/PB-1).
- **PB-4:** `claude`, `codex`, `pi`, `opencode`, `agy`, and other commands keep their status rules, and the office reads no title state from them.
- **PB-5:** Holds, rate limits, the queue with its 10-minute limit (0012/FR-005), bells, exits, failures, and the idle limit of a temp work as before (0007, 0022/PB-4, 0020/FR-004 with 0024/FR-025). Keep awake works as before; a sleep that a CEO or a team lead asks for is refused while a title session asks permission, because it uses 0018/FR-002 (g) (0088/FR-007).
- **PB-6:** Every byte of the CLI still reaches the attached terminals and the recent output unchanged (0050/PB-4), and a title never changes the task line (0011/FR-007).

## User experience

No new view. The details of an agent show the new source, and the hook status setting gets a new description.

**Flow:** the person starts a `gemini` agent as before. After the first prompt, the details read `from title`. The list, the item, and the notification use the words of 0024. The person can turn the source off with the hook status setting, whose description names `gemini` and says that its status comes from the window title and is not proven.

**Visible states:** in the details, the reason stands in brackets after the source. `<v>`, `<min>`, and `<max>` are versions.

| State | Status and event | Source and reason in the details | Covered by |
|---|---|---|---|
| Title says Working | `working` | `from title` (gemini shows its state in the window title; the office cannot check who wrote it) | FR-003 |
| Title says Ready after a turn | `waiting for input`; `finished its turn` | the same | FR-003 |
| Title says Action Required | `waiting for input`; `asks permission` | the same | FR-004 |
| Silent under Working | quiet rules | `late` (the title says Working, but the terminal was silent for 5 minutes) | FR-005 |
| Question under Working | quiet rules | `late` (the title says Working, but the screen shows a question) | FR-005 |
| No known title yet, hidden or fixed title | as today | `estimated` (gemini has shown no title that the office knows) | FR-002 |
| Only Ready so far | as today | `estimated` (the title has shown no turn yet) | FR-003 |
| Unknown title after a known one | as today | `estimated` (the window title is not one that the office knows) | FR-006 |
| Work under Ready | as today | `estimated` (the title says Ready, but the terminal shows work) | FR-006 |
| Version not checked yet | as today | `estimated` (the office checks the gemini version) | FR-001 |
| Version too old | as today | `estimated` (gemini `<v>` is older than `<min>`, so the office does not read its title) | FR-001 |
| Version too new | as today | `estimated` (gemini `<v>` is newer than the versions the office has checked, so the office does not read its title) | FR-001 |
| No version | as today | `estimated` (gemini gave no version, so the office does not read its title) | FR-001 |
| Check timed out | as today | `estimated` (gemini did not answer the version check within 5 seconds) | FR-001 |
| Hook status off | as today | `estimated` (hook status is off) | 0024/FR-024 |
| Empty, loading, server not reachable, unauthorized | as in 0001 | none | 0001/FR-026, 0001/FR-027 |

**Design:** none is needed; the change adds text to existing places.

**Accessibility:** a screen reader reads the source and its whole reason as one text in the details, for example "Status source: from title, gemini shows its state in the window title; the office cannot check who wrote it". It reads `asks permission` with the row, as in 0024. A change of the source alone is not announced and moves no focus. Nothing is shown by color or by the sign of the title alone.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Title table | The known titles of one kind of CLI. | known titles with their title state, minimum version, newest checked version | At most one per kind. Part of the office, not a setting. |
| Title record of a session | What the office knows from the titles of one session. | last title state, its time, status source, reason | One per running session. Ends with the session and is never stored. Holds no title text. |

## Success criteria

- **SC-001:** In 20 turns of the real `gemini` program, for which a closed box with a stand-in for the model is enough (10 answers, 5 interrupts, 5 errors), 20 of 20 show `working` within 2 seconds of the prompt and `waiting for input` within 2 seconds of the end of the turn.
- **SC-002:** In 10 turns with a tool that prints nothing at all for 60 seconds, 0 changes to `waiting for input`, 0 items, and 0 notifications come before the turn ends.
- **SC-003:** In 10 tool approvals of the real `gemini` program, 10 of 10 show `asks permission` within 2 seconds, in 10 commands that print a question and wait for typing, 10 of 10 show it within 2 seconds of the Action Required title, 0 of 50 waiting texts are typed while the title says Action Required, and 0 sleeps occur in 3 times the idle time, also when the person dismissed the item.
- **SC-004:** In 100 test runs with the same terminal output and waiting text, once without titles and once with random, false, and old titles, 0 texts are typed earlier with titles than without, 0 are typed while a question of the 0012 check shows, and 0 agents go to sleep while the quiet rules show `working`.
- **SC-005:** In 10 sessions whose title stays on Working while the terminal is silent, 10 of 10 show `late` with its reason within 5 minutes and 10 seconds with a quiet period of 5 seconds, and a directive sent at the start of the silence is typed before its 10-minute limit when no other condition holds it.
- **SC-006:** After each of exit, crash, restart, sleep and wake, continue, and a server restart, 10 times each with an old Working and 10 times with an old Action Required title, 0 new sessions show a state of the old title.
- **SC-007:** With the title hidden, with the changing title off, with a version outside the checked range, and with the hook status off, 10 sessions each give the same status changes as without this change, and 40 of 40 show the matching reason. With model thoughts in the title, 10 of 10 turns show `working`.
- **SC-008:** With a unique marker in the brackets of 50 titles, the marker is in 0 log lines, 0 notifications, 0 action records, 0 views other than the terminal, and 0 stored rows other than the terminal output.
- **SC-009:** In 10 starts with and 10 without this change, the command line, the environment, and the set of files changed by the office in the folders of `gemini` differ in 0 places.
- **SC-010:** In each of the states of the states table, the details show the text of the table, and a screen reader reads it, in 100% of the states.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| No title comes, or it is empty. | Empty | Estimated, with the reason (FR-002, FR-006). |
| `gemini` starts and shows folder trust or sign in under a Ready title. | Boundary | A Ready title alone never allows typing. Before the first turn it changes nothing; the rules of today and the screen check decide (FR-003, PB-2). |
| A dialog opens after the turn ended, so the title says Ready. | Boundary | `finished its turn` shows; the screen check keeps text out; a waiting item with an open question also stops a sleep (0018/FR-002 b). |
| A dialog opens in a turn while the title says Working. | Boundary | After the quiet period the session is late, if the question check finds it; otherwise after the silent limit (FR-005). |
| A command that printed output is silent, and `gemini` shows Action Required. | Boundary | `asks permission` shows, because `gemini` itself says so; it ends when the title changes (US2/S6, A5). |
| The title changes to Ready, but the terminal is not quiet yet. | Boundary | The status changes at once; text waits until the quiet rules agree, with the wait reason "the agent works on a turn" (FR-003, 0012/FR-002). |
| The person types or has a draft under a Ready title. | Concurrent | No text is typed, as today (0012/FR-002). |
| The person moves through a question with the arrow keys. | Concurrent | The ask stays open until the title changes (FR-004). |
| The person interrupts, or the turn ends with an error. | Failure | Ready ends the turn with `finished its turn`; the title does not tell an error apart (A8). |
| A program that writes to the terminal of `gemini` sets a title of its own. | Unauthorized | It is unknown: estimated until the next known title (FR-006). |
| Such a program writes a false Ready title. | Unauthorized | The status can be wrong for at most the work bound while the terminal shows work; no text is typed earlier than today (FR-006, PB-2). |
| Such a program writes a false Working title. | Unauthorized | Text waits; the session is late after the silent limit (FR-005). |
| Such a program writes a false Action Required title. | Unauthorized | Text waits, and the person sees `asks permission`. The next real title ends it, at the latest after the person's next prompt (A11). A text that waits 10 minutes is withdrawn and recorded (0012/FR-005). |
| A title holds control characters or very long text. | Invalid | It is unknown, or its title state counts and its text is dropped (FR-002, FR-007). |
| The version check hangs. | Failure | It ends after 5 seconds; the start was not delayed (FR-001). |
| `gemini` crashes or its session ends under a Working title. | Failure | The exit shows as today; the title state is gone (FR-002). |
| Such a program writes many known titles in a short time. | Unauthorized | The status follows each one, and the person can get a notification for each turn that seems to end (A12). |
| A second window attaches, or the app opens again. | Concurrent | The title state does not change; old output is not read again (FR-002). |
| The hook status setting changes while `gemini` runs. | Concurrent | The change applies from the next session start (0024/FR-024). |

## Assumptions

A1 to A3 were open until the closed-box run of 2026-12-22 (Context). A4 stays open.

- **A1 (seen in the run):** the title follows the state within 0.1 seconds on Linux.
- **A2 (seen in the run):** a tool approval and a choice show Action Required; folder trust and sign in show Ready. The question of a plan was not seen. For a question that the title does not show, the screen check guards the text (US2/S5), FR-005 ends a false Working, and the user guide names it.
- **A3 (seen in the run):** a program that `gemini` runs can set the title only when it writes on purpose to the terminal of `gemini`. The requirements hold for any writer.
- **A4 (open; to be checked before the user guide names macOS or Windows):** the titles reach the office unchanged on macOS and Windows, in the forms of the title table. Where they do not, no known title comes and the session stays estimated with the reason. If a form differs, the title table is amended first.
- **A5:** Action Required always shows as `asks permission`, also when it is a silent command and not a question. The title does not say what is asked, and one word for "look at this agent" is enough.
- **A6:** The silent limit is 5 minutes. With 0.74.1 it is a safety net: a sign moves on the screen for as long as `gemini` works, so silence under a Working title means that something is wrong or that the person has stopped the moving sign. 5 minutes is half of the time after which waiting text is withdrawn, so a stuck title delays text but does not lose it with the default quiet period. It is not a setting.
- **A7:** The minimum version and the newest checked version are both 0.74.1 until a later check widens the range. An office release raises the newest one only after a check of the new `gemini`.
- **A8:** The title does not tell an answer, an interrupt, and an error apart, so all three read `finished its turn`. This is accepted.
- **A9:** The office waits for the quiet period before it types, also after a Ready title. This costs a few seconds, as today, and it makes PB-2 true whoever wrote the title.
- **A10:** The hook status setting also covers the title (0024/FR-024). The person has one question, "does the CLI tell the office its state, or does the office guess?", and `pi`, whose reports also come through the terminal, already follows the same setting. A second switch would add a choice without a need.
- **A11:** A false or stuck Action Required title keeps office text out until the title changes, also in an agent that has finished. The person sees `asks permission`, and the next prompt ends it. This is accepted: a time limit would let text into a real question.
- **A12:** The office does not limit the notifications that a program can cause by writing titles on purpose. Such a program already runs with the rights of the person and can cause the same with output today.

## Out of scope

- `agy`, `opencode`, and every other kind of CLI. Each needs its own title table, its own check, and its own change.
- Hooks or any other source of an exact status for `gemini`.
- What a question asks, the folder name, and the thoughts of the model.
- Answering a question for the person.
- A new view, a new status, a new setting, or a history of titles.
- A `compacting` text and an error event for `gemini`; the title shows neither.
- Split: proposed 0093a "show the status from the title" (US1, US4) and then 0093b "the gates follow the title" (US2, US3), because the change has 7 new and 7 changed requirements in five capabilities. Kept as one, because a shown question into which the office still types would be worse than today.

## Clarifications

### Session 2026-12-22

The review decided the first five answers on the owner's behalf; the owner may overturn each one. The owner gave the sixth.

- Q: Is the status from a title `exact`? Answer: No, because nothing proves who wrote a title. It gets its own name in the details (0024/FR-019). Decided on the owner's behalf.
- Q: What happens with a missing or unknown title? Answer: The rules of today go on, and the details say why (FR-002, FR-006). Decided on the owner's behalf.
- Q: Which versions of `gemini` are read? Answer: Only from the minimum version to the newest checked version, as for `codex` (FR-001). Decided on the owner's behalf.
- Q: May the office change a setting, a file, an option, or an environment value so that the title shows? Answer: No. A person who hid the title or shows thoughts in it keeps that; the thoughts form is read by its sign alone (PB-1, title table). Decided on the owner's behalf.
- Q: Is this only for `gemini`? Answer: Yes in this change, but another program can be added later with its own title table (Terms). Decided on the owner's behalf.
- Q: May `gemini` be started to prove the open facts? Answer: Yes, in a closed box. The owner allowed it on 2026-12-22, and the results are in Context and A1 to A3.
- Q: What is the name of the source? Answer: `from title`, with a reason that says that the office cannot check who wrote it. Default of this spec.
- Q: Does the hook status setting cover the title? Answer: Yes (A10). Default of this spec.

## Deviations

None yet.
