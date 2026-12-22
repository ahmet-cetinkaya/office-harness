---
status: approved
shape: full
capability: agent-status
supersedes: 0001/FR-014, 0008/FR-002, 0012/FR-002, 0018/FR-002, 0024/FR-015, 0024/FR-018, 0024/FR-021, 0024/FR-025, 0024/SC-008, 0050/FR-002, 0055/A7
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-22
---

# 0093: A question on the screen shows as asks permission

## Intent

For an agent whose CLI does not report its state, the office takes movement on the screen as work. Some CLIs keep a sign moving while they wait for the person. When `opencode` asks to approve a command, the agent shows `working` for as long as nobody answers, and nobody is called. The same happens when a command that `gemini` runs asks "[y/N]". Other questions show as waiting, but with the words of a finished turn. The office already reads the screen for an open question before it types (0012). This change lets such a question also decide the status, so that the person is called for it.

The change needs nothing from a CLI: no option, no file, no setting, no version.

## Context

- This change extends `agent-status` (0024, 0050). It changes single entries of `server-and-terminal` (0001), `needs-you-queue` (0008, 0055), `directive-delivery` (0012), and `idle-sleep` (0018).
- The facts below were seen on 2026-12-22 with the real `gemini` 0.74.1 and `opencode` 2.5.1 on Linux, in a closed box with no network and a stand-in for the model. The recorded screens were then replayed through the check of 0012 that the office uses today, and through the question lines of this spec. They are input to the plan, not requirements.

| Screen | Status today | Check of 0012 today | Question lines (Terms) |
|---|---|---|---|
| `opencode`: approve a command | **`working`, wrong** | finds it | found: answers |
| `opencode`: approve a file change | waiting | finds it | found: answers |
| `opencode`: question of the model | waiting | **misses it** | found: keys |
| `gemini`: approve a command, approve a file change | waiting | finds them | found: marked choice |
| `gemini`: choice | waiting | **misses it**, because of the frame | found: marked choice, keys |
| `gemini`: folder trust | waiting | finds it | found: marked choice |
| `gemini`: sign in | waiting | **misses it**, because of the frame | found: marked choice |
| A command of `gemini` that asks "Overwrite a.txt? [y/N]" | **`working`, wrong** | finds it | found: yes or no |
| A command of `gemini` that asks "Password:" or "Continue?" | `working`, wrong | misses it | missed (A2) |
| The same "[y/N]" command after it ended | right | **finds it, wrong** | not found |
| All other recorded screens: answers, silent tools, start, idle | right | not found | not found |

- In the three choices that the check misses today, the office can type a waiting text into the open choice. FR-003 ends that.

## Terms

| Term | Meaning |
|---|---|
| Session, quiet period, visible output, estimated and late session, permission ask | As defined in 0001, 0024, and 0050. |
| Bottom lines | The last 15 lines of the screen that show anything, as in 0012. |
| Question line | One of the bottom lines that, without the frame and the spaces around it, is one of these: **marked choice**, a selection mark of 0012 (❯ › ▶ ► → ● >) and a number, as "● 1. Allow once", with the number before or after it on another bottom line, where the marks "›" and ">" count only while a question line of another kind also shows, because CLIs draw them before the person's own text; **answers**, at least two of "Allow once", "Always allow", and "Reject"; **keys**, a key hint that names both Enter and Esc, each with its own action, and does not say that a key sends, stops, or interrupts, because those are hints of the input line or of running work ("Enter/Esc to cancel" gives both keys one action and does not count); **yes or no**, a line that ends with "(y/n)", "[y/n]", "(yes/no)", or "[yes/no]", or with one of them and ":" or "?". Upper and lower case do not count. |
| Standing question | At least one question line has shown the same text on every screen of the last quiet period. Every other part of the screen may change: a moving sign, a clock, a counter, other lines. |
| Screen ask | The time from FR-001 to FR-002 in which the office takes one question as open. |

## User stories

### US1: The person is called for a question of any agent (Priority: P1)

An agent on `opencode` asks to approve a command. After the quiet period the agent shows `waiting for input` with `asks permission`, although a sign still moves on its screen, and the person gets one item and one notification.

**Why this priority:** today the agent waits without a limit and looks busy.

**Independent test:** let an agent show a question with a moving sign beside it, watch the status, and answer by keyboard.

- **S1:** Given an agent without an exact status that shows `working`, When a question stands on its screen for the quiet period while a sign moves, Then within 1 second it shows `waiting for input`, with 1 item and 1 notification that say `asks permission`.
- **S2:** Given a screen ask, When the person answers and the CLI goes on, Then the status is `working` within 2 seconds after the question left the screen, and the item leaves.
- **S3:** Given a screen ask, When the person moves through the choices, Then the ask stays open and no second item or notification comes.
- **S4:** Given a question on a screen where nothing moves, When the quiet period ends, Then the item says `asks permission` and not that the agent was quiet.

### US2: The office types nothing into a question and lets no such agent sleep (Priority: P1)

**Why this priority:** text typed into a choice can select an answer.

**Independent test:** send 5 directives to an agent that shows a framed choice, then answer the choice.

- **S1:** Given a question line on the screen, When a directive, a report, an answer, or a briefing waits for the agent, Then nothing is typed until the question is gone, also in the choices of `gemini` and `opencode` that the check misses today.
- **S2:** Given a screen ask and idle sleep on, When the idle time passes, Then the agent does not sleep, also when the person dismissed the item.

### US3: Text that only looks like a question calls nobody for long (Priority: P2)

**Why this priority:** a false call costs attention and hides the real ones.

**Independent test:** play recorded work screens that hold question words to the office and count the items.

- **S1:** Given a command that asked "[y/N]" and ended, When its output is still on the screen, Then it is not a question, because more text follows on that line.
- **S2:** Given an agent that prints words such as "do you want to" or "permission required" in an answer, When it works on, Then the status does not change, because words alone are not a question line.
- **S3:** Given a false screen ask from quoted text, When the text leaves the bottom lines or changes, Then the ask ends and the status is that of today.

## Requirements

### ADDED

- **FR-001** (US1, US3): WHEN a standing question shows in an estimated or late session, THE SYSTEM SHALL within 1 second open a screen ask: show `waiting for input` with the event `asks permission`, also WHILE other parts of the screen change, count a change from `working` as a prompted change (0022 Terms), and keep 1 item with at most 1 notification for the whole ask; WHEN the quiet period ends at the same moment, only this event counts. An item that the person dismissed or that left because the person opened the agent SHALL NOT come back for the same ask.
- **FR-002** (US1, US3): THE SYSTEM SHALL end a screen ask WHEN the bottom lines have shown no question line for 1 second, or WHEN the session ends or becomes exact, and by nothing else, input of the person included. The status is then the one that 0001/FR-014 and 0050/FR-002 give from the visible output, which THE SYSTEM SHALL keep following during the ask; a change to `working` is a prompted change, so that the item leaves (0008/FR-005), and an agent that still waits keeps its item with the event of an estimated session and causes no new notification.
- **FR-003** (US2): THE SYSTEM SHALL treat every question line on the bottom lines as an open question of 0012/FR-002, in every session and also before the quiet period has passed.

### MODIFIED

Each entry is the full final text. Only the clauses that name 0093 are new.

- **0001/FR-014** (US1): THE SYSTEM SHALL show every agent of the office with its name and its status as text, where the status is one of `starting`, `working`, `waiting for input`, `exited`, `failed`, `stopped`, `interrupted`, or `asleep`; for an estimated or late session, `waiting for input` means that the CLI runs and produced no visible output during the quiet period (0050/FR-001), or that a question stands on its screen (0093/FR-001); for an exact session it means that no turn runs and no compaction runs, or that a permission ask is open (0024/FR-011, 0024/FR-013); and `asleep` means that the office ended the CLI after an idle time and keeps its last session for a wake (0018/FR-003). (modified by 0018, 0024, 0050, 0093)
- **0008/FR-002** (US1): THE SYSTEM SHALL show each item with the agent's name, project, latest event as the office saw it (for an exact session `finished its turn`, `its turn ended with an error`, or `asks permission`; for any other session `asks permission` while a screen ask is open (0093/FR-001); otherwise quiet for the quiet period, bell, exit with its exit code, put on hold by the office with the limit it hit, or a report with its kind), and wait time, as text, and, while the item holds a report, the report's kind and its whole text in visible form. (modified by 0093)
- **0012/FR-002** (US1): THE SYSTEM SHALL type a directive only WHILE the target waits for input, no person input reached the target's terminal in the last 30 seconds, no unsent person text waits at its input line, no pending office text (a startup prompt or an unsubmitted directive) waits in the target's current session, the bottom lines of the target's screen show no open question (a yes-or-no choice, a choice list with a selection mark, a question line (0093 Terms), or a request for permission or approval), and, WHILE the target's session is exact (0024), no permission ask is open and no compaction runs (0024/FR-016); otherwise THE SYSTEM SHALL keep the directive in the queue. For a task directive that 0052/FR-002 delivers into a new task session, the startup prompt that the office typed at the start of that session is not pending office text, because 0052/FR-002 submits it with the task. (modified by 0024, 0052, 0093)
- **0018/FR-002** (US1): WHILE idle sleep is on, THE SYSTEM SHALL begin to put an agent to sleep within 60 seconds of the first moment at which the agent shows `waiting for input`, the idle time has passed since its idle-since moment, and none of these blocking conditions holds: (a) the agent does not show `waiting for input`; (b) it has an item in Needs you that is not a plain waiting item, that is, an item that recorded a bell, a failure, an exit, an automatic hold, a resume hold, a kept leftover, or a permission ask (0024), an item that holds a report for the person, or a waiting item whose agent's screen shows an open question under the question check of 0012/FR-002; (c) a hold covers it (0007/FR-004); (d) a directive, a report, or an answer waits in its queue (0012, 0015, 0055); (e) pending office text or unsent person text waits at its input line (0012); (f) one of its children runs; (g) the agent's session is exact and a permission ask is open, or a screen ask is open (0093/FR-001), also when the agent has no item (0024/FR-017); (h) the agent is a CEO whose keep-awake switch is on (0088/FR-001). The idle-since moment is the latest of the agent's last prompted change to `waiting for input`, the last person input that reached its terminal, and the last time the person turned idle sleep on or changed the idle time; an unprompted change does not move it. THE SYSTEM SHALL check all eight conditions again right before it ends the CLI, and SHALL NOT end it when one of them holds. (modified by 0022, 0024, 0055, 0088, 0093)
- **0024/FR-015** (US3): WHILE a session has had no accepted report, or runs without the office settings file, THE SYSTEM SHALL follow 0001, 0003, 0008, 0012, 0018, and 0022 without change, except as 0093 says for a screen ask. (modified by 0093)
- **0024/FR-021** (US3): THE SYSTEM SHALL NOT change the status, the notifications, the items, the gates, or the sleep of a session of a CLI other than `claude`, `pi` (by 0053/FR-005), and `codex` (by 0057/FR-004), except as 0093 says for a screen ask; for a `pi` session, a report is a status report of 0053/FR-005, "starts with the office settings file" and "runs with the office settings file" read "starts with its status reports on" and "runs with them on", and FR-007, FR-008, and FR-010 do not apply; for a `codex` session, a report is a report of a status hook of 0057/FR-004, "starts with the office settings file" and "runs with the office settings file" read "starts with the status options" and "runs with them", FR-001 to FR-004 are replaced by 0057/FR-001 to 0057/FR-003 and 0057/FR-005, in FR-024 and A10 "make no office settings file" and "gets no office settings file" read "add no status option", and in FR-010 the end of a session revokes its secret and there is no file to delete. (modified by 0053, 0057, 0093)
- **0024/SC-008:** For agents on `gemini`, `opencode`, and custom commands, 0 office settings files are made, 0 options are added to their command lines, and the 0001 status tests give the same results as before, except while a screen ask is open (0093); for agents on `codex`, 0 office settings files are made and the only added options are the status options of 0057/FR-001. (modified by 0057, 0093)
- **0024/FR-018** (US1, US2): THE SYSTEM SHALL show the event of an item and of a notification for an exact session as `finished its turn`, `its turn ended with an error`, or `asks permission`, and for an estimated or late session as before (`quiet for the quiet period`), or as `asks permission` while a screen ask is open (0093/FR-001). (modified by 0093)
- **0024/FR-025** (US2): THE SYSTEM SHALL NOT end a temp for its idle limit (0020/FR-004) WHILE a permission ask of an exact session of that temp, or a screen ask of that temp (0093/FR-001), is open, also when its item is gone. (modified by 0093)
- **0050/FR-002**: WHILE an estimated or late session shows `waiting for input` and no screen ask is open (0093/FR-001), THE SYSTEM SHALL change it to `working` only WHEN visible output arrives at least 3 times, each at least 100 milliseconds after the one before it, all within 1 second, or WHEN visible output arrives after the person typed into the terminal since the quiet period; visible output that does neither SHALL NOT change the status. WHILE a screen ask is open, only its end changes the status (0093/FR-002). Focus and pointer reports, and the answers to the CLI's queries for device attributes, a mode, or a colour, that the terminal sends on its own are not typing. (modified by 0093)
- **0055/A7:** For CLIs that report no permission ask exactly (for example gemini and opencode, and codex until 0057 ships), a permission prompt that is not a screen ask (0093) shows only as quiet for the quiet period, so its item is answerable; only the question check of 0012/FR-002 keeps the answer from being typed into the prompt. That residual risk stays. (modified by 0093)
- **0024 Terms, Estimated session:** A session that has had no accepted report yet, or that runs without the office settings file. It follows 0001, 0003, 0008, 0012, 0018, and 0022 unchanged, except as 0093 says for a screen ask. (modified by 0093)

### REMOVED

None.

### PRESERVED

- **PB-1:** An exact session (`claude`, `pi`, `codex`) keeps its status, events, items, and notifications; only its reports decide them (0024/FR-011, 0024/FR-013).
- **PB-2:** The office starts every CLI as before and adds no option, environment value, or file, and changes no setting of the person (0001/FR-020, 0001/FR-021).
- **PB-3:** Everything that keeps office text out today still does: each word and list of the check of 0012, the 30 seconds after person input, unsent text, pending office text, and the check before Enter (0012/FR-002, 0012/FR-003).
- **PB-4:** Without a question line, an estimated or late session has the status of today, at the times of today (0050/FR-001, 0050/FR-002).
- **PB-5:** The statuses stay the eight of 0001/FR-014, and the status source of the session does not change (0024/FR-019).

## User experience

No new view, text, or setting. The list, the item, and the notification use `asks permission` as for an exact session (0024).

| State | Status and event | Covered by |
|---|---|---|
| Question on the screen for less than the quiet period | as today; office text waits | FR-003 |
| Question on the screen for the quiet period | `waiting for input`; `asks permission` | FR-001 |
| Question gone, the CLI works | `working`; the item leaves | FR-002 |
| Question gone, the CLI is quiet | `waiting for input`; quiet for the quiet period | FR-002 |
| Empty, loading, server not reachable, unauthorized | as in 0001 | 0001/FR-026, 0001/FR-027 |

**Design:** none is needed.

**Accessibility:** the event is text and is read with the row, as in 0024. Focus does not move.

## Success criteria

- **SC-001:** In a replay of the recorded screens of the Context table with their times, 100% of the screens marked "found" show `asks permission` within the quiet period plus 1 second, and 0 other screens do.
- **SC-002:** In 10 approvals with a sign that changes every 100 milliseconds beside them, 10 of 10 give exactly 1 item and 1 notification, and 10 of 10 show `working` within 2 seconds after the question left.
- **SC-003:** While each of the found screens shows, 0 of 50 waiting texts are typed, and 50 of 50 are typed within 2 seconds of the moment at which every condition of 0012/FR-002 holds again.
- **SC-004:** With a screen ask open for 3 times the idle time, 0 of 10 agents go to sleep, and with one open for 3 times the idle limit 0 of 10 temps are ended, also when the person dismissed the item.
- **SC-005:** The status tests of exact sessions give the same results as before, also when a question line shows on their screens.
- **SC-006:** A replay of 10 minutes of work with ended "[y/N]" commands and with the words of 0012 in answers gives 0 items and 0 notifications.
- **SC-007:** The screens of `claude`, `codex`, `pi`, and `agy` that show no dialog (idle, working, with a draft) give 0 question lines, and so does a numbered text of the person behind ">" or "›" while a sign moves.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A CLI shows "Thinking... (Enter/Esc to cancel)" or "Enter to send, Esc to interrupt" while it works. | Boundary | No question line (Terms). |
| A question shows for less than the quiet period. | Boundary | No change of status; office text waits (FR-003). |
| The person moves the mark before the quiet period ends. | Boundary | The changed line starts again; a line that did not change, such as the key hint, still counts (Terms). |
| The CLI draws the whole screen new, and the question is gone for a moment. | Boundary | The ask goes on when a question line is back within 1 second (FR-002). |
| A second question follows the first within 1 second. | Boundary | It is the same ask, with 1 item (A4). |
| The question is higher than the bottom lines. | Boundary | It is not found, as in 0012. |
| An agent quotes a dialog in its answer and then works for a long time with no new text. | Invalid | A false `asks permission` with 1 item; it ends when the text leaves the bottom lines or changes (A3). |
| The person has a numbered text behind ">" or "›" while the agent works. | Concurrent | No question line, so the status stays (Terms). Before typing, 0012 still reads it as a question, as today. |
| A program prints a question line on purpose. | Unauthorized | The same as the row above. No text is typed because of it. |
| A command asks "Password:" or "Continue?". | Empty | As today (A2). |
| The window of the terminal changes its size during a question. | Concurrent | A line that wraps in a new way starts again; an open ask stays while a question line shows (FR-002). |
| A question shows in an exact session, or before its first report. | Concurrent | Exact: the reports decide the status. Before the first report the session is estimated, so FR-001 applies until the report comes (FR-002). |
| The CLI ends or crashes during a question. | Failure | The ask ends with the session; the exit shows as today. |
| The server starts again during a question. | Failure | The session is new to the office, so the quiet period counts from its first screen. |

## Assumptions

- **A1:** `asks permission` also stands for a choice, a folder trust question, and a sign in. One event for "this agent needs an answer in its terminal" is enough, and an item with it takes no answer from the list (0055), which is right for all of them.
- **A2:** A question without a question line stays as today. "Password:" and "Continue?" look like normal output, and a rule for them would call the person for each quiet build.
- **A3:** Quoted dialogs can give a false call, and so can an answer of `claude` that starts with "● 1." over "2.", in a session without its reports, because `claude` draws "●" before each answer. A sentence that names both keys or two answers, such as "Enter saves, Escape cancels" or "always allow or reject", reads as a question line in every session. The question lines are narrower than the words of 0012 for that reason. The cost is 1 item, and office text that waits until the quoted lines leave.
- **A4:** Two questions within 1 second count as one, because the person is already called and answers both in the same place.
- **A5:** macOS and Windows, other releases, and other CLIs were not seen. The rule reads only text, so it works there as far as the texts are the same; where they are not, the behavior is that of today.

## Out of scope

- **Considered, not taken: the window title of `gemini`.** It says Ready, Working, or Action Required, within 0.1 seconds. It would add for one CLI the end of a turn and an approval a few seconds sooner. It says Ready at folder trust and sign in, and Action Required for every command that printed something and is silent for 30 seconds, a slow build included. `opencode` has no state in its title.
- **Considered, not taken: a plugin for `opencode`.** It would give an exact status, but the list of plugins that the office passes replaces the list of the person.
- A `working` status when the person turned the moving sign of a CLI off and a tool is silent.
- Answering a question for the person, or showing what it asks.
- A new mark, word, or list for one CLI only.

## Clarifications

### Session 2026-12-22

Decided by the review on the owner's behalf; the owner may overturn each one.

- Q: One source per CLI, or one rule for all? Answer: One rule that reads the screen, for every session without an exact status.
- Q: Must the whole screen be still? Answer: No, only a question line (Terms).
- Q: Does the whole word list of 0012 decide the status? Answer: No. The recorded "[y/N]" of an ended command would then call the person. 0012 keeps its list, because there a false match only delays a text. Default of this spec.

## Deviations

None yet.
