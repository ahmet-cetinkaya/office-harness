---
status: in_progress
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-30
shape: full
capability: project-team-memory
---

# 0119: The memory of the office as a network graph

## Intent

The memory of projects and teams (0100, 0101) stands behind the tab of one project or one team, so few people find it, and nobody sees the memory of the whole office. This change gives it a screen of its own: a network graph of every project, team, and entry, that moves with push and pull, with the list and the open entry on the same screen. An entry can name another one as `[[title]]` in its text, and the graph shows these links. Agents get two small helps: a search that finds the nearest entries when none has every word, and a reminder after a finished task.

## Parts

Two people can build the change at the same time. Each requirement and each criterion names its part.

| Part | What | Requirements |
|---|---|---|
| A | The office: links, the reading of the whole office, and what agents get | FR-001 to FR-005; modified 0015/FR-004, 0015/FR-007, 0100/FR-003, 0100/FR-009 |
| B | The window: the Memory view with the graph, the list, and the open entry | FR-006 to FR-014; the other modified entries |

Part A gives part B three things, and part B asks for nothing else that is new:

1. The entries of the whole office without their texts, with the targets of their links (FR-003).
2. The entries that match a search (FR-004).
3. For one entry, its links and the entries that link to it (FR-004).

Their exact form is in the [contract](contracts/memory-graph.md). Part B works out no target of a link by itself. The search of agents (0100/FR-003) and the reminder (FR-005) stand alone: no other requirement needs them.

## Terms

| Term | Meaning |
|---|---|
| Entry, kind, state, version, proposal, reach, pinned entry, memory write | As defined in 0100. |
| Memory | The entries of one project or one team (the scope of 0100). |
| Middle view, view tab, navigation region, agent region | As defined in 0031. |
| Link | A title between double square brackets in the text of an entry, as FR-001 says. |
| Target | The one entry that a link leads to (FR-002). |
| Memory view | The new middle view: the graph, the list, and the open entry. |
| Graph | The network graph of the Memory view. |
| Hub | The point of the graph that stands for one project or one team. |
| Dot | The point of the graph that stands for one entry. |
| Settle | Each line pulls the two points that it joins together, all points push each other away, and the graph moves until these forces balance. Then it rests: nothing in it moves. |
| Waiting entry | A proposed entry, or an active entry with a proposed change or a removal proposal that waits for the person. |

## User stories

### US1: The person sees the memory of the whole office (Priority: P1)

**Why this priority:** the feature is hidden today. The picture and the list of all entries are the smallest part that makes it visible.

**Independent test:** in an office with 2 projects and 3 teams with entries, press Memory in the navigation region, and let an agent add an entry while the view shows.

- **S1:** Given an office with entries, When the person presses the Memory row, Then the graph shows each project and team as a hub and each entry as a dot at its hub, and the list holds the same entries.
- **S2:** Given 2 proposals that wait, When the person looks at the Memory row, Then it says 2, and the waiting entries are marked in the graph and in the list.
- **S3:** Given the open view, When an agent adds an entry to its team, Then its dot appears at the hub of the team, the dots around it move softly aside, and then the graph rests.
- **S4:** Given an office without entries, When the view opens, Then it says what the memory is and offers Add entry.
- **S5:** Given a graph at rest, When the person drags a dot, Then the dots that are joined to it follow, the others make room, and after the person lets go the graph rests again.

### US2: Entries lead to each other (Priority: P1)

**Why this priority:** without links between entries the graph shows only what the tree shows already.

**Independent test:** write `[[title]]` of another entry into the text of an entry, open it, press the link, and look at "Linked from" there.

- **S1:** Given a team entry whose text names a project entry as `[[title]]`, When the person opens it in the Memory view and presses the link, Then the project entry opens, and its "Linked from" names the team entry.
- **S2:** Given a link, When its target gets another title, Then the link still leads to it, until another entry in reach of the link has the old title as its title.
- **S3:** Given a link to a title that no entry has, When the entry is open, Then the words show with "No entry with this title", and the graph has no line for it.

### US3: The person looks closer (Priority: P2)

**Why this priority:** a picture of many entries needs a way to the few that matter at the moment.

**Independent test:** search for a word, pick a kind, and compare the graph with the list; then put the pointer on a dot.

- **S1:** Given a search word, When the matches show, Then the graph and the list show the same entries.
- **S2:** Given a dot with links, When the pointer is on it, Then it and the entries it is joined to stand out from the rest.

### US4: Nobody needs the graph (Priority: P2)

**Why this priority:** a screen reader, a narrow window, or a computer without graphics must not close the feature.

**Independent test:** do each action of the memory with the keyboard alone, with the graph made unavailable.

- **S1:** Given a computer that cannot draw the graph, When the view opens, Then the list shows with one line that says so, and every action works.
- **S2:** Given a window of 360 CSS px, When the view opens, Then the list shows first, and one action shows the graph.

### US5: Agents find more and keep more (Priority: P2)

**Why this priority:** the graph is as good as what agents write and find, but it works without this story.

**Independent test:** let an agent search with one word too many, and let an agent that wrote nothing into the memory send a `done` report.

- **S1:** Given an entry with 3 of the 4 words of a search, and none with all 4, When an agent searches, Then it gets that entry and the sentence that no entry has every word.
- **S2:** Given an agent that wrote nothing into the memory since its last `done` report, When it sends a `done` report, Then the answer says that it can keep what helps the next agent.

## Requirements

### ADDED: part A

- **FR-001** (A; US2): THE SYSTEM SHALL take as a link each title that stands on one line between `[[` and `]]` in the current text of an active entry; SHALL end a link at the first `]]` that leaves each single bracket inside the title with its partner, so that a title that ends with a replaced secret value, as in `[[Key of [secret NAME]]]`, can be linked; SHALL compare a written title with the titles of entries ignoring case and the spaces at its ends, in any language; SHALL take no link to a title that holds `[[`, `]]`, or a bracket without its partner; and SHALL take no link from a proposed entry, a proposed change, an archived or rejected entry, or an earlier version.
- **FR-002** (A; US2): WHEN a link is shown or asked for, THE SYSTEM SHALL lead it to the first active entry that it finds in this order: an entry of the same memory that has this title now; for an entry of a team, an entry of the project that the team belongs to at that moment that has this title now; an entry of the same memory that had this title in a kept earlier version; for an entry of a team, such an entry of that project; and among several entries that had the title, the one that had it last. SHALL lead it nowhere else, so that whoever may read the entry may read each target; IF no entry is found, or the entry found is the one that holds the link, THEN SHALL give the link no target; and SHALL count of one entry only its first 50 different links, where links with equal written titles (FR-001) are one.
- **FR-003** (A; US1, US2): WHEN the window reads the memory of the whole office, THE SYSTEM SHALL give each active and each proposed entry of each project and each team that is not archived, without its text, with its id, memory, title, kind, state, author, time, marks (0101/FR-001), and the targets of its links, each target once, all as of one moment; SHALL work out links only after it replaced each stored secret value (0100/FR-004); SHALL let each open window show a change of any of this within 2 seconds, a change of the place or the archive of a team included; SHALL change no entry and mark nothing as seen because of a reading; and IF an agent asks for this reading or for FR-004, THEN SHALL refuse it, because only the person does this, and record the refusal.
- **FR-004** (A; US2, US3): WHEN the window reads one active entry, THE SYSTEM SHALL also give its links, each with its target or with the fact that it has none, and the active entries of projects and teams that are not archived that link to it, the newest change first, at most 100, with the number of the others; and WHEN the window searches the whole office, SHALL give the entries of FR-003 that match by the rule of 0101/FR-001, in the title and the text and never in the title alone, where an entry also matches through a proposed change of it that waits.
- **FR-005** (A; US5): WHEN the office accepts a report of the kind `done` (0015/FR-001) from an agent that is not a temp and has at least one project or team in its reach, and it kept no memory write of that agent, a removal proposal included, since the last `done` report that it accepted from it before, or, when there is none, since the start of its session, THE SYSTEM SHALL add to the answer of that report one line that says that the agent can keep in the memory what it learned, with the words "if it helps the next agent"; SHALL add this line to no other answer; and SHALL type nothing into a terminal, send no message, start no agent, and count nothing toward a limit because of it.

### ADDED: part B

- **FR-006** (B; US1): THE SYSTEM SHALL offer the middle view Memory with its own row in the navigation region, after Tasks, and its own view tab, under the rules of the other middle views (0031/FR-003, 0082, 0033/FR-004); SHALL show in the row, as text, the number of proposals that wait for the person in all projects and teams that are not archived, WHILE there is one; and SHALL show in the view the memory of the whole office, whatever the project choice of the window is.
- **FR-007** (B; US1, US4): WHILE the Memory view shows, THE SYSTEM SHALL show the graph or the list, as the person chooses with one action, the graph first; SHALL show beside it the open entry, or, WHILE none is open, each entry that waits, the 5 newest entries, and the first 5 with the mark Needs a look (0101/FR-001) with the number of all of them, or the matches WHILE a search or a filter is set, where of the entries that wait and of the matches the first 60 show, with "and <k> more in the list" for the others; SHALL list each active and each proposed entry in one row with its title, kind, memory, author, time, and marks as text, the newest change first; SHALL offer the choice of all memories, which is the first, or of one; WHILE one memory is chosen, SHALL offer everything that 0101 offers in the Memory tab of that project or team, with the archived and rejected entries behind the same switch and only in the list; whatever the choice is, SHALL offer Add entry, which asks for the memory WHILE none is chosen, and on an open entry each action of 0101/FR-002 and 0101/FR-003; and SHALL count a memory as seen (0101/FR-006) only WHEN the person chose it and its list shows on the screen, never because of the choice alone, the graph, an open entry, or the list of the whole office; WHEN the person asks for something that takes away a form with text that is not saved (another entry by a dot, a link, or a row, another memory, Add entry, or Close), SHALL first ask "Discard changes?" and SHALL keep the text until the person agrees; without such text SHALL ask nothing; and WHILE another view shows, SHALL keep the text.
- **FR-008** (B; US1, US2): THE SYSTEM SHALL draw in the graph one hub for each project and each team that is not archived, also for one without entries, with its name, the number of its entries, and, WHILE one waits, the number of those that wait; one common ground behind a project, its teams, and their entries; one dot for each active and each proposed entry, joined to the hub of its memory; a line from the hub of each team that has a project to the hub of that project; and one line without a direction between two entries WHERE at least one links to the other; SHALL draw a pinned entry larger than the others, and a waiting entry as the dashed outline of the shape of its kind, not filled; SHALL tell the four kinds apart by a shape or a sign, and a project from a team in the same way, never by color alone; and SHALL give each dot a name with its title, kind, memory, and marks as words.
- **FR-009** (B; US3): THE SYSTEM SHALL offer in the Memory view one search and the filters for the kind, Waiting, Needs a look, Pinned, and the memory, which all hold together; SHALL show in the list only the entries that match, and SHALL dim or hide in the graph each entry that does not, so that both always show the same matches; SHALL say the number of matches and offer one action that clears the search and the filters; WHILE the pointer is on a dot, or keyboard focus is on the row of an entry beside the graph, SHALL show the name of its dot, light it and the entries that a line joins to it, and dim the rest; WHEN the person presses a dot, SHALL open the entry; and WHEN the person presses a hub, SHALL choose its memory.
- **FR-010** (B; US2): WHILE an active entry is open in the Memory view, THE SYSTEM SHALL show each link with a target as its written words, as a control that opens the target; each link without a target as plain words with "No entry with this title"; and a link of the entry to itself and each link past the first 50 as plain words alone; SHALL list under the text "Links to" and "Linked from", each entry once with its title of now and its memory, as a control that opens it, and "and <k> more" for those past the 100 of FR-004; and SHALL show the brackets as they were written in an edit.
- **FR-011** (B; US4): THE SYSTEM SHALL let the person zoom in, zoom out, move the graph, and choose "Show all" with the pointer, with buttons, and with the keyboard; SHALL make the graph itself one stop in the Tab order that Tab and Shift+Tab leave, with an accessible name and a text that gives the number of memories, entries, and links and says that the list holds the same entries; and SHALL offer everything that the graph tells or does also through the list, the search, the filters, and the open entry.
- **FR-012** (B; US1): WHEN an entry, a link, a project, or a team comes, changes, or goes, THE SYSTEM SHALL show it in the open graph without an action of the person, SHALL let the graph settle from the places that its points have, so that no point jumps, SHALL keep the open entry, and SHALL keep the zoom and the place of the picture once the person changed them, and until then the whole graph in sight; WHILE the pointer is on a dot or a hub, SHALL keep it at its place; WHILE the person drags one, SHALL keep it at the pointer and let the others follow and make room, and WHEN the person lets go, SHALL let the graph settle; SHALL open and choose nothing because of a drag, and store nothing of it; WHEN the person goes to another view and back in the same window, SHALL keep the choice of graph or list, the chosen memory, the search, the filters, and the open entry; WHILE the graph rests and the person does nothing, and WHILE the window is hidden, SHALL draw no frame; and WHERE the system asks to reduce motion, SHALL show the graph at rest at once at the open of the view, after each change, and after each drag, with nothing that moves by itself.
- **FR-013** (B; US4): WHILE the window is 960 CSS px wide or more, THE SYSTEM SHALL let the Memory view also take the place of the agent region; WHEN the person opens an agent by any route, SHALL show the agent region there again until the person opens an entry; and WHEN the person leaves the view, SHALL show the agent region as it was, which is no open of an agent. WHILE the window has no room for a Memory view of 560 CSS px and the region beside it, SHALL show the list first, the graph behind one action; an open agent that takes more of the room SHALL NOT change this. WHILE the window has no such room, SHALL also show an open entry in the place of the graph and the list, with Back, and leave out what FR-007 shows beside them WHILE none is open, because the list has it with its order and its filters. IF the graph cannot be drawn on this computer, THEN SHALL show the list alone with one line that says so. SHALL show each state of the table States.
- **FR-014** (B; US3): WHILE the graph shows, THE SYSTEM SHALL offer in the Memory view one value each for Push (how strongly the points push each other away), Pull (how strongly a line pulls), and Distance (how long a line is at rest), with a name and the value as text, for the pointer and the keyboard; WHEN the person changes one, SHALL use it at once and let the graph settle; SHALL offer Reset, which puts all three back to the values that the app comes with; and SHALL keep the three values for this window over a close and a restart of the app, and in the office nothing of them. IF a kept value cannot be read, THEN SHALL use the one that the app comes with.

### MODIFIED

Each entry names only the clause that changes. The rest of the requirement stays.

Part A:

- **0100/FR-003** (US5; stands alone): the match rule gets, for a search without a page mark: "IF no active entry that the search covers has every word, THEN THE SYSTEM SHALL answer with at most 5 of the entries that have at least one of the words in the title or the text, those with the most different words of the query first, then those with more of them in the title, then the newest change first; with the number of further entries of this kind; and with the sentence, outside the text of any entry, that no entry has every word". WHERE the search names a page mark, only an entry with every word matches, as before.
- **0100/FR-009** (US2): the memory part also says, in half a sentence, that `[[title]]` in a text links another entry. It keeps the limit of 1,000 characters, and a running agent learns it at its next start, without a briefing update.
- **0015/FR-004** and **0015/FR-007** (US5): the answer to the sender also holds the line of 0119/FR-005 WHERE it applies.

Part B:

- **0031/FR-001** (US1): the fixed order becomes "Office, Organization, Needs you, Tasks, Memory, Templates, Temps, Schedules", and the Memory row shows the number of 0119/FR-006. The term Middle view of 0031 gets "Memory (0119)", and 0031/A1 gets the Memory row among the rows with a number.
- **0031/SC-001** and **0033/SC-004** (US1): "10 middle views" and "10 of 10 middle views" become 11 and 11 of 11.
- **0033/FR-004** (US1): after "as 0107/FR-009 says", the text gets "and the Memory view takes it as 0119/FR-013 says".
- **0101/FR-001** (US1): the Memory tab also offers one action that opens the Memory view with this memory chosen.
- **0101/FR-002** to **0101/FR-005** and **0101/FR-008** to **0101/FR-010** (US1, US4): what these offer in the Memory tab of a project or a team, the Memory view offers too, as 0119/FR-007 says.
- **0101/FR-006** (US1): "WHEN the list of a Memory tab has loaded" becomes "WHEN the list of a Memory tab has loaded, or the list of a memory that the person chose shows in the Memory view", and "until the person leaves the tab" also means until the person makes another choice or leaves the view.

### PRESERVED

- **PB-1:** Agents reach and write what the table Access of 0100 says. The requests to read, add, replace, and propose a removal keep their fields, limits, and answers (0100/PB-7), and a search keeps its fields.
- **PB-2:** Needs you gets no item, and no notification is sent, because of an entry, a proposal, or a link (0101/PB-1).
- **PB-3:** The office backup and the export of a memory hold what they held: a link is part of the text, and a secret is "[secret]" (0100/FR-008, 0100/PB-6, 0101/FR-005).
- **PB-4:** The Memory tab in the Organization view shows and offers what it does today, with the text of an entry as it was written, and the marks of the tree stay (0101/FR-001, 0101/FR-006).
- **PB-5:** Showing, searching, and deciding starts, stops, or restarts no agent and queues no briefing update. Only a review wakes an agent (0101/PB-3).
- **PB-6:** The search of the person finds only entries with every word (0101/FR-001).
- **PB-7:** A report is accepted, refused, typed, shown, recorded, and limited as before (0015/FR-001 to 0015/FR-010).
- **PB-8:** The app opens with the Office view or the Organization view, never with the Memory view (0003/FR-008, 0031/A4).
- **PB-9:** No office data leaves the machine (0001/FR-005), and the office runs and calls no model for the memory.

## User experience

### Flow

The person presses Memory in the navigation region. The screen shows the graph of the whole office and, beside it, what waits, what is new, and what needs a look. One action shows the list of all entries in the place of the graph. A press on a dot or on a row opens the entry. From there a link in the text, "Links to", and "Linked from" lead on to other entries. The person can choose one memory and then has the checks, the review, the undo, and the export of that project or team. In the Organization view the Memory tab leads to the same place with its memory chosen.

### States

| State | What shows | Covered by |
|---|---|---|
| Loading | "Loading memory" in the place of the graph or the list | FR-013 |
| Success | The graph or the list, and beside it the open entry or what waits, is new, or needs a look | FR-007, FR-008 |
| No entry in the office | One sentence that says what the memory is, that agents add what they learn, and that the person can add an entry, with Add entry | US1/S4 |
| No project and no team | The same sentence, and that a memory belongs to a project or a team. Add entry is unavailable. | FR-013 |
| No match | "No entry matches" with the action that clears the search and the filters | FR-009 |
| Searching | The matches before stay until the new ones come. When the search fails, they stay with the reason and Try again. | FR-009 |
| Error | "The memory could not be loaded" with the reason and Try again, never an empty list. When a later reading fails, the last picture stays with the same line. | FR-013 |
| The graph cannot be drawn | The list with one line that says that this computer cannot show the graph | US4/S1 |
| Narrow | The list, with one action that shows the graph and one that leads back | US4/S2 |
| Refused, saving, review open | As in the Memory tab (0101, States) | FR-007 |
| Not authorized, or the server is not reachable | The states of 0001 before the regions, as for every view | FR-006 |

### Accessibility

- Every action works with the keyboard alone. The graph never keeps the focus (FR-011).
- The kind, the marks, and the links of an entry are words in its row or in the open entry. No mark is only a color, a size, or a sign. A filter that shows only its sign in a narrow window has its word as its accessible name.
- Opening an entry moves the focus to its heading. Back returns it to the row of the entry, or to the next one when the entry left the list.
- The number of matches and each result of an action are announced once. Entries that arrive are announced as a number, not one by one.
- The view follows 0033 for contrast, focus, text size, and zoom, in the light and in the dark theme and in a forced-colors mode, with no sideways scrolling down to 360 CSS px.
- A drag of a dot changes only the picture and tells nothing, so it needs no other way with the keyboard.
- **Design:** the owner picked the look on a mockup on 2026-12-30, with the change that the graph moves with push and pull: the graph with its search and filters in the middle, and the open entry in the place of the agent region.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Link | One entry that names another one. It is worked out and never stored. | The written title, the target or none | Belongs to the current text of one active entry; at most 50 count for an entry. |

No stored entry, version, proposal, or pin gets a new attribute.

## Success criteria

Part A:

- **SC-001:** Of 21 written links, 21 give the expected target or none: other case, spaces at the ends, a title without spaces between its words, a title that ends with a replaced secret, a team entry to its team and to its project, one title in both, an earlier title in both, an earlier title that another entry has now, two entries that had one title, a team that moved to another project, a project entry to a team, a team entry to another team and to another project, a proposed, an archived, and a rejected target, the entry itself, an unknown title, a title with `[[`, and brackets over two lines.
- **SC-002:** After the reading of an office with 20 links and the open of each linked entry, 0 texts, versions, states, and pins have changed, 0 memories count as seen, and an export of each memory holds the same files as before. Of 3 such requests of an agent (the reading, the search, one entry with its links), a CEO included, 3 are refused and recorded, and 0 titles are in the answers.
- **SC-003:** For 10 searches of an agent, each with the words of one entry and one word that no entry has, 10 of 10 answers hold that entry and say that no entry has every word. The same 10 with a page mark find 0 entries, and 10 searches with an entry that has every word give the answers of before.
- **SC-004:** The line of the reminder comes in 4 of 4 cases: a member, a lead, and a CEO without a memory write since the last `done` report, and an agent without an earlier `done` report and without a write in its session. It comes in 0 of 9 others: after an add, after a replace, after a removal proposal, after a proposal for a project, for a temp, for an agent without a project and a team, and for a `question`, a `blocked`, and an `info` report.
- **SC-005:** Of the briefings of a lead, a member, a temp, and a CEO, 4 of 4 name the link in a memory part of at most 1,000 characters, and an update of the office to this change queues 0 briefing updates, except that a program that takes its briefing only as typed text gets one change note when its session goes on after the update.

Part B:

- **SC-006:** From the Office view, the person opens a waiting entry in any of 10 memories with at most 3 actions (10 of 10), and the number in the Memory row equals the number of proposals that wait. Opening the view changes the marks of 0 memories, choosing one memory in the graph those of 0, and showing its list those of 1.
- **SC-007:** With the graph unavailable and with the keyboard alone, a test does 15 of 15 actions: search, filter, open, follow a link, go back along "Linked from", add, edit, pin, confirm, archive, restore, approve, undo an agent, export, and start a review.
- **SC-008:** For 10 pairs of a search and filters over 2,000 entries, the entries that the graph shows as matches are those of the list (10 of 10), one of them found by a word that stands only in the text, and each result shows within 1 second.
- **SC-009:** With 10 memories of 200 entries each and 4,000 links, on the reference computer (0051/A8): the first picture shows within 2 seconds after the press on the Memory row (10 of 10); in 10 seconds of moving, zooming, and dragging a dot, at least 95 percent of the frames that the screen can show are drawn (570 of 600 at 60 Hz), counted in the app window, whose clock gives whole milliseconds only, so that a limit of 17 ms for a frame cannot be measured; an entry that an agent adds shows within 2 seconds; after the first picture, 5 of 5 added entries, and 5 of 5 drags, the graph rests within 5 seconds, no point moves more than 24 CSS px between two frames while it settles, the open entry is as before, and so are the zoom and the place of the picture when the person changed them before; and 10 seconds at rest draw 0 frames.
- **SC-010:** With "reduce motion" on, the open of the view, 5 changes of the memory, and 5 drags give 0 elements that move by themselves.
- **SC-011:** At widths of 1440, 1300, 960, and 360 CSS px and at 200% zoom, in both themes, an automated accessibility scan of the view, an open entry with links, and the empty state finds 0 serious or critical violations, and the window has 0 sideways scrolling and 0 clipped texts.
- **SC-012:** After a change of Push, Pull, and Distance and a restart of the app, 3 of 3 values are as the person left them, and after Reset and another restart 3 of 3 are those that the app comes with. At the lowest and at the highest value of each (6 of 6), the graph of SC-009 rests within 5 seconds.

## Edge cases

| Case | Kind | Behavior |
|---|---|---|
| The brackets hold nothing or only spaces. | Empty | No link. The characters show as they are. |
| A line opens two brackets and does not close them. | Invalid | No link. A later complete link in the text still counts. |
| A replaced value stands in the text and in the title. | Boundary | Both hold the same replaced words, so the link still leads there. |
| An entry has 60 different links. | Boundary | The first 50 count, with or without a target. The others show as plain words. |
| Two entries link to each other, or an entry names one target by its old and its new title. | Boundary | One line in the graph, and one row in each list. |
| A team has no project. | Boundary | Its hub stands alone, and its links lead only into its own memory. |
| A team moves to another project. | Concurrent | Its links are worked out with the new project from then on. |
| An entry changes from waiting to active. | Concurrent | Its links, and links to it, count from the approval on. A proposed change counts from its approval on; until then the current text counts. |
| The open entry is archived or deleted in another window. | Concurrent | The entry says so, as in the Memory tab, and links to it have no target. |
| The memory changes while the window reads it. | Concurrent | The window reads again, at most 5 times, and then shows the error with Try again, so that no picture mixes two moments. |
| The memory changes while the person drags a dot. | Concurrent | The dot stays at the pointer. When its entry leaves the graph, the drag ends and the graph settles. |
| An archived team is restored, or a project is deleted. | Concurrent | Its hub and its entries come or go within 2 seconds, and the choice goes back to all memories when its memory is gone. |
| The office was imported. | Boundary | Links work by the titles of now. Earlier titles are not in the backup (0100/FR-008), so a link to an old title has no target. |
| The text of an entry holds orders, HTML, or an address. | Unauthorized | It shows as plain text. Only a link of FR-001 becomes a control, and it opens only an entry. |
| An agent searches with one word that no entry has. | Empty | "No entry matches", as before. |
| The query has a word twice. | Boundary | It counts once. |
| The refused `done` report of an agent on hold. | Unauthorized | It is refused as before, so no line comes. |
| The agent of a review proposes nothing and sends its `done` report. | Boundary | The line comes, as after any other task. |
| An agent slept, or the background server started again, between its memory write and its `done` report. | Failure | The write still counts, so no line comes. |

## Assumptions

- **A1:** The Memory row stands after Tasks, because these rows are about the work, and the rows after them are about setting it up.
- **A2:** A title of now wins over an earlier title, also when the earlier one is in the own memory of the entry. The person sees the titles of now, so a link goes where its words stand.
- **A3:** "Had it last" means that this entry gave the title up later than the others.
- **A4:** The Memory view takes the place of the agent region, as the detail of Needs you does (0107/FR-009), so that the graph and the entry have room side by side, as in the look that the owner picked.
- **A5:** The number in the Memory row counts proposals, as the memory line of 0101 does. An entry with two proposed changes counts twice there and is one dot.
- **A6:** Archived and rejected entries show only WHILE one memory is chosen, because the reading of the whole office does not hold them.
- **A7:** SC-009 counts 4,000 links, two for each entry. More links are drawn too, without a promised speed.
- **A8:** In an answer without a full match, the entries go down from the most words to one word, so that a long query still gives up to 5 entries. Its sentence stands where "No entry matches" stands today, so an agent sees no new field.
- **A9:** 0100/PB-7 fixes what an agent sees by 0100/FR-003 itself, so a change of that requirement is a change of the contract by its own rule. Requests, fields, ids, limits, and refusals stay, and PB-7 keeps its text.
- **A10:** A continued session is the same session for FR-005 (0018/FR-007).
- **A11:** The reminder does not look at the caps of 0100/FR-006. An agent whose proposals have reached a cap gets the line and then the refusal of the cap.
- **A12:** The same office gives the same picture at the next open only as far as the forces do so. It is good to have and not promised, and a place that the person gave a dot is not kept over a close.

## Out of scope

- Search by meaning, and any model that the office runs.
- A map by time, a picture in three dimensions, and links that the person makes by drawing a line.
- Writing links anew after a title changed, and a mark in the daily check for a link without a target.
- Counts of how often an entry was read, and a return to an earlier version with one press.
- Links to tasks, files, agents, or web pages, and links in a title or a source.
- Links in the text that the Memory tab of the Organization view shows.
- New fields for agents: an agent follows a link with a search for its title.
- Split: proposed "links and the Memory view" (FR-001 to FR-004, FR-006 to FR-014) and "helps for agents" (FR-005 and 0100/FR-003); kept as one, because the owner's proxy put both into this change.

This change ends the line "A list of the memory of the whole office in one place" of the Out of scope of 0101.

## Deviations

- 2026-12-30: SC-009: 95 percent of the frames take 17 ms or less → amended: at least 95 percent of the frames that the screen can show are drawn. The clock of the app window counts whole milliseconds, and an empty screen reads 16 and 17 already. Approved by delegated review, 2026-12-30.
- 2026-12-30: FR-013: the view shows the list first below 720 CSS px → amended: below 560. In a window of 1100 px the view is 628 px wide, so the approved look with the graph would have opened as a list. Approved by delegated review, 2026-12-30.
- 2026-12-30: SC-005: 0 briefing updates after the update of the office → amended: with one exception, one change note for a program that takes its briefing only as typed text. Each change of the briefing reaches such a program in this way when its session goes on. Approved by delegated review, 2026-12-30.
- 2026-12-30: FR-007: said nothing about text that is not saved → amended: the view asks before it takes such text away. A press on a dot or a link would have lost it without a word. Approved by delegated review, 2026-12-30.
- 2026-12-30: FR-013: the width of the view itself decides whether the list shows first → amended: the room of the window decides. With the real width the graph and the list would change places at the moment when the person opens an entry, because the entry takes the place of a wider agent. Approved by delegated review, 2026-12-30.
- 2026-12-30: FR-007: each entry that waits and each match shows beside the graph → amended: the first 60, and the number of the others as text. The list has all of them. Approved by delegated review, 2026-12-30.
