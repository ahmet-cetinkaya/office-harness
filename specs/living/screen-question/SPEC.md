# A question on the screen

## Intent

For an agent whose CLI does not report its state, the office takes movement on the screen as work. Some CLIs keep a sign moving while they wait for the person. When `opencode` asks to approve a command, the agent shows `working` for as long as nobody answers, and nobody is called. The same happens when a command that `gemini` runs asks "[y/N]". Other questions show as waiting, but with the words of a finished turn. The office already reads the screen for an open question before it types (0012). This change lets such a question also decide the status, so that the person is called for it.

It needs nothing from a CLI: no option, no file, no setting, no version.

## Sources

Archived change specs merged here:

- [0093-question-on-screen](../../changes/archive/0093-question-on-screen/SPEC.md)

The user stories, the recorded screens, and the clarifications are in the archived spec. The `US` tags below name its stories.

## How to read this file

- An id such as `0093/FR-001` names the requirement `FR-001` of change 0093.
- A bare id inside a text, such as `FR-001`, names a requirement of change 0093.
- Requirements removed by a later change: none.
- Change 0093 also modified entries that live in other files. The final text of 0001/FR-014 is in [Server and terminal](../server-and-terminal/SPEC.md), of 0008/FR-002 and 0055/A7 in [Needs-you queue](../needs-you-queue/SPEC.md), of 0012/FR-002 in [Directive delivery](../directive-delivery/SPEC.md), of 0018/FR-002 in [Idle sleep](../idle-sleep/SPEC.md), and of 0024/FR-015, 0024/FR-018, 0024/FR-021, 0024/FR-025, 0024/SC-008, 0050/FR-002, and the term Estimated session in [Exact agent status from CLI hooks](../agent-status/SPEC.md).

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0008, 0055: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0012, 0094: [Directive delivery](../directive-delivery/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0022: [Idle sleep](../idle-sleep/SPEC.md)
- 0024, 0050: [Exact agent status from CLI hooks](../agent-status/SPEC.md)

## Terms

| Term | Meaning |
|---|---|
| Session, quiet period, visible output, estimated and late session, permission ask | As defined in 0001, 0024, and 0050. |
| Bottom lines | The last 15 lines of the screen that show anything, as in 0012. |
| Question line | One of the bottom lines that, without the frame and the spaces around it, is one of these: **marked choice**, a selection mark of 0012 (❯ › ▶ ► → ● >) and a number, as "● 1. Allow once", with the number before or after it on another bottom line, where the marks "›" and ">", and "❯" at the first column, count only while a question line of another kind also shows, because CLIs draw them before the person's own text; **answers**, at least two of "Allow once", "Always allow", and "Reject"; **keys**, a key hint that names both Enter and Esc, each with its own action, and does not say that a key sends, stops, or interrupts, because those are hints of the input line or of running work ("Enter/Esc to cancel" gives both keys one action and does not count); **yes or no**, a line that ends with "(y/n)", "[y/n]", "(yes/no)", or "[yes/no]", or with one of them and ":" or "?". Upper and lower case do not count. |
| Standing question | At least one question line has shown the same text on every screen of the last quiet period. Every other part of the screen may change: a moving sign, a clock, a counter, other lines. |
| Screen ask | The time from FR-001 to FR-002 in which the office takes one question as open. |

## Requirements

- **0093/FR-001** (US1, US3): WHEN a standing question shows in an estimated or late session, THE SYSTEM SHALL within 1 second open a screen ask: show `waiting for input` with the event `asks permission`, also WHILE other parts of the screen change, count a change from `working` as a prompted change (0022 Terms), and keep 1 item with at most 1 notification for the whole ask; WHEN the quiet period ends at the same moment, only this event counts. An item that the person dismissed or that left because the person opened the agent SHALL NOT come back for the same ask.
- **0093/FR-002** (US1, US3): THE SYSTEM SHALL end a screen ask WHEN the bottom lines have shown no question line for 1 second, or WHEN the session ends or becomes exact, and by nothing else, input of the person included. The status is then the one that 0001/FR-014 and 0050/FR-002 give from the visible output, which THE SYSTEM SHALL keep following during the ask; a change to `working` is a prompted change, so that the item leaves (0008/FR-005), and an agent that still waits keeps its item with the event of an estimated session and causes no new notification.
- **0093/FR-003** (US2): THE SYSTEM SHALL treat every question line on the bottom lines as an open question of 0012/FR-002, in every session and also before the quiet period has passed.

## Preserved behaviors

- **0093/PB-1:** An exact session (`claude`, `pi`, `codex`) keeps its status, events, items, and notifications; only its reports decide them (0024/FR-011, 0024/FR-013).
- **0093/PB-2:** The office starts every CLI as before and adds no option, environment value, or file, and changes no setting of the person (0001/FR-020, 0001/FR-021).
- **0093/PB-3:** Everything that keeps office text out today still does: each word and list of the check of 0012, the 30 seconds after person input, unsent text, pending office text, and the check before Enter (0012/FR-002, 0012/FR-003). Since 0094, one answer key at a question stops counting as unsent text once the question is over (0094/FR-001).
- **0093/PB-4:** Without a question line, an estimated or late session has the status of today, at the times of today (0050/FR-001, 0050/FR-002).
- **0093/PB-5:** The statuses stay the eight of 0001/FR-014, and the status source of the session does not change (0024/FR-019).

## Success criteria

- **0093/SC-001:** In a replay of the recorded screens of the Context table with their times, 100% of the screens marked "found" show `asks permission` within the quiet period plus 1 second, and 0 other screens do.
- **0093/SC-002:** In 10 approvals with a sign that changes every 100 milliseconds beside them, 10 of 10 give exactly 1 item and 1 notification, and 10 of 10 show `working` within 2 seconds after the question left.
- **0093/SC-003:** While each of the found screens shows, 0 of 50 waiting texts are typed, and 50 of 50 are typed within 2 seconds of the moment at which every condition of 0012/FR-002 holds again.
- **0093/SC-004:** With a screen ask open for 3 times the idle time, 0 of 10 agents go to sleep, and with one open for 3 times the idle limit 0 of 10 temps are ended, also when the person dismissed the item.
- **0093/SC-005:** The status tests of exact sessions give the same results as before, also when a question line shows on their screens.
- **0093/SC-006:** A replay of 10 minutes of work with ended "[y/N]" commands and with the words of 0012 in answers gives 0 items and 0 notifications.
- **0093/SC-007:** The screens of `claude`, `codex`, `pi`, and `agy` that show no dialog (idle, working, with a draft) give 0 question lines, and so does a numbered text of the person behind ">" or "›", or behind "❯" at the first column, while a sign moves.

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
| The person has a numbered text behind ">" or "›", or behind "❯" at the first column, while the agent works. | Concurrent | No question line, so the status stays (Terms). Before typing, 0012 still reads it as a question, as today. |
| A program prints a question line on purpose. | Unauthorized | The same as the row above. No text is typed because of it. |
| A command asks "Password:" or "Continue?". | Empty | As today (A2). |
| The window of the terminal changes its size during a question. | Concurrent | A line that wraps in a new way starts again; an open ask stays while a question line shows (FR-002). |
| A question shows in an exact session, or before its first report. | Concurrent | Exact: the reports decide the status. Before the first report the session is estimated, so FR-001 applies until the report comes (FR-002). |
| The CLI ends or crashes during a question. | Failure | The ask ends with the session; the exit shows as today. |
| The server starts again during a question. | Failure | The session is new to the office, so the quiet period counts from its first screen. |

## Assumptions

- **0093/A1:** `asks permission` also stands for a choice, a folder trust question, and a sign in. One event for "this agent needs an answer in its terminal" is enough, and an item with it takes no answer from the list (0055), which is right for all of them.
- **0093/A2:** A question without a question line stays as today. "Password:" and "Continue?" look like normal output, and a rule for them would call the person for each quiet build.
- **0093/A3:** Quoted dialogs can give a false call, and so can an answer of `claude` that starts with "● 1." over "2.", in a session without its reports, because `claude` draws "●" before each answer. A sentence that names both keys or two answers, such as "Enter saves, Escape cancels" or "always allow or reject", reads as a question line in every session. The question lines are narrower than the words of 0012 for that reason. The cost is 1 item, and office text that waits until the quoted lines leave.
- **0093/A4:** Two questions within 1 second count as one, because the person is already called and answers both in the same place.
- **0093/A5:** macOS and Windows, other releases, and other CLIs were not seen. The rule reads only text, so it works there as far as the texts are the same; where they are not, the behavior is that of today.

## Out of scope

- **Considered, not taken: the window title of `gemini`.** It says Ready, Working, or Action Required, within 0.1 seconds. It would add for one CLI the end of a turn and an approval a few seconds sooner. It says Ready at folder trust and sign in, and Action Required for every command that printed something and is silent for 30 seconds, a slow build included. `opencode` has no state in its title.
- **Considered, not taken: a plugin for `opencode`.** It would give an exact status, but the list of plugins that the office passes replaces the list of the person.
- A `working` status when the person turned the moving sign of a CLI off and a tool is silent.
- Answering a question for the person, or showing what it asks.
- A new mark, word, or list for one CLI only.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0093-question-on-screen - 2026-12-22
