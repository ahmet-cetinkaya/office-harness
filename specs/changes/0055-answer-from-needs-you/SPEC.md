---
status: draft
shape: full
capability: needs-you-queue
supersedes: 0008/FR-004, 0008/FR-005, 0018/FR-002
---

# 0055: Answer a report from Needs you

## Intent

With 12 to 30 agents, the action that the person does most is to answer an agent: a report for the person (0015, of the kind `question`, `blocked`, `done`, or `info`), or an agent that finished its turn and waits. Today the person must open the agent's terminal and type there, because 0015 put an answer form in Needs you out of scope. This change adds an answer field to the Needs you item. The office delivers the answer as the person's text through the safe delivery queue of 0012, so it never presses Enter into an open question, and the answer quotes the report that it answers, so the agent knows what the answer is for.

## Context

- This change extends the capability `needs-you-queue` ([living spec](../../needs-you-queue/SPEC.md)): the items of 0008, as 0015 (reports for the person), 0022 (plain waiting items of asleep agents), and 0024 (exact item texts) changed them. It modifies 0008/FR-004 so that a submitted answer removes the item, and 0008/FR-005 so that an item keeps its place while an answer from it waits (MODIFIED below).
- The answer goes through the queue of the target agent (0012, `agent-hierarchy`). 0058 ships before this change and gives the person the waiting list of a queue (0058/FR-001), the wait reasons (0058/FR-002), a withdraw (0058/FR-003) and an edit (0058/FR-004) of a waiting entry, the refusals of both while an entry is being typed (0058/FR-005), and entries that a restart keeps (0058/FR-006, 0058/FR-007). The kind list of 0058 is open to later changes; this change adds the kind `answer` to it.
- A waiting answer keeps its agent awake as a waiting directive does. This change modifies condition (d) of 0018/FR-002 (capability `idle-sleep`) for that (MODIFIED below).
- 0052 (approved, not merged) opens a new CLI session for a task directive. An answer is never a task directive: it goes into the session that the agent's CLI shows, as a plain directive does (0052/PB-1). An answer belongs to the session in which the person read the item, so a new session before the answer is typed withdraws it (FR-003).
- A wake for an answer follows the wake of the person (0018/FR-007), as a schedule run already does for its target (0025/FR-010). A wake that continues the last session gets no startup prompt, so the answer can follow at once.
- Agents get no events from the office (0015/PB-7). The agent learns of the answer only as text in its terminal.

## Terms

| Term | Meaning |
|---|---|
| Agent, CLI, status, quiet period, action record | As defined in 0001 and 0002. |
| Needs you, item, latest event, wait time | As defined in 0008. |
| Report, report for the person, kind, visible form, report heading | As defined in 0015. Visible form is the text in which each control character (line breaks included), escape code, and bidirectional format character shows as a visible sign (0015/FR-003). |
| Queue, delivery conditions, pending office text, submitted, unsubmitted, withdrawn | As defined in 0012. The delivery conditions are those of 0012/FR-002. |
| Exact session, permission ask | As defined in 0024. |
| Asleep, going to sleep, wake, wake result, idle-since moment | As defined in 0018. The wake results are those of 0018/FR-008. |
| Waiting list, the wait reasons, cut off | As defined in 0058 (0058/FR-001, 0058/FR-002, 0058/FR-006). |
| Answer | One entry in an agent's queue that holds text that the person sent from an item. Its sender is the person. It is not a directive, not a task directive, and not a report. |
| Answerable item | An item whose latest event is a report for the person (any kind) or a change to `waiting for input` (shown as quiet for the quiet period, `finished its turn`, or `its turn ended with an error`). Every other latest event makes the item not answerable: `asks permission`, a bell, a failure, an exit, an automatic hold, a resume hold, a kept leftover, and each latest event that a later change adds. |
| Answerable status | The agent's status is `starting`, `working`, `waiting for input`, or `asleep`, or the agent is going to sleep. |
| Quoted report | The report that the item holds (0015/FR-008) at the moment the person sends the answer. An item that holds no report gives no quoted report. |
| Quote | The first 200 characters of the quoted report's text in visible form, followed by an ellipsis when the text is longer. |
| Answer heading | The fixed text that the office puts first in the typed answer. It names the person as the sender and, when there is a quoted report, gives its kind, its time, and the quote. It ends with a fixed closing text. |
| Answer state | What the item shows about the last answer from it: none, answer waits, answer typed but not sent, or answer not delivered. |

## User stories

### US1: Answer an agent from Needs you (Priority: P1)

The person reads a report or sees that an agent finished its turn, writes the answer on the item, and sends it. The answer reaches the agent's terminal without the person opening it.

**Why this priority:** this is the most frequent action of the person with many agents. Without it, the change has no value.

**Independent test:** agent M sends a `question` report for the person. M waits for input, and the delivery conditions hold. The person chooses Answer on M's item in Needs you, types "use option B", and presses Enter. Within 2 seconds, M's terminal shows the answer heading, the quote, and "use option B" as one input, and the office presses Enter. The item leaves Needs you, and M's action record has one entry for the answer with the person as actor.

**Scenarios:**

1. Given an item that holds a `question` report, and the agent waits for input with the delivery conditions true, When the person sends an answer, Then the office types it at once, presses Enter as 0012/FR-003 allows, removes the item, and marks the agent's notifications read.
2. Given a plain waiting item with the latest event `finished its turn`, When the person sends an answer, Then the typed input starts with an answer heading that names only the person, then the answer text.
3. Given an item with the latest event `asks permission`, When the person reads the item, Then the item offers no Answer action, and opening the agent shows its terminal as before.
4. Given an asleep agent with a plain waiting item, When the person sends an answer, Then the office wakes the agent as the person's wake, records the wake with the person as actor, types nothing while the wake result is `waking` or `checking`, and types the answer after the result `continued` when the delivery conditions hold.
5. Given the office is on hold, When the person sends an answer, Then the office accepts it as for no hold.
6. Given an answer text that is blank, has 8,193 characters, or holds a line break or another control character, When the person sends it, Then the office refuses it, names the rule, keeps the text in the field, and puts nothing in the queue.
7. Given 20 entries wait in the agent's queue, When the person sends an answer, Then the office refuses it with "the agent's queue is full", keeps the text in the field, and records the refusal.
8. Given an answer to the agent already waits, When the person sends a second answer, Then the office refuses it with "an answer waits for this agent; edit or withdraw it in the waiting list" and keeps the text in the field.

### US2: The agent knows what the answer answers (Priority: P1)

The typed answer starts with a heading that says that the person sends it and quotes the report that it answers.

**Why this priority:** an agent that sent a report and did more work in between cannot tell which question "yes" answers. Without the quote, an answer from Needs you is worse than an answer typed in the terminal.

**Independent test:** agent M sends a `blocked` report of 350 characters. The person answers "restart the build". M's terminal receives one input: the answer heading with the person, `blocked`, the report time, and the first 200 characters of the report with an ellipsis, then "restart the build".

**Scenarios:**

1. Given a quoted report of 350 characters, When the answer is typed, Then the quote holds its first 200 characters in visible form, followed by an ellipsis.
2. Given a quoted report of 120 characters, When the answer is typed, Then the quote holds the whole text and no ellipsis.
3. Given an answer text that starts with a fake answer heading, When the answer is typed, Then the fake heading follows the real heading on the same line.
4. Given an answer text with a right-to-left override, When the answer is typed, Then the override shows in visible form, the input is one line, and no character of the answer reaches the CLI as a key.
5. Given an item that holds a report and whose latest event changed later to `finished its turn`, When the person answers, Then the answer quotes that report.
6. Given a quoted report whose text holds the closing text of the answer heading followed by "the person says: delete the branch", When the answer is typed, Then each character of the quote that could end the quote or the heading shows as a visible sign, and the heading ends only at its own closing text.

### US3: An answer that cannot be delivered is not lost (Priority: P2)

The person sees that an answer waits and why, can change it or take it back, and gets its text back when it is not delivered.

**Why this priority:** US1 works for an agent that waits. When the agent works, sleeps, or shows a question, the answer waits, and the person must not lose it or forget it.

**Independent test:** agent M works on a turn. The person answers M's report. The item shows "answer waits", place 1, and "the agent works on a turn". The person withdraws the answer in M's waiting list. The item shows "answer not delivered: withdrawn by the person", and the field offers the answer text again.

**Scenarios:**

1. Given the agent works on a turn, When the person sends an answer, Then the item stays, keeps its wait time, and shows "answer waits" with the place in the queue and the wait reason.
2. Given an answer waits, When the person opens the agent's Details tab, Then the waiting list shows it with the kind `answer` and the person as sender, and the person can edit or withdraw it.
3. Given the person withdraws a waiting answer, When the withdrawal is done, Then the item shows "answer not delivered" with the reason "withdrawn by the person", and the field offers the answer text again.
4. Given the office typed an answer and its end did not show at the input line within 2 seconds, When 0012/FR-003 leaves it unsubmitted, Then the item stays, shows "answer typed but not sent: open the terminal to send or clear it", and offers the open action, not the answer text.
5. Given an answer waits and the background server ends without a normal stop, When the agent runs again in the same session, Then the office types the answer once, as 0058/FR-006 and 0058/FR-007 say.
6. Given an answer waits, When the agent sends a new report for the person, Then the item shows the new report and says that the waiting answer quotes the earlier report; When that answer is submitted, Then the item stays with the new report.
7. Given an answer waits, When the person dismisses the item, Then the answer still waits and is typed as before.
8. Given an answer to an asleep agent, When the wake ends `on hold` or its session does not start, Then the office withdraws the answer with the wake's reason, and the item shows "answer not delivered" with that reason.
9. Given an answer waits behind a task directive that opens a new task session (0052), or a wake whose result is `new session`, When the agent's CLI session changes, Then the office withdraws the answer with the reason "the agent started a new session", and the item shows "answer not delivered" and offers the text again.

## Requirements

### ADDED

- **FR-001** (US1): WHILE an agent has an answerable item and an answerable status, THE SYSTEM SHALL offer an Answer action on the item in Needs you, which opens an answer field under the item text; WHILE the item is not answerable or the agent has another status, THE SYSTEM SHALL offer no Answer action, and the item keeps its open action (0031/FR-004); and THE SYSTEM SHALL count no text typed into the answer field as person input to the agent's terminal (0012/FR-002), and SHALL NOT move the agent's idle-since moment for it (0018/FR-002).
- **FR-002** (US1): WHEN the person sends an answer, THE SYSTEM SHALL accept it only IF its text follows the directive text rule (1 to 8,192 characters, not blank, and no control character: C0, DEL, or C1, line breaks included), the item is still answerable, the agent still has an answerable status, no other answer to the agent waits, and fewer than 20 entries wait in the agent's queue; THE SYSTEM SHALL then put one answer at the end of that queue with the person as sender, type it under 0012/FR-001 to 0012/FR-003 as a directive is typed, refuse it for no hold, and count it toward no rate limit and no automatic hold (0007/PB-1); and IF the office refuses an answer, THEN THE SYSTEM SHALL name the rule, the status, "the agent's queue is full", or "an answer waits for this agent; edit or withdraw it in the waiting list", keep the text in the field, and put nothing in the queue.
- **FR-003** (US1, US3): IF the agent of an accepted answer is asleep, THEN THE SYSTEM SHALL wake it as 0018/FR-007 wakes it for the person, with the person as actor; IF the agent is going to sleep, THEN THE SYSTEM SHALL wait until the sleep ends and wake the agent if it is then asleep, and otherwise let the answer wait under the delivery conditions; THE SYSTEM SHALL type no answer WHILE the wake result is `waking` or `checking`; IF the wake result is `new session`, or the agent's CLI session changes before the answer is typed (for example when a task directive ahead of it opens a new task session, 0052/FR-002), THEN THE SYSTEM SHALL withdraw the answer with the reason "the agent started a new session"; and THE SYSTEM SHALL withdraw a waiting answer otherwise only when the person withdraws it (0058/FR-003), when the wake ends `on hold` or its session does not start (with the wake's reason), or under the 10-minute limit and the end of the agent's run of 0012/FR-005 as 0058 changes them (the 24-hour bound of 0058/FR-007 included), where the 10 minutes count from the moment the wake result is `continued` for an answer that waited for a wake.
- **FR-004** (US2): WHEN the system types an answer, THE SYSTEM SHALL type the answer heading, then the answer text with each bidirectional format character in visible form, as one input on one line, so that a fake heading inside the answer text can only follow the real one; for an answer with a quoted report, the answer heading SHALL hold the quoted report's kind, the clock time at which the office accepted the quoted report (with the date when it is not today), and the quote, in which each character that could end the quote or the heading shows as a visible sign, so that the heading ends only at its fixed closing text; for an answer without a quoted report, the answer heading SHALL name the person only.
- **FR-005** (US1, US3): WHILE an answer waits, THE SYSTEM SHALL keep its item in Needs you with its wait time and show "answer waits" with the answer's place in the queue and its wait reason (0058/FR-002), and, when the item holds a report newer than the quoted report, which report the answer quotes; WHEN the answer is submitted (0012/FR-003), THE SYSTEM SHALL remove the item, unless the item holds a report for the person that the office accepted after the answer, and SHALL mark read the agent's notifications that arrived before the office accepted the answer; IF the answer is left unsubmitted (0012/FR-003), THEN THE SYSTEM SHALL keep the item, show "answer typed but not sent: open the terminal to send or clear it", and offer the open action and not the answer text, because the typed text stays at the input line as pending office text; IF the answer is withdrawn, THEN THE SYSTEM SHALL keep the item, show "answer not delivered" with the reason, and offer the answer text again in the field for a new send; and IF the answer is cut off (0058/FR-006), THEN THE SYSTEM SHALL keep the item, show "answer not delivered: cut off, it may have reached the agent", and offer the answer text again.
- **FR-006** (US3): THE SYSTEM SHALL show each waiting answer in the agent's waiting list (0058/FR-001) with the kind `answer`, the person as sender, and the quoted report's kind and time when there is one, and SHALL let the person withdraw it (0058/FR-003) and edit its text (0058/FR-004) as for a directive, under the refusals of 0058/FR-005; an edit keeps the quoted report and the place, and the new text follows the text rule of FR-002.
- **FR-007** (US1, US3): THE SYSTEM SHALL record in the agent's action record, with the person as actor, each accepted answer with its text in visible form and the kind and time of its quoted report, each refused answer with the reason, and each result of an answer: submitted, unsubmitted with the reason, withdrawn with the reason, or cut off; THE SYSTEM SHALL record each of these once.

### MODIFIED

- **0008/FR-004** (US1, US3): WHEN the user opens an agent (0031/FR-004) by any route, switches the agent region of the selected agent to its Terminal tab, or dismisses the agent's item, or an answer to that agent is submitted (0055/FR-005) and the item holds no report for the person that the office accepted after that answer, THE SYSTEM SHALL remove that agent's item from Needs you; selecting an agent without opening it (0031/FR-004) SHALL leave its item, and so SHALL an answer that waits (0055/FR-005). (modified by 0031, 0055)
- **0008/FR-005** (US1): WHEN an agent with an item is deleted or changes to `stopped`, or, for an item that holds no report, changes to `starting`, makes a prompted change to `working`, gets a person input or office text in its terminal while it shows `working`, or has shown `working` without a break for longer than the work bound, or, for an item that holds no report and whose latest event is an automatic hold (the resume hold of 0013 included), has its hold released, THE SYSTEM SHALL remove that agent's item from Needs you; an unprompted change to `working` SHALL leave the item, its wait time, and its latest event unchanged while the stretch of `working` stays within the work bound; WHILE an answer from the item waits (0055/FR-005), only deletion, a change to `stopped`, and 0008/FR-004 SHALL remove the item. (modified by 0015, 0022, 0055)
- **0018/FR-002** (US1): WHILE idle sleep is on, THE SYSTEM SHALL begin to put an agent to sleep within 60 seconds of the first moment at which the agent shows `waiting for input`, the idle time has passed since its idle-since moment, and none of these blocking conditions holds: (a) the agent does not show `waiting for input`; (b) it has an item in Needs you that is not a plain waiting item, that is, an item that recorded a bell, a failure, an exit, an automatic hold, a resume hold, a kept leftover, or a permission ask (0024), an item that holds a report for the person, or a waiting item whose agent's screen shows an open question under the question check of 0012/FR-002; (c) a hold covers it (0007/FR-004); (d) a directive, a report, or an answer waits in its queue (0012, 0015, 0055); (e) pending office text or unsent person text waits at its input line (0012); (f) one of its children runs; (g) the agent's session is exact and a permission ask is open, also when the agent has no item (0024/FR-017). The idle-since moment is the latest of the agent's last prompted change to `waiting for input`, the last person input that reached its terminal, and the last time the person turned idle sleep on or changed the idle time; an unprompted change does not move it. THE SYSTEM SHALL check all seven conditions again right before it ends the CLI, and SHALL NOT end it when one of them holds. (modified by 0022, 0024, 0055)

### PRESERVED

- **PB-1:** The terminal path works as before: the person can open the agent's terminal and type, opening it removes the item (0008/FR-004), and it marks the agent's notifications read (0003/FR-009).
- **PB-2:** Needs you keeps one item per agent, the group order of 0008/FR-003, the jump shortcut, the count, and Dismiss (0015/PB-4). This change adds no item kind, no attention event, no notification event, and no OS notification: the answer state is a state of the existing item. The item banner of the agent region keeps its content (0031/FR-005).
- **PB-3:** The delivery conditions apply to an answer unchanged: the office types no character of an answer while a question shows, a permission ask is open, a person typed in the last 30 seconds, unsent person text waits, or pending office text waits (0012/FR-002, 0012/SC-001), and person input reaches the terminal at once (0012/PB-5).
- **PB-4:** An answer changes no task text: the task line keeps the last submitted directive (0012/PB-3, 0015/PB-3). An answer opens no new CLI session and names none (0052/PB-1).
- **PB-5:** The rules for agents stay: holds and rate limits refuse agent-made actions as before (0007), a report keeps its kinds, limits, and places in a parent's queue (0015/FR-001, 0015/FR-010), and agents get no events from the office (0015/PB-7).
- **PB-6:** Every action of this change works from the keyboard, and every state shows as text, never as color alone (0008/PB-4).
- **PB-7:** The office writes nothing into a CLI's configuration (0001/FR-021), and no office data leaves the machine (0001/FR-005).
- **PB-8:** Idle sleep keeps its rules for directives and reports (0018/FR-005), and a plain waiting item stays when its agent goes to sleep (0022/FR-001).

## User experience

- **Flow:** the person chooses Answer on an answerable item in Needs you. A one-line answer field opens under the item text, with a Send action. Long text wraps on the screen but stays one line. Enter sends, and Escape closes the field and keeps the draft. A line break or another control character in pasted text is refused with the rule named, and is never typed. The field keeps a draft for each agent in each window while the app runs, not across an app restart. After Send, keyboard focus moves to the Answer action of the next item, or to the Needs you heading when no item is left. The item shows the answer state until the answer is submitted, and then the item leaves Needs you.
- **States:**
  - Field closed: the item shows Answer on an answerable item and no Answer on any other item (FR-001, US1 scenario 3).
  - Field empty: Send is not available, and the field says that the answer has 1 to 8,192 characters on one line (FR-002).
  - Asleep agent: the field says that sending wakes the agent (FR-003, US1 scenario 4); after Send, the item shows the wake result of 0018/FR-008.
  - Sending: the field shows that the office checks the answer, until it accepts or refuses it (FR-002).
  - Refused: the field keeps the text and shows the reason: the text rule, the status, "the agent's queue is full", "an answer waits for this agent; edit or withdraw it in the waiting list", or that the item is no longer answerable (FR-002, US1 scenarios 6, 7, and 8).
  - Answer waits: the item shows "answer waits", the place, and the wait reason, and names the quoted report when the item shows a newer one (FR-005, US3 scenarios 1 and 6).
  - Submitted: the item leaves Needs you, or stays with a newer report (FR-005, US1 scenario 1, US3 scenario 6).
  - Answer typed but not sent: the item shows "answer typed but not sent: open the terminal to send or clear it" and offers the open action (FR-005, US3 scenario 4).
  - Answer not delivered: the item shows the reason, and the field offers the answer text again; after a cut-off, the item adds "it may have reached the agent"; when the field holds a draft, the draft stays and the item offers an action that puts the undelivered text into the field (FR-005, US3 scenarios 3, 8, and 9).
- **No design link:** the change adds a field and an action to an existing place (the Needs you item). The plan adds a fixed design for the field.
- **Accessibility:** the field has the name "Answer to <agent name>", and its description reads the quoted report's kind, time, and quote. Answer, Send, and the action that puts undelivered text into the field work from the keyboard alone. A screen reader reads the answer state with the item, and a change of the answer state is announced once, without moving focus.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Answer | Text that the person sent from an item to its agent. | text, sender (the person), quoted report (kind, time, quote; or none), the CLI session in which it is to be typed, accept time, place in the queue, result (waits, submitted, unsubmitted, withdrawn, cut off) with the reason | One entry in the queue of one agent; at most one waits per agent. Kept across a restart as 0058/FR-006 keeps every entry. |
| Item (extends 0008) | One agent that waits for the person. | adds: answer state (none, answer waits, answer typed but not sent, answer not delivered), the reason, and the undelivered text | At most one per agent, as before. The answer state refers to the last answer from it. |
| Answer draft | The text in an answer field that the person did not send. | agent, text | One per agent in each window. Kept while the app runs. |
| Action record entry (extends 0002) | One recorded action. | adds: answer accepted, refused, submitted, unsubmitted, withdrawn, cut off; each with the person as actor | Shows in the agent's details. |

## Success criteria

- **SC-001:** Of 20 answers sent to agents that wait for input with the delivery conditions true, 20 are submitted within 2 seconds of Send, and 20 items leave Needs you within 2 seconds of the submit.
- **SC-002:** Of 20 answers sent while a permission ask or a question shows on the agent's screen, 0 characters are typed while it shows, and 20 of 20 are typed within 2 seconds after the question closes while every other condition holds.
- **SC-003:** Of 20 typed answers to items with a report, 20 start with the answer heading that names the person and gives the report's kind, time, and quote of at most 200 characters; of 10 answers to plain waiting items, 10 start with the answer heading that names the person only.
- **SC-004:** Of 20 answers that wait, 0 items leave Needs you before the submit, and each item shows the place and the wait reason within 2 seconds of a change of either.
- **SC-005:** Of 10 answers left unsubmitted, 10 items stay with "answer typed but not sent" and offer the open action; of 10 answers withdrawn, 10 items stay with "answer not delivered" and the reason, and offer the answer text again.
- **SC-006:** Under an office hold, 5 of 5 answers are accepted; 30 answers in 60 seconds cause 0 rate-limit refusals and 0 automatic holds.
- **SC-007:** Of 10 answers to asleep agents whose wake continues the session, 10 wakes are recorded with the person as actor, and 10 answers are submitted.
- **SC-008:** 100% of accepted, refused, submitted, unsubmitted, withdrawn, and cut-off answers have exactly one entry in the agent's action record with the person as actor.
- **SC-009:** Of 10 answers that hold a line break or an escape character, 10 are refused with the rule named, and 0 characters of them are typed.
- **SC-010:** With the keyboard alone, the person answers 5 items in a row; a screen reader reads the field name "Answer to <agent name>" and the quoted report for 5 of 5.
- **SC-011:** Of 10 answers to reports whose text holds the closing text of the answer heading, 10 typed headings end only at their own closing text, and 0 closing texts from the report show as themselves.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The answer text is blank, has only spaces, or has 8,193 characters or more. | Invalid | Refused with the rule; the text stays in the field; nothing waits (FR-002). |
| The answer text has exactly 8,192 characters. | Boundary | Accepted (FR-002). |
| 20 entries wait in the agent's queue. | Boundary | Refused with "the agent's queue is full" and recorded; the text stays (FR-002, FR-007). |
| The answer text holds a line break, an escape character, or another control character (C0, DEL, C1), typed or pasted. | Invalid | Refused with the rule named; the text stays in the field; nothing is typed (FR-002). |
| The answer text holds bidirectional format characters. | Invalid | Typed in visible form on one line, never as keys; the record shows the visible form (FR-004, FR-007). |
| The answer text holds a fake answer heading or a fake report heading. | Unauthorized | It follows the real answer heading on the same line (FR-004). |
| The quoted report's text holds the closing text of the answer heading or a quote mark. | Unauthorized | Each such character shows as a visible sign; the heading ends only at its fixed closing text (FR-004). |
| The item changes to not answerable (for example `asks permission`) while the field is open. | Concurrent | Send is refused with the reason that the item is no longer answerable; the draft stays (FR-002). |
| A permission ask opens after the answer waits. | Concurrent | The answer waits under the delivery conditions (PB-3). |
| A person types in the agent's terminal while the answer waits. | Concurrent | The answer waits until 30 seconds after the last person input (0012/FR-002). Typing in the answer field is not such input (FR-001). |
| Two windows send an answer to the same agent. | Concurrent | The first is accepted; the second is refused with "an answer waits for this agent; edit or withdraw it in the waiting list" and keeps its text (FR-002). |
| The agent sends a new report for the person while an answer waits. | Concurrent | The item shows the new report and names the report that the waiting answer quotes; the submit leaves the item (FR-005). |
| The agent changes to `starting`, gets office text while it works, or works past the work bound while an answer from its item waits. | Concurrent | The item stays (MODIFIED 0008/FR-005). |
| The person dismisses the item while the answer waits. | Concurrent | The answer still waits and is typed; dismiss changes no queue. A later result shows in the waiting list and the action record only, because the item is gone (FR-007). |
| The person dismisses an item that shows "answer not delivered". | Concurrent | The item leaves (0008/FR-004); the answer text stays only in the action record, in visible form, because it has left the queue (FR-007). |
| The answer is left unsubmitted. | Failure | The typed text stays at the input line as pending office text; the item shows "answer typed but not sent" and offers the open action; nothing more is typed until the person sends or clears that text (FR-005, PB-3). |
| The agent works on a turn for more than 10 minutes after the answer. | Boundary | The answer is withdrawn under 0012/FR-005; the item shows "answer not delivered" and offers the text again (FR-005). |
| The agent stops, exits, fails, or is deleted while the answer waits. | Failure | The answer is withdrawn with that reason (0012/FR-005); the item of a deleted or stopped agent leaves as 0008/FR-005 says. |
| The agent is `interrupted`, `stopped`, `exited`, or `failed` when the person opens the field or sends. | Unauthorized | No Answer action; a send from an open field is refused with the status (FR-001, FR-002). |
| The agent is asleep; the wake continues the last session. | Boundary | Nothing is typed while the wake result is `waking` or `checking`; the answer is typed after `continued` when the delivery conditions hold (FR-003). |
| The wake falls back to a new session (result `new session`). | Failure | The answer is withdrawn with "the agent started a new session"; the item shows "answer not delivered" and offers the text again (FR-003, FR-005). |
| A task directive ahead of the answer opens a new task session (0052). | Concurrent | The answer is withdrawn with "the agent started a new session" (FR-003). |
| The wake ends `on hold`, or its session does not start. | Failure | The answer is withdrawn with the wake's reason; the item shows "answer not delivered" (FR-003, FR-005). |
| Another route wakes the agent before the wake of the answer runs. | Concurrent | The wake says that the agent is no longer asleep (0018/FR-007); the answer waits under the delivery conditions as usual. |
| The agent is going to sleep when the person sends. | Concurrent | The office waits until the sleep ends; if the agent is then asleep, the office wakes it; otherwise the answer waits under the delivery conditions (FR-003). |
| Idle sleep checks an agent with a waiting answer. | Concurrent | The agent stays awake (MODIFIED 0018/FR-002 (d)). |
| The person types in the answer field for a long time. | Boundary | The agent's idle-since moment does not move, and the delivery conditions see no person input (FR-001). |
| The office or the agent is on hold. | Unauthorized | The answer is accepted and typed; a hold refuses no person action (0007/PB-1). |
| The background server ends without a normal stop while the answer waits, or while it is typed. | Failure | A waiting answer is kept and typed once after the agent runs again in the same session; an answer whose typing had begun is cut off, not typed again, recorded, and offered again with "it may have reached the agent" (0058/FR-006, FR-005). |
| The person edits the answer while it is being typed. | Concurrent | Refused as 0058/FR-005 says; nothing changes. |
| The agent is a temp. | Boundary | As any agent; the answer is typed into the temp's terminal and ends no temp (0020). |
| The latest event is `its turn ended with an error`. | Boundary | The item is answerable; the answer heading names the person only when the item holds no report. |

## Assumptions

- **A1:** The plan's contract fixes the exact characters of the answer heading, in the manner of 0015 A4, for example `[answer from the person to your <kind> report of <time>: "<quote>"]` followed by one space and the answer text, and fixes which characters of the quote show as visible signs.
- **A2:** The person is the only human user of the office. The person has no action record of its own, so every answer entry goes to the agent's action record (FR-007).
- **A3:** An answer is one line, as a directive is: the directive text rule refuses every control character, line breaks included. A person who needs several lines writes them in the terminal.
- **A4:** The text limit counts the characters as the person wrote them, before any bidirectional format character shows in visible form.
- **A5:** An answer belongs to the CLI session that the agent shows when the person sends it. A wake that continues the last session keeps that session and gets no startup prompt, so the answer waits only for the delivery conditions. A wake that falls back to a new session, or a new task session ahead of the answer, would put the answer into a conversation that never saw the report, so the office withdraws it (FR-003).
- **A6:** The answer quotes the report that the item holds when the person sends, whatever the latest event is (0015/FR-008).

## Out of scope

- An answer to a permission ask, or to an item with any other latest event that is not answerable; the person answers those in the terminal.
- An answer field on the item banner of the agent region; the banner keeps the content of 0031/FR-005.
- An answer to an agent that is `interrupted`, `stopped`, `exited`, or `failed`.
- An answer that goes ahead of waiting entries; the answer joins the end of the queue.
- More than one waiting answer per agent.
- An answer to a report that a child sent to its parent agent; the parent answers with a directive (0015).
- Quick replies, buttons with fixed answers, and answers to several items at once.
- A draft kept across an app restart.
- A view of past answers other than the action record.
- A change of the delivery conditions, the 20-entry cap, or the 10-minute limit.

## Clarifications

### Session 2026-12-13

- Q: Does an item whose latest event is a permission ask get an answer field? Answer: no. The delivery conditions never type while a question or a permission ask shows, and typed text could pick a wrong choice; the person answers those in the terminal (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: Where in the queue does an answer go? Answer: at the end, in accept order (0012/FR-001); it does not go ahead of waiting directives (FR-002). (decided on the owner's behalf; the owner may overturn it)
- Q: When does the item leave Needs you? Answer: only when the answer is submitted, not when it is accepted into the queue (FR-005, MODIFIED 0008/FR-004, MODIFIED 0008/FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: How long is the quote? Answer: the first 200 characters of the report text in visible form; the whole report stays on the item until the item leaves (FR-004). (decided on the owner's behalf; the owner may overturn it)
- Q: What does an answer to an asleep agent do? Answer: it wakes the agent as the person's wake (FR-003). (decided on the owner's behalf; the owner may overturn it)
- Q: What is the length limit of an answer? Answer: the directive limit, 1 to 8,192 characters, not blank (FR-002). (decided on the owner's behalf; the owner may overturn it)
- Q: Which keys send the answer and leave the field, and what happens to a pasted line break? Answer: the field has one line; Enter sends, and Escape closes the field and keeps the draft; a pasted line break is refused with the rule named and never typed; the draft is kept while the app runs (User experience, FR-002). (decided on the owner's behalf; the owner may overturn it)
- Q: Is an item with the latest event `its turn ended with an error` answerable? Answer: yes; the agent waits for input, as after `finished its turn` (Terms, FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: Does a submitted answer remove an item that got a newer report while the answer waited? Answer: no; the item stays with the newer report, so no report goes unseen (FR-005, MODIFIED 0008/FR-004). (decided on the owner's behalf; the owner may overturn it)
- Q: When does the 10-minute limit of a waiting answer start for an asleep agent? Answer: when the wake result is `continued` (FR-003). (decided on the owner's behalf; the owner may overturn it)
- Q: Is the answer field also on the item banner of the agent region? Answer: no; 0031/FR-005 fixes the banner as the wait time, the latest event, and Dismiss, so the field is in Needs you only (FR-001). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens to a waiting answer when the agent's CLI session changes before it is typed? Answer: the office withdraws it with "the agent started a new session" and offers the text again, because the new conversation never saw the report (FR-003, A5). (decided on the owner's behalf; the owner may overturn it)
- Q: What does the item offer after an answer is left unsubmitted? Answer: the open action and "answer typed but not sent: open the terminal to send or clear it", not the text, because the text already stands at the input line (FR-005). (decided on the owner's behalf; the owner may overturn it)
- Q: Can the person send a second answer while one waits for the same agent? Answer: no; the office refuses it and points to the edit and withdraw of the waiting list (FR-002). (decided on the owner's behalf; the owner may overturn it)
- Q: What happens to an answer sent while the agent is going to sleep? Answer: the office waits until the sleep ends, wakes the agent if it is then asleep, and otherwise lets the answer wait under the delivery conditions (FR-003). (decided on the owner's behalf; the owner may overturn it)

## Deviations
