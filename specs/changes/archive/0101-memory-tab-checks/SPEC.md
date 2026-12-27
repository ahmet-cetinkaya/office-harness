---
status: shipped
shape: full
capability: project-team-memory
approved_by: Ahmet Çetinkaya
approved_at: 2026-12-23
---

# 0101: The Memory tab and the checks of a memory

## Intent

Agents write into the memory of their team and propose entries for their project (0100), but the person cannot see it, decide on it, or repair it. The person wants to know what the agents will read as true, notice what is new without searching for it, and remove what is wrong or old. This change gives each project and each team a Memory tab with every entry and proposal, and checks that point at entries worth a look. The office never changes an entry by itself.

This change ships after 0100, 0097, and 0098. The page of a project or a team is the detail region as those changes leave it.

## Terms

| Term | Meaning |
|---|---|
| Entry, scope, kind, state, version, proposal, reach, pinned entry | As defined in 0100. |
| Page | The detail region of a project or a team (0040/FR-003), with the detail tabs Overview and Memory after this change. |
| Removal proposal | A proposal of an agent to remove an active entry (FR-007). |
| New, changed | An entry or proposal that an agent added, or an entry that an agent changed, after the person last opened the Memory tab of its scope. |
| Memory line | The one line on Overview that says how many entries are new or changed and how many proposals wait. |
| Memory mark | The sign on a project or team row of the tree while something is new, changed, or waits. |
| Flag | A reason of the daily check why an active entry, or the scope, needs a look. |
| Review | A look through the entries of one scope by one agent that the person picked. It is open from its start until FR-009 ends it. |

## User stories

### US1: The person sees what is in the memory (Priority: P1)

**Why this priority:** the agents act on these entries, so the person must be able to read them. Every other story needs the list.

**Independent test:** let an agent add 3 entries to a team; look at the tree, the Overview, and the Memory tab, and open one entry.

- **S1:** Given a team whose agent added 3 entries, When the person looks at the tree, Then the team row shows the memory mark, and the Overview of the team says "Memory: 3 new, 0 waiting".
- **S2:** Given the Memory tab, When it opens, Then it lists the entries with the 3 marked as new, and the mark leaves the tree row.
- **S3:** Given the list, When the person types a word or picks a filter, Then only the matching entries show, with their number.
- **S4:** Given an entry with 2 earlier versions, When the person opens it, Then its text, source, author, and all 3 versions show.
- **S5:** Given a scope without entries, When the tab opens, Then it says so and offers Add entry.

### US2: The person decides on proposals (Priority: P1)

**Why this priority:** without a decision no project entry ever reaches an agent.

**Independent test:** let an agent propose a new entry, a change, and a removal; approve one, edit and approve one, and reject one.

- **S1:** Given a proposed entry, When the person approves it, Then it is active, and the next search of an agent of the project finds it.
- **S2:** Given a proposed change, When the person opens it, Then the current text and the proposed text show together, and Edit then approve keeps the person's text.
- **S3:** Given a proposal, When the person rejects it, Then no agent finds it, and an active entry that it would change stays as it is.
- **S4:** Given an active entry that an agent can read, When the agent proposes its removal, Then the entry stays active until the person approves, and is archived then.
- **S5:** Given a proposed change of an entry that changed after the proposal, When the person presses Approve, Then nothing changes, and the tab says that the entry changed.

### US3: The person keeps the memory in order (Priority: P2)

**Why this priority:** the person can live with a wrong entry for a while when the list shows it.

**Independent test:** add, edit, pin, archive, restore, and permanently delete an entry with the keyboard alone.

- **S1:** Given the Memory tab, When the person adds or edits an entry, Then it is active at once, and the earlier version stays in its history.
- **S2:** Given an active entry, When the person pins it, Then the next briefing of an agent that can read it names its title, and no running agent gets a briefing update.
- **S3:** Given an archived entry, When the person restores it, Then agents find it again.

### US4: The person undoes one agent, or takes the memory along (Priority: P2)

**Why this priority:** an agent that misunderstood its task can write many wrong entries, and one-by-one repair takes too long.

**Independent test:** let one agent add 2 entries and change 2, let another agent change one of these again, and undo the first agent.

- **S1:** Given an agent that added and changed entries, When the person picks the agent and a time, Then a list shows what the undo does to each entry before anything changes.
- **S2:** Given that list, When the person confirms, Then the added entries are archived, the changed ones have their earlier text again, and an entry that somebody else changed later is untouched and named.
- **S3:** Given a scope with entries, When the person exports it to a folder, Then a new folder there holds one Markdown file for each active entry.

### US5: The office points at entries worth a look (Priority: P3)

**Why this priority:** old entries mislead slowly, and the person can find them by hand.

**Independent test:** make entries that meet each reason, run the day's check, and compare the entries before and after.

- **S1:** Given an entry whose source file is gone, When the daily check ran, Then the filter "Needs a look" shows the entry with that reason, and its text is unchanged.
- **S2:** Given a flagged entry that is right, When the person presses Confirm, Then the reason "not read or confirmed for 90 days" goes.

### US6: An agent reviews the memory (Priority: P3)

**Why this priority:** it costs use of an agent, and the memory works without it.

**Independent test:** start a review of a team memory with a member of that team, and let it change an entry.

- **S1:** Given the button Review with an agent, When the person picks an agent and starts, Then the agent gets the request, and every write it makes to the scope waits as a proposal, also in its own team.
- **S2:** Given a new office, When the person opens the checks, Then the daily check is on and the weekly review is off.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person opens the Memory tab of a project or a team, THE SYSTEM SHALL list the active entries and the waiting proposals of that scope alone, the newest change first, each with its title, kind, author, time, and its marks as text (pinned, new, changed, waiting, needs a look); SHALL offer a search by the match rule of 0100/FR-003 over all of them, the filters All, Waiting, and Needs a look, each with its number, and a switch that also shows archived and rejected entries, each with its number and its cap of 200 (0100/FR-007); WHEN the person opens one entry, SHALL show its title, text, kind, and source as plain text in visible form (0015/FR-003), the kind of each author (person, agent, or temp) apart from the name, whether the person wrote or approved the current version, its last read, its flags, its proposals, and each version with author and time; and SHALL show each change in every open window within 2 seconds.
- **FR-002** (US3): THE SYSTEM SHALL let the person, in the Memory tab, add an entry and edit an active one, active at once with the person as author; pin and unpin an active entry; confirm an active entry as still right; archive an active entry, which ends its pin and rejects its waiting proposals; restore an archived or rejected entry as active; and, after a question that names the entry, delete one permanently with all its versions and proposals; under the rules of 0100/FR-001 and 0100/FR-006 for the length, the characters, the title, and the cap of 200, and under no hold and no rate limit; IF a rule refuses the action, or the entry changed after the person opened it, THEN THE SYSTEM SHALL change nothing, show the reason at the field or the entry, and keep what the person typed; and SHALL record each action with the person as actor.
- **FR-003** (US2): WHEN the person opens a proposal, THE SYSTEM SHALL show its author, its time, the title, text, kind, and source of the current and of the proposed version side by side for a change, each changed field marked, and the reason for a removal, with Approve, Edit then approve (not for a removal), and Reject; WHEN the person approves, SHALL make a proposed entry active, a proposed change the current version, and a proposed removal an archived entry; WHEN the person edits then approves, SHALL keep the proposed version and the person's version after it; WHEN the person rejects, SHALL keep the proposal as rejected; IF the entry changed after the proposal was made, THEN SHALL refuse Approve, show the current version, and still offer the other two actions; IF another active entry has the title, or the scope holds 200 active entries, THEN SHALL change nothing and say why; and SHALL let only the person decide, tell no agent by a message, and record each decision.
- **FR-004** (US4): WHEN the person picks "Undo an agent" in a Memory tab, an agent that wrote in this scope (a deleted one included), and a time, THE SYSTEM SHALL list first what the undo does: each entry that the agent added since that time is archived, each entry that it changed gets the version from before its first change since that time as a new version, which keeps the author, the kind of the author, and the approval mark of the version that it brings back, each of its waiting proposals that it made since that time is rejected, and so is each waiting proposal for an entry that the undo archives, and each entry that anybody else changed after the agent's first change since that time, or whose earlier title another active entry has now, stays and is named with that reason; WHEN the person confirms, SHALL do exactly the listed changes as one change with the person as actor, in this scope alone; and IF an entry of the list changed meanwhile, THEN SHALL change nothing and show the new list.
- **FR-005** (US4): WHEN the person exports the memory of a scope and picks a folder, THE SYSTEM SHALL write into one new folder there, named from the id of the scope and the date, one Markdown file for each active entry, with its title, kind, scope, author, date, source, and text, and each secret placeholder, and each stored secret value, also one saved after the entry, as "[secret]" without its name (0026/FR-015); SHALL name each file from the id and the kind of its entry, never from its title or text; SHALL replace no file that exists; SHALL say how many files it wrote and where, and that proposals, archived entries, and earlier versions are not in them; and IF a write fails, THEN SHALL remove what this export wrote and show the reason.
- **FR-006** (US1): WHILE a scope has a new or changed entry or a waiting proposal, THE SYSTEM SHALL show the memory mark on its row in the tree and the numbers in the memory line on its page; WHEN the list of a Memory tab has loaded, SHALL take the newest change that the list holds, not the time of the clock, as the point up to which the person has seen it, in every window and across restarts, so that nothing counts as new or changed until the next write of an agent, while the entries that were new keep their mark in this list until the person leaves the tab; SHALL keep the mark and the number of waiting proposals until the person decides them; and SHALL count no write of the person as new or changed.
- **FR-007** (US2): WHEN an agent asks to remove an active entry in its reach and names the version that it read and a reason of 1 to 300 characters under the character rules of 0100/FR-006, THE SYSTEM SHALL keep a removal proposal and leave the entry active, also in the agent's own team, as a memory write under the refusals, limits, and records of 0100/FR-005 and 0100/FR-006, and in the same way for every agent program (0100/FR-010); and IF a removal proposal for the entry already waits, THEN SHALL refuse with that reason.
- **FR-008** (US5): WHILE the daily check of a scope is on, which it is for each project and team until the person turns it off in the Memory tab, THE SYSTEM SHALL check the scope once a day while the background server runs, and at its start when the last check is older than 24 hours, without any agent and any model; SHALL flag each two active entries with titles that nearly match (A3), each active entry for which 90 days passed since the latest of: a read by an agent, a write of the entry by anybody, a confirm or an approval of the person, and its import, each active entry whose source is a file in the folder of the project that no longer exists there (a path that its text places outside that folder, a network path, and a link that leads out of it are not looked at), and the scope WHILE it holds 180 or more active entries; SHALL remove a flag WHEN its reason is gone, at once for a change, a read, or a confirm of the entry and otherwise at the next check; and SHALL change no entry, state, or pin because of a check, and open no source file.
- **FR-009** (US6): WHEN the person picks "Review with an agent", one running or asleep agent, and Start, THE SYSTEM SHALL put one review request, with the person as sender and with a text that the office fixes, that names the memory requests that the review needs, with the search that leads to every active entry of the scope (0100/FR-003), and holds no text of any entry, into the queue of that agent (0012) and wake it when it is asleep (0018/FR-007); SHALL offer only agents that are not temps and whose reach holds the scope, and say that a review uses the plan of the agent; WHILE the review is open, SHALL keep every memory write of that agent to the scope as a proposal, also for its own team; SHALL show in the tab who reviews and since when, with End review; SHALL end the review WHEN the agent sends a `done` report after it got the request, WHEN the person ends it, WHEN the agent stops, is archived or deleted, or loses the scope from its reach, WHEN the request leaves the queue untyped, and 24 hours after its start; and SHALL allow one open review for a scope.
- **FR-010** (US6): THE SYSTEM SHALL offer in the Memory tab the setting "Weekly review", off by default, with an agent, a weekday, and a time; WHEN the person turns it on, SHALL make one weekly schedule of the person (0025) that shows in the schedules view, that no agent can edit, switch, or delete, and that starts a review under FR-009 at each run with the fixed text, with the holds, missed runs, and notices of 0025; SHALL show at the setting the agent, day, and time of that schedule, a change of them in the schedules view included, where nobody changes its text; IF a review of the scope is open or the agent can no longer read the scope at a run, THEN SHALL start none and record the run with that reason; WHEN the person turns the setting off, or deletes the schedule in either place, SHALL show the setting as off and start no further run; and WHILE the schedule is off for a reason of 0025, SHALL show that reason at the setting.

### MODIFIED

The texts of 0040/FR-001 and 0040/FR-003 start from the living specs, which hold 0097 and 0098.

- **0040/FR-001** (US1, US5): WHILE the Organization view shows, THE SYSTEM SHALL show the active agents of the project choice in a tree with, at level 1, the CEO row first, then one project row per project in the order of the project list (by name, ignoring case), then the No project group WHILE it holds rows, then the Archived group last WHILE it holds rows (0044/FR-005); under a project row (or the No project group), its teams in the floor order of 0032 (the newest team first), then a No team group WHILE the project has agents without a team; under a team row, its lead first WHILE it has one, then its members in the order of creation; under an agent row, its temps, and the temps of those temps at the next level, also when the parent is a member of a team; an agent without a team, and a temp without a parent, in the No team group of its own project, or of No project WHILE it has no project; and a team's lead or member whose own project differs from the team's project under that team, with its own project as text on its row. WHILE one project is chosen, THE SYSTEM SHALL show the row of another project, or the No project group, only above a shown agent row, and SHALL count in it only the agents of the project choice. Each agent row SHALL show the agent's name, "CEO", "lead", or "temp" where it applies, its status as text with a glyph and the notes `asks permission` and `compacting` (0024/FR-020), "On hold" while the agent is on hold, or "held by" and the ancestor's name while the hold of an ancestor covers it (0007/FR-004), a Needs you mark while it has an item, and a second line with the task line and its age (0011/FR-001) followed by the last output line, or the last output line alone while it has no task text. Each project and team row SHALL show its name and, as text, the number of agents under it in the project choice, the number of them that are running, and the number of them with an item, without archived agents, and the memory mark of 0101/FR-006 WHILE it applies. The tree SHALL show each change of these values within 2 seconds. (modified by 0044, 0098, 0101)
- **0040/FR-003** (US1, US2): WHEN the person clicks a project or team row or presses Space on it, THE SYSTEM SHALL make it the selected item and show in the agent region, as the detail region: for a project, its name with Rename, its folder as text with Change folder (0097/FR-001), its counts of FR-001, its teams, and the actions New team, New agent, From template, and Delete project; for a team, its name with Rename, its project with Move to, its lead with its status and Change lead, or "no lead" with Add lead WHILE it has none, its counts, and the actions Add member, From template, and Delete team; WHILE a project or a team is the selected item, THE SYSTEM SHALL show its detail in the agent region in two detail tabs, Overview, which shows first and holds what this requirement names for the item and the memory line of 0101/FR-006, and Memory (0101/FR-001), and no agent terminal and no agent tab, and SHALL keep every agent running as before; WHILE the three regions show, THE SYSTEM SHALL keep keyboard focus on the row, and WHILE one region shows at a time, SHALL show the detail region with Back and move keyboard focus to its heading, where Back returns focus to the row. WHEN the person presses Enter on a project, team, or group row, THE SYSTEM SHALL expand or collapse it; a click or Space on a group row changes no selection. WHEN the person opens or selects an agent by any route (0031/FR-004), THE SYSTEM SHALL make that agent the selected item in place of a team or project. WHEN an item becomes the selected item by any route, THE SYSTEM SHALL expand the rows above it once, keep a later collapse by the person, and scroll its row into view; and WHILE the Organization view shows the selected item's row, SHALL mark it as selected with a sign that is not color alone. THE SYSTEM SHALL keep a selected agent in the last view and SHALL NOT keep a selected team or project there. (modified by 0097, 0098, 0101)
- **0040/FR-008** (US5): THE SYSTEM SHALL expose the tree as one tree with one tab stop, each row as a tree item with its level (its true depth), its position and set size, its expanded state where it has rows below it, and its selected state; SHALL give each agent row an accessible name with its name, role, status, the notes and the hold mark of FR-001, "needs you" with the latest event, its parent's name, and its project when it differs from its place, and each project and team row an accessible name with its kind, name, and counts, and with the numbers of the memory mark as words WHILE it shows (0101/FR-006); SHALL move keyboard focus with Up and Down to the previous and next shown row, Right to expand a collapsed row or else to its first row below, Left to collapse an expanded row or else to its parent row, Escape to collapse an expanded row (as the Team view does today), Home and End to the first and last shown row, and typing to the next row whose name starts with the typed text; SHALL act on Enter and Space as FR-003 and 0031/FR-004 say, on F2 with rename, on Delete with the archive question of FR-007 on an active agent row, the permanent delete question of 0044/FR-007 on an archived agent row, the End temp question on a temp row, and the delete question on a team or project row, and on Shift+F10 and the Menu key with the row action menu; SHALL make every row action also available in the detail region or the agent region; SHALL expose the status filter as a group of toggle buttons with their pressed state; SHALL keep keyboard focus on a row that stays in the tree, also at a new place; WHEN the focused row leaves the tree for any reason (a delete, the filter or the search, a stop, a dismissed item, a change in another window, or an ended temp), SHALL move focus to the next shown row, else the previous shown row, else the parent row, else the heading of the Organization view, and announce that the row left; and SHALL announce each status change once in the live region of the window, whatever views have a view tab. (modified by 0044, 0101)
- **0002/FR-008** (US1, US2, US4, 0088/US4, 0088/US5): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office and comment on cards and add and get their attachments ([0030/FR-001](../../../living/task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../../../living/scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../../../living/agent-definition/SPEC.md)), put an idle agent of its own subtree to sleep and wake an asleep agent of its own subtree ([0088/FR-007, 0088/FR-008](../../../living/ceo-keep-awake/SPEC.md)), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO every project and team, the fields of the agents of its own subtree, and only the id, name, role, and place of other agents; a team lead its own team, its project, and its own subtree, 0074/FR-001), continue the last session of an interrupted descendant and read its earlier sessions, rename the current session of an agent of its own subtree (0102/FR-001, 0102/FR-002), ask the person to confirm a delete, an archive, a restore, a permanent delete, a grant of a secret, a change of the folder of a project (a CEO only), or a change of its own command or working folder (0074/FR-004, 0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with or without their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team) under 0074/FR-002 and 0074/FR-003, and, for any agent, list the cards of which it is the assignee, read such a card, and comment on it and add and get its attachments ([0090/FR-008](../../../living/task-page/SPEC.md)), and, for any agent with a project or a team in its reach, search, read, and add to the memory of the projects and teams in its reach and propose changes of it, its removal included (0100/FR-002 to 0100/FR-006, 0101/FR-007). (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088, 0090, 0097, 0098, 0100, 0101, 0102)
- **0035/FR-001** (US1): THE SYSTEM SHALL let an agent whose role is CEO or team lead read the schedules of its own subtree with the version of each, and make, edit, switch off, and delete subtree schedules, a review schedule (0101/FR-010) excepted, which it only reads, and switch on an agent-made subtree schedule that is not office-off, on its own connection, under the rules of 0025 and 0034 and the limits of FR-003 and FR-004, without the confirmation of a delete that the person gets. (modified by 0101)
- **0025/FR-014** (US4): THE SYSTEM SHALL let the person, through the desktop app, make, edit, switch, run, or delete any schedule and change the schedule cap; and a CEO or team lead agent may read schedules and make, edit, switch, and delete subtree schedules, within the rules of 0035, a review schedule (0101/FR-010) excepted, which only the person edits, switches, runs, or deletes; only the person switches on a schedule of the person or an office-off schedule; Run now stays for the person only; and IF any other agent asks for any of these actions, THEN THE SYSTEM SHALL refuse the request, tell the agent the reason, and record the refusal as 0002/FR-009 requires. (modified by 0035, 0101)
- **0035/FR-003** (US1): IF a schedule agent makes or edits a schedule whose target is not a descendant of the agent, or is the agent itself, or whose new-temp parent is neither the agent nor a team lead in its subtree, THEN THE SYSTEM SHALL keep nothing and name the rule; AND IF a schedule agent asks to edit, switch, or delete a schedule that is not a subtree schedule, or asks to switch on a schedule of the person or an office-off schedule, or asks to edit, switch, or delete a review schedule (0101/FR-010), THEN THE SYSTEM SHALL refuse the request with that reason and record the refusal; a name never decides ownership; and a schedule with the off reason "imported" (0061/FR-007) counts as an office-off schedule in every rule of 0025 and 0035 until the person switches it on. (modified by 0061, 0101)

### PRESERVED

- **PB-1:** Needs you gets no item of a new kind, and no notification is sent, because an entry or a proposal exists, changes, or waits (0008/FR-001, 0100/FR-005). A `done` report and a schedule notice show as they do today.
- **PB-2:** Everything that the page of a project or a team shows and offers after 0097 and 0098 stays, under Overview (0040/FR-003).
- **PB-3:** Showing, searching, filtering, and deciding in the Memory tab starts, stops, or restarts no agent (0040/PB-4) and queues no briefing update (0100/FR-009). Only a review wakes an agent.
- **PB-4:** Outside an open review, the writes of agents follow the table Access of 0100, with one exception: a write to a pinned entry, or to an entry whose current version the person wrote, waits (0100/FR-005).
- **PB-5:** The search, read, add, and replace requests of agents keep their fields and answers (0100/PB-7). The removal proposal is one more request and follows the same contract.
- **PB-6:** The keys of the tree, the regions, and the agent tabs stay as they are (0040/FR-008, 0033/FR-001).

## User experience

### Flow

The page of a project or a team gets two detail tabs, Overview and Memory. Overview shows first and holds the page of today with the memory line. Pressing the memory line opens the Memory tab. The tree shows the memory mark.

```text
v [folder] Site   4 agents, 1 running      [memory: 2 waiting]
  v [people] Web   3 agents, 1 running     [memory: 3 new]

[people] Team Web
[Overview] [Memory]
Name      Web                 [Rename]
Project   Site                [Move to]
Lead      the lead, working   [Change lead]
Agents    3 agents, 1 running
Memory    3 new, 0 waiting    [Open]
[Add member] [From template] [Delete team]
```

The Memory tab:

```text
[people] Team Web
[Overview] [Memory]
[Search memory            ]  [Add entry] [More v]
[All 24] [Waiting 1] [Needs a look 2]   [ ] Show archived and rejected

New       how-to    Run the browser tests alone      agent 2, today 14:02
Waiting   change    Port of the test server          agent 3, today 13:40
Pinned    decision  Dates are stored in UTC          you, 12 May
Look      fact      The build needs 8 GB             the lead, 2 Feb
          Not read or confirmed for 90 days

Checks    Daily check [on]   last check today 09:00, 2 need a look
          Weekly review [off]      [Review with an agent]
```

"More" holds Undo an agent and Export to a folder. One entry, opened from the list:

```text
[Back to the list]
The build needs 8 GB                              fact, active
With less memory the last step stops without a message.
Source    scripts/build            Last read  4 Feb
Needs a look: not read or confirmed for 90 days
[Confirm] [Edit] [Pin] [Archive] [Delete permanently]

History
  Version 2   the lead   2 Feb 10:12   [Show]
  Version 1   agent 2    1 Feb 16:40   [Show]
```

A proposed change:

```text
Waiting: agent 3 proposes a change, today 13:40
Now        Port of the test server     The server uses port 4100.
Proposed   Port of the test server     The server uses port 4200.
[Approve] [Edit then approve] [Reject]
```

The undo, before the confirm:

```text
+-- Undo an agent in the memory of Web ----------- x -+
| Agent  [agent 2          v]   Since [today] [12:00] |
|                                                     |
| 2 entries are archived                              |
|   Run the browser tests alone                       |
|   Use the short name                                |
| 1 entry gets its earlier text                       |
|   Port of the test server                           |
| 1 entry stays: the lead changed it later            |
|   Dates are stored in UTC                           |
|-----------------------------------------------------|
| [Undo 3 changes] [Cancel]                           |
+-----------------------------------------------------+
```

### States

| State | What shows | Covered by |
|---|---|---|
| Loading | "Loading memory" in the place of the list. The tab does not count as opened yet. | FR-006 |
| Empty scope | "No entries yet. Agents add what they learn, and you can add an entry." with Add entry | US1/S5 |
| No match | "No entry matches" with one action that clears the search and the filter | FR-001 |
| Nothing waits, nothing to look at | "No proposal waits" or "Nothing needs a look", with the time of the last check | FR-001, FR-008 |
| Success | The list, or the entry with its history | FR-001 |
| Saving | The pressed action is unavailable until the answer comes | FR-002 |
| Refused | The reason at the field or the entry, with the typed text kept | FR-002, FR-003 |
| Error | "The memory could not be loaded" with the reason and Try again; an error is never shown as an empty list | FR-001 |
| Not authorized, or the server is not reachable | The states of 0001 before the regions, as for every view (0040/PB-5) | PB-2 |
| Review open | "Agent 3 reviews this memory since 14:10" with End review | FR-009 |
| No agent can review | The dialog says that no running or asleep agent can read this memory; Start is unavailable | FR-009 |
| Project folder is missing | The line of the daily check says that sources were not checked | FR-008 |

### Accessibility

- The detail tabs are one stop in the Tab order. The arrow keys change the tab, as for the agent tabs, and the chosen tab is exposed as chosen.
- Each entry in the list has an accessible name with its title, kind, author, date, and its marks as words. No mark is only a color or a sign (0040/PB-5).
- Every action, the undo, the review, and the export work with the keyboard alone.
- Opening an entry moves the focus to its heading. Back returns it to the entry in the list, or to the next one when the entry left the list.
- The number of matches, each result of an action, and each refusal are announced once. New entries that arrive while the tab is open are announced as a number, not one by one.
- In the proposed change, "Now" and "Proposed" are headings, so that the two texts are told apart without the layout. In a narrow window they stand one below the other.
- Dialogs follow 0045, and the page has no sideways scrolling down to 360 CSS px (0033/FR-005).
- **No design link:** the texts above fix the content and the order, not the look.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Last opened | When the person last opened the Memory tab of a scope. | Time | One per scope, for the one person of the office. |
| Removal proposal (extends the proposals of 0100) | An agent's wish to remove an entry. | Reason, version it is based on, author, time, waiting or rejected | Belongs to one active entry; at most one waits for an entry. |
| Flag | A reason why an entry or a scope needs a look. | Reason, the other entry for nearly matching titles, time found | Made and removed only by the check; belongs to one entry or one scope. |
| Confirmation | The person's word that an entry is still right. | Time | The latest one per entry. |
| Review | One review of a scope by an agent. | Agent, start, end, why it ended, started by the person or by the schedule | At most one open per scope. |
| Check settings | What runs for a scope. | Daily check on or off, time of the last check, the weekly schedule if any | One per scope; removed with it. |

## Success criteria

- **SC-001:** Without opening a tab, the person can tell from the tree which of 10 projects and teams have something new or waiting (10 of 10), and after the open of a tab with nothing waiting its mark is gone in every window within 2 seconds.
- **SC-002:** In a scope with 200 entries, the person finds and opens a named entry in under 30 seconds with the keyboard alone.
- **SC-003:** Of 6 proposals (2 new, 2 changes, 2 removals), each pair approved once and rejected once, 6 of 6 end in the state of FR-003, and agents find exactly the approved result.
- **SC-004:** Each of 5 refused actions (a title in use, the 201st active entry, a text of 2,001 characters, an edit of an entry that changed, an approval of a change whose entry changed) changes 0 entries and keeps the typed text.
- **SC-005:** In the independent test of US4, 2 added entries are archived, 1 changed entry has its earlier text, 1 entry is untouched and named, an entry that another agent changed between two changes of the first one is untouched and named too, and 0 versions are lost. An entry that the undo brings back shows the author and the approval mark of the earlier version (1 of 1).
- **SC-006:** An export of 20 active entries writes 20 files that a plain text editor opens, replaces 0 files, and holds 0 secret names.
- **SC-007:** A check of entries that meet each of the 4 reasons gives 4 of 4 flags, 0 flags for 10 entries that meet none, a day-old unread entry and a day-old import among them, and 0 changed entries; no agent gets any text because of it.
- **SC-008:** In a review of a team memory by a member of the team, 5 of 5 writes wait as proposals, and the first write after the end of the review is active at once.
- **SC-009:** In a new office 0 weekly reviews run; after the person turns one on, 1 schedule shows in the schedules view, and after the person turns it off, 0 runs follow.
- **SC-010:** An automated accessibility scan finds 0 serious or critical violations in the list, an open entry, a proposed change, the undo, and the review dialog, in a wide and in a 360 CSS px window.

## Edge cases

| Case | Kind | Behavior |
|---|---|---|
| A search text matches only archived entries while the switch is off. | Empty | "No entry matches", with the number of archived and rejected matches and the switch. |
| The person restores or approves at 200 active entries. | Boundary | Refused with the cap; the person archives one first. |
| The person approves a proposed entry whose title an active entry has now. | Invalid | Refused with that title; Edit then approve stays. |
| Two windows decide the same proposal. | Concurrent | The first decision counts. The second window shows it and changes nothing. |
| An agent writes while the person types an edit. | Concurrent | The save is refused; the newer version shows beside the typed text (FR-002). |
| The project or the team is deleted in another window. | Concurrent | The page closes, as it does today. |
| A team is archived while its tab is open. | Concurrent | The page closes, and an open review ends. The entries come back with the team (0100/FR-007). |
| The chosen undo time is later than every write of the agent, or lies in the future. | Invalid | The list says that there is nothing to undo; the confirm is unavailable. |
| An agent asks to approve, reject, pin, confirm, archive, or undo. | Unauthorized | Refused and recorded: only the person does it (0100). |
| An agent proposes the removal of an entry outside its reach. | Unauthorized | Refused as for an entry that does not exist (0100/FR-002). |
| The program of the picked agent cannot call the call helper. | Failure | No proposal comes. The review shows as open until the person ends it or 24 hours passed, and nothing in the memory changes. |
| The source is a commit, a path outside the folder of the project, or a path in a team without a project. | Boundary | The check does not look at it and sets no flag for it. |
| The source is a file that exists only in the own worktree of an agent. | Boundary | No flag: the check looks only in the folder of the project, and only a file that a save or an earlier check found there can be gone. |
| The folder of the project does not exist on this machine. | Failure | The check sets no flag for sources and says that it did not check them. |
| The background server was off for 5 days. | Failure | One check runs at the next start, not five. |
| The export folder cannot be written, or the disk is full. | Failure | No file of this export stays, and the reason shows (FR-005). |
| The office is on hold. | Boundary | The person decides and edits as before (0007/FR-005). The agent of an open review gets the refusal of the hold for its writes. A weekly run is refused with the hold as reason (0025/FR-007). |
| An office was imported. | Boundary | No entry counts as new, a waiting proposal still counts as waiting, each daily check is on, and a weekly review comes in off, as every imported schedule (0061/FR-007). |

## Assumptions

- **A1 (stated limit):** On Windows, and wherever 0080 cannot hide the private folder, an agent process can change the stored entries directly. There the approval in this tab is no barrier, and "proposals only" in a review holds only for the requests of the agent.
- **A2:** Overview is the first tab each time the person selects a project or a team, so that the page opens as it does today.
- **A3:** Two titles nearly match when, after case, punctuation, and repeated spaces are ignored, they are equal, or differ in no more characters than one tenth of the length of the longer title, rounded down.
- **A4:** The 90 days count from the latest of: the last read by an agent, a write of the entry by anybody, a confirm or an approval by the person, and its import. Opening an entry in the tab does not count, because a look at a flagged entry would hide its flag without a decision.
- **A5:** A scope is near its cap of 200 from 180 active entries on.
- **A6:** The daily check and the weekly review are set for each project and team in its own Memory tab. The Settings view does not change.
- **A7:** An approved removal archives the entry, so that a wrong approval can be taken back. Only the person deletes permanently.
- **A8:** An undo works in one scope. An agent that wrote in its team and in its project is undone in each tab. An undo names one agent; what its temps wrote is undone by naming each temp.
- **A9:** An entry that the person approved without an edit counts as written by the agent, so the undo covers it. One that the person edited does not.
- **A10:** The agent of a review keeps its cap of 20 waiting proposals (0100/FR-006), so a review gives at most 20 at a time.
- **A11:** The review uses the `done` report that agents already have. When it goes to the person, it shows in Needs you as every report does.
- **A12:** The person's marks of new and changed and the state of the daily check switch are not in the office backup. Pins are (0100/FR-008).

## Out of scope

- Search by meaning, and any model that the office runs or calls. A review is work of an agent that the person picked.
- A list of the memory of the whole office in one place.
- Syncing memory between machines, and an import of Markdown files into the memory.
- Memory files that the office keeps up to date in a repository. An export is one copy at one moment.
- Reading or writing the memories that the CLI programs keep themselves.
- Finding secrets that the office does not know.
- An outside memory program (0100).
- One-click return to a chosen earlier version. The person reads it in the history and edits the entry.
- A message to the agent about a decision. It reads the state of its proposal (0100/FR-004), except the one of a removal proposal, because the fields of that answer stay as they are (0100/PB-7).
- Split: proposed "Memory tab" (FR-001 to FR-007) and "memory checks and reviews" (FR-008 to FR-010); kept as one, because the request for this spec set its content.
