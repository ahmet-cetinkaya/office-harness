---
status: shipped
shape: full
capability: agent-panel
plan: specs/changes/archive/0031-window-regions/PLAN.md
supersedes: 0003/FR-008 (as modified by 0005), 0005/FR-001, 0005/FR-006, 0008/FR-004, 0008/FR-010, 0005/SC-005, 0005/SC-006, 0005/PB-2, 0027/PB-7
---

# 0031: Window regions

## Intent

Today the desktop app shows the agent list or the office scene, and an agent's terminal takes the place of what the user looked at. The owner chose a new layout on 2026-11-28: one window with a navigation column on the left, the chosen view in the middle, the selected agent on the right, and a small status bar at the bottom. The office is the default view in the middle, so the user sees the office and one agent's terminal at the same time, and every view of the app is one action away. This change moves every existing function into these regions and adds no new agent action.

## Context

- This is the first of three changes of the new layout. They ship in this order: 0031 window regions, [0032 office building](../0032-office-building/SPEC.md) (the new office scene), and [0033 window accessibility](../0033-window-accessibility/SPEC.md) (keyboard moves between regions, reflow, zoom, contrast, and themes). The layout is split into three changes so that each change has ten requirements or fewer. One plan can build all three.
- The owner chose the design on 2026-11-28. The design is not in this repository. This spec states its behavior in text, and the plan adds a fixed copy of the design before it builds the visuals. The drawings of the design use text smaller than 12 CSS px in places. The build follows the spec (0033/FR-005), not the drawing.
- This change extends the capability `agent-panel` ([living spec](../../../living/agent-panel/SPEC.md)). It also modifies requirements of the [office scene](../../../living/office-scene/SPEC.md) and of the [Needs-you queue](../../../living/needs-you-queue/SPEC.md).
- `docs/PRD.md` section 4.1 says: "The panel is the main interface. A later view (R7, R8) opens from the panel and does not replace it." With this change, the rule reads: "The window is the main interface. A later view (R7, R8) opens in the window as a middle view, beside the agent region, and replaces no region of the window." The office scene (R7) is now the default middle view, but it stays one middle view among others, and the terminal of the selected agent stays in view beside it. This change amends that line of the PRD.
- This change gives four terms of earlier changes a new meaning (Terms): "the panel" is the window, "the agent list" is the Agents view, "the office scene" is the Office view, and "the agent whose terminal is open in the focused window" is the agent whose Terminal tab shows in the focused window. With these meanings, these requirements keep their text and need no change: 0003/FR-001, 0003/FR-004, 0003/FR-005, 0003/FR-006 (exception (b)), 0003/SC-002, 0003/SC-006, 0005/FR-005, 0008/FR-009 ("in either view" now means "whatever middle view shows"), 0027/FR-001 and 0027/SC-001 (the user opens the board with one action from the Tasks row or the Tasks tab and leaves it with one action for any other middle view), and 0029/FR-007 (the project choice of the board view is the project switcher above the middle view). The 0008 edge case "an attention event occurs for the agent whose terminal is open in the focused window" uses the same meaning: such an event adds no item.
- 0017/FR-007 keeps its text. Its message, that the office ends processes left from the last run, shows in the status bar, beside the state of the background server (FR-006), and in the "Resume interrupted" dialog as before.
- This change also changes two preserved statements of earlier changes. 0005/PB-2 now reads: "The window is the main interface (`docs/PRD.md` section 4.1, as this change amends it). The Agents view keeps every function of the agent list, and the Office view adds no agent function that the Agents view lacks." Both views open an agent and select an agent without opening it (FR-004). 0027/PB-7 now reads: "When the desktop app opens, it opens the Office view or the Agents view as the last view says (0003/FR-008). The board view is not a last view (0027/A8)."
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| Agent, status, project, CLI, desktop app | As defined in 0001. |
| Role, team, CEO, team lead, member | As defined in 0002. |
| Needs you, item, wait time, jump shortcut | As defined in 0008. |
| Window | The one desktop app window of 0003/FR-001. Where an earlier spec says "the panel", it means the window. |
| Navigation region | The column at the left edge of the window. It lists the middle views and the short Needs you list. |
| Middle region | The area between the navigation region and the agent region. It shows one middle view at a time. |
| Middle view | One of: Office (the office scene of 0005, drawn as 0032 says), Agents (the agent list of 0003), Needs you (the queue of 0008), Tasks (the board of 0027), Team (the hierarchy view of 0002/FR-004), Templates (the templates of 0009), Temps (the temps view of 0020/FR-009), Schedules (the schedules view of 0025), Notifications (the notification list of 0003/FR-006), Safety (the hold and the limits of 0007), and Settings (the office settings, the idle sleep of 0018 included). Where an earlier spec says "the agent list", it means the Agents view. Where it says "the office scene" or "the scene", it means the Office view. |
| View tab | A tab above the middle region for one open middle view. |
| Agent region | The column at the right edge of the window. It shows the selected agent. |
| Agent tab | One of the four tabs of the agent region: Terminal, Details, Settings, and Files. |
| Selected agent | The agent that the agent region shows. A window has one selected agent or none. |
| Open an agent | Make an agent the selected agent and show its terminal with keyboard focus (FR-004). |
| Select an agent | Make an agent the selected agent without opening it: keyboard focus stays where it is (FR-004). |
| Agent whose Terminal tab shows in the focused window | The selected agent, while the agent region shows on the Terminal tab and the window has the system focus. At a width where one region shows at a time (0033), this holds only while the agent region shows. Where an earlier spec says "the agent whose terminal is open in the focused window", it means this agent. |
| Short Needs you list | The Needs you items in the navigation region, in a short form. The Needs you view keeps the full form of 0008/FR-002. |
| Status bar | The line at the bottom edge of the window. |
| Last view | As defined in 0003, with the attributes that Key entities gives. |

## User stories

### US1: See the office and one agent's terminal together (Priority: P1)

The user opens the app and sees the office in the middle. The user opens an agent from the office, from the Agents view, from a Needs you item, or with a shortcut. The agent's terminal shows on the right, and the office stays in view.

**Why this priority:** the owner chose this layout because a terminal must not hide the office. This is the smallest slice that gives the layout its value.

**Independent test:** with 12 agents, the user opens the app and clicks a desk. Within 1 second the agent region shows that agent's terminal with live output, and the Office view still shows in the middle. The user opens a second agent from the Agents view: the agent region shows the second agent, and the Agents view stays.

**Scenarios:**

1. Given the app opens with no last view, When it shows the window, Then the middle region shows the Office view, and the agent region asks the user to select an agent.
2. Given any middle view, When the user opens an agent by a click or Enter on its row or desk, by a short Needs you item, by its agent shortcut, by the switcher, or by the jump shortcut, Then the agent region shows that agent on the Terminal tab with keyboard focus in its terminal, and the middle view does not change.
3. Given an agent is selected, When the user shows another middle view, Then the agent region keeps that agent and its agent tab, and the project choice does not change.
4. Given no agent is selected and Needs you has items, When the user looks at the agent region, Then it asks the user to select an agent and offers "Next that needs you", which opens the agent at the top of Needs you.
5. Given an agent is selected, When it is deleted, Then the agent region says that the agent was deleted, and keyboard focus that was in the agent region moves to the heading of the middle view.
6. Given the Agents view or the Office view, When the user presses Space on an agent's row or desk, Then the agent region shows that agent on the agent tab that shows, and keyboard focus stays on the row or desk.

### US2: Reach every view with one action (Priority: P1)

The navigation region lists every middle view. One click or Enter shows the view in the middle region, with its view tab.

**Why this priority:** the new layout must not lose a function that the app has today (0005/PB-2, as this change states it).

**Independent test:** from the Office view, the user shows each of the 11 middle views with one action from the navigation region, with the keyboard and with the pointer, and each view works as before. The user closes the Tasks tab, and the Office view shows.

**Scenarios:**

1. Given any middle view, When the user activates a row of the navigation region, Then the middle region shows that view, and a view tab for it shows above the middle region.
2. Given more than one view tab, When the user activates a view tab, Then the middle region shows its view.
3. Given the view tabs, When the user looks at them, Then every view tab except Office has a close control.
4. Given the Tasks view shows, When the user closes its view tab, Then the middle region shows the Office view.
5. Given the Agents view, When the user uses a function of the agent list of 0003 and 0011, Then it works as before.

### US3: See what needs attention without a search (Priority: P2)

The navigation region shows a short Needs you list and the counts, and the status bar shows the state of the office. When the selected agent has a Needs you item, the agent region shows it as a banner.

**Why this priority:** the Needs you view works today. The short list and the status bar save steps, but US1 and US2 are useful without them.

**Independent test:** with 5 items in 3 groups, the navigation region shows 3 group headings in the order of 0008/FR-003, each with its number of items, and each item with the agent's name and its wait time. Enter on an item opens that agent and removes the item. The status bar shows the number of agents, the number of items, and the hold state, and the number of items goes from 5 to 4.

**Scenarios:**

1. Given Needs you has items, When the user looks at the navigation region, Then it shows the items grouped by latest event in the order of 0008/FR-003, each group under a heading with its name and its number of items, and each item with the agent's name and its wait time as text.
2. Given a short Needs you item, When the user activates it, Then the agent region shows that agent on the Terminal tab with keyboard focus, and the item goes (0008/FR-004).
3. Given the selected agent has an item, When the agent region shows the agent, Then a banner shows that the agent needs the user, the wait time, the latest event, and Dismiss, and Dismiss removes the item.
4. Given the number of agents, the number of items, or the office hold changes, When 2 seconds pass, Then the status bar shows the new values as text.
5. Given Needs you has no items, When the user looks at the navigation region, Then the short list says that no agent needs the user.

### US4: Open the app where it was left (Priority: P3)

The user closes the app and opens it later. The window shows the same view, the same selected agent on the same agent tab, and the same project choice.

**Why this priority:** it saves a few actions at each start. The layout is useful without it.

**Independent test:** the user closes the app with the Agents view showing, agent X selected on the Details tab, and project P chosen. When the app opens, within 3 seconds it shows the Agents view, agent X on the Details tab, and project P.

**Scenarios:**

1. Given the user closed the app with the Office view or the Agents view showing, When the app opens, Then it shows that view, the selected agent on its agent tab, and the project choice.
2. Given the user closed the app with another middle view showing, When the app opens, Then it shows the last of the Office view and the Agents view that showed, with the selected agent on its agent tab.
3. Given the selected agent of the last view was deleted while the app was closed, When the app opens, Then no agent is selected.

## Requirements

### ADDED

- **FR-001** (US2): THE SYSTEM SHALL show a navigation region with one row for each middle view, in the fixed order Office, Agents, Needs you, Tasks, Team, Templates, Temps, Schedules, and, apart at the bottom of the region, Notifications, Safety, and Settings, each row with the view's name as text, the Agents row with the number of agents in the project choice, the Needs you row with the number of items, and the Notifications row with the number of unread notifications, each number as text; and WHEN the user activates a row, THE SYSTEM SHALL show that middle view.
- **FR-002** (US3): WHILE Needs you has items, THE SYSTEM SHALL show in the navigation region a short Needs you list, with the items grouped by latest event in the order of 0008/FR-003, each group under a heading with the group's name and its number of items, no heading for a group with no items, and each item with the agent's name and its wait time as text and with the agent's project and the latest event in its accessible name; WHILE Needs you has no items, THE SYSTEM SHALL say there that no agent needs the user; and WHEN the user activates an item, THE SYSTEM SHALL open that agent.
- **FR-003** (US2): WHEN the user shows a middle view, THE SYSTEM SHALL show a view tab for it above the middle region, keep the view tabs in the order of the navigation region, give every view tab except Office a close control, show above the middle view its name, the project switcher of 0003/FR-005 for the Office, Agents, and Tasks views (the board filter of 0029), and the search for an agent by name for the Office and Agents views; and WHEN the user closes the view tab of the middle view that shows, THE SYSTEM SHALL show the Office view.
- **FR-004** (US1): WHEN the user opens an agent by a click or Enter on its row or desk, by a short Needs you item, by its agent shortcut, by the switcher, by the jump shortcut, or by "Next that needs you", THE SYSTEM SHALL make it the selected agent, show it in the agent region on the Terminal tab with keyboard focus in its live terminal, keep the middle view that shows and the project choice, and, WHILE the middle view shows the agent's row or desk, show the row or desk as selected and scroll it into view; and WHEN the user presses Space on an agent's row in the Agents view or on its desk in the Office view, THE SYSTEM SHALL select the agent, show it in the agent region on the agent tab that shows, and keep keyboard focus on the row or desk.
- **FR-005** (US1, US3): WHILE an agent is selected, THE SYSTEM SHALL show in the agent region a header with the agent's name, its status as text, and the hold and stop actions that the agent has today (0007, 0001); a line with the program of its command, its project, its role and parent, and its working folder; WHILE the agent has a Needs you item, a banner with the wait time, the latest event, and a Dismiss action (0008/FR-004); and the agent tabs Terminal (the live terminal of 0001, with a line that names the agent that receives the typing and the current focus shortcut), Details (the details of 0003 and 0011), Settings (the agent definition of 0001), and Files (the file view of 0016); and WHILE no agent is selected, THE SYSTEM SHALL ask the user there to select an agent and, WHILE Needs you has items, offer "Next that needs you".
- **FR-006** (US3): THE SYSTEM SHALL show a status bar with, as text, the name of the machine that runs the office, the state of the background server, which says while the sweep of 0017 runs that the office ends processes left from the last run (0017/FR-007), the number of agents of the office, the number of Needs you items, and whether the office is on hold (0007), and, as shortcut hints, only app shortcuts that exist with their current keys, and SHALL show each change of these values within 2 seconds.

### MODIFIED

- **0003/FR-008** (as modified by 0005) (US4): WHEN the user opens the desktop app, THE SYSTEM SHALL show the current state of the office with the last view, where the last view names the project choice, the selected agent, its agent tab, and the last of the Office view and the Agents view that showed, and SHALL show that middle view, that agent, and that agent tab. Steps 1 and 6 of the 0003 Flow and 0003/SC-006 read "the last view" in this meaning.
- **0005/FR-001** (US1): THE SYSTEM SHALL show the office scene as the Office view, the default middle view, beside the other middle views, and SHALL let the user switch between the Office view and any other middle view with one action each.
- **0005/FR-006** (US1): WHEN the user switches from one middle view to another, THE SYSTEM SHALL keep the project choice, the search for an agent by name, and the selected agent with its agent tab.
- **0008/FR-004** (US1, US3): WHEN the user opens an agent (0031/FR-004) by any route, switches the agent region of the selected agent to its Terminal tab, or dismisses the agent's item, THE SYSTEM SHALL remove that agent's item from Needs you; selecting an agent without opening it (0031/FR-004) SHALL leave its item.

### REMOVED

- **0008/FR-010:** the special case "WHILE the office scene is open" has no place in the new window. The jump shortcut opens the top agent in the agent region whatever middle view shows, keeps the middle view and the project choice, and shows the agent's desk or row as selected and in view, as 0031/FR-004 says for every way to open an agent. 0008/FR-007 keeps its text.

### PRESERVED

- **PB-1:** The Agents view keeps every function of the agent list: the name, project, status, last output line, task line, role, and team of each agent (0003/FR-002, 0003/FR-003, 0011/FR-001), the agent shortcuts and the switcher (0003 A1), and the project switcher (0003/FR-005).
- **PB-2:** Every view keeps its behavior, and only its place changes: Needs you (0008/FR-001 to 0008/FR-009), the board (0027, 0028), the hierarchy view (0002/FR-004), the templates (0009), the temps view (0020/FR-009), the schedules view (0025), the notifications (0003/FR-006, 0003/FR-007, 0003/FR-009), the hold and the limits (0007), and the file view (0016).
- **PB-3:** Idle sleep stays one office setting (0018/FR-001) and shows under Settings. The Settings tab of an agent shows no idle sleep field.
- **PB-4:** While a terminal has keyboard focus, every key goes to the CLI except the app shortcuts of 0001/FR-017 as modified by 0008. This change adds no shortcut to that list.
- **PB-5:** The loading, server-not-reachable, and not-authorized states of 0001 show before the regions (0001/FR-026, 0001/FR-027, 0003/PB-5).
- **PB-6:** Opening the app, showing a view, or selecting an agent starts, stops, or changes no agent (0005/PB-4), and closing the app keeps every agent running (0001/FR-019).
- **PB-7:** Every status shows as text, never color alone, in every region (0001/FR-014), and every action is available from the keyboard (0001/FR-028).
- **PB-8:** No office data leaves the user's machine (0001/FR-005).

## User experience

**Flow:**

1. The user opens the app. The states of 0001 show while the app loads or cannot reach the server. Then the window shows the navigation region, the middle region with the last view or the Office view, the agent region with the selected agent or the request to select one, and the status bar.
2. The user activates a row of the navigation region or a view tab. The middle region shows that view, and the agent region does not change.
3. The user opens an agent. The agent region shows it on the Terminal tab with keyboard focus in its terminal.
4. The user switches agent tabs to read the details, change the agent's definition, or browse its files.
5. The user closes the app. The app keeps the last view.

**Design:** the owner chose the design on 2026-11-28. It has a neutral dark look, regions as rounded inset cards with a small gap between them, view tabs in a pill shape, the agent tabs as a segmented control above the agent region, and a thin status bar. A fixed copy of the design is not in this repository yet (Context).

**Visible states:**

| State | What the user sees | Covered by |
|---|---|---|
| Loading, server not reachable, not authorized | The states of 0001, before the regions. | PB-5 |
| First start | The Office view, and the request to select an agent. | US1 scenario 1 |
| No agent selected | The request to select an agent, and "Next that needs you" while Needs you has items. | FR-005, US1 scenario 4 |
| An agent selected | The header, the line, and the agent tabs. | FR-005 |
| The selected agent needs the user | The banner with the wait time, the latest event, and Dismiss. | FR-005, US3 scenario 3 |
| The selected agent was deleted | The text that the agent was deleted. | US1 scenario 5 |
| Needs you has items | The short Needs you list and the counts. | FR-001, FR-002 |
| Needs you has no items | The text that no agent needs the user. | FR-002, US3 scenario 5 |
| The office has no agents | The empty state of the Office view (0032), the count 0 on the Agents row, and the request to select an agent without "Next that needs you". | Edge cases |

**Accessibility:**

- The navigation region is a navigation landmark named "Navigation". The middle region is the main landmark. The agent region is a complementary landmark named "Agent". The status bar is the content information landmark.
- Each count is text, and each row's accessible name includes its count.
- View tabs and agent tabs are tab lists. Their keyboard moves are in 0033.
- Change 0033 adds the keyboard moves between regions, the reflow, the zoom rules, the contrast rules, and the themes.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Last view (modified, extends 0003 and 0005) | Where the user left the app. | project choice, selected agent, agent tab, last middle view (Office or Agents) | One per desktop app on the machine, as in 0003 A4. The open view tabs are not kept. |

## Success criteria

### ADDED

- **SC-001:** From the Office view, the user shows each of the 11 middle views with 1 action from the navigation region, 11 of 11 times with the keyboard and 11 of 11 times with the pointer, and each view shows its content as before.
- **SC-002:** With 30 agents running, from the Office view, the user opens any agent with 1 click or 1 key press, its terminal shows live output in the agent region within 1 second, and the Office view stays, in 20 of 20 trials.
- **SC-003:** Over 20 switches between middle views, the project choice, the search, the selected agent, and its agent tab keep their values 20 of 20 times.
- **SC-004:** With 5 items in 3 groups, the short Needs you list shows 3 headings in the order of 0008/FR-003 with the right counts, and 5 names with their wait times; activating each item opens its agent with keyboard focus in the terminal and removes the item within 2 seconds, 5 of 5 times.
- **SC-005:** In 20 samples taken with All projects chosen while 12 agents change status and 5 items come and go, the number of agents, the number of items, and the hold state in the status bar equal those of the Agents view, the Needs you view, and the Safety view within 2 seconds, 20 of 20 times, and the status bar shows 0 hints for a shortcut that does not exist.
- **SC-006:** The jump shortcut, pressed once from each of 5 middle views, opens the top agent in the agent region with keyboard focus within 1 second and keeps the middle view and the project choice, 5 of 5 times.
- **SC-007:** After the user closes the app in 5 different states (middle view, selected agent, agent tab, and project choice), the app opens in that state within 3 seconds, 5 of 5 times; after a close with the Tasks view showing, it opens the last of the Office view and the Agents view that showed.
- **SC-008:** The existing tests of 0003, 0008, 0011, 0016, 0020, 0025, and 0027 pass with only their way into a view changed, and the Settings tab of an agent shows 0 idle sleep fields.
- **SC-009:** With 5 agents with items, selecting each agent with Space while the Details tab shows leaves its item and shows its banner, and switching to its Terminal tab removes the item within 2 seconds, 5 of 5 times. In the focused window, 5 attention events for the agent whose Terminal tab shows add 0 items and send 0 OS notifications, and 5 attention events for the selected agent while its Details tab shows add its item and show its banner within 2 seconds, 5 of 5 times.

### MODIFIED

- **0005/SC-005:** With only the keyboard, a user switches from the Agents view to the Office view, opens a desk, switches back to the Agents view, and selects a row with Space while focus stays on the row, with 0 pointer actions.
- **0005/SC-006:** After a round trip from the Agents view to the Office view and back, the project choice and the selected agent equal their earlier values in 100% of 20 trials.

## Edge cases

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

## Assumptions

- **A1:** Only the Agents, Needs you, and Notifications rows show a count. The design shows a count on the Tasks row as sample data, and no rule for that count exists.
- **A2:** When the user closes the view tab that shows, the Office view shows. The Office view is the default, and this rule is easy to predict.
- **A3:** The view tabs keep the order of the navigation region, and the user cannot reorder the tabs or the rows. The owner's words were read as "arranged in a vertical column", not as "the user can drag them". The "+" tab of the design is left out until a view needs a second tab.
- **A4:** The last view keeps only the Office view or the Agents view as its middle view, so 0027/A8 stays. The open view tabs are not kept: a new start shows the Office tab and, when the last middle view is Agents, the Agents tab.
- **A5:** The search for an agent by name is one search for the Office view and the Agents view, because 0005/FR-007 asks for the same result in both.
- **A6:** Notifications, Safety, and Settings are middle views, not dialogs, so that every view of the app shows in the same place.
- **A7:** The hold and stop actions in the agent region header are the actions that the agent has today, with the confirmations that they have today.
- **A8:** The status bar names the one machine that runs the office. More than one machine is parked (0006).
- **A9:** The agent region shows the program of the agent's command, not its arguments, so that the line stays short.

## Out of scope

- The new drawing of the office scene (0032), and the keyboard moves between regions, reflow, zoom, contrast, and themes (0033).
- A command palette and a shortcut for it.
- Reordering view tabs or navigation rows, a "+" tab, and a second tab of one view.
- A cost or token view, a meeting room (0004, parked), more than one machine (0006, parked), and scheduled temps.
- A new agent action.
- Split: the layout is split into 0031, 0032, and 0033 under the Size rule (Context).

## Clarifications

### Session 2026-11-30

- Approval: the owner approved this spec on 2026-11-30. The approval covers the intent, not the risky operations that a plan may propose.
- Q: Which layout? → A: The design that the owner chose on 2026-11-28: navigation on the left, the chosen view in the middle, the selected agent with Terminal, Details, Settings, and Files tabs on the right, and a status bar.
- Q: Can the user reorder the tabs? → A: No. The order is fixed (A3). Decided when this spec was requested.
- Q: Does the per-agent idle sleep field or the command palette of the design go into the spec? → A: No. Idle sleep is an office setting (0018/FR-001), and a palette key would take a key from the CLI (0001/FR-017). The sample numbers of the design are not requirements.

## Deviations
