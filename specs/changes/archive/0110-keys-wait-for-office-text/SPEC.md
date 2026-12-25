---
status: shipped
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-24
shape: small
capability: directive-delivery
---

# 0110: Keys of the person wait while the office sends a text

## Intent

The office pastes a text at the input line of an agent and presses Enter when the text shows there. A person who types in that moment sends the text of the office and their own as one message. This change lets the keys of the person wait until the office is done, so that each text goes on its own.

## Terms

| Term | Meaning |
|---|---|
| Office text | Each text that the office types with an Enter: a directive, a task with the startup prompt in front of it, a briefing, a report, or an answer. |
| Sending | It starts with the last check that the input line is free, which the office makes right before it takes an office text for typing. It ends when the Enter of the text is out, when the office gives up on the Enter (0012/FR-003), or when the office does not type the text after all, because the line is in use, the text was withdrawn or changed, or the typing failed. It takes at most about 2 seconds, usually a small part of a second. The Enter follows 0.1 seconds after the text shows, and only when the text still stands at the line then, because a CLI can take an Enter right after a paste for a line break. |
| Input of the person | Everything that a window sends into the terminal: keys, pastes, clicks, the wheel, and a change of the focus. Only the answers that the terminal itself gives to a question of the CLI are not. |

## Requirements

### ADDED

- **FR-001:** WHILE the office is sending into a terminal, THE SYSTEM SHALL accept each input of the person for that terminal at once, so that the window waits for nothing, and SHALL keep it. However the sending ends, THE SYSTEM SHALL then give the kept input to the CLI in the order in which it came, before any later input and before the next office text, and SHALL lose, change, and repeat none of it. This holds for the input of every window. IF the line is in use at the last check, THEN the text waits in the queue, in the place that it has or would get today. IF the office gave up on the Enter, THEN the text stays at the line as 0012/FR-003 says. IF the session ends before the kept input is out, THEN THE SYSTEM SHALL drop that input with the session and never give it to a later session.
- **FR-002:** WHEN the person presses Ctrl+C during the sending and no earlier key or paste waits, THE SYSTEM SHALL press no Enter, end the sending, and record that the person interrupted it. Before the first character of the text is out, it SHALL type nothing of the text, record the text as withdrawn, and give the Ctrl+C to the CLI at once. After that, it SHALL give the Ctrl+C to the CLI right after the last character of the text, never inside it, and record the text as unsubmitted. IF only clicks, the wheel, or changes of the focus wait, THEN they go out first and the Ctrl+C follows at once. IF an earlier key or paste waits, THEN Ctrl+C waits behind it, so that the order stays.
- **FR-003:** THE SYSTEM SHALL give the kept input to the CLI as separate inputs, each as it came, with a short pause after the Enter of the office and between two of them, so that the CLI reads an Enter as an Enter and not as a part of a paste. The pause SHALL be so short that the kept input runs out while the person holds a key or turns the wheel.

### MODIFIED

- **0012/PB-5:** Person input reaches the terminal unchanged, and at once except WHILE the office sends a text into it (0110/FR-001), which takes at most about 2 seconds (0110, Terms); outside that time the queue never holds it back.
- **0018/PB-5**, **0025/PB-3**, and **0091/PB-3** repeat this promise and get the same exception. The rest of each entry stays.

### PRESERVED

- **PB-1:** Outside the sending, each input of the person reaches the CLI as before, with no wait and in no measurably longer time (SC-007).
- **PB-2:** The conditions of 0012/FR-002 for typing and the Enter rule of 0012/FR-003 stay.
- **PB-3:** The answers of the terminal to a question of the CLI never wait. When one input holds an answer and a key, the answer goes and the key waits.
- **PB-4:** The name command keeps its own rule: after an input of the person the office presses no key (0102/FR-003).
- **PB-5:** An input that waited counts as typing of the person when it reaches the CLI, so the pause of 30 seconds and the unsent text at the line follow from it (0012/FR-002). The office first notes how its own text ended, sent, left at the line, or interrupted, and only then counts the kept input, so an Enter of the person that sends a left text also ends the wait of the queue.

## Success criteria

- **SC-001:** With a CLI that shows the text after 1 second, a line with Enter that the person types at 30 different moments of the sending arrives as its own message after the text of the office (30 of 30), and the office text has no character of it.
- **SC-002:** In 90 starts of an agent that gets its briefing typed, with a line of the person 0 to 290 ms after the agent first waits, the briefing and the line are two messages (90 of 90).
- **SC-003:** 200 single keys from two windows during the sending arrive complete, and the keys of each window in their order (200 of 200).
- **SC-004:** The kept input arrives complete and in order after each other end of the sending: the text never shows, with no Enter of the office; the text is withdrawn between the last check and the typing; the typing fails (1 of 1 each). When the session ends during the sending and a new one starts, the new one gets none of it (1 of 1).
- **SC-005:** Ctrl+C before the text is out: nothing of the text reaches the CLI (1 of 1). Ctrl+C during a text of 8 KB or while the office waits for the text to show: it reaches the CLI within 100 ms after the last character of the text, and no Enter follows (1 of 1 each). The record says why in each case. After a click into the terminal it still stops the sending (1 of 1). After an earlier key it arrives behind that key (1 of 1).
- **SC-006:** A key that the person presses at 200 moments around the last check never stands in front of the office text in one message (200 of 200): either it came first and the text waits in the queue, or it arrives after the text was sent. Each of the two happens at least 20 times.
- **SC-007:** Outside the sending, the median time of 2,000 single keys from the request to the terminal is at most 0.1 ms longer than without this change, measured in one run with blocks of both builds in turns.
- **SC-008:** During a sending into one agent, a key into another agent from the same window arrives within 100 ms (20 of 20).
- **SC-009:** With each supported CLI that runs in the closed test box, a line with Enter that waited is a message of its own after the office text (3 of 3 for each CLI). The report names each CLI that was not tried. The kept input runs out within 1 second after the sending while a key repeats 30 times a second and the wheel turns (1 of 1).

## Edge cases

- A task that first opens its own session: the sending starts only when the session is open and the task text is about to be typed. No key waits for the start of a session.
- The desktop app closes during the sending: the background server has the keys and still gives them to the CLI.
- A briefing that the person interrupts with Ctrl+C after its text is out is not typed again until it changes, and the agent's section says so, as for a briefing that does not show today. A briefing of which nothing was typed is queued again.
- The background server stops during the sending: the sessions end with it, and so do the keys.
- The office gave up on the Enter and the person had already pressed Enter: that Enter also sends the text of the office that is still at the line, as it does today. The person sees both in the terminal.

## Assumptions

- **A1:** After Ctrl+C the CLI clears its input line. A CLI that does not keeps the text there, and the person sees it.

## Out of scope

- The startup prompt of an agent alone: the office types it without an Enter and leaves the sending to the person (0012 A11), so there is no sending.
- The name command: it has its own check (PB-4).

## Clarifications

- 2026-12-25: Which living requirements promise that input goes to the CLI at once? 0012/PB-5, 0018/PB-5, 0025/PB-3, and 0091/PB-3. They get the exception of FR-001, with its limit of time. 0001/FR-017 says which keys go to the CLI and not when, and 0007/PB-1 speaks of the hold switch, so both stay. This amendment changes no behavior.
- 2026-12-25: `gemini` did not send a text of the office, also before this change (6 of 6): it takes an Enter within 40 ms after a paste for a line break. The pause before the Enter under Terms repairs it.
