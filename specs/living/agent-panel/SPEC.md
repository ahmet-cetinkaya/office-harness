# Agent panel

## Intent

One panel lists every agent of every project with its status, last output, and task line, and gives the shortcuts, the notifications, and the switcher around that list. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0003-panel-practicality](../../changes/archive/0003-panel-practicality/SPEC.md)
- [0011-task-line](../../changes/archive/0011-task-line/SPEC.md)
- [0031-window-regions](../../changes/archive/0031-window-regions/SPEC.md)
- [0053-pi-agent-kind](../../changes/archive/0053-pi-agent-kind/SPEC.md) (modifies 0047/FR-001 only; its other entries are in [Server and terminal](../server-and-terminal/SPEC.md))
- [0091-workspace-references](../../changes/archive/0091-workspace-references/SPEC.md) (modifies 0031/FR-005 only; its other entries are in [Workspace tab and line references](../workspace-references/SPEC.md))

0031, 0032, and 0033 shipped together; their QA report is [qa-report.md](../../changes/archive/0031-window-regions/qa-report.md).

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none in this file. 0031 removed 0008/FR-010, which is in the [Needs-you queue](../needs-you-queue/SPEC.md).
- Since 0031, the terms "the panel", "the agent list", "the office scene", and "the agent whose terminal is open in the focused window" have new meanings, which the Terms of Change 0031 in [Agent panel](SPEC.md) give. An older entry that keeps its text is to be read with them.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0003/FR-002 | 0011 | Change 0003, Requirements |
| 0003/FR-006 (in part) | 0007, 0015, 0022, 0095 | Change 0003, Requirements |
| 0003/SC-004 | 0022, 0095 | Change 0003, Success criteria |
| 0003/FR-008 | 0005, 0031 | Change 0003, Requirements |
| 0003/FR-009 | 0111 | Change 0003, Requirements |
| 0003 Key entities, Notification | 0025 | Change 0003, Key entities |
| 0003 Key entities, Last view | 0005, 0031, 0070 | Change 0003, Key entities |
| 0031 Key entities, Last view | 0070 | Change 0031, Key entities |
| 0031/FR-005 | layout fix after 0031 shipped (#206), 0068, 0079, 0091 | Change 0031, Requirements |
| 0031/FR-001 | 0040, 0042, 0049 | Change 0031, Requirements |
| 0031/SC-001 | 0040, 0049 | Change 0031, Success criteria |
| 0031/SC-005 | 0049 | Change 0031, Success criteria |
| 0031 Terms, Middle view; 0031/A6 | 0049 | Change 0031, Terms and Assumptions |
| 0011/PB-2 | 0052 | Change 0011, Preserved behaviors |
| 0047/FR-001 | 0053 | Change 0047, Requirements |

Changes of other capabilities that this file names:

- 0002, 0052: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0012: [Directive delivery](../directive-delivery/SPEC.md)
- 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0022: [Idle sleep](../idle-sleep/SPEC.md)
- 0088, 0095: [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0005, 0032: [Office scene](../office-scene/SPEC.md)
- 0042, 0049: [Settings and About](../settings-and-about/SPEC.md)
- 0051, 0070: [Office isometric](../office-isometric/SPEC.md)
- 0027, 0029: [Task board](../task-board/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)
- 0017: [Leftover processes and ended commands](../process-cleanup/SPEC.md)
- 0025: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0068: [Agent briefing](../agent-briefing/SPEC.md)
- 0091: [Workspace tab and line references](../workspace-references/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0036: [Keyboard shortcuts](../keyboard-shortcuts/SPEC.md)
- 0040: [Organization view](../organization-view/SPEC.md). Since 0040, "the Agents view", "the agent list", "a row of the Agents view", "the hierarchy view", and "the Team view" mean the Organization view or an agent row of its tree.

## Change 0003: Panel practicality

### Intent

The owner named switching and searching between agents as his main problem: other tools make him walk through a scene or open many windows to find an agent and its result. This change makes the desktop app one panel in which he sees every agent of every project, opens any agent's terminal in one step, switches projects in one step, and gets a notification when an agent finishes or needs him. Opening the app shows the office where he left it. This change covers R1 and R9 of `docs/PRD.md`.

### Requirements

- **0003/FR-001** (US1): THE SYSTEM SHALL show the agent list, the agent terminals, and the agent details in one window, without a separate window per agent or per project.
- **0003/FR-002** (US1): THE SYSTEM SHALL show, in one list, the name, project, status, last output line, and task line of every agent in every project. (modified by 0011)
- **0003/FR-003** (US1): WHERE the office has a hierarchy from 0002, THE SYSTEM SHALL also show each agent's role and team in the agent list.
- **0003/FR-004** (US1, R9 criterion 1): WHEN the user clicks an agent in the panel or presses that agent's keyboard shortcut, THE SYSTEM SHALL open that agent's live terminal.
- **0003/FR-005** (US1, R9 criterion 3): WHEN the user picks one project or "All projects" in the project switcher, THE SYSTEM SHALL show only the agents of that choice.
- **0003/FR-006** (in part) (US3): WHEN an agent exits, fails, changes from `working` to `waiting for input`, rings the terminal bell, is put on hold automatically (0007/FR-008), or sends a report for the person (0015/FR-007), THE SYSTEM SHALL notify the user with the agent's name and the event, EXCEPT that (a) while an unread bell notification of that agent exists, a further bell adds none, and while an unread report notification of that agent exists, a further report adds none; (b) for the agent whose terminal is open in the focused desktop app window, an exit, failure, `waiting for input`, or bell event shows in the notification list as read and sends no OS notification, and exception (b) does not apply to the automatic hold or to a report, because the terminal does not show them; (c) an unprompted change to `waiting for input` (0022 Terms) adds no notification and sends no OS notification; and (d) an exit or a failure of a kept-awake CEO that the office starts again by itself, as 0088/FR-005 says, adds its unread notification and sends no OS notification. (modified by 0007, 0015, 0022, 0095)
- **0003/FR-007** (US2): IF a notification occurs while the desktop app is closed, THEN THE SYSTEM SHALL show it as unread when the app opens.
- **0003/FR-008** (US2): WHEN the user opens the desktop app, THE SYSTEM SHALL show the current state of the office with the last view, where the last view names the project choice, the selected agent, its agent tab, and the last of the Office view and the Agents view that showed, and SHALL show that middle view, that agent, and that agent tab. Steps 1 and 6 of the 0003 Flow and 0003/SC-006 read "the last view" in this meaning. (modified by 0005, 0031)
- **0003/FR-009** (US2): WHEN the user opens a notification, or opens the terminal of an agent that has unread notifications, THE SYSTEM SHALL show those notifications of that agent as read. WHEN a click on a system notification opens the agent WHILE the window of the app has no focus, THE SYSTEM SHALL show them as read only once the window has the focus and still shows that agent. (modified by 0111)

FR-002 states R9 criterion 2. FR-006 notifies only for the four events it lists: a status change that the user caused (`stopped`) and `interrupted` after a server restart notify nobody.
Later additions to the shortcuts and the events (recorded 2026-11-23; no requirement of this spec changed). The fixed shortcuts are `Ctrl+Shift+F1` to `Ctrl+Shift+F10` here. [Change 0008](../needs-you-queue/SPEC.md) added `Ctrl+Shift+F11` (jump to the agent that needs you), and change 0007 added `Ctrl+Shift+H` (the office hold). The server holds 12 reserved shortcuts in all (`RESERVED_SHORTCUTS` in `src/modules/agent/domain/src/value_objects/settings.rs`). [Change 0007](../hold-and-limits/SPEC.md) (FR-008) added the notification event `auto_hold` to the four events of FR-006, so the server then knew five. Later changes added more, and `NotificationEvent` in `src/modules/notification/domain/src/enums/notification_event.rs` now holds 11 events. [Change 0008](../needs-you-queue/SPEC.md) added the Needs you queue. It is a separate queue with its own requests and event, not a notification event. Changed by 0017: the notification event `leftover_kept` is added; see `specs/changes/archive/0017-orphan-sweep/contracts/sweep-protocol.md`. Changed by 0020: the notification event `temp_ended` is added; see `specs/changes/archive/0020-temporary-agents/contracts/temp-protocol.md`. Changed by 0037: the notification event `definition_changed` is added, so `NotificationEvent` holds 12 events; see [the agent definition spec](../agent-definition/SPEC.md).

This change modified: 0001/FR-017. The final text is under [Change 0001](../server-and-terminal/SPEC.md), Requirements.

### Preserved behaviors

- **0003/PB-1:** Closing the desktop app keeps every agent running and recording its output (0001/FR-019).
- **0003/PB-2:** office-harness sends no office data outside the user's machine; notifications are local to the machine (0001/FR-005).
- **0003/PB-3:** Every desktop app action is available from the keyboard, including the actions that this change adds (0001/FR-028).
- **0003/PB-4:** Every status shows as text, never color alone, in the agent list too (0001/FR-014).
- **0003/PB-5:** The loading, server-not-reachable, and not-authorized states of 0001 still show before the panel (0001/FR-026, 0001/FR-027).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Agent (extends 0001) | One agent CLI that office-harness runs. | last output line | As in 0001. |
| Notification | An event that the user must see. | agent (optional), schedule (optional), event (`exited`, `failed`, `waiting for input`, bell, and the events that later changes add, a schedule run result and missed runs of 0025 included), time, read or unread | Belongs to the office. Refers to one agent, or to one schedule of 0025 and to its target while the target exists, or, for the missed runs of one minute (0025/FR-006), to no agent and no schedule. (modified by 0025) |
| Last view | Where the user was when the desktop app closed. | project choice, selected agent, agent tab, last middle view (Office or Agents), `scene_check` (an object with `result`, `reason`, and `app_version`) | One per desktop app on the machine. The open view tabs are not kept (0031/A4). `scene_check` is stored on this computer; a value that is missing or not known reads as not checked. A style value that an earlier version stored is ignored and left out at the next store (0070/FR-001). (modified by 0005, 0031; extended by 0051; modified by 0070) |

### Success criteria

- **0003/SC-001:** With 30 agents across 3 projects that run at the same time, the agent list in one window shows all 30, and each status change and each change of the last output line shows in the list within 2 seconds.
- **0003/SC-002:** From the panel, the user opens any agent's live terminal with 1 click or 1 shortcut, and the terminal shows live output within 1 second.
- **0003/SC-003:** The user switches from one project to another, or to "All projects", with 1 action.
- **0003/SC-004:** While the desktop app runs, the user gets a notification within 10 seconds after an agent exits, fails, rings the bell, or makes a prompted change to `waiting for input` (that is, within 10 seconds after the quiet period ends), except as 0003/FR-006 (a) to (d) say. (modified by 0022, 0095)
- **0003/SC-005:** After the desktop app was closed while 3 agents changed status, 100% of those notifications show as unread on reopen.
- **0003/SC-006:** When the user opens the desktop app, the panel shows the last view within 3 seconds.
- **0003/SC-007:** With 30 agents running, a user finds the agent that waits for him and types into its terminal within 10 seconds of the notification.

## Change 0011: Task line per agent

### Intent

The PRD asks "what is each agent doing now?". The agent list of 0003 shows each agent's status and last output line, but not what the agent was asked to do. This change adds one short line per agent with the last task the office gave it: the text of the last directive it received, or a task text the user set, with how long ago it was given. The line comes only from text the office itself sent or the user typed, never from the CLI's output, so it is labelled as the task given, not as what the agent does now. This change amends the approved change 0003.

### Terms

| Term | Meaning |
|---|---|
| Agent, new task, action record | As defined in 0001. |
| Directive | As defined in 0002. |
| Agent list | As defined in 0003. |
| Task text | The last task the office gave an agent: the text of the last directive it received, or the text the user set. |
| Receives (a directive) | The office has entered the directive into the agent's terminal (0002/FR-010). A directive that the office refuses is not received. |
| Task line | The task text as shown in the agent list: its first line, shortened, with its age. |

### Requirements

- **0011/FR-001** (US1): THE SYSTEM SHALL show, for each agent with a task text, a task line with the first line of the task text, up to 80 characters followed by an ellipsis when shortened, and the time since the task text was set, labelled as the task given.
- **0011/FR-002** (US1): WHEN an agent receives a directive, THE SYSTEM SHALL set the agent's task text to the directive's text and its time to the time of the directive.
  - Amended by 0012 (`specs/changes/archive/0012-safe-directive-delivery/SPEC.md`): an agent receives a directive when the office submits it, text and Enter. A directive that waits in the queue, is withdrawn, or is left unsubmitted does not set the task text (0012 PB-3).
- **0011/FR-003** (US2): WHEN the user sets, edits, or clears an agent's task text in the agent's details, THE SYSTEM SHALL apply that text and record the change in the action record with the user as actor. IF the text has more than 8,192 characters, THEN THE SYSTEM SHALL refuse it and name the limit.
- **0011/FR-004** (US1): WHEN a new task starts on an agent, THE SYSTEM SHALL clear the agent's task text.
- **0011/FR-005** (US1): THE SYSTEM SHALL show the full task text in the agent's details.
- **0011/FR-006** (US1): THE SYSTEM SHALL show the task line and the task text without applying any control character or terminal escape code in them.
- **0011/FR-007** (US1): THE SYSTEM SHALL NOT change an agent's task text from the agent's terminal output or window title.

This change modified: 0003/FR-002 (the list now shows the task line: "THE SYSTEM SHALL show, in one list, the name, project, status, last output line, and task line of every agent in every project."). The final text is under Change 0003, Requirements.

Modified by later changes: none.

### Preserved behaviors

- **0011/PB-1:** A directive is entered into the target's terminal as before (0002/FR-010); the task text only shows it, and the office types nothing more into the CLI.
- **0011/PB-2:** A new task starts a new CLI session as before (0001/FR-024), and continuing a previous session (0001/FR-025) keeps the task text, except when the session that is reopened is a task session: then the task text becomes the last submitted text of that task (0052/FR-009). (modified by 0052)
- **0011/PB-3:** The office reads no CLI prompt or title and writes nothing to a CLI's configuration (0001/FR-021).
- **0011/PB-4:** Status and the last output line show as before (0003/FR-002, 0001/FR-014), as text, never color alone.
- **0011/PB-5:** Every desktop app action that this change adds, including setting the task text, is available from the keyboard (0001/FR-028).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Agent (extends 0001) | One agent CLI that office-harness runs. | task text, task text time, source (directive or user) | As in 0001. Kept across restarts (0001/FR-003). |

### Success criteria

- **0011/SC-001:** Within 2 seconds after a directive, the target's row shows the directive's first line, up to 80 characters, and its age.
- **0011/SC-002:** While an agent prints output and changes its window title for 5 minutes, its task line changes 0 times except for its age.
- **0011/SC-003:** A task text with newlines and terminal escape codes shows as one line in the row with 0 applied codes.
- **0011/SC-004:** After a new task starts, 100% of affected agents show no task line until the next directive or user edit.
- **0011/SC-005:** After a restart of the background server, 100% of task texts and their ages are the same as before.

### Notes from Deviations

- **Concurrency test size.** The test for two directives at once sends 3 directives, because the per-target limit is 3 per 60 seconds.
- **Action record label.** The action record shows the `task_text` kind as "Changed the task text", in the style of the other labels.
- **Control characters in `visibleText`.** The line feed is kept (it only breaks the line); `taskLine` cuts at it, and the details wrap it. The check for C0, DEL, and C1 uses the `\p{Cc}` property class, because the linter refuses control characters in a regular expression.
- **One order for a stored text and its event.** A shared `TaskOrder` orders a directive's stored text and its `agent.task` event against a user edit, so clients see the events in the order the texts were stored (`agent.task.set` and `agent.new_task` take it too). A row runs its one-minute age clock only while it has a task. An open task editor says so when the task text changes under it; the draft stays and Save still replaces the new text.
- **None of the notes defers or changes a requirement.**

## Change 0031: Window regions

### Intent

Today the desktop app shows the agent list or the office scene, and an agent's terminal takes the place of what the user looked at. The owner chose a new layout on 2026-11-28: one window with a navigation column on the left, the chosen view in the middle, the selected agent on the right, and a small status bar at the bottom. The office is the default view in the middle, so the user sees the office and one agent's terminal at the same time, and every view of the app is one action away. This change moves every existing function into these regions and adds no new agent action.

### Terms

| Term | Meaning |
|---|---|
| Agent, status, project, CLI, desktop app | As defined in 0001. |
| Role, team, CEO, team lead, member | As defined in 0002. |
| Needs you, item, wait time, jump shortcut | As defined in 0008. |
| Window | The one desktop app window of 0003/FR-001. Where an earlier spec says "the panel", it means the window. |
| Navigation region | The column at the left edge of the window. It lists the middle views and the short Needs you list. |
| Middle region | The area between the navigation region and the agent region. It shows one middle view at a time. |
| Middle view | One of: Office (the office scene of 0005, drawn as 0032 says), Agents (the agent list of 0003), Needs you (the queue of 0008), Tasks (the board of 0027), Team (the hierarchy view of 0002/FR-004), Templates (the templates of 0009), Temps (the temps view of 0020/FR-009), Schedules (the schedules view of 0025), Notifications (the notification list of 0003/FR-006), Settings (the office settings, the idle sleep of 0018 and, in its Safety group, the hold and the limits of 0007 included, 0049), and About (0042). Where an earlier spec says "the agent list", it means the Agents view. Where it says "the office scene" or "the scene", it means the Office view. |
| View tab | A tab above the middle region for one open middle view. |
| Agent region | The column at the right edge of the window. It shows the selected agent. |
| Agent tab | One of the three tabs of the agent region: Terminal, Details, and Settings. The files of an agent open in a workspace tab of the middle region (0091). |
| Selected agent | The agent that the agent region shows. A window has one selected agent or none. |
| Open an agent | Make an agent the selected agent and show its terminal with keyboard focus (FR-004). |
| Select an agent | Make an agent the selected agent without opening it: keyboard focus stays where it is (FR-004). |
| Agent whose Terminal tab shows in the focused window | The selected agent, while the agent region shows on the Terminal tab and the window has the system focus. At a width where one region shows at a time (0033), and while a card page shows (0104), this holds only while the agent region shows. Where an earlier spec says "the agent whose terminal is open in the focused window", it means this agent. |
| Short Needs you list | The Needs you items in the navigation region, in a short form. The Needs you view keeps the full form of 0008/FR-002. |
| Status bar | The line at the bottom edge of the window. |
| Last view | As defined in 0003, with the attributes that Key entities gives. |

The window replaces the panel (0031). The meanings below apply wherever an earlier requirement of any living spec says "the panel", "the agent list", "the office scene", or "the agent whose terminal is open in the focused window".

- This change gives four terms of earlier changes a new meaning (Terms): "the panel" is the window, "the agent list" is the Agents view, "the office scene" is the Office view, and "the agent whose terminal is open in the focused window" is the agent whose Terminal tab shows in the focused window. With these meanings, these requirements keep their text and need no change: 0003/FR-001, 0003/FR-004, 0003/FR-005, 0003/FR-006 (exception (b)), 0003/SC-002, 0003/SC-006, 0005/FR-005, 0008/FR-009 ("in either view" now means "whatever middle view shows"), 0027/FR-001 and 0027/SC-001 (the user opens the board with one action from the Tasks row or the Tasks tab and leaves it with one action for any other middle view), and 0029/FR-007 (the project choice of the board view is the project switcher above the middle view). The 0008 edge case "an attention event occurs for the agent whose terminal is open in the focused window" uses the same meaning: such an event adds no item.
- 0017/FR-007 keeps its text. Its message, that the office ends processes left from the last run, shows in the status bar, beside the state of the background server (FR-006), and in the "Resume interrupted" dialog as before.

### Requirements

- **0031/FR-001** (US1): THE SYSTEM SHALL show a navigation region with one row for each middle view, in the fixed order Office, Organization, Needs you, Tasks, Templates, Temps, Schedules, and, apart at the bottom of the region, Notifications, Settings, and About (0042), each row with the view's name as text, the Organization row with the number of agents in the project choice, the Needs you row with the number of items, the Notifications row with the number of unread notifications, each number as text, and the Settings row with "On hold" as text WHILE the office is on hold; and, below the rows, a small "Support the project" link that opens the support page in the system browser (0042/FR-013); and WHEN the user activates a row, THE SYSTEM SHALL show that middle view. (The Agents row and the Team row are gone. The Organization view replaces both, 0040.) (modified by 0040, 0042, and 0049; 0049 took the Safety row out and moved its content into Settings)
- **0031/FR-002** (US3): WHILE Needs you has items and the navigation region shows its rows with labels (not in the icon layout of 0033/FR-004), THE SYSTEM SHALL show in the navigation region a short Needs you list, with the items grouped by latest event in the order of 0008/FR-003, each group under a heading with the group's name and its number of items, no heading for a group with no items, and each item with the agent's name and its wait time as text and with the agent's project and the latest event in its accessible name; WHILE Needs you has no items, THE SYSTEM SHALL say there that no agent needs the user; and WHEN the user activates an item, THE SYSTEM SHALL open that agent.
- **0031/FR-003** (US2): WHEN the user shows a middle view, THE SYSTEM SHALL show a view tab for it above the middle region, keep the view tabs in the tab order (0082/FR-007), which is the order of the navigation region until the user moves a tab, give every view tab except Office a close control, show above the middle view its name, the project switcher of 0003/FR-005 for the Office, Agents, and Tasks views (the board filter of 0029), and the search for an agent by name for the Office and Agents views; and WHEN the user closes the view tab of the middle view that shows, THE SYSTEM SHALL show the Office view. (modified by 0082)
- **0031/FR-004** (US1): WHEN the user opens an agent by a click or Enter on its row or desk, by a short Needs you item, by its agent shortcut, by the switcher, by the jump shortcut, or by "Next that needs you", THE SYSTEM SHALL make it the selected agent, show it in the agent region on the Terminal tab with keyboard focus in its live terminal, keep the middle view that shows and the project choice, and, WHILE the middle view shows the agent's row or desk, show the row or desk as selected and scroll it into view; and WHEN the user presses Space on an agent's row in the Agents view or on its desk in the Office view, THE SYSTEM SHALL select the agent, show it in the agent region on the agent tab that shows, and keep keyboard focus on the row or desk.
- **0031/FR-005** (US1, US3): WHILE an agent is selected, THE SYSTEM SHALL show in the agent region a header on one row with the agent's name, its status as text, and the hold and stop actions that the agent has today (0007, 0001), and, for an agent that is not archived, the "Files" action that shows its workspace tab (0091/FR-001); WHILE the agent has a Needs you item, a banner on one row with the wait time, the latest event, and a Dismiss action (0008/FR-004); WHILE its tray holds a reference, the tray bar of 0091/FR-006; and the agent tabs Terminal (the live terminal of 0001, with a line that names the agent that receives the typing and the current focus shortcut), Details (a line with the program of its command, its project, its role and parent, and its working folder, then the details of 0003 and 0011, then the briefing section of 0068/FR-005), and Settings (the agent definition of 0001, the persona of 0068/FR-006, and the system prompt with Expert mode of 0079/FR-004); and WHILE no agent is selected, THE SYSTEM SHALL ask the user there to select an agent and, WHILE Needs you has items, offer "Next that needs you". (modified after 0031 shipped, #206: the line with the program, project, role and parent, and working folder moved from the header into the Details tab, so that the Terminal tab grows from 572 to 692 CSS px at 1440x900; modified by 0068: the Details tab gains the briefing section and the Settings tab the persona; modified by 0079: the Settings tab gains the system prompt field group; modified by 0091: the Files agent tab is gone, and the header gets the "Files" action and the tray bar, so the file view opens as a workspace tab of the middle region, see [Workspace tab and line references](../workspace-references/SPEC.md))
- **0031/FR-006** (US3): THE SYSTEM SHALL show a status bar with, as text, the name of the machine that runs the office, the state of the background server, which says while the sweep of 0017 runs that the office ends processes left from the last run (0017/FR-007), the number of agents of the office, the number of Needs you items, and whether the office is on hold (0007), and, as shortcut hints, only app shortcuts that exist with their current keys, and SHALL show each change of these values within 2 seconds.

### Preserved behaviors

- **0031/PB-1:** The Agents view keeps every function of the agent list: the name, project, status, last output line, task line, role, and team of each agent (0003/FR-002, 0003/FR-003, 0011/FR-001), the agent shortcuts and the switcher (0003 A1), and the project switcher (0003/FR-005).
- **0031/PB-2:** Every view keeps its behavior, and only its place changes: Needs you (0008/FR-001 to 0008/FR-009), the board (0027, 0028), the hierarchy view (0002/FR-004), the templates (0009), the temps view (0020/FR-009), the schedules view (0025), the notifications (0003/FR-006, 0003/FR-007, 0003/FR-009), the hold and the limits (0007), and the file view (0016).
- **0031/PB-3:** Idle sleep stays one office setting (0018/FR-001) and shows under Settings. The Settings tab of an agent shows no idle sleep field.
- **0031/PB-4:** While a terminal has keyboard focus, every key goes to the CLI except the app shortcuts of 0001/FR-017 as modified by 0008. This change adds no shortcut to that list.
- **0031/PB-5:** The loading, server-not-reachable, and not-authorized states of 0001 show before the regions (0001/FR-026, 0001/FR-027, 0003/PB-5).
- **0031/PB-6:** Opening the app, showing a view, or selecting an agent starts, stops, or changes no agent (0005/PB-4), and closing the app keeps every agent running (0001/FR-019).
- **0031/PB-7:** Every status shows as text, never color alone, in every region (0001/FR-014), and every action is available from the keyboard (0001/FR-028).
- **0031/PB-8:** No office data leaves the user's machine (0001/FR-005).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Last view (modified, extends 0003 and 0005) | Where the user left the app. | project choice, selected agent, agent tab, last middle view (Office or Agents), `scene_check` | One per desktop app on the machine, as in 0003 A4. The open view tabs are not kept. `scene_check` has `result` (`available` or `unavailable`), `reason` (`cannot_start`, `too_slow`, or null), and `app_version` (extended by 0051). A style value that an earlier version stored is ignored and left out at the next store (0070/FR-001). (modified by 0070) |

### Success criteria

- **0031/SC-001:** From the Office view, the user shows each of the 10 middle views with 1 action from the navigation region, 10 of 10 times with the keyboard and 10 of 10 times with the pointer, and each view shows its content as before. (modified by 0040 and 0049)
- **0031/SC-002:** With 30 agents running, from the Office view, the user opens any agent with 1 click or 1 key press, its terminal shows live output in the agent region within 1 second, and the Office view stays, in 20 of 20 trials.
  - Measurement note (2026-12-14): the first open of a page does one-time start-up work, so the e2e check times it against a looser bound of 2 seconds, and the 20 trials exclude it. (decided on the owner's behalf; the owner may overturn it)
  - Measurement note (2026-12-16): the page times each open itself, from the time stamp of the click or key press to the first frame that shows the new output line, so the test runner's waits before it sends the input and its polls after are not counted.
  - Measurement note (2026-12-17): on a runner that draws WebGL in software, the page stops for about 1 second in its first scene frames. The e2e check waits for the first scene frames to be drawn and for 1.5 seconds without a frame longer than 250 ms before the first open, so that stop is not counted as the time of an open. The budget, the 20 trials, and the first-open bound stay.
- **0031/SC-003:** Over 20 switches between middle views, the project choice, the search, the selected agent, and its agent tab keep their values 20 of 20 times.
- **0031/SC-004:** With 5 items in 3 groups, the short Needs you list shows 3 headings in the order of 0008/FR-003 with the right counts, and 5 names with their wait times; activating each item opens its agent with keyboard focus in the terminal and removes the item within 2 seconds, 5 of 5 times.
- **0031/SC-005:** In 20 samples taken with All projects chosen while 12 agents change status and 5 items come and go, the number of agents, the number of items, and the hold state in the status bar equal those of the Agents view, the Needs you view, and the Safety group of the Settings view within 2 seconds, 20 of 20 times, and the status bar shows 0 hints for a shortcut that does not exist. (modified by 0049)
- **0031/SC-006:** The jump shortcut, pressed once from each of 5 middle views, opens the top agent in the agent region with keyboard focus within 1 second and keeps the middle view and the project choice, 5 of 5 times.
- **0031/SC-007:** After the user closes the app in 5 different states (middle view, selected agent, agent tab, and project choice), the app opens in that state within 3 seconds, 5 of 5 times; after a close with the Tasks view showing, it opens the last of the Office view and the Agents view that showed.
- **0031/SC-008:** The existing tests of 0003, 0008, 0011, 0016, 0020, 0025, and 0027 pass with only their way into a view changed, and the Settings tab of an agent shows 0 idle sleep fields.
- **0031/SC-009:** With 5 agents with items, selecting each agent with Space while the Details tab shows leaves its item and shows its banner, and switching to its Terminal tab removes the item within 2 seconds, 5 of 5 times. In the focused window, 5 attention events for the agent whose Terminal tab shows add 0 items and send 0 OS notifications, and 5 attention events for the selected agent while its Details tab shows add its item and show its banner within 2 seconds, 5 of 5 times.

### Modified requirements of other capabilities

The final text of each is in the living file of its capability, with a note that 0031 modified it.

| Requirement | Final text is under |
|---|---|
| 0005/FR-001, 0005/FR-006, 0005/SC-005, 0005/SC-006, 0005/PB-2 | [Office scene](../office-scene/SPEC.md), Change 0005 |
| 0008/FR-004 (modified), 0008/FR-010 (removed) | [Needs-you queue](../needs-you-queue/SPEC.md), Change 0008, Requirements |
| 0027/PB-7 | [Task board](../task-board/SPEC.md), Change 0027, Preserved behaviors |

This change modified 0003/FR-008 and the Last view entity of this file; their final text is under Change 0003.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office has no agents. | Empty | The Office view shows its empty state, the Agents row shows 0, and the agent region asks the user to select an agent without "Next that needs you". |
| Needs you has no items. | Empty | The short list says that no agent needs the user, the agent region offers no "Next that needs you", and the jump shortcut says that no agent needs the user (0008/FR-008). |
| The last view names an agent that was deleted while the app was closed. | Boundary | No agent is selected, and the agent region asks the user to select one. |
| The user closed the app while a view other than Office or Agents showed. | Boundary | The app opens the last of the Office view and the Agents view that showed (0003/FR-008, modified). |
| The selected agent is deleted. | Concurrent | US1 scenario 5. |
| An attention event occurs for the selected agent. | Boundary | While its Terminal tab shows in the focused window, the event adds no item, and it shows as read with no OS notification (0003/FR-006). While the agent region shows another agent tab, or the window does not have the system focus, the event adds the item, and the banner shows (FR-005). |
| The user selects an agent that has an item with Space. | Boundary | The item stays, and the banner shows. Switching to the Terminal tab, opening the agent, or Dismiss removes the item (0008/FR-004, modified). |
| The selected agent is not running (`exited`, `failed`, or `stopped`). | Failure | The Terminal tab shows its recent output and takes no typing (0001/FR-016), and keyboard focus goes to the heading of the agent region, which names the agent, as the 0008 note on jump focus says. |
| The project choice hides the selected agent's row and desk. | Boundary | The agent region keeps the agent. |
| The Settings tab has changes that are not saved, and the user opens another agent or another agent tab. | Failure | The window asks whether to discard the changes. Cancel keeps the agent, the tab, and the changes. |
| An agent's name or working folder is too long for the agent region. | Boundary | The text is cut with a visible sign, and the accessible name and the Details tab hold the full text. |
| A middle view has a view tab, and the user activates its navigation row again. | Boundary | The view shows. No second view tab is added. |
| Two windows of the desktop app are open. | Concurrent | Each window keeps its own middle view, view tabs, and selected agent. The last view follows 0003 A4. |
| The server stops, or rejects the token, while the window is open. | Failure, Unauthorized | The states of 0001 show, as today (PB-5). |
| The office goes on hold, or the hold is released. | Boundary | The status bar shows the new hold state as text within 2 seconds (FR-006). |

### Assumptions

- **0031/A1:** Only the Agents, Needs you, and Notifications rows show a count. The design shows a count on the Tasks row as sample data, and no rule for that count exists.
- **0031/A2:** When the user closes the view tab that shows, the Office view shows. The Office view is the default, and this rule is easy to predict.
- **0031/A3:** The navigation rows keep their order, and the user cannot reorder them. The owner's words were read as "arranged in a vertical column", not as "the user can drag them". The "+" tab of the design is left out until a view needs a second tab. (modified by 0082: the user can reorder the view tabs, see [View tabs](../view-tabs/SPEC.md))
- **0031/A4:** The last view keeps only the Office view or the Agents view as its middle view, so 0027/A8 stays. The open view tabs are not kept: a new start shows the Office tab and, when the last middle view is Agents, the Agents tab.
- **0031/A5:** The search for an agent by name is one search for the Office view and the Agents view, because 0005/FR-007 asks for the same result in both.
- **0031/A6:** Notifications, Settings, and About are middle views, not dialogs, so that every view of the app shows in the same place. (modified by 0049: the Safety view is now the Safety group of Settings)
- **0031/A7:** The hold and stop actions in the agent region header are the actions that the agent has today, with the confirmations that they have today.
- **0031/A8:** The status bar names the one machine that runs the office. More than one machine is parked (0006).
- **0031/A9:** The agent region shows the program of the agent's command, not its arguments, so that the line stays short.

## Change 0047: Command presets in the new agent form

This file does not yet hold the other entries of change 0047. The entry below is the final text of 0047/FR-001 as 0066 and 0053 modified it, kept here under its original id. The ship step of 0066 merges its own entries.

### Requirements

- **0047/FR-001** (US1): THE SYSTEM SHALL show a Command preset field directly below the Command field of the new agent form, with the presets Claude Code (program `claude`), Codex (`codex`), Antigravity CLI (`agy`), OpenCode (`opencode`), Pi (`pi`), and Custom, in this order. (modified by 0066 and 0053; 0066 replaced Gemini CLI with Antigravity CLI in its code before 0053 shipped)

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0003-panel-practicality - 2026-11-23
- 0011-task-line - 2026-11-28
- 0052-task-sessions - 2026-12-13
- 0031-window-regions - 2026-12-03
- 0042-about-screen - 2026-12-17 - new capability, folded into [Settings and About](../settings-and-about/SPEC.md); modified 0031/FR-001
- 0049-settings-calm - 2026-12-17 - new capability, folded into [Settings and About](../settings-and-about/SPEC.md); modified 0031/FR-001, 0031/SC-001, 0031/SC-005, 0031 Terms, and 0031/A6
- 0070-isometric-only - 2026-12-14
- 0053-pi-agent-kind - 2026-12-13 (0047/FR-001 only)
- 0091-workspace-references - 2026-12-21 (0031/FR-005 only; its other entries are in [Workspace tab and line references](../workspace-references/SPEC.md))
- 0095-one-notice-for-a-retried-ceo - 2026-12-23 - modified 0003/FR-006 and 0003/SC-004; its own entries are in [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- 0082-view-tab-reorder - 2026-12-18 - new capability, folded into [View tabs](../view-tabs/SPEC.md); modified 0031/FR-003 and 0031/A3
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
- 0111-linux-hands-on-faults - 2026-12-27 - modified 0003/FR-009; its own requirements are in the [Needs-you queue](../needs-you-queue/SPEC.md)
- 0104-task-panel - 2026-12-23 - modified the term Agent whose Terminal tab shows in the focused window; its new entries are in [Task page](../task-page/SPEC.md)
