---
status: approved
shape: small
capability: directive-delivery
supersedes: 0012/FR-002, 0012/SC-008
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-23
---

# 0094: An answer key is not a half-typed line

## Intent

A person often answers a question of a CLI with one key and no Enter, such as `1`, `y`, or Escape. The office counts that key as unsent text until someone presses Enter, Ctrl+C, or Ctrl+U, so directives are withdrawn after 10 minutes and the agent does not go to sleep. This change lets such a key stop counting once its question is over.

## Terms

As in 0012 (A5): unsent person text. As in 0024: exact, estimated, and late session, permission ask, report.

| Term | Meaning |
|---|---|
| Question, exact session | Open from a permission ask until the next report that the office applies to the session, then over. A new ask is also a report and opens a new question. The first key still ends the shown ask (0024/FR-013), but not the question. The screen never ends it, also when the session turns late. |
| Question, any other session | Open while a question line (0093 Terms) shows on the screen; over when none has shown for 1 second. |
| Question keys | The person's keys that reach the terminal while a question is open; on the screen, while its question line shows. All keys of one question are one run. |
| Answer key | A run of exactly one key: one printable character, or Escape. Any other run is no answer key, also one with an arrow or Tab, because those can bring back or complete a whole line. |

## Requirements

### ADDED

- **FR-001**: WHEN the question of an answer key is over, THE SYSTEM SHALL stop counting that answer key as unsent person text, and SHALL still count text typed before the question and keys that are not question keys.
- **FR-002**: WHILE a question is open, and afterwards IF its run is not an answer key, THE SYSTEM SHALL count the whole run as keys outside a question; Enter or a line-clearing key empties the line.

### MODIFIED

- **0012/FR-002**: THE SYSTEM SHALL type a directive only WHILE the target waits for input, no person input reached the target's terminal in the last 30 seconds, no unsent person text waits at its input line (an answer key stops counting as 0094/FR-001 says), no pending office text (a startup prompt or an unsubmitted directive) waits in the target's current session, the bottom lines of the target's screen show no open question (a yes-or-no choice, a choice list with a selection mark, a question line (0093 Terms), or a request for permission or approval), and, WHILE the target's session is exact (0024), no permission ask is open and no compaction runs (0024/FR-016); otherwise THE SYSTEM SHALL keep the directive in the queue. For a task directive that 0052/FR-002 delivers into a new task session, the startup prompt that the office typed at the start of that session is not pending office text, because 0052/FR-002 submits it with the task. (modified by 0024, 0052, 0093, 0094)
- **0012/SC-008**: Of 10 directives sent while a person's half-typed line waits unsent, 0 are typed until the person sends or clears the line, except a single character typed at a question, which 0094/A2 accepts. (modified by 0094)

### PRESERVED

- **PB-1:** A line that was typed before a question, or after it, holds directives until the person sends or clears it (0012/FR-002).
- **PB-2:** Every key, an answer key included, starts the 30-second pause (0012/SC-003).
- **PB-3:** The wait reasons keep their words and order (0058/FR-002); when unsent text no longer waits, the next one shows.

## Success criteria

With stand-in CLIs, in an exact and an estimated session:

- **SC-001:** For each of `1`, `y`, and Escape (with a report in the exact session), 10 of 10 directives are typed without a further key, within 2 seconds after the question is over and every other condition of 0012/FR-002 holds.
- **SC-002:** 0 of 10 directives are typed before the person sends or clears the line, for each of: two characters at the question; Up alone at the question; Escape then Up, with a report after them in the exact session; a half-typed line before the question, then `1`; `1`, then one character after the question is over; and, only in the exact session, Escape with no report.
- **SC-003:** With idle sleep on, 10 of 10 agents that only an answer key kept awake go to sleep in the time of 0018/SC-002.

## Edge cases

- A second question on the screen within 1 second of the first is the same question: one character for each makes two, which still count.
- Keys typed after Enter while the question is open count as today.
- A question that the office does not recognise is handled as today.

## Assumptions

- **A1:** For an answer key only, this change replaces the part of 0012 A5 that holds a typed character or a lone Escape until Enter or a line-clearing key.
- **A2 (accepted worst error):** A question can take free text, or a quoted dialog can look like one. If the person typed exactly one printable character there and the question then ends, that character can stand before a directive and be sent with it. At most one character per question; two or more keys at one question are never let go. When the person sends such a one-character line, the office reads it as an empty line.
- **A3:** Idle sleep reads the same unsent person text (0018/FR-002 e), so an answer key stops keeping the agent awake too.

## Out of scope

- Reading the input line from the screen, and new question shapes.
- Sending or clearing text for the person, and a new hint or setting.
