# Needs-you queue

## Intent

The Needs-you queue gathers the agents that wait for the person, so that nothing that needs an answer stays hidden. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0008-needs-you-queue](../../changes/archive/0008-needs-you-queue/SPEC.md)
- [0055-answer-from-needs-you](../../changes/archive/0055-answer-from-needs-you/SPEC.md)
- [0111-linux-hands-on-faults](../../changes/archive/0111-linux-hands-on-faults/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: 0008/FR-010 (removed by 0031). Its entry stays under the original id and states the removal.
- Since 0031, the terms "the panel", "the agent list", "the office scene", and "the agent whose terminal is open in the focused window" have new meanings, which the Terms of Change 0031 in [Agent panel](../agent-panel/SPEC.md) give. An older entry that keeps its text is to be read with them.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0008/FR-001 | 0022 | Change 0008, Requirements |
| 0008/FR-002 | 0015, 0024, 0093 | Change 0008, Requirements |
| 0008/FR-003 | 0015 | Change 0008, Requirements |
| 0008/FR-004 | 0031, 0055, 0074, 0111 | Change 0008, Requirements |
| 0008/FR-005 | 0015, 0022, 0055, 0074 | Change 0008, Requirements |
| 0008/FR-010 | removed by 0031 | Change 0008, Requirements |
| 0008/SC-005 | 0050 | Change 0008, Success criteria |
| 0055/A7 | 0093 | Change 0055, Assumptions |

Changes of other capabilities that this file names:

- 0093: [A question on the screen](../screen-question/SPEC.md)
- 0003: [Agent panel](../agent-panel/SPEC.md)
- 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0013: [Resume all interrupted agents](../bulk-resume/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0022: [Idle sleep](../idle-sleep/SPEC.md)
- 0005: [Office scene](../office-scene/SPEC.md)
- 0031: [Agent panel](../agent-panel/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0074: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0012, 0058, 0063: [Directive delivery](../directive-delivery/SPEC.md)
- 0018: [Idle sleep](../idle-sleep/SPEC.md)
- 0052: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)

## Change 0008: Needs-you queue

### Intent

With 12 to 30 agents, the owner must find the agents that wait for him. Today 0003 gives him one notification per event, but a notification list is ordered by arrival, keeps items after the agent moved on, and has no key that takes him to the next agent that waits. This change adds one standing list in the panel, "Needs you", with one item per agent that waits for him, grouped by what happened and ordered by how long it has waited, and one key that opens the terminal of the agent at the top. Each item says what the office saw, not what the agent meant. This change amends the approved change 0003.

### Terms

| Term | Meaning |
|---|---|
| Agent, project, status, quiet period, desktop app | As defined in 0001. |
| Panel, agent list, notification | As defined in 0003. |
| Attention event | One of the events of 0003/FR-006 as modified by 0007: an agent changes from `working` to `waiting for input`, exits, fails, rings the terminal bell, or is put on hold automatically (0007/FR-008). |
| Needs you | The list in the panel that this change adds. It holds at most one item per agent that waits for the person, and, by 0074, one confirmation item for each open request of an agent for a delete, an archive, a restore, a permanent delete, a grant of a secret, or a change of its own command or working folder. |
| Item | The entry of one agent in Needs you. |
| Wait time | The time since the oldest attention event of the item that the user has not handled. |
| Jump shortcut | The app shortcut that opens the terminal of the agent at the top of Needs you. |

### Requirements

- **0008/FR-001** (US1): WHEN an attention event occurs that 0003/FR-006 does not show as read on arrival, THE SYSTEM SHALL add an item for that agent to Needs you, or, if the agent already has an item, SHALL keep that one item and its wait time and record the new event as its latest event. A bell that 0003/FR-006 (a) coalesces still counts as an attention event for Needs you. An unprompted change to `waiting for input` is not an attention event for Needs you: THE SYSTEM SHALL NOT add an item for it and SHALL NOT change an existing item, its wait time, or its latest event because of it.
- **0008/FR-002** (US1): THE SYSTEM SHALL show each item with the agent's name, project, latest event as the office saw it (for an exact session `finished its turn`, `its turn ended with an error`, or `asks permission`; for any other session `asks permission` while a screen ask is open (0093/FR-001); otherwise quiet for the quiet period, bell, exit with its exit code, put on hold by the office with the limit it hit, or a report with its kind), and wait time, as text, and, while the item holds a report, the report's kind and its whole text in visible form. (modified by 0093)
- **0008/FR-003** (US1): THE SYSTEM SHALL order the items in groups by their latest event, `failed` first, then `waiting for input`, bell, automatic hold (the resume hold of 0013 included), report, permission ask (`permission_asked`, 0024), and kept leftover (`leftover_kept`, 0017), then `exited`, and inside each group by wait time, longest first, and items with the same wait time by agent name.
- **0008/FR-004** (US1, US3): WHEN the user opens an agent (0031/FR-004) by any route, switches the agent region of the selected agent to its Terminal tab, or dismisses the agent's item, or an answer to that agent is submitted (0055/FR-005) and the item holds no report for the person that the office accepted after that answer, THE SYSTEM SHALL remove that agent's item from Needs you; selecting an agent without opening it (0031/FR-004) SHALL leave its item, and so SHALL an answer that waits (0055/FR-005); none of these SHALL remove a confirmation item of 0074, which stays until the person accepts or declines it or it turns stale (0074/FR-005). WHEN a notification click (0111, Terms) opens the agent WHILE the window of the app has no focus, THE SYSTEM SHALL count this as an open only once the window has the focus and still shows that agent; until then the item stays. This holds on every system, because the item is about what the person has seen. (modified by 0031, 0055, 0074, 0111)
- **0008/FR-005** (US1): WHEN an agent with an item is deleted or changes to `stopped`, or, for an item that holds no report, changes to `starting`, makes a prompted change to `working`, gets a person input or office text in its terminal while it shows `working`, or has shown `working` without a break for longer than the work bound, or, for an item that holds no report and whose latest event is an automatic hold (the resume hold of 0013 included), has its hold released, THE SYSTEM SHALL remove that agent's item from Needs you; an unprompted change to `working` SHALL leave the item, its wait time, and its latest event unchanged while the stretch of `working` stays within the work bound; WHILE an answer from the item waits (0055/FR-005), only deletion, a change to `stopped`, and 0008/FR-004 SHALL remove the item; none of these SHALL remove a confirmation item of 0074, which shows stale WHEN its asking agent or its target is deleted or archived (0074/FR-005). (modified by 0015, 0022, 0055, 0074)
- **0008/FR-006** (US1): IF an attention event occurs while the desktop app is closed, THEN THE SYSTEM SHALL show its item in Needs you, with the wait time counted from the event, when the app opens.
- **0008/FR-007** (US2): WHEN the user presses the jump shortcut and Needs you has items, THE SYSTEM SHALL open the terminal of the agent at the top of Needs you with keyboard focus.
- **0008/FR-008** (US2): IF the user presses the jump shortcut while Needs you is empty, THEN THE SYSTEM SHALL keep the current view and say that no agent needs the user.
- **0008/FR-009** (US3): WHILE Needs you has one or more items, THE SYSTEM SHALL show the number of items as text next to Needs you in the panel and in the desktop app's window title in either view. Since 0031, "in either view" means whatever middle view shows, and "the panel" is the window (modified by 0031).
- **0008/FR-010** (US2): Removed by 0031. The special case "WHILE the office scene is open" has no place in the new window. The jump shortcut opens the top agent in the agent region whatever middle view shows, keeps the middle view and the project choice, and shows the agent's desk or row as selected and in view, as 0031/FR-004 says for every way to open an agent. 0008/FR-007 keeps its text. (removed by 0031)
- **0001/FR-017** (as modified by 0003, 0007, 0036, and 0038) (US2): WHILE an agent's terminal has keyboard focus, THE SYSTEM SHALL send every key to the agent's CLI except the documented app shortcuts that approved changes let out of a terminal (the focus, agent, and switcher shortcuts of 0003 A1, and any that another approved change adds, such as the 0007 office hold shortcut), the jump shortcut, and the keys that the view takes for text editing (0038/FR-004 to 0038/FR-007): the selection keys outside a full-screen view, copy, paste, and select all. The keys that the table of 0038 sends to the program send the sequence it names. (modified by 0038, see [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md))

Modified by later changes: 0008/FR-001 (by 0022), 0008/FR-002 (by 0015, 0024), 0008/FR-003 (by 0015), 0008/FR-004 (by 0031, 0055, 0074), 0008/FR-005 (by 0015, 0022, 0055, 0074), 0008/FR-010 (removed by 0031). This change modified 0001/FR-017, and 0007, 0036, and 0038 modified it again; its final text is the last entry above, and the entry under [Change 0001](../server-and-terminal/SPEC.md) is to be read with it.

### Preserved behaviors

- **0008/PB-1:** Notifications keep their 0003 behavior: each attention event notifies once (0003/FR-006), unread notifications survive app closure (0003/FR-007), and opening a terminal marks them read (0003/FR-009). Needs you adds no OS notification and no repeated alert.
- **0008/PB-2:** The office does not read CLI prompts and does not create, change, or delete anything in a CLI's configuration (0001/FR-021).
- **0008/PB-3:** `stopped` and `interrupted` cause no attention event (0003/FR-006).
- **0008/PB-4:** Every desktop app action, including the jump shortcut and dismiss, is available from the keyboard (0001/FR-028), and every status and event shows as text, never color alone (0001/FR-014).
- **0008/PB-5:** No office data leaves the user's machine (0001/FR-005).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Item | One agent that waits for the user. | agent, first unhandled event time, latest event (kind, exit code when it applies), latest event time | At most one per agent. Kept by the background server, so it survives app closure. |

### Success criteria

- **0008/SC-001:** With 30 agents running and 5 of them with items, Needs you lists exactly those 5 in the order of FR-003, and one press of the jump shortcut shows the top agent's live terminal with keyboard focus within 1 second.
- **0008/SC-002:** With 5 items, 5 presses of the jump shortcut open the 5 agents' terminals in the order of FR-003, and Needs you is empty afterwards.
- **0008/SC-003:** An item shows in Needs you, and the count in the window title changes, within 2 seconds after the attention event (for `waiting for input`, after the quiet period ends).
- **0008/SC-004:** After the desktop app was closed while 3 attention events occurred, 100% of their items show in Needs you within 3 seconds after the app opens.
- **0008/SC-005:** An agent that produces visible output (0050/FR-001) at least once per quiet period, rings no bell, and does not exit never gets an item. (modified by 0050)

### Notes from Deviations

- **Name lookup port.** The notification module reads an agent's name through a port, `AgentNameLookup`, so that it does not depend on the agent module. The server adapter is in the background server's bridges.
- **Two plan tasks in one commit.** The server hooks task and the protocol task landed in one commit.
- **Text of a failed item.** The detail of a `failed` item is the status text that the server sends, such as "the command ended with exit code 2", not a text that the desktop builds from the exit code. The contract says so.
- **Free key in the test.** The end-to-end test of a key that reaches the CLI uses `Control+Alt+F11`, because `Ctrl+Shift+F12` is the default focus shortcut and so is not free.
- **Focus shortcut module moved.** `focus-shortcut.ts` moved from the desktop terminal module to `src/core/shortcuts/`, beside a new `focus-shortcut-state.ts`, so that the shared state loads the focus shortcut once at app start. A change of the setting applies at the next app start.
- **Dismiss of an item that is gone.** A dismiss that the server answers with `not_found` is a success in the desktop, because the item is already gone.
- **Jump focus for an agent that is not running.** The terminal of an agent that is not running is read-only and takes no keyboard focus. The jump then puts focus on the terminal view heading, whose accessible name names the agent ("Terminal, <agent name>"). This refines FR-007 for that case.
- **Criteria that tests ran in a narrower form (QA report).** The 1 second bound of 0008/SC-001 is tested on a mock core only. The 3 second bound of 0008/SC-004 is not timed by a test. 0008/SC-005 is stated per quiet period, and its test uses a quiet period of 2000 ms with an agent that writes every 100 ms, watched for 3 seconds. The server runs use fake CLIs.
- **Rows that no person has run.** A screen reader pass, 200 percent zoom, the real window title and the real jump key on a desktop environment, and a run with a real agent CLI are not run. macOS and Windows hands-on rows are waived, as for 0003, 0005, and 0007.
- **Edge cases without a full test.** No test removes the title bar of the window, and no 0008 test targets the unreachable-server and rejected-token states of 0001.

## Change 0055: Answer a report from Needs you

### Intent

With 12 to 30 agents, the action that the person does most is to answer an agent: a report for the person (0015, of the kind `question`, `blocked`, `done`, or `info`), or an agent that finished its turn and waits. Today the person must open the agent's terminal and type there, because 0015 put an answer form in Needs you out of scope. This change adds an answer field to the Needs you item. The office delivers the answer as the person's text through the safe delivery queue of 0012, so it never presses Enter into an open question, and the answer quotes the report that it answers, so the agent knows what the answer is for.

### Terms

| Term | Meaning |
|---|---|
| Agent, CLI, status, quiet period, action record | As defined in 0001 and 0002. |
| Needs you, item, latest event, wait time | As defined in 0008. |
| Report, report for the person, kind, visible form, report heading | As defined in 0015. Visible form is the text in which each control character (line breaks included), escape code, and bidirectional format character shows as a visible sign (0015/FR-003). |
| Queue, delivery conditions, pending office text, submitted, unsubmitted, withdrawn | As defined in 0012. The delivery conditions are those of 0012/FR-002. Pending office text ("a startup prompt or an unsubmitted directive") includes an answer that the office typed and left unsubmitted, because an answer is typed as a directive is (0055/FR-002). |
| Exact session, permission ask | As defined in 0024. |
| Asleep, going to sleep, wake, wake result, idle-since moment | As defined in 0018. The wake results are those of 0018/FR-008. |
| Waiting list, the wait reasons, entry id, version | As defined in 0058 (0058/FR-001, 0058/FR-002, Terms). |
| Cut off, kept entry | As defined in 0063 (0063/FR-001). |
| Answer | One entry in an agent's queue that holds text that the person sent from an item. Its sender is the person. It is not a directive, not a task directive, and not a report. |
| Answerable item | An item whose latest event is a report for the person (any kind) or a change to `waiting for input` (shown as quiet for the quiet period, `finished its turn`, or `its turn ended with an error`). Every other latest event makes the item not answerable: `asks permission`, a bell, a failure, an exit, an automatic hold, a resume hold, a kept leftover, and each latest event that a later change adds. |
| Answerable status | The agent's status is `starting`, `working`, `waiting for input`, or `asleep`, or the agent is going to sleep. |
| Current session | The CLI session that the agent's CLI shows (with 0052, the task session that it shows), or, for an asleep agent, the last session that a wake continues (0018/FR-003). The office identifies the session by the CLI session id that the CLI reports, or, when the CLI reports none, by the run of the CLI, where a run that a wake continues keeps the session (0018/FR-003). The current session changes only when a different session id is learned (or, with no id, a different run starts); a start of a run in the same CLI session, such as a wake or a continue, changes nothing. While an agent is `starting` and its session is not yet known, it has no current session. |
| Shown item state | The id of the report that the item holds and the id of its latest event, as the answer field showed them. Send carries both. |
| Quoted report | The report that the item held when the answer field showed it (0015/FR-008), named by its id in the shown item state. An item that holds no report gives no quoted report. |
| Answer session | The agent's current session at the moment the office accepted the quoted report, or, for an item without a quoted report, at the moment its latest event happened (0055/FR-001). |
| Quote | The first 200 characters of the quoted report's text in visible form, followed by an ellipsis when the text is longer. |
| Answer heading | The fixed text that the office puts first in the typed answer. It names the person as the sender and, when there is a quoted report, gives its kind, its time, and the quote. It ends with a fixed closing text. |
| Answer state | What the item shows about the last answer from it: none, answer waits, answer typed but not sent, or answer not delivered (withdrawn, cut off, or lost). |
| Undelivered text | The text of an answer that was withdrawn or cut off, in visible form, with a Copy action. It stays on the item until the item leaves or the person sends a new answer. An answer lost at a start has none. |

### Requirements

- **0055/FR-001** (US1): THE SYSTEM SHALL record, with each report for the person and each latest event of an item, the agent's current session at that moment, and SHALL take as the item's answer session the session recorded with the report that it holds, or with its latest event when it holds no report; WHILE an agent has an answerable item and an answerable status, its current session is the item's answer session, and the item does not show "answer typed but not sent", THE SYSTEM SHALL offer an Answer action on the item in Needs you, which opens an answer field under the item text; WHILE the item is not answerable, the agent has another status, its current session is not the answer session, or the item shows "answer typed but not sent", THE SYSTEM SHALL offer no Answer action, and the item keeps its open action (0031/FR-004); THE SYSTEM SHALL treat the Answer action, the answer field, and Send as parts of the item and not as an open of the agent (0031/FR-004); and THE SYSTEM SHALL count no text typed into the answer field as person input to the agent's terminal (0012/FR-002), and SHALL NOT move the agent's idle-since moment for it (0018/FR-002).
- **0055/FR-002** (US1): WHEN the person sends an answer, THE SYSTEM SHALL accept it only IF its text follows the directive text rule (1 to 8,192 characters, not blank, and no control character: C0, DEL, or C1, line breaks included), the item is still in Needs you and still answerable, the report and the latest event that it holds are still those of the shown item state that Send carries, the agent still has an answerable status, its current session is still the answer session, no other answer to the agent waits, and no answer from the item stands typed but not sent; THE SYSTEM SHALL then put one answer at the end of that queue with the person as sender and the answer session as its session, count it toward neither the cap of 20 directives of 0012/FR-004 nor the report places of 0015/FR-010, so that a queue holds at most 20 entries of other kinds and one answer, type it under 0012/FR-001 to 0012/FR-003 as a directive is typed, refuse it for no hold, and count it toward no rate limit and no automatic hold (0007/PB-1); and IF the office refuses an answer, THEN THE SYSTEM SHALL name the rule, the status, "the item is gone", "the item is no longer answerable", "the item changed", "the agent shows another session", "an answer waits for this agent; edit or withdraw it in the waiting list", or "an answer was typed but not sent; open the terminal", keep the text in the field, and put nothing in the queue.
- **0055/FR-003** (US1, US3): IF the agent of an accepted answer is asleep, THEN THE SYSTEM SHALL wake it as 0018/FR-007 wakes it for the person, with the person as actor; IF the agent is going to sleep, THEN THE SYSTEM SHALL wait until the sleep ends and wake the agent if it is then asleep, and otherwise let the answer wait under the delivery conditions; THE SYSTEM SHALL type no answer WHILE the wake result is `waking` or `checking`; IF the wake result is `new session`, or the agent's current session changes from the answer session before the answer is typed (for example when a task directive ahead of it opens a new task session, 0052/FR-002), THEN THE SYSTEM SHALL withdraw the answer with the reason "the agent started a new session"; and THE SYSTEM SHALL withdraw a waiting answer otherwise only when the person withdraws it (0058/FR-003), when the wake ends `on hold` or its session does not start (with the wake's reason), or under the 10-minute limit and the end of the agent's run of 0012/FR-005 as 0063 changes them (the 24-hour bound of 0063/FR-002 included), with the 10 minutes counted from the moment the office accepted the answer; and WHEN the background server starts with a kept answer whose agent is asleep, THE SYSTEM SHALL withdraw that answer with the reason "the background server ended before the wake".
- **0055/FR-004** (US2): WHEN the system types an answer, THE SYSTEM SHALL type the answer heading, then the answer text with each bidirectional format character in visible form, as one input on one line, so that a fake heading inside the answer text can only follow the real one; for an answer with a quoted report, the answer heading SHALL hold the quoted report's kind, the clock time at which the office accepted the quoted report (with the date when it is not today), and the quote, in which each character that could end the quote or the heading shows as a visible sign, so that the heading ends only at its fixed closing text; for an answer without a quoted report, the answer heading SHALL name the person only.
- **0055/FR-005** (US1, US3): WHILE an answer waits, THE SYSTEM SHALL keep its item in Needs you with its wait time and show "answer waits" with the answer's place in the queue and its wait reason (0058/FR-002), and, when the item holds a report newer than the quoted report, which report the answer quotes; WHEN the answer is submitted (0012/FR-003), THE SYSTEM SHALL remove the item, unless the item holds a report for the person that the office accepted after the answer, and SHALL mark read the agent's notifications that arrived before the office accepted the answer; IF the answer is left unsubmitted (0012/FR-003), THEN THE SYSTEM SHALL keep the item, show "answer typed but not sent: open the terminal to send or clear it", and offer the open action and not the answer text, because the typed text stays at the input line as pending office text; IF the answer is withdrawn, THEN THE SYSTEM SHALL keep the item unless 0008/FR-004 or 0008/FR-005 removes it, show "answer not delivered" with the reason and the undelivered text with a Copy action, and, WHILE 0055/FR-001 offers the Answer action, also offer that text in the field for a new send; IF the answer is cut off (0063/FR-001), THEN THE SYSTEM SHALL do the same with "answer not delivered: cut off, it may have reached the agent"; and IF the answer is lost at a start (0063/FR-003), THEN THE SYSTEM SHALL keep the item unless 0008/FR-004 or 0008/FR-005 removes it, show "answer not delivered: lost at the start", and offer no text, because the office has none.
- **0055/FR-006** (US3): THE SYSTEM SHALL show each waiting answer in the agent's waiting list (0058/FR-001) with the kind `answer`, the person as sender, and the quoted report's kind and time when there is one, and SHALL let the person withdraw it (0058/FR-003) and edit its text (0058/FR-004) as for a directive, as a kind that this change names as editable, under the refusals of 0058/FR-005; an edit keeps the quoted report, the answer session, and the place, and the new text follows the text rule of 0055/FR-002.
- **0055/FR-007** (US1, US3): THE SYSTEM SHALL record in the agent's action record, with the person as actor, each accepted answer with its text in visible form and the kind and time of its quoted report, each refused answer with the reason, and each result of an answer: submitted, unsubmitted with the reason, withdrawn with the reason, cut off, or lost at a start; THE SYSTEM SHALL record each of these once; this action record is the one that 0058/FR-003 and 0063/FR-001 name for the kind `answer`.

### User experience

- **Flow:** the person chooses Answer on an answerable item in Needs you. A one-line answer field opens under the item text, with a Send action. Long text wraps on the screen but stays one line. Enter sends, and Escape closes the field and keeps the draft. A line break or another control character in pasted text is refused with the rule named, and is never typed. The field keeps a draft for each agent in each window while the app runs, not across an app restart. After Send, keyboard focus moves to the Answer action of the next item, or to the Needs you heading when no item is left. The item shows the answer state until the answer is submitted, and then the item leaves Needs you.
- **States:**
  - Field closed: the item shows Answer on an answerable item and no Answer on any other item (0055/FR-001).
  - Field empty: Send is not available, and the field says that the answer has 1 to 8,192 characters on one line (0055/FR-002).
  - Asleep agent: the field says that sending wakes the agent (0055/FR-003); after Send, the item shows the wake result of 0018/FR-008.
  - Sending: the field shows that the office checks the answer, until it accepts or refuses it (0055/FR-002).
  - Refused: the field keeps the text and shows the reason: the text rule, the status, "the item is gone", "the item is no longer answerable", "the item changed", "the agent shows another session", "an answer waits for this agent; edit or withdraw it in the waiting list", or "an answer was typed but not sent; open the terminal" (0055/FR-002).
  - Answer waits: the item shows "answer waits", the place, and the wait reason, and names the quoted report when the item shows a newer one (0055/FR-005).
  - Submitted: the item leaves Needs you, or stays with a newer report (0055/FR-005).
  - Answer typed but not sent: the item shows "answer typed but not sent: open the terminal to send or clear it" and offers the open action (0055/FR-005).
  - Answer not delivered: the item shows the reason and the undelivered text with a Copy action; while the item offers Answer, the field also offers the text, and when the field holds a draft, the draft stays and the item offers an action that puts the undelivered text into the field; after a cut-off, the item adds "it may have reached the agent"; after a loss at a start, the item says "lost at the start" and shows no text (0055/FR-005).
- **No design link:** the change adds a field and an action to an existing place (the Needs you item). The plan adds a fixed design for the field.
- **Accessibility:** the field has the name "Answer to <agent name>", and its description reads the quoted report's kind, time, and quote. Answer, Send, and the action that puts undelivered text into the field work from the keyboard alone. A screen reader reads the answer state with the item, and a change of the answer state is announced once, without moving focus.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Answer | Text that the person sent from an item to its agent. | text, sender (the person), quoted report (id, kind, time, quote; or none), the shown item state, the answer session, accept time, place in the queue, result (waits, submitted, unsubmitted, withdrawn, cut off, lost at a start) with the reason | One entry in the queue of one agent, with an entry id and a version (0058); at most one waits per agent, outside the cap of 0012/FR-004. Kept across a restart as 0063/FR-001 keeps every entry. |
| Item (extends 0008) | One agent that waits for the person. | adds: answer state (none, answer waits, answer typed but not sent, answer not delivered), the reason, the undelivered text (none after a loss at a start), and the answer session of its report and of its latest event | At most one per agent, as before. The answer state refers to the last answer from it. |
| Answer draft | The text in an answer field that the person did not send. | agent, text | One per agent in each window. Kept while the app runs. |
| Action record entry (extends 0002) | One recorded action. | adds: answer accepted, refused, submitted, unsubmitted, withdrawn, cut off, lost at a start; each with the person as actor | Shows in the agent's details. |

### Success criteria

- **0055/SC-001:** Of 20 answers sent to agents that wait for input with the delivery conditions true, 20 are submitted within 2 seconds of Send, and 20 items leave Needs you within 2 seconds of the submit.
- **0055/SC-002:** Of 20 answers sent while a permission ask or a question shows on the agent's screen, 0 characters are typed while it shows, and 20 of 20 are typed within 2 seconds after the question closes while every other condition holds.
- **0055/SC-003:** Of 20 typed answers to items with a report, 20 start with the answer heading that names the person and gives the report's kind, time, and quote of at most 200 characters; of 10 answers to plain waiting items, 10 start with the answer heading that names the person only.
- **0055/SC-004:** Of 20 answers that wait, 0 items leave Needs you before the submit, and each item shows the place and the wait reason within 2 seconds of a change of either.
- **0055/SC-005:** Of 10 answers left unsubmitted, 10 items stay with "answer typed but not sent" and offer the open action; of 10 answers withdrawn, 10 items stay with "answer not delivered", the reason, and the undelivered text with a Copy action, and the field offers the text again.
- **0055/SC-006:** Under an office hold, 5 answers to 5 agents are accepted (5 of 5); 30 answers in 60 seconds to 10 agents, each sent after the earlier answer to the same agent was submitted, cause 0 rate-limit refusals and 0 automatic holds.
- **0055/SC-007:** Of 10 answers to asleep agents whose wake continues the session, 10 wakes are recorded with the person as actor, and 10 answers are submitted.
- **0055/SC-008:** 100% of accepted, refused, submitted, unsubmitted, withdrawn, cut-off, and lost answers have exactly one entry in the agent's action record with the person as actor.
- **0055/SC-009:** Of 10 answers that hold a line break or an escape character, 10 are refused with the rule named, and 0 characters of them are typed.
- **0055/SC-010:** With the keyboard alone, the person answers 5 items in a row; a screen reader reads the field name "Answer to <agent name>" and the quoted report for 5 of 5.
- **0055/SC-011:** Of 10 answers to reports whose text holds the closing text of the answer heading, 10 typed headings end only at their own closing text, and 0 closing texts from the report show as themselves.
- **0055/SC-012:** Of 20 answers whose agent shows a session other than the answer session (5 sends after a 0052 switch to another task session, 5 sends while the agent is `starting` a new task of the person, 5 waiting answers after a wake result `new session`, and 5 waiting answers after a new session shown), 0 characters are typed into another session; the 10 sends are refused with "the agent shows another session", and the 10 waiting answers are withdrawn with "the agent started a new session", and their items show the undelivered text with a Copy action.
- **0055/SC-013:** Of 10 sends whose field showed a report or a latest event that a newer one replaced before Send, 10 are refused with "the item changed", 10 drafts stay, and 0 answers wait.
- **0055/SC-014:** Of 10 answers that wait while the agent sends a newer report for the person, 10 items name the report that the answer quotes, and after the submit 10 of 10 items stay with the newer report.
- **0055/SC-015:** Of 10 answers that wait when the background server is killed, with the agent continued in the same session after the start, 10 are typed once; of 5 kept answers whose agent is asleep at the start, 5 are withdrawn with "the background server ended before the wake" and recorded once; of 5 kept answers that the start cannot read, 5 items show "answer not delivered: lost at the start" with no text, and 5 are recorded once.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The answer text is blank, has only spaces, or has 8,193 characters or more. | Invalid | Refused with the rule; the text stays in the field; nothing waits (0055/FR-002). |
| The answer text has exactly 8,192 characters. | Boundary | Accepted (0055/FR-002). |
| 20 entries of other kinds wait in the agent's queue. | Boundary | Accepted at place 21; the answer takes no place of the cap of 0012/FR-004 or of the report places, so directives keep at least 10 places (0055/FR-002, 0015/PB-2). |
| The answer text holds a line break, an escape character, or another control character (C0, DEL, C1), typed or pasted. | Invalid | Refused with the rule named; the text stays in the field; nothing is typed (0055/FR-002). |
| The answer text holds bidirectional format characters. | Invalid | Typed in visible form on one line, never as keys; the record shows the visible form (0055/FR-004, 0055/FR-007). |
| The answer text holds a fake answer heading or a fake report heading. | Unauthorized | It follows the real answer heading on the same line (0055/FR-004). |
| The quoted report's text holds the closing text of the answer heading or a quote mark. | Unauthorized | Each such character shows as a visible sign; the heading ends only at its fixed closing text (0055/FR-004). |
| The item changes to not answerable (for example `asks permission`) while the field is open. | Concurrent | Send is refused with "the item is no longer answerable"; the draft stays (0055/FR-002). |
| The item leaves Needs you while the field is open. | Concurrent | Send is refused with "the item is gone"; the draft stays (0055/FR-002). |
| A newer report or a new latest event replaces what the field showed, or another window's answer was submitted and a new item came, before Send. | Concurrent | Send is refused with "the item changed"; the draft stays, and the field shows the current item (0055/FR-002, 0055/SC-013). |
| The agent shows another session than the answer session (another task session, a new task of the person, or `starting` with no known session). | Concurrent | No Answer action; a send is refused with "the agent shows another session" (0055/FR-001, 0055/FR-002, 0055/SC-012). |
| A permission ask opens after the answer waits. | Concurrent | The answer waits under the delivery conditions (0012/FR-002). |
| A person types in the agent's terminal while the answer waits. | Concurrent | The answer waits until 30 seconds after the last person input (0012/FR-002). Typing in the answer field is not such input (0055/FR-001). |
| Two windows send an answer to the same agent. | Concurrent | The first is accepted; the second is refused with "an answer waits for this agent; edit or withdraw it in the waiting list" and keeps its text (0055/FR-002). |
| The agent sends a new report for the person while an answer waits. | Concurrent | The item shows the new report and names the report that the waiting answer quotes; the submit leaves the item (0055/FR-005). |
| The agent changes to `starting`, gets office text while it works, or works past the work bound while an answer from its item waits. | Concurrent | The item stays (MODIFIED 0008/FR-005). |
| The person dismisses the item while the answer waits. | Concurrent | The answer still waits and is typed; dismiss changes no queue. A later result shows in the waiting list and the action record only, because the item is gone (0055/FR-007). |
| The person dismisses an item that shows "answer not delivered". | Concurrent | The item leaves (0008/FR-004); the answer text stays only in the action record, in visible form, because it has left the queue (0055/FR-007). |
| The answer is left unsubmitted. | Failure | The typed text stays at the input line as pending office text; the item shows "answer typed but not sent" and offers the open action and no Answer action; a send from another window is refused with "an answer was typed but not sent; open the terminal"; nothing more is typed until the person sends or clears that text (0055/FR-001, 0055/FR-002, 0055/FR-005). |
| The agent works on a turn for more than 10 minutes after the answer. | Boundary | The answer is withdrawn under 0012/FR-005; the item shows "answer not delivered" and the undelivered text with a Copy action, and the field offers the text again (0055/FR-005). |
| The agent stops, exits, fails, or is deleted while the answer waits. | Failure | The answer is withdrawn with that reason (0012/FR-005); the item of a deleted or stopped agent leaves as 0008/FR-005 says; the item of an exited or failed agent stays, shows "answer not delivered" and the undelivered text with a Copy action, and offers no Answer action (0055/FR-001, 0055/FR-005). |
| The agent is `interrupted`, `stopped`, `exited`, or `failed` when the person opens the field or sends. | Unauthorized | No Answer action; a send from an open field is refused with the status (0055/FR-001, 0055/FR-002). |
| The agent is asleep; the wake continues the last session. | Boundary | Nothing is typed while the wake result is `waking` or `checking`; the answer is typed after `continued` when the delivery conditions hold (0055/FR-003). |
| The wake falls back to a new session (result `new session`). | Failure | The answer is withdrawn with "the agent started a new session"; the item shows "answer not delivered" and the undelivered text with a Copy action, and no field, because the session is not the answer session (0055/FR-001, 0055/FR-003, 0055/FR-005). |
| A task directive ahead of the answer opens a new task session (0052). | Concurrent | The answer is withdrawn with "the agent started a new session" (0055/FR-003). |
| The wake ends `on hold`, or its session does not start. | Failure | The answer is withdrawn with the wake's reason; the item shows "answer not delivered" and the undelivered text with a Copy action (0055/FR-003, 0055/FR-005). |
| Another route wakes the agent before the wake of the answer runs. | Concurrent | The wake says that the agent is no longer asleep (0018/FR-007); the answer waits under the delivery conditions as usual. |
| The agent is going to sleep when the person sends. | Concurrent | The office waits until the sleep ends; if the agent is then asleep, the office wakes it; otherwise the answer waits under the delivery conditions (0055/FR-003). |
| Idle sleep checks an agent with a waiting answer. | Concurrent | The agent stays awake (MODIFIED 0018/FR-002 (d)). |
| The person types in the answer field for a long time. | Boundary | The agent's idle-since moment does not move, and the delivery conditions see no person input (0055/FR-001). |
| The office or the agent is on hold. | Unauthorized | The answer is accepted and typed; a hold refuses no person action (0007/PB-1). |
| The background server ends while the answer waits, or crashes while it is typed. | Failure | A waiting answer is kept and typed once after the agent runs again in the same session; an answer whose typing had begun is cut off, not typed again, recorded, and shown again as undelivered text with "it may have reached the agent" (0063/FR-001, 0055/FR-005); a kept answer that the start cannot read is lost, recorded once, and shown as "answer not delivered: lost at the start" with no text (0063/FR-003, 0055/FR-005). |
| The background server ends while an answer waits for the wake of an asleep agent. | Failure | At the next start, the kept answer is withdrawn with "the background server ended before the wake" and recorded; an item that is still there shows "answer not delivered" and the undelivered text with a Copy action (0055/FR-003, 0055/FR-005, 0055/SC-015). |
| The person edits the answer while it is being typed. | Concurrent | Refused as 0058/FR-005 says; nothing changes. |
| The agent is a temp. | Boundary | As any agent; the answer is typed into the temp's terminal and ends no temp (0020). |
| The latest event is `its turn ended with an error`. | Boundary | The item is answerable; the answer heading names the person only when the item holds no report. |

### Assumptions

- **0055/A1:** The plan's contract fixes the exact characters of the answer heading, in the manner of 0015 A4, for example `[answer from the person to your <kind> report of <time>: "<quote>"]` followed by one space and the answer text, and fixes which characters of the quote show as visible signs. The first character of the heading is not a command prefix of a supported CLI (`/`, `!`, `#`, or `@`), so the typed answer never runs a CLI command.
- **0055/A2:** The person is the only human user of the office. The person has no action record of its own, so every answer entry goes to the agent's action record (0055/FR-007).
- **0055/A3:** An answer is one line, as a directive is: the directive text rule refuses every control character, line breaks included. A person who needs several lines writes them in the terminal.
- **0055/A4:** The text limit counts the characters as the person wrote them, before any bidirectional format character shows in visible form.
- **0055/A5:** An answer belongs to its answer session: the session in which the agent sent the quoted report, or in which the latest event of an item without a report happened. The office sees a session change as a different CLI session id (Terms); a `/clear` that the person types in a CLI that reports no session change is not seen, so an answer can still reach a cleared conversation. That residual risk stays. A wake that continues the last session keeps that session and gets no startup prompt, so the answer waits only for the delivery conditions. A wake that falls back to a new session, or a new task session ahead of the answer, would put the answer into a conversation that never saw the report, so the office withdraws it (0055/FR-003).
- **0055/A6:** The answer quotes the report that the field showed, whatever the latest event is (0015/FR-008); if the item holds another report or latest event at Send, the office refuses the answer (0055/FR-002).
- **0055/A7:** For CLIs that report no permission ask exactly (for example gemini and opencode, and codex until 0057 ships), a permission prompt that is not a screen ask (0093) shows only as quiet for the quiet period, so its item is answerable; only the question check of 0012/FR-002 keeps the answer from being typed into the prompt. That residual risk stays. (modified by 0093)

### Out of scope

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

### Notes from Deviations

- **An item that shows "answer not delivered" keeps the protection of a waiting answer (0055/FR-005, MODIFIED 0008/FR-005) (2026-12-14).** An item that shows answer not delivered is removed only by deletion, a stop, a terminal open, and Dismiss, as while an answer waits, so that the undelivered text stays as /SC-012, and the edge rows say. Reason: 0055/FR-005's "unless 0008/FR-005 removes it" would otherwise remove an item with no report at the `starting` of the new session. (decided on the owner's behalf; the owner may overturn it)
- **A crash between the record of a submit and the removal of its kept row can give a second record (0055/FR-007, 0055/SC-008) (2026-12-14).** A crash after the record of a submit that removed the item, and before the removal of its row, gives a second record for the same answer (cut off), although 0055/FR-007 says to record each result once and 0055/SC-008 says exactly one entry. Reason: the item may be gone, so nothing proves that the first record was the only one, and a possible second record beats a missing one (0063 OD-9). (decided on the owner's behalf; the owner may overturn it)

## Change 0111: Faults of the Linux desktop app in daily use

### Intent

A run of the app on a Linux desktop showed three faults. A click on a system notification opens the agent, but the window stays behind the others, and the question of the agent leaves Needs you although nobody has seen it. Attach opens a file dialog that is not the one of the desktop. And a language that the person chose but did not save is lost without a word. This change repairs them.

### Terms

| Term | Meaning |
|---|---|
| Notification click | A click on the body of a system notification that names an agent. |
| Portal | The service of a Linux desktop that shows its own file dialog for an app (XDG Desktop Portal). |

### Requirements

- **0111/FR-001:** WHERE the app runs on Linux, WHEN the person clicks on a system notification that names an existing agent, THE SYSTEM SHALL open that agent and bring the window of the app to the front, also from the minimized state, with the permission that the desktop gives for this click. IF the desktop gives none or refuses it, THEN THE SYSTEM SHALL still open the agent and ask for the attention of the person as the desktop offers it.
- **0111/FR-002:** WHERE the app runs on Linux with a portal that offers a file dialog, WHEN the person activates Attach, THE SYSTEM SHALL show the file dialog of the portal. IF no such portal answers within 2 seconds at the start of the app, THEN THE SYSTEM SHALL show the file dialog that it shows today. The programs that the app starts SHALL NOT take over this choice.
- **0111/FR-003:** WHILE the chosen agent language is not the saved one, THE SYSTEM SHALL say beside Save that the choice is not saved.

This change modified: 0008/FR-004, 0003/FR-009, and 0022/PB-2. The final text of 0008/FR-004 is under Change 0008, that of 0003/FR-009 in the [Agent panel](../agent-panel/SPEC.md), and that of 0022/PB-2 in [Idle sleep](../idle-sleep/SPEC.md).

### Preserved behaviors

- **0111/PB-1:** An agent that the person opens in a window with the focus leaves Needs you at once (0008/FR-004).
- **0111/PB-2:** Which events notify stays as it is (0003/FR-006). Outside a notification click, a notification is read as before (0003/FR-009).
- **0111/PB-3:** Attach takes the same files with the same rules (0090/FR-010).
- **0111/PB-4:** The agent language changes only at Save (0099/FR-003).
- **0111/PB-5:** On Windows and macOS the way in which notifications are sent, what a click does with the window, and the file dialogs stay as they are. Only the item in Needs you follows the changed 0008/FR-004.

### User experience

- 0111/FR-003: the text "Not saved yet." stands before Save while the choice differs, and screen readers read it when it comes.

### Success criteria

- **0111/SC-001:** On a KDE Plasma desktop with Wayland, a notification click brings the window in front of another window that has the focus, and opens the right agent (5 of 5), and from the minimized state (1 of 1).
- **0111/SC-002:** With a desktop that refuses the front, the agent is open, and its item stays in Needs you until the window gets the focus (1 of 1).
- **0111/SC-003:** Attach opens the dialog of the desktop on KDE Plasma (1 of 1) and on the supported Ubuntu versions (1 of 1 each), and the dialog of today on a system without a portal (1 of 1). A chosen file is attached in each case. An editor that the app starts has the same portal setting as when the person starts it (1 of 1).
- **0111/SC-004:** The text of FR-003 shows after each choice that differs from the saved one, and goes at Save and at a return to the saved choice (3 of 3).

### Edge cases

- Another agent is opened before the window gets the focus: the item of the first agent stays.
- The agent of the notification was deleted: nothing opens, as today.
- The notification service restarts while a notification shows: a click on it does nothing, and the item stays.
- The app gets the setting for the file dialog from the person: it stays as the person set it.
- Two notifications show, and the person clicks on the older one: its agent opens.

### Assumptions

- **0111/A1:** On GNOME the permission of a click goes only to the program that sent the notification. So on Linux the app sends its notifications itself.
- **0111/A2:** GNOME was not in the hands-on run. SC-001 is checked there when a desktop with GNOME is at hand; the report says so when it was not.
- **0111/A3:** Nobody has tried whether a click brings the window to the front on Windows and macOS. When it does not, the item now stays until the person comes to the window.

### Out of scope

- Files that the person drops on the window on Linux (0090/FR-010 says what happens).
- Settings other than the agent language.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0008-needs-you-queue - 2026-11-28
- 0031-window-regions - 2026-12-03 - folded in as modified and removed requirements only; its own requirements are in the [Agent panel](../agent-panel/SPEC.md)
- 0055-answer-from-needs-you - 2026-12-16
- 0074-ceo-office-control - 2026-12-18
- 0111-linux-hands-on-faults - 2026-12-27 - modified 0008/FR-004, and, in other capabilities, 0003/FR-009 and 0022/PB-2
- 0093-question-on-screen - 2026-12-22 - modified 0008/FR-002 and 0055/A7; its own requirements are in [A question on the screen](../screen-question/SPEC.md)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
