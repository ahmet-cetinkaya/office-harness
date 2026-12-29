# Needs-you queue

## Intent

The Needs-you queue gathers the agents that wait for the person, so that nothing that needs an answer stays hidden. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0008-needs-you-queue](../../changes/archive/0008-needs-you-queue/SPEC.md)
- [0055-answer-from-needs-you](../../changes/archive/0055-answer-from-needs-you/SPEC.md)
- [0107-needs-you-documents](../../changes/archive/0107-needs-you-documents/SPEC.md)
- [0111-linux-hands-on-faults](../../changes/archive/0111-linux-hands-on-faults/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: 0008/FR-010 (removed by 0031). Its entry stays under the original id and states the removal.
- Since 0107, the Needs you view is a list with the detail of one item beside it, and a choice of an agent fills the answer field. Where an entry of 0055 places the answer field "under the item text", read the detail; the line of the 0055 Out of scope about quick replies holds only for buttons that send at once (0107/A8).
- Since 0031, the terms "the panel", "the agent list", "the office scene", and "the agent whose terminal is open in the focused window" have new meanings, which the Terms of Change 0031 in [Agent panel](../agent-panel/SPEC.md) give. An older entry that keeps its text is to be read with them.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0008/FR-001 | 0022 | Change 0008, Requirements |
| 0008/FR-002 | 0015, 0024, 0093, 0107 | Change 0008, Requirements |
| 0008/FR-003 | 0015, 0107 | Change 0008, Requirements |
| 0008/FR-004 | 0031, 0055, 0074, 0107, 0111 | Change 0008, Requirements |
| 0008/FR-005 | 0015, 0022, 0055, 0074 | Change 0008, Requirements |
| 0008/FR-007 | 0107 | Change 0008, Requirements |
| 0008/FR-010 | removed by 0031 | Change 0008, Requirements |
| 0008/SC-002 | 0107 | Change 0008, Success criteria |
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
- 0016, 0039: [File browser](../file-browser/SPEC.md)
- 0026, 0096: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)
- 0068, 0073, 0079: [Agent briefing](../agent-briefing/SPEC.md)
- 0080: [Private files out of the agents' reach](../agent-confinement/SPEC.md)
- 0090, 0105: [Task page](../task-page/SPEC.md)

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
- **0008/FR-002** (US1): THE SYSTEM SHALL show each item with the agent's name, project, latest event as the office saw it (for an exact session `finished its turn`, `its turn ended with an error`, or `asks permission`; for any other session `asks permission` while a screen ask is open (0093/FR-001); otherwise quiet for the quiet period, bell, exit with its exit code, put on hold by the office with the limit it hit, or a report with its kind), and wait time, as text, and, while the item holds a report, the report's kind and its text in visible form, which the list may shorten and the detail (0107/FR-006) shows whole, with the choices and the document of the report (0107/FR-005, 0107/FR-007). (modified by 0093, 0107)
- **0008/FR-003** (US1): THE SYSTEM SHALL keep one order of all items, which the jump shortcut, "Next that needs you", "Next waiting", and the short Needs you list use, and which the Needs you view uses inside each project group (0107/FR-008): in groups by their latest event, `failed` first, then `waiting for input`, bell, automatic hold (the resume hold of 0013 included), report, permission ask (`permission_asked`, 0024), and kept leftover (`leftover_kept`, 0017), then `exited`, and inside each group by wait time, longest first, and items with the same wait time by agent name. (modified by 0015, 0107)
- **0008/FR-004** (US1, US3): WHEN the user opens an agent (0031/FR-004) by any route, switches the agent region of the selected agent to its Terminal tab, or dismisses the agent's item, or an answer to that agent is submitted (0055/FR-005) and the item holds no report for the person that the office accepted after that answer, THE SYSTEM SHALL remove that agent's item from Needs you, but for the exceptions that follow; selecting an agent without opening it (0031/FR-004) SHALL leave its item, and so SHALL an answer that waits (0055/FR-005), and so, for an item that holds a report, SHALL "Open terminal" in its detail (0107/FR-009), a switch of the selected agent to its Terminal tab, and the restore of the last view after a start of the app, each of which marks the notifications of the agent read as an open does; none of these SHALL remove a confirmation item of 0074, which stays until the person accepts or declines it or it turns stale (0074/FR-005). An item that holds a report of the kind `question` SHALL stay after an open by any route and after a read of its notification, and SHALL leave only WHEN the person dismisses it, an answer to that agent is submitted as above, the person sends that agent a message in its terminal, the agent sends a newer report, or the agent is stopped, archived, or deleted; after its program ends by itself, with or without a failure, and after a restart of the server, it SHALL stay. A message is a line with text that the person typed or pasted and sends with Enter, also one that starts with a path such as `/home/me`; what the person types at a question or a menu on the agent's screen, a command of the agent's program, which starts with `/`, and an Enter after keys that show no text, such as an arrow key, or on a line that a word erase emptied, are none. While an answer from the item waits or was not delivered, a message SHALL leave the item. WHEN a notification click (0111, Terms) opens the agent WHILE the window of the app has no focus, THE SYSTEM SHALL count this as an open only once the window has the focus and still shows that agent; until then the item stays. This holds on every system, because the item is about what the person has seen. (modified by 0031, 0055, 0074, 0107, 0111)
- **0008/FR-005** (US1): WHEN an agent with an item is deleted or changes to `stopped`, or, for an item that holds no report, changes to `starting`, makes a prompted change to `working`, gets a person input or office text in its terminal while it shows `working`, or has shown `working` without a break for longer than the work bound, or, for an item that holds no report and whose latest event is an automatic hold (the resume hold of 0013 included), has its hold released, THE SYSTEM SHALL remove that agent's item from Needs you; an unprompted change to `working` SHALL leave the item, its wait time, and its latest event unchanged while the stretch of `working` stays within the work bound; WHILE an answer from the item waits (0055/FR-005), only deletion, a change to `stopped`, and 0008/FR-004 SHALL remove the item; none of these SHALL remove a confirmation item of 0074, which shows stale WHEN its asking agent or its target is deleted or archived (0074/FR-005). (modified by 0015, 0022, 0055, 0074)
- **0008/FR-006** (US1): IF an attention event occurs while the desktop app is closed, THEN THE SYSTEM SHALL show its item in Needs you, with the wait time counted from the event, when the app opens.
- **0008/FR-007** (US2): WHEN the user presses the jump shortcut and Needs you has items, THE SYSTEM SHALL open the terminal of the agent at the top of Needs you with keyboard focus. The next presses SHALL pass an item that the jump opened and that stays because it holds a question (0008/FR-004), until each other item had its turn; then the jump SHALL start again at the top. (modified by 0107)
- **0008/FR-008** (US2): IF the user presses the jump shortcut while Needs you is empty, THEN THE SYSTEM SHALL keep the current view and say that no agent needs the user.
- **0008/FR-009** (US3): WHILE Needs you has one or more items, THE SYSTEM SHALL show the number of items as text next to Needs you in the panel and in the desktop app's window title in either view. Since 0031, "in either view" means whatever middle view shows, and "the panel" is the window (modified by 0031).
- **0008/FR-010** (US2): Removed by 0031. The special case "WHILE the office scene is open" has no place in the new window. The jump shortcut opens the top agent in the agent region whatever middle view shows, keeps the middle view and the project choice, and shows the agent's desk or row as selected and in view, as 0031/FR-004 says for every way to open an agent. 0008/FR-007 keeps its text. (removed by 0031)
- **0001/FR-017** (as modified by 0003, 0007, 0036, and 0038) (US2): WHILE an agent's terminal has keyboard focus, THE SYSTEM SHALL send every key to the agent's CLI except the documented app shortcuts that approved changes let out of a terminal (the focus, agent, and switcher shortcuts of 0003 A1, and any that another approved change adds, such as the 0007 office hold shortcut), the jump shortcut, and the keys that the view takes for text editing (0038/FR-004 to 0038/FR-007): the selection keys outside a full-screen view, copy, paste, and select all. The keys that the table of 0038 sends to the program send the sequence it names. (modified by 0038, see [Terminal appearance and text-edit keys](../terminal-appearance/SPEC.md))

The table and the notes at the top of this file name the later changes of each requirement. Change 0008 modified 0001/FR-017, and 0007, 0036, and 0038 modified it again; its final text is the last entry above, and the entry under [Change 0001](../server-and-terminal/SPEC.md) is to be read with it.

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
- **0008/SC-002:** With 5 items, 5 presses of the jump shortcut open the 5 agents' terminals in the order of FR-003, and Needs you then holds only the items that hold a question. (modified by 0107)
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

## Change 0107: One screen for every question, with a document that explains it

The full specification of this change, with its user stories and clarifications, is in the archive: [0107-needs-you-documents](../../changes/archive/0107-needs-you-documents/SPEC.md). A reference such as `US3/S2` names a scenario there.

### Intent

The person runs many agents in many projects. A question from an agent arrives as one short line, so the person opens a terminal or looks for a file before the answer is possible. This change makes Needs you the one screen for this work. It shows the questions, the requests for approval, and the reports of all agents of all projects. Each report for the person and each request for a confirmed action can carry one document, in Markdown or HTML, that explains it. The person reads the preview and answers in the same place.

### Terms

| Term | Meaning |
|---|---|
| Needs you, item, latest event, wait time, jump shortcut | As defined in 0008. |
| Report, report for the person, kind, visible form | As defined in 0015. |
| Answer action, answer field, answer waits, shown item state | As defined in 0055. |
| Confirmed action, confirmation item | As defined in 0074. Each request makes one item. |
| Folder now | As defined in 0105: the folder that the agent works in now. |
| Isolated frame | As defined in 0039: an area that shows rendered content and has no rights. |
| Document | One Markdown or HTML file that an agent names in a report for the person or in a request for a confirmed action. |
| Kept copy | The copy of the document that the office makes when it accepts the request. The person sees the kept copy, never the file of the agent. |
| Question | The text that says what the agent wants: the text of the report, or, for a confirmation item, the sentence that the office writes (0074/FR-005). For every other item, the latest event as the office saw it. |
| Office-made item | An item that holds no report and is no confirmation item, for example a question on the screen, a bell, an exit, a failure, a hold, or a kept leftover. |
| Choice | A short answer that an agent offers with a report for the person. |
| Shown item | The item whose detail the window shows. To show an item does not open its agent (0031/FR-004). |
| Detail | The full content of the shown item: its question, its actions, and the preview of its document. |
| Middle region, agent region, selected agent | As defined in 0031. |
| Queue order | The one order of all items of 0008/FR-003, with no regard to projects and filters. |
| Project group | The items of the agents of one project. An agent with no project is in the group "No project". A confirmation item is in the group of the agent that asks. |
| View kind | Decisions, Reports, or Problems. The table under FR-008 gives each item exactly one. |

### Requirements

- **0107/FR-001** (US1, US2): WHERE a report for the person or a request for a confirmed action names a document, THE SYSTEM SHALL read the named file once, at the moment of the request, keep the copy with the item that the request makes, and tell the agent the file name and the time of the copy; a later change of the file SHALL change nothing in the kept copy. A request names one file by its path, with a name that ends in `.md` or `.html` in any case of letters. This is the only way to hand over a document.
- **0107/FR-002** (US1, US2): IF a request with a document meets a row of the table "Refusals", THEN THE SYSTEM SHALL refuse the whole request, keep nothing of it (when only the item could not be stored, its notification can stay; it names the kind of the report and holds no text and no document), leave an earlier item of the agent and its kept copy as they are, tell the agent the rule that it broke, record the refusal, and count it toward no rate limit and no automatic hold. THE SYSTEM SHALL check the receiver, the ending of the name, and the choices before it reads the file, SHALL read no more than 1 MiB and one byte of it, and SHALL read no document of an agent that has had 10 documents refused in the last 60 seconds after the office began to take the file (a refusal for the receiver, the ending, or the choices does not count here), and refuse such a request with that reason. IF a hold, a rate limit, or the role of the agent refuses the request, THEN THE SYSTEM SHALL answer with that reason as today and read no file.

  Refusals:

  | Rule | The request is refused when |
  |---|---|
  | Receiver | the report goes to a parent agent, or it is a `done` report of a temp, which ends the temp and its item (0020/FR-005) |
  | One file | it names more than one document, a name with another ending, a text in place of a file, or an attachment of a card |
  | Place | the file does not exist, resolves outside the agent's folder now, or is no regular file, or the agent has no folder now. The first two give the same reason, so that the answer does not tell whether a file outside the folder exists |
  | Data folder | the file resolves inside the data folder of the office, except in the worktree there that holds the agent's folder now. The reason is one fixed text that does not tell whether the file exists |
  | Content | the file is empty, is larger than 1 MiB (1,048,576 bytes), also after the replacement of secret values (FR-004), is not valid UTF-8, or is a binary file (0016) |
  | Office total | the kept copies of the office would be larger than 100 MB (100,000,000 bytes) together, without the copy that this request replaces |
  | Storage | the office cannot read the file to its end or cannot keep the copy whole |

- **0107/FR-003** (US1, US2): THE SYSTEM SHALL keep each kept copy in the private folder of the office (0080/FR-001), readable only by the OS user who owns the office, never in a repository or in a folder of an agent; SHALL offer it to the windows of the person only and through no request of an agent; SHALL keep it while the app is closed and over a restart of the background server; and WHEN its item leaves Needs you by any route, or a newer report for the person replaces its report, with or without a document, SHALL remove it within 2 seconds. WHEN the background server starts, THE SYSTEM SHALL remove each kept copy that has no item.
- **0107/FR-004** (US1, US2, US4): BEFORE the office keeps a document or a choice, THE SYSTEM SHALL replace each exact occurrence of a stored secret value in the content, in the file name, and in the choices by `[secret NAME]` (0026/FR-012), and SHALL do the same again each time before it shows them; SHALL try to open a locked store before the first replacement (0096/FR-001); WHEN the person saves, replaces, or deletes a secret or resets the store, SHALL replace the values in every kept copy, file name, and choice in the step of 0096/FR-002, one document after the other and before the briefing texts; IF a kept copy is no UTF-8 text in this step, THEN SHALL remove that copy, record this in the log without its content, keep its item, which then says that the document is missing, and go on; IF something other than a file stands in the place of a kept copy, THEN SHALL treat the copy as missing and go on; IF a kept copy cannot be read, written, or removed, THEN SHALL refuse the change of the secret and leave the briefing texts as they are, while the documents before it keep the placeholder, and a second try SHALL replace the rest; and SHALL show each control character and each bidirectional format character of the file name and of a choice in visible form.
- **0107/FR-005** (US1, US2): THE SYSTEM SHALL show the kept copy only in an isolated frame, rendered as the files view renders the same content (0039/FR-006): no script runs, nothing loads from the network or from the disk, and no link, form, or self-refresh in it navigates, opens, or sends anything; raw HTML inside Markdown SHALL show only there. THE SYSTEM SHALL draw around the frame a visible border and above it a label with the name of the agent as the author, the file name, the time of the copy, and the words "Buttons and links in this document do nothing", all outside the frame, so that the document can neither change nor cover them, the question, or an action. The document SHALL scroll inside its own area, which is at least 320 CSS px high; the detail as a whole scrolls when the window is lower.
- **0107/FR-006** (US1, US2, US3): WHEN the person shows an item, THE SYSTEM SHALL show its detail in this order: the agent and its project, the question in full, the choices, the actions of the item (Answer, Accept and Decline, "Open terminal", and Dismiss, as each item offers them today; "Open terminal" is the open action of 0031/FR-004), and last the document. THE SYSTEM SHALL let the person use the question and the actions while the document loads, when it cannot be shown, and when its kept copy is missing, with a text that says which of these holds. THE SYSTEM SHALL prepare the drawing of a document without a stop of the window, and IF that takes more than 3 seconds, THEN SHALL end it and say that the document cannot be shown. IF the last drawing of a document began and did not end, also before a restart of the app, THEN THE SYSTEM SHALL draw it again only when the person chooses "Show the document". WHILE an item has no document, THE SYSTEM SHALL show no document area.
- **0107/FR-007** (US4): THE SYSTEM SHALL let a report for the person name at most 4 choices, each with 1 to 80 characters, not blank, and different from the others. IF a report breaks one of these rules, goes to a parent agent, or a request for a confirmed action names choices, THEN THE SYSTEM SHALL refuse it as FR-002 says. WHILE the item offers the Answer action, WHEN the person picks a choice, THE SYSTEM SHALL open the answer field and put the choice into it: in place of the content when the field is empty or holds only a choice of this or of an earlier report of the agent, and otherwise after the content, with a space between. THE SYSTEM SHALL send nothing before the person chooses Send. The limits of a choice hold for the choice as the agent wrote it; after a replacement of secret values it may be longer, and two choices may read the same. WHILE the item offers no Answer action, THE SYSTEM SHALL show the choices as plain text.
- **0107/FR-008** (US3): THE SYSTEM SHALL show in the Needs you view the items of all agents of all projects, whatever project the window has chosen elsewhere, in one group per project, in the order of the project names with "No project" last, each group with its name and its number of shown items as text, and inside a group in the queue order. THE SYSTEM SHALL offer a filter for the project and a filter for the view kind, each with "All" as the first and default choice and each choice with the number of items that it would show with the other filter as it is; SHALL show only the items that meet both; and SHALL keep the filters for each window until the app closes. IF items exist and none meets the filters, THEN THE SYSTEM SHALL say how many items the filters hide and offer one action that clears them.

  The first row that holds decides the view kind:

  | View kind | Item |
  |---|---|
  | Problems | The latest event is a failure, an exit, a turn that ended with an error, an automatic hold, a resume hold, or a kept leftover. |
  | Decisions | It is a confirmation item, its latest event is `asks permission`, or it holds a report of the kind `question` or `blocked`. |
  | Reports | Every other item: a report of the kind `done` or `info`, a finished turn, a quiet agent, or a bell. |

- **0107/FR-009** (US3): WHILE the Needs you view shows, THE SYSTEM SHALL show the list of items in the middle region and the detail of one shown item in the place of the agent region; WHEN the person opens an agent by any route, SHALL show the agent region again in that place, with the list still in the middle region; WHEN the person shows an item, also the one that was shown before, SHALL show its detail there again and leave keyboard focus on the item in the list, or, while one region shows, put it on the heading of the detail; and WHEN the person leaves the view, SHALL show the agent region as it was, which is no open of the agent. WHILE one region shows at a time (0033/FR-004), THE SYSTEM SHALL show the list or the detail, with the action "Back to the list" and the key Escape, which move keyboard focus to the item in the list. THE SYSTEM SHALL show the first item when the view opens, without a move of keyboard focus, IF the window has room for both and shows no item; IF an item arrives while the person uses the agent in the agent region, THEN SHALL keep that agent there and add the item only to the list; SHALL show for each item in the list the name of the agent, its view kind, its latest event, its wait time, its answer state, and whether it has a document, all as text; and SHALL let the person reach each item, the filters, each action, and the document with the keyboard alone, with no place that holds the focus.
- **0107/FR-010** (US3): WHEN the office accepts an answer, a decision, or a dismiss of the shown item, THE SYSTEM SHALL say the outcome once as text, show the next item of the list, and put keyboard focus on its Answer action or, when it offers none, on its heading, and never on Accept or Decline; IF the person shows another item or opens an agent before the office answers, THEN SHALL only say the outcome and leave the shown content and keyboard focus as they are. THE SYSTEM SHALL let Accept, Decline, and Dismiss of a detail act only after that detail has been in view for 500 ms; they stay focusable, and an activation that began before that SHALL do nothing. The next item is the first one below that has no waiting answer, or else the first such item of the list. IF there is none, THEN THE SYSTEM SHALL put the focus on the heading of the view and say in the place of the detail that the person can choose an item, or that no agent needs the person.
- **0107/FR-011** (US1, US2): IF the report or the request of the shown item was replaced, or the item left Needs you, before the person answers or decides, THEN THE SYSTEM SHALL refuse the answer, the acceptance, or the decline of the person with "the item changed", or with "the item is gone" when no newer item took its place, keep the text in the answer field, and change nothing; the office SHALL decide this itself, also for a window that has not yet heard of the change. WHEN a window hears of such a change, THE SYSTEM SHALL keep the question and the document that it shows, say that the item changed or is gone, and offer one action that shows the current item or the list.
- **0107/FR-012** (US1, US2): THE SYSTEM SHALL add to the action record entry of each accepted report and each accepted request the file name, the size, and a fingerprint of the kept copy, and the choices, and to the entry of the person's answer or decision the fingerprint of the copy that the person saw, which is the same one unless a change of a secret rewrote the copy in between, or, IF the window did not load the copy whole, THEN that the copy was missing or not opened, SHALL write its part of an entry apart from the text of the agent, so that the text cannot imitate it, and SHALL NOT put the content of a document into the action record, a notification, a log, or the terminal of an agent.
- **0107/FR-013** (US1, US2, US4): THE SYSTEM SHALL name the document and the choices, with the limits of FR-002 and FR-007, in the line of the briefing that tells how to send a report (0068/FR-001) and in the parts of the default role texts that speak of a report to the person or of a confirmed action (0073/FR-001, 0079/FR-003), inside the length limits that these texts have today. A custom text of the person SHALL stay as it is.
- **0107/FR-014** (US1, US2): WHILE the detail has a document area, THE SYSTEM SHALL offer the action "Full screen" in the label of the document, with its shortcut (Ctrl+Shift+F, or Cmd+Shift+F on macOS) in its hover text. WHEN the person uses it, THE SYSTEM SHALL show the document area over the whole app window: the label of FR-005 as a bar with the action "Close", and below it the document in the same frame, with the same protections, and with no second read or drawing; Markdown in lines of a readable width, HTML in the full width. WHILE it shows, THE SYSTEM SHALL show no question, choice, or action of the item and let the keyboard reach only the bar and the document; the rules of FR-006 for a drawing hold there too. WHEN the person chooses "Close" or presses Escape while the focus is in the bar, THE SYSTEM SHALL show the detail as it was; the bar SHALL name that key. The links, buttons, and fields of a document SHALL take no keyboard stop, so that Tab leads from the document to the bar. WHILE a terminal has the focus, or an app shortcut of the person has the same keys, the shortcut SHALL do nothing here. WHEN it opens or closes, THE SYSTEM SHALL put keyboard focus on that action and leave the scroll distance of the document as it is: the line at the top can be another one, because the text wraps in another way, and a close without a scroll in between goes back to the line from before. IF the item changes or leaves while it shows, THEN THE SYSTEM SHALL close it and give the notice of FR-011.

This change modified 0008/FR-002, 0008/FR-003, 0008/FR-004, 0008/FR-007, and 0008/SC-002 of Change 0008 above, which hold the final text. It also modified, in other capabilities: 0007/FR-007 in [Hold switch and agent action limits](../hold-and-limits/SPEC.md), 0015/FR-001 and 0015/FR-003 in [Agent state and reports in the hierarchy](../agent-reports/SPEC.md), 0026/FR-012 in [Secrets that reach running agents](../agent-secrets/SPEC.md), 0033/FR-004 in [Window accessibility](../window-accessibility/SPEC.md), and 0074/FR-005 in [Agent hierarchy and directives](../agent-hierarchy/SPEC.md).

### Preserved behaviors

- **0107/PB-1:** The jump shortcut, "Next that needs you", and the short Needs you list open the terminal of the agent, and the open removes its item, except a confirmation item, as today, also when the item holds a report other than a question (0008/FR-004, 0008/FR-007, 0031/FR-002, 0031/FR-004). The filters and the project groups do not change which agent the jump opens.
- **0107/PB-2:** An answer takes the way of 0055: the same text rule, the same queue, the same answer heading, and the same answer states (0055/FR-001 to 0055/FR-007). The heading quotes the report, never the document, and stays on one line: a line break of the report shows there as its sign.
- **0107/PB-3:** A report or a request that names no document and no choice has the same result as before. The text of a report keeps its limit of 1,000 characters (0015/FR-001).
- **0107/PB-4:** A report to a parent agent is typed into the terminal of the parent as before (0015/FR-004).
- **0107/PB-5:** Each confirmed action needs its own acceptance, one agent has at most 10 open confirmation items, and no text of an agent changes the action that runs (0074/FR-005).
- **0107/PB-6:** The files view keeps its own limit of 512 KiB, its frame, and its rules (0016, 0039/FR-006), and the attachments of a card stay as they are (0090).
- **0107/PB-7:** The office backup carries no item of Needs you (0061), so it carries no kept copy.
- **0107/PB-8:** The office reads no text of a CLI question to the person and writes nothing into a CLI's configuration (0008/PB-2). No office data leaves the machine (0008/PB-5).

### User experience

- **Flow:** The person opens Needs you, sees the project groups and the filters, and shows an item with a click, Enter, or Space. The detail starts with the question. Then come the choices as buttons and the actions, then the document in its frame. The person answers or decides, and the next item shows.
- **Layout:** a list with the detail beside it.
  - 960 CSS px wide or more: the list is in the middle region. The detail has the room that the agent region has in the other views, with the same separator (0033/FR-006).
  - Less than 960 CSS px wide: the view shows the list or the detail. "Back to the list" and Escape return to the item in the list, with keyboard focus on it.
  - "Open terminal" opens the agent. Its terminal then shows where the detail was. The item leaves as today, but a confirmation item and an item that holds a report stay (0008/FR-004). The next item that the person shows brings the detail back.
- **Escape in the answer field** closes only the field and keeps the draft, as today (0055).
- **States:**
  - No items: "No agent needs you", with no filter and no detail (0008).
  - Items, but none meets the filters: the number of hidden items and "Clear filters" (FR-008; US3/S2).
  - Document shown: the frame with its border and label (FR-005; US1/S1).
  - Document in full screen: the bar with the label and "Close", and the document over the whole app window (FR-014; US1/S6).
  - Document loading: "Loading the document" in place of the frame; the actions work (FR-006).
  - Last drawing did not end: "Show the document" in place of the frame; the actions work (FR-006).
  - Document missing or not shown: "The document is missing" or "The document cannot be shown", with the file name; the actions work (FR-006).
  - Items, but none shown: "Choose an item" in the place of the detail (FR-010).
  - Office-made item: what the office saw, the action "Open terminal", and no document area (FR-006; US3/S5).
  - Item changed or gone while it shows: the notice and one action (FR-011; US2/S3).
  - Answer refused, answer waits, not delivered: as in 0055.
  - The office cannot be reached, or it rejects the token: the state that the app has today for every view (0001). No action of an item works until the office answers.
- **Accessibility:** An item in the list has an accessible name with the agent, the project, the view kind, the latest event, the wait time, "has a document" where it applies, and the answer state. Up, Down, Home, and End move between items. F6 moves from the list to the detail, as to every region (0033/FR-001). The frame has the name "Document <file name> from <agent>". The keyboard scrolls the document. While the focus is inside the frame, the keys of the app, Escape and F6 included, do not reach it; Tab and Shift+Tab lead out of the frame, in full screen to "Close". The outcome and the notice of FR-011 are announced once, without a move of focus for the notice. No state shows by color alone.
- **Design:** the section "The screen" of [design.md](../../changes/archive/0107-needs-you-documents/design.md).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Document (kept copy) | The file that explains one item. | file name in visible form, type (Markdown or HTML), size, content with secret values replaced, time of the copy, fingerprint, author (the agent) | At most one per report for the person and one per confirmation item. It never changes. It ends with its item or with the report that it belongs to. |
| Report for the person (extends 0015) | The last report on the item of an agent. | adds: document or none, 0 to 4 choices in their order | One per agent, so at most one document per agent from reports. |
| Confirmation item (extends 0074) | One request that waits for the person. | adds: document or none | At most 10 open per agent, so at most 10 documents per agent from requests. |
| Action record entry (extends 0002) | One recorded action. | adds: file name, size, and fingerprint of the document, and the choices | It stays after the kept copy is gone. |
| View filter | What the list shows. | project, view kind | One per window. Not kept when the app closes. |

### Success criteria

- **0107/SC-001:** Of 20 reports for the person from 20 agents, each with a document of at most 100 KiB (10 Markdown, 10 HTML), 20 items show within 2 seconds after the agent sends them, and 20 previews show within 2 seconds after the person shows the item, with the question above the document in 20 of 20.
- **0107/SC-002:** For each row of the table "Refusals", a request that breaks it is refused with the rule named and recorded once (7 of 7 rows). After each, 0 new items and 0 new kept copies exist, the earlier item and its document are unchanged, and the next correct request is accepted. 6 such refusals in 60 seconds cause 0 rate limit refusals and 0 automatic holds.
- **0107/SC-003:** An HTML and a Markdown document, each with a script, an event handler, a remote picture, a remote style, a form, a link, a self-refresh, a nested frame, a link with `target="_self"`, `autofocus`, a `dns-prefetch` and a `preconnect` element, and content placed to cover the whole window, are shown and everything in them is activated: 0 scripts run, 0 network requests leave the app, 0 files of the disk load, 0 windows open, no name of another host is looked up or connected to, the app window does not navigate, and the question, the label, the border, and the actions stay visible and usable (2 of 2).
- **0107/SC-004:** A document of 1,048,576 bytes is accepted and one of 1,048,577 bytes is refused. With kept copies of 99,500,000 bytes in the office, a document of 500,000 bytes is accepted and one of 500,001 bytes is refused (4 of 4).
- **0107/SC-005:** After the app closes and the background server restarts, 5 of 5 documents still show. After an answer that is submitted, a decision, a dismiss, an open of the agent, and a newer report without a document, 0 of the 5 kept copies exist within 2 seconds.
- **0107/SC-006:** With a stored secret value in the content, the file name, and a choice, the value shows 0 times in the kept copy, the item, the notification, and the action record. After the person saves another value that a kept copy holds, the next show of the item holds it 0 times.
- **0107/SC-007:** With 30 agents in 4 projects and 12 items, the view shows 4 groups with the right numbers, each combination of a project and a view kind shows exactly its items, the 3 view kinds together hold each of the 12 items once, and the number next to Needs you stays 12.
- **0107/SC-008:** With the keyboard alone, the person answers 5 items of 3 projects in a row with no other key to select an item in between, and keyboard focus never lands on Accept or Decline by itself (0 of 5). The view in each state of User experience has 0 serious or critical accessibility violations, and at 360, 959, 960, and 1300 CSS px and at 200% zoom the window has 0 sideways scrolling and no clipped text. At 959 and 360 CSS px one region shows, and "Back to the list" puts the focus on the item that was shown (2 of 2). At 960 and 1300 CSS px the list and the detail show together, "Open terminal" puts the terminal in the place of the detail with the list in view, and a show of the same item and of another item brings the detail back (2 of 2).
- **0107/SC-014:** With 5 confirmation items waiting, 5 double clicks on Accept decide exactly 5 items, one for each double click; with 5 other items, 5 double clicks on Dismiss remove exactly 5.
- **0107/SC-015:** With one Markdown and one HTML document, at 360 and 1500 CSS px, light and dark, "Full screen" and "Close" each work with the mouse and with the keyboard: the document covers the whole app window, 0 actions of the item can be reached, the focus is on the action after each change, a close without a scroll in between shows the line that was at the top of the document before, 0 further reads of the document happen, and there are 0 serious or critical accessibility violations (8 of 8). From a click into a document with 100 links, at most 2 presses of Tab reach "Close". The headless Chromium of the browser tests has one more stop of its own, so the test there presses Tab 3 times. A newer report and an item that leaves each close it with the notice (2 of 2).
- **0107/SC-009:** Of 10 answers and 10 decisions on an item that a newer report or request replaced after the person showed it, 20 are refused with "the item changed", 0 answers are typed, 0 actions run, and 10 answer texts stay in the field.
- **0107/SC-010:** Of 10 picks of a choice, 10 fill the answer field and 0 send anything; a pick with 5 typed words in the field keeps the 5 words. Of 5 sends that follow, 5 agents get the content of the field.
- **0107/SC-011:** A Markdown document of 1 MiB that is one table of 20,000 rows, a Markdown document of long runs of `[`, `*`, and `>`, and an HTML document with 10,000 nested elements and heavy styles are shown: the question and the actions show within 1 second, and each action answers within 1 second, also while the document loads (3 of 3). After the app is ended while a document draws and started again, that document draws only after "Show the document". A document that the window ends after 3 seconds with "The document cannot be shown" (FR-006) counts as shown when the question and the actions meet these times.
- **0107/SC-012:** Of 5 accepted reports and 5 accepted requests with a document, 10 record entries hold the file name, the size, and the fingerprint, the entry of the person's answer or decision holds the same fingerprint (10 of 10), and a known phrase of the documents shows 0 times in the record, the notifications, and the terminals.
- **0107/SC-013:** The next briefing of a CEO, a team lead, and a member with default texts names the document, its endings, its size limit, and the choices with their limits (3 of 3), in a text within the limits of today.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A report has only its text. | Empty | As before; no document area and no choices (PB-3, FR-006). |
| The file has 0 bytes, or a report names an empty list of choices. | Empty | The file: refused (FR-002). The empty list: accepted as no choices (FR-007). |
| A name such as `plan.md.txt`, `page.htm`, or `REPORT.HTML`. | Boundary | The last ending decides: the first two are refused, the third is accepted (FR-001, FR-002). |
| A replaced secret value makes the kept copy larger than 1 MiB. | Boundary | Refused as too large when the document is taken. A secret that the person saves later can make a kept copy larger; it stays, and the office total counts it (FR-002, FR-004). |
| A choice has 81 characters, or a report has 5 choices or two equal ones. | Invalid | Refused with the rule (FR-007). |
| A choice holds a line break, an escape character, or a right-to-left override. | Invalid | It shows in visible form on one line and goes into the answer field in that form (FR-004). |
| The file is a link inside the folder to a file inside the folder. | Boundary | Accepted; the ending of the named path and the file behind it both follow the rules (FR-002). |
| The file is a link to the data folder of the office, or to a file outside the folder. | Unauthorized | Refused with the fixed reason of its rule (FR-002). |
| A part of the path is swapped while the office reads. | Concurrent | The office decides on the file that it opened, not on its name, and refuses when that file breaks a rule (FR-002). |
| The agent writes the file while the office copies it, or it grows over the limit. | Concurrent | The kept copy is what the office read, or the request is refused as too large. The label names the time of the copy (FR-001, FR-002). |
| The agent changes or deletes its file after the request. | Concurrent | The preview stays (FR-001). |
| The disk is full. | Failure | Refused with the storage rule; no item and no part of a copy stay (FR-002). |
| The background server stops between the keeping of the copy and the making of the item. | Failure | At the next start, a copy without an item is removed. An item never shows a part of a document (FR-003). |
| The kept copy is damaged or was deleted by hand. | Failure | "The document is missing" or "The document cannot be shown"; the person can still answer or decide (FR-006). The next change of a secret removes a damaged copy and does not fail on it (FR-004). |
| The document has a self-refresh, a link that looks like Accept, or a form that asks for a password. | Unauthorized | Nothing happens on any use. The border, the author, and the line about its buttons show outside the frame (FR-005). |
| The document has a huge table, a very long line, or thousands of nested elements. | Failure | It scrolls inside its area. The question and the actions stay usable (FR-005, FR-006, SC-011). |
| An agent sends many reports with documents. | Failure | The limit of reports refuses the 6th in 60 seconds (0015/FR-006), and each accepted one replaces the document before it. |
| An agent sends many requests with documents. | Failure | At most 10 are open (0074/FR-005). One agent holds at most 11 documents, about 11 MiB. |
| Another agent asks for the document, or an agent without the right to ask for the confirmed action names one. | Unauthorized | No request of an agent gives a kept copy (FR-003). The second is refused for its role, and no file is read (FR-002). |
| Two windows show the same item, and one answers or decides. | Concurrent | The other shows that the item is gone or that an answer waits, and its own answer or decision is refused (FR-011, 0055/FR-002). |
| The person writes an answer while a newer report comes. | Concurrent | The text stays, the old question and document stay in view with the notice, and Send is refused with "the item changed" (FR-011). |
| A bell or another event changes the latest event of the shown item. | Concurrent | The document stays, because it belongs to the report. An answer follows 0055/FR-002. |
| The agent of the shown item stops, is archived, or is deleted. | Concurrent | The item leaves as 0008/FR-005 says; the window says that it is gone (FR-011). |
| The person opens the agent or uses the jump before reading the document. | Boundary | Through the jump or another route, the item of a question and its kept copy stay (0008/FR-004); every other item and its kept copy go, as today (PB-1, FR-003); the file of the agent stays in its folder, and the action record names it. Through "Open terminal" of the detail, both stay (0008/FR-004). |
| An agent is selected, and the person opens the Needs you view. | Boundary | The detail takes the place of the agent region. The agent keeps running, and its item stays. An event of that agent notifies, because its terminal does not show. After the view closes, the agent region shows that agent again (FR-009). |
| The window gets narrower than 960 CSS px while a detail shows. | Boundary | The detail stays, with the answer text, and "Back to the list" appears (FR-009). |
| The person changes a filter so that it hides the shown item. | Boundary | The detail and the answer text stay until the person shows another item (FR-008, FR-009). |
| The last item of the chosen project leaves. | Empty | The filter stays, and the view says how many items it hides or that no agent needs the person (FR-008). |
| The person saves a secret after the copy was made. | Boundary | The kept copy, the file name, and the choices are rewritten with the placeholder before the secret changes (FR-004). |

### Assumptions

- **0107/A1:** "Floor" in the wish means a project. Since 0032 a floor of the Office view is one team, so this change uses the word project on the screen.
- **0107/A2:** A document has at most 1 MiB, more than the 512 KiB of the files view (0016), because a report can hold its pictures as data, and these make it large. The limits are fixed, not settings.
- **0107/A3:** The office total stays at 100 MB. One agent can hold at most about 11 MiB, so no single agent can fill it. When it is full, an agent can still send the report without the document.
- **0107/A4:** The existing cap of 10 open confirmation items per agent (0074/FR-005) is enough, so this change adds no other cap.
- **0107/A5 (known limit):** A value in another writing, such as an encoded one, is not found. A store that cannot be opened when the copy is made leaves the values that the office does not know in the copy, until the next change of a secret.
- **0107/A6:** Hidden or reordered text inside a document is possible, as in the files view (0039). The question, the action, and the targets come from outside the frame, so the person decides on those.
- **0107/A7:** A `done` report ends a temp and removes its item, so the person would never see its document. The office refuses it and says so. A temp sends its document with an `info` report for the person first.
- **0107/A8:** A pick of a choice is a help for typing. It replaces the line "Quick replies, buttons with fixed answers" of the 0055 Out of scope only this far.
- **0107/A9:** After an answer, focus goes to the Answer action of the next item, as in 0055, and now also the detail of that item shows. The order of the list is the order of the project groups, not the queue order.
- **0107/A10:** The hidden private folder of 0080 keeps the kept copies from agent sessions. Where the OS cannot hide it, the limits that 0080 names hold here too.
- **0107/A11:** 0106 also changes the briefing (0068). FR-013 adds words to the lines that are there when this change ships, so the two can ship in either order.
- **0107/A12 (decided for the owner, who can change it):** The layout is the list with the detail beside it, in the room of the agent region (Clarifications). The other form was one column in which each item opens in its place.
- **0107/A13:** The three view kinds and their table are a default of this spec. They change only what the filter shows.
- **0107/A15 (decided by the writer, the owner can change it):** "Open terminal" in the detail, a switch to the Terminal tab, and the restore of the last view keep an item that holds a report, with or without a document, so that a look does not delete what the person has not decided on. The jump shortcut and the other routes remove it as today, except a question, which stays until it is answered (0008/FR-004).
- **0107/A14:** A hard link to a file of the data folder is not recognised, as for an attachment (0105/A5).

### Out of scope

- A document in a report to a parent agent, in a directive, or in an answer of the person.
- More than one document per item, other file types, pictures as own files, and links that work in the preview.
- A document written inside the request, or taken from an attachment of a card.
- A history of past documents, a search, a comparison of two versions, a save of the document, and a print.
- The text of a question that a CLI shows on its screen, and an answer to it from Needs you.
- Answers or decisions for several items at once, and a standing approval.
- A change of the short Needs you list, of the banner of the agent region, or, but for a question (0008/FR-004, 0008/FR-007), of the jump shortcut or of the rule that an open removes the item.
- A Needs you view with the list, the detail, and a terminal at the same time.
- Kept copies in the office backup.
- Split: proposed `needs-you-documents` (FR-001 to FR-007 and FR-011 to FR-013, with US1, US2, and US4), then `needs-you-one-screen` (FR-008 to FR-010, with US3); kept as one, because the wish is one screen and the request asks for one spec. The 13 requirements are over the usual ten, and the user can still ask for the split before approval.

## Change 0111: Faults of the Linux desktop app in daily use

### Intent

A run of the app on a Linux desktop showed three faults. A click on a system notification opens the agent, but the window stays behind the others, and the question of the agent leaves Needs you although nobody has seen it. Attach opens a file dialog that is not the one of the desktop. And a language that the person chose but did not save is lost without a word. This change repairs them.

### Terms

| Term | Meaning |
|---|---|
| Notification click | A click on the body of a system notification that names an agent. |
| Portal | The service of a Linux desktop that shows its own file dialog for an app (XDG Desktop Portal). |

### Requirements

- **0111/FR-001:** WHERE the app runs on Linux, WHEN the person clicks on a system notification that names an existing agent, THE SYSTEM SHALL open that agent and bring the window of the app to the front, also from the minimized state, with the permission that the desktop gives for this click. IF the desktop gives none or refuses it, THEN THE SYSTEM SHALL still open the agent and ask for the attention of the person as the desktop offers it. IF the agent of the notification no longer exists, on any system, THEN THE SYSTEM SHALL bring the window to the front, show the Needs you view, and say there as text, until another view shows, that the agent is gone or archived. A click that starts the app waits for the first list of the agents. (modified by a repair of the notifications)
- **0111/FR-002:** WHERE the app runs on Linux with a portal that offers a file dialog, WHEN the person activates Attach, THE SYSTEM SHALL show the file dialog of the portal. IF no such portal answers within 2 seconds at the start of the app, THEN THE SYSTEM SHALL show the file dialog that it shows today. The programs that the app starts SHALL NOT take over this choice.
- **0111/FR-003:** WHILE the chosen agent language is not the saved one, THE SYSTEM SHALL say beside Save that the choice is not saved.
- **0111/FR-004:** WHERE the app runs on Linux, IF a system notification cannot be shown, or the desktop does not answer within 5 seconds, THEN THE SYSTEM SHALL say so once as text in the Needs you view, with the reason, until a notification shows again. The text is no item and does not count in "Needs you". IF the message bus of the session announces more than one address, THEN THE SYSTEM SHALL try them in their order. (added by a repair of the notifications)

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
- 0107-needs-you-documents - 2026-12-27 - modified 0008/FR-002, 0008/FR-003, 0008/FR-004, 0008/FR-007, and 0008/SC-002, and, in other capabilities, 0007/FR-007, 0015/FR-001, 0015/FR-003, 0026/FR-012, 0033/FR-004, and 0074/FR-005
- 0111-linux-hands-on-faults - 2026-12-27 - modified 0008/FR-004, and, in other capabilities, 0003/FR-009 and 0022/PB-2
- 0093-question-on-screen - 2026-12-22 - modified 0008/FR-002 and 0055/A7; its own requirements are in [A question on the screen](../screen-question/SPEC.md)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
