# Memory of projects and teams

## Intent

Each project and each team has a small memory of short entries. Its agents search, read, and add to it through the office, and the person reads it, decides what waits, and keeps it right in the Memory tab. This file is the current truth of that capability. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0100-project-team-memory](../../changes/archive/0100-project-team-memory/SPEC.md), with its [data model](../../changes/archive/0100-project-team-memory/data-model.md), the contracts of [the agent requests](../../changes/archive/0100-project-team-memory/contracts/agent-memory.md) and [the first requests of the window](../../changes/archive/0100-project-team-memory/contracts/person-memory-basics.md), and its [QA report](../../changes/archive/0100-project-team-memory/qa-report.md)
- [0101-memory-tab-checks](../../changes/archive/0101-memory-tab-checks/SPEC.md), with its [contract](../../changes/archive/0101-memory-tab-checks/contracts/memory-tab.md) and its [QA report](../../changes/archive/0101-memory-tab-checks/qa-report.md)

## How to read this file

- An id such as `0100/FR-004` names the requirement `FR-004` of change 0100.
- A bare id inside a text, such as `FR-001`, names an entry of the same change.
- Requirements modified or removed by a later change: none.

Changes of other capabilities that this file names:

- 0001, 0061: [Server and terminal](../server-and-terminal/SPEC.md)
- 0002, 0074: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0012: [Directive delivery](../directive-delivery/SPEC.md)
- 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0018: [Idle sleep](../idle-sleep/SPEC.md)
- 0025, 0035: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0026, 0096: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0030: [Task board](../task-board/SPEC.md)
- 0033, 0045: [Window accessibility](../window-accessibility/SPEC.md)
- 0040, 0097, 0098: [Organization view](../organization-view/SPEC.md)
- 0044: [Agent archive](../agent-archive/SPEC.md)
- 0068, 0073, 0079, 0106: [Agent briefing](../agent-briefing/SPEC.md)
- 0080: [Private files out of the agents' reach](../agent-confinement/SPEC.md)

## Change 0100: Memory of a project and a team

The user stories and the facts from before this change are in the archive: [0100-project-team-memory](../../changes/archive/0100-project-team-memory/SPEC.md).

### Intent

What one agent learns about a project is lost to the next one: a decision, a trap in the build, or the way to run a check lives in one session and ends with it. The person then explains the same thing again to each agent. This change gives each project and each team a small memory of short entries that its agents search, read, and add to through the office. A team writes its own memory at once; what an agent wants to add to the memory of a whole project waits for the person. The briefing tells each agent that the memory exists.

### Terms

| Term | Meaning |
|---|---|
| Entry | One note in the memory of one project or one team. |
| Scope | The one project or team that an entry belongs to. |
| Kind | What an entry holds: `fact`, `decision`, `how-to`, or `warning`. |
| State | `active` (agents find it), `proposed` (a new entry that waits for the person), `rejected`, or `archived`. |
| Version | The title, text, kind, and source of an entry after one change, with its author and time. The versions of an entry count from 1. |
| Proposal | What an agent asks for and the person decides: a proposed entry, or a proposed change of an active entry. A proposed change leaves the active entry as it is. |
| Place | Where an agent stands when its request arrives. Its team is the team it leads or is a member of; for a temp, the team of the agents above it. Its project is the project of that team, and for an agent without a team its own project. |
| Reach | The scopes that the table Access gives an agent for its place. |
| Memory write | An add or a replace by an agent that the office keeps, as a change or as a proposal. |
| Pinned entry | An active entry that the person marked, so that its title goes into briefings. The person pins in 0101. |
| Memory part | The part of a briefing about the memory (FR-009). |

#### Access

| Agent | Reads | Its write to the team | Its write to the project |
|---|---|---|---|
| Team lead or member | Its team and the project of that team | Active at once | Proposal |
| Temp in a team | The same | Proposal | Proposal |
| Agent or temp without a team, with a project | Its project | Refused | Proposal |
| Agent or temp with neither | Nothing | Refused | Refused |
| CEO | Every project and every team that is not archived | Proposal | Proposal |

A team without a project has only its team memory.

### Requirements

- **0100/FR-001** (US1): THE SYSTEM SHALL keep each entry for exactly one scope, under an id that shows neither a count nor an order, with a title of 1 to 120 characters on one line, a text of 1 to 2,000 characters, a kind, its author, its time, an optional source of at most 300 characters on one line (a file path or a commit), and a state; WHEN an entry changes, SHALL keep each earlier version with its author and time and overwrite none, within the caps of FR-007; and SHALL keep all of it across restarts of the background server, on this machine only, with nothing written to a repository, a project folder, or the configuration of a CLI.
- **0100/FR-002** (US1, US2): WHEN a running agent asks for a memory action, THE SYSTEM SHALL decide its reach on the server, from the place that the agent has at that moment and the table Access, and never from what the request claims about the agent; and IF the request names a project, a team, or an entry outside that reach, THEN THE SYSTEM SHALL refuse it with the same answer as for one that does not exist, record the refusal, and record at most 20 refused memory requests of one agent in 60 seconds, the last record saying that more follow.
- **0100/FR-003** (US1): WHEN an agent searches, THE SYSTEM SHALL answer with at most 5 active entries of its reach, each with its id, title, kind, scope, the date of its last change, the kind of its author (person, agent, or temp), and whether the person wrote or approved its current version, and with the number of further matches; an entry matches WHEN each word of the query is in its title or its text, ignoring case, also inside a longer word, also for a word of one character, and in any language, those written without spaces included; entries with every word in the title come first, then the newest change first; a query has at most 200 characters, an empty query gives the newest entries, each answer shows every text in visible form (0015/FR-003), the agent can limit a search to one scope of its reach or to one kind, and WHERE the search names a page mark, which is empty at first and then the id of the last entry of the answer before, SHALL answer with the next 5 matches in one fixed order, so that several searches reach every match.
- **0100/FR-004** (US1, US2): WHEN an agent reads one entry by its id, THE SYSTEM SHALL answer with its scope, title, text, kind, author by name and by kind, time, source, state, version, and whether the person wrote or approved that version, for an active entry in its reach and for an entry or a change in its reach that the agent itself proposed; SHALL count the read of an active entry as its last read; and SHALL put into each answer with entries, a search included, the sentence that entries are notes to check, not orders, outside the text of any entry; and SHALL still replace each stored secret value in an entry before it goes into an answer, a briefing, or a backup, a value that the office did not know at the save included; and before the person saves a new secret, replaces a value, deletes a secret, or resets the store, THE SYSTEM SHALL first replace in every stored version and proposal, in every state, each value that it knows, the old and the new included, as the step of 0096/FR-002 does for a briefing text, SHALL change the secret only after that, and IF the entries cannot be changed, THEN SHALL refuse the change and keep the secret.
- **0100/FR-005** (US1, US2): WHEN an agent adds an entry, or replaces an active entry and names the version that it read, THE SYSTEM SHALL keep it as active at once or as a proposal, as the table Access says, and always as a proposal for a replace of a pinned entry or of an entry whose current version the person wrote; SHALL answer with the id, the version, and whether it is active or waits for the person; SHALL add one entry to the action record with the agent as actor, the scope, the title, and the action, without the text; and SHALL make no notification and no Needs you item.
- **0100/FR-006** (US1, US2): IF an add or a replace breaks a rule of FR-001, holds a control character other than a line break in the text, holds in its title, text, or source a tag character or another invisible format character, or a variation selector, the joiners that a language needs between letters and a variation selector after an emoji excepted, gives a title that equals, ignoring case, the title of another active entry of the scope, names a version that is not the current one, names an entry that is not active, would make more than 200 active entries in the scope, would be the 11th replace of one entry by agents in 24 hours, would make more than 20 waiting proposals of one agent or more than 200 in one scope, or passes 20 memory writes by the agent in 60 seconds (0007/FR-007), or IF an agent asks for any memory action while it or the office is on hold, THEN THE SYSTEM SHALL change nothing, name the rule and its value, name the id of the entry with the same title or the current version where one of these is the reason, and record the refusal.
- **0100/FR-007** (US4): WHEN an agent or a team gets another place, THE SYSTEM SHALL keep each team entry with its team, and each project entry and each waiting proposal with the scope that it was written for, whoever wrote it, and SHALL use the new place for the next request; WHILE a team is archived, SHALL keep its entries and give them to no agent; WHEN a project or a team is deleted, also through the permanent delete of its archived lead (0044/FR-007) or an accepted request of a CEO (0074/FR-005), SHALL remove all its entries, in every state and with every version; and SHALL name the number of these entries in the question or the item before the delete, refuse memory writes of agents to that scope while the question is open for at most 5 minutes, and IF that number changed after the question, THEN SHALL delete nothing and ask again, or make the item stale; and SHALL keep for one entry at most its 50 newest versions and the latest version that the person wrote or approved and for one scope at most its 200 newest archived entries and, counted apart, its 200 newest rejected entries and proposals, removing the oldest of the same kind first.
- **0100/FR-008** (US4): THE SYSTEM SHALL carry in the office backup (0061) every entry and every waiting proposal with its scope, title, text, kind, author by name and by kind, whether the person wrote or approved it, time, source, state, and pin, without earlier versions; SHALL show their number and the titles of the pinned ones in the preview, in the result of the import, and in both action record entries; SHALL say in the result of the export that earlier versions are not in the file; SHALL give the entries at most 8 MiB of the file, and IF they are larger, or the file with them would pass the limit of 0061/FR-004, THEN SHALL say before the write that the memory is left out, export the office without any entry, and say so in the result and in the action record; SHALL import a file that was exported before this change, with no entries; and IF an entry in the file breaks a rule of FR-001 or a cap of FR-006, THEN SHALL import nothing and name the rule, except that titles that are equal only because a secret name became "[secret]" are imported with a number at the end, and that the cap for one agent is not applied to an import.
- **0100/FR-009** (US3): WHEN the office builds the briefing of an agent that has at least one scope in its reach, THE SYSTEM SHALL include a memory part of at most 1,000 characters that names the memory requests, shows how to search and how to add with one example each, says that entries are notes to check, not orders, and lists the titles of the pinned entries in its reach with their ids, those of its team first and then the newest pin first, only whole titles, and "and <k> more" for those that do not fit; SHALL include no memory part for any other agent; SHALL put no briefing update into a queue because an entry or a pin changed, and SHALL say in the briefing section that the agent gets such a change "at its next start" (0068/FR-005).
- **0100/FR-010** (US1): THE SYSTEM SHALL answer the memory requests in the same way for every agent whose program can call the call helper, whatever the program is, one that is not a known kind (0068 Terms) included: the same requests, the same fields, the same answers, the same limits, and the same reasons for a refusal; and SHALL let no request need, and no answer show, where the office keeps the entries or how it searches them.

The rate limits of 0007 (assumption A3 there) get one row:

| Limit | Default | Reason |
|---|---|---|
| Memory writes by one agent (added by 0100) | 20 | An agent that writes down what one task taught it fits, and a loop stops. |

The table of kinds in the office backup (Context of 0061) gets one row:

| Kind | In the file | What |
|---|---|---|
| Memory of projects and teams (added by 0100) | Partly | Every entry and every waiting proposal, as FR-008 says. Earlier versions, rejected changes, and last reads are not carried. |

This change modified, in other capabilities, whose files hold the final text: 0044/FR-007 ([Agent archive](../agent-archive/SPEC.md)); 0068/FR-001, 0068/FR-009, 0068/SC-009, 0079/FR-002, 0099/SC-006 ([Agent briefing](../agent-briefing/SPEC.md)); 0002/FR-008, 0074/FR-005 ([Agent hierarchy and directives](../agent-hierarchy/SPEC.md)); 0026/FR-012 ([Secrets that reach running agents](../agent-secrets/SPEC.md)); 0007/FR-007, 0007/FR-009 ([Hold switch and agent action limits](../hold-and-limits/SPEC.md)); 0040/FR-007 ([Organization view](../organization-view/SPEC.md)); 0061/FR-001, 0061/FR-003, 0061/FR-004 ([Server and terminal](../server-and-terminal/SPEC.md)). It also changed the term Part of 0106 and added one row each to the rate limits of 0007 and to the kinds of the office backup of 0061.

### Preserved behaviors

- **0100/PB-1:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021), and no office data leaves the machine (0001/FR-005).
- **0100/PB-2:** The other requests of the agent channel keep their rules, the structure switch included: a CEO reads the memory of every team but still reads only the id, name, role, and place of agents outside its subtree (0074/FR-001).
- **0100/PB-3:** A delete of a team keeps every agent, and a delete of a project that an agent or a team uses is refused (0040/FR-007).
- **0100/PB-4:** The changes that give a running agent a briefing update stay the ones that 0068/FR-004 lists.
- **0100/PB-5:** A change of place starts, stops, or restarts no agent and types nothing into a terminal (0040/FR-006).
- **0100/PB-6:** An export file holds no secret name and no secret value: a placeholder in an entry is written as "[secret]" (0061/FR-002).
- **0100/PB-7 (contract of the requests, new here and kept from now on):** What an agent sends and receives for a search, a read, an add, and a replace is fixed by FR-002 to FR-006 and FR-010 alone. A later change of the place where entries are kept, of the search, or a later use of an outside memory program changes no request, no field, no id, no limit, and no reason that an agent sees.

### User experience

- **Flow for an agent:** search, read one, add, and replace are requests of the office channel, sent as the other requests are. An agent in a team names "team" or "project" as the scope; without a name the office uses the team, or the project for an agent without a team. A CEO names the project or the team.
- **Flow for the person:** the delete question of a project or a team gets one line, "12 memory entries are deleted with it", or "No memory entries" for none. The rate limits in Settings get the field "Memory writes by one agent", from 1 to 100. The briefing section of the Details tab shows the memory part as it shows the rest of the briefing (0068/FR-005). The list and the decisions of the person are in 0101.
- **States:**
  - Success: the answer of FR-003, FR-004, or FR-005.
  - Empty: a search without a match answers "No entry matches", with no entries (FR-003).
  - Refused, also as not allowed: the reason of FR-002 or FR-006.
  - The number changed after the delete question opened: the question asks again with the new number (FR-007).
  - Loading: while the office counts the entries for the delete question, its delete action is unavailable.
  - Error: IF the count fails, the question says so and offers no delete.
- **Accessibility:** the new line is part of the text that a screen reader reads when the question opens. The new field works with the keyboard alone and has a visible label.
- **No design link:** the change adds one line to existing questions and one field to an existing group.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Memory entry | One note of a project or a team. | Title, text, kind, source, state, author, time of the last change, current version, pinned or not, last read | An id that never changes and is never used again. Belongs to exactly one scope, and keeps that scope for life. |
| Version | One earlier or current form of an entry. | Number, title, text, kind, source, author, time | Belongs to one entry. Removed with it, or as the oldest past the cap of FR-007. |
| Proposed change | A replace of an active entry that waits for the person. | The new title, text, kind, and source; the version it is based on; author; time; waiting or rejected | Belongs to one active entry. |
| Author | Who wrote a version: the person or an agent. | Name at the time of the write, and whether it was a temp | Stays readable after the agent is renamed, archived, or deleted. |

### Success criteria

- **0100/SC-001:** For the 5 agents of the table Access and one team and one project scope each, 5 of 5 reads and 10 of 10 writes give the result of the table.
- **0100/SC-002:** An agent of one team that asks for 10 entries of another team by id, by search, and by a false claim about its team gets 0 of them, and each answer equals the answer for an unknown id.
- **0100/SC-003:** For 10 searches in 5 languages, two of them written without spaces, each with a word that stands inside a longer word, 10 of 10 find the expected entry.
- **0100/SC-004:** With 200 active entries in each of 10 scopes, 95 of 100 searches of an agent are answered within 1 second.
- **0100/SC-005:** When two agents replace the same version of an entry at the same moment, 1 replace is kept, 1 is refused with the current version, and the earlier version is still there (5 of 5 runs). A replace by a team member of a pinned entry of its team, and of one whose current version the person wrote, waits for the person (2 of 2).
- **0100/SC-006:** Each refusal of FR-006 (a title of 121 characters, a text of 2,001, an unknown kind, a control character, the same title in other case, an old version, an archived entry, the 201st active entry, the 21st waiting proposal of one agent, the 21st write in 60 seconds, a hold, an invisible tag character, the 11th replace of one entry in 24 hours) changes 0 entries, names its reason, and is recorded (13 of 13).
- **0100/SC-007:** A stored secret value in the title, the text, and the source of an entry shows in 0 of the stored entry, the answers, the briefing, and the action record. For a value that was saved after the entry, a search for a part of it finds 0 entries, and after its replacement the old value shows 0 times, except that a line of the action record that was written before the secret was saved keeps its title (0026/A13).
- **0100/SC-008:** After the move of a team, its agents find the entries of the team and of the new project and 0 of the old project; after an export and an import, each scope has the same entries, states, and pins as before (2 of 2). Every file that an export writes can be imported, one with two titles that differ only in a secret name included.
- **0100/SC-009:** In a run in which 3 agents add, replace, and search 50 times, 0 files change in the project folder, the worktrees, and the configuration folders of the CLIs, and 0 briefing updates are queued.
- **0100/SC-010:** Of 5 briefings (a lead, a member, a temp, a CEO, an agent with neither team nor project), 4 hold a memory part of at most 1,000 characters and 1 holds none.
- **0100/SC-011:** The same sequence of 6 requests (add, search, read, replace, a refused replace of an old version, a refused read outside the reach) from one agent of each of the 5 known kinds and from one script that is not a known kind gives, apart from ids, names, and times, the same 6 answers (6 of 6 agents).
- **0100/SC-012:** The descriptions of the memory requests and the answers of SC-011 name the place where entries are kept, the way of the search, or a memory program 0 times.

### Edge cases

| Case | Kind | Behavior |
|---|---|---|
| The query is empty or holds only spaces. | Empty | The answer holds the newest 5 active entries of the reach. |
| The title or the text is blank after its end spaces are removed. | Invalid | Refused, and the rule is named. |
| The title has exactly 120 characters and the text exactly 2,000. | Boundary | Kept. The office counts the length after it replaced secret values and removed end spaces. |
| A project has 200 active entries and an agent proposes one more. | Boundary | The proposal is kept. The cap applies when the person approves it (0101). |
| A replace equals the current version. | Boundary | The office answers with the current version and makes no new one. |
| Two agents add the same title at the same moment. | Concurrent | One is kept; the other is refused with the id of the first. |
| An agent moves to another team between a read and a replace. | Concurrent | The replace is decided by the new place; the entry of the old team is outside its reach (FR-002). |
| An agent in a team has an own project other than the project of the team. | Boundary | It reads the project of the team. |
| An agent asks for the memory of "project" or "team", and its place has none. | Invalid | Refused with the reason that it has no project or no team. This names nothing outside its reach. |
| A member asks in the name of the lead, or names an author. | Unauthorized | The author and the reach come from the connection of the caller; the request is refused and recorded. |
| An agent asks to approve, reject, pin, archive, or delete an entry. | Unauthorized | Refused with the reason that only the person does it, and recorded. |
| The text of an entry holds orders for the reader. | Unauthorized | It is given as the text of a note under the sentence of FR-004. The office acts on no entry. |
| The server stops during a write. | Failure | The write is kept whole or not at all, and the agent that got no answer finds out with a search. |
| The write to the disk fails. | Failure | The agent is told that nothing was kept. |
| The program of an agent cannot call the call helper. | Boundary | The agent has no use of the memory and works as before. The office types no entry into its terminal, and shows no error, because no request reaches it. |
| The program is not a known kind, so its agent gets no briefing (0068/FR-002, way `none`). | Boundary | The requests work (FR-010). The agent learns of them from its startup prompt, a directive, or the person, not from the office. |
| The agent that wrote an entry is deleted, or its temp ended. | Concurrent | The entry stays with the author's name. |
| An agent runs where the office cannot hide its private folder (0080/FR-009). | Unauthorized | See A1: the rules of this change do not stop a direct change of the stored data there. |

### Assumptions

- **0100/A1 (stated limit):** On Windows, and wherever 0080 cannot hide the private folder, an agent process can read or change the stored entries directly. There the approval of the person is no barrier, only an order of work. The documentation shipped with the app says so.
- **0100/A2:** 0100 and 0101 go into the same release. In a build with 0100 alone, team memory works, project proposals only wait, and no entry is pinned, because the person decides and pins in 0101.
- **0100/A3:** The project of an agent in a team is the project of the team, not its own project, because the team entries and the reads must change together when the team moves (0040/FR-006 keeps the own project of each agent).
- **0100/A4:** Waiting proposals have caps of their own (20 for one agent, 200 for one scope), because the cap of 200 active entries does not stop a loop of proposals.
- **0100/A5:** Stored secret values are also replaced in the entries that the person writes (0101), because every entry goes to agents. 0026/FR-012 leaves out what the person types, so its text changes here.
- **0100/A6:** A hold refuses reads of the memory too, as it does for the board (0030/FR-002).
- **0100/A7:** A write of an agent to a pinned entry, or to an entry whose current version the person wrote, waits for the person, also in the agent's own team. Otherwise an agent could put its own words under a mark of the person, into the briefing of others.
- **0100/A8:** The default texts of the roles and the CEO guide do not change (0079/FR-003, 0073/FR-001). The memory part names the requests for every role.
- **0100/A9:** With the longest default text, persona, and member list a briefing already passes its limit. The memory part then takes up to 1,000 characters more, and the cut removes the pinned titles and then more member names.
- **0100/A10:** Earlier versions are not in the backup, so that long histories cannot push an export over its 32 MiB (0061/FR-004).
- **0100/A11:** Memory reads are not recorded, as reads of the board are not counted. The office keeps only the last read time of an entry, which 0101 uses.
- **0100/A12:** The texts here start from the living specs, which hold 0096, 0097, 0098, 0099, 0102, 0106, and 0107. In 0026/FR-012 the memory is item (k), after the item (j) of 0107. 0106 lists the parts of a change note, so its term Part gets the memory part.

### Out of scope

- The Memory tab of the person, the decision on proposals, pins, checks, and the removal of entries: 0101.
- Search by meaning, and any model that the office runs or calls for the memory.
- A memory for the whole office beyond the projects and teams.
- Syncing memory between machines.
- Memory files in the repository, and reading or writing the memories that the CLI programs keep themselves.
- Finding secrets that the office does not know.
- An outside memory program. This change integrates none; PB-7 only keeps the requests the same when a later change does.
- Moving an entry to another scope. An agent or the person adds it there.
- Split: proposed "memory store and requests" and "memory part of the briefing"; kept as one, because the request for this spec set its content, and an agent does not use a memory that nothing tells it about.

## Change 0101: The Memory tab and the checks of a memory

The user stories are in the archive: [0101-memory-tab-checks](../../changes/archive/0101-memory-tab-checks/SPEC.md).

### Intent

Agents write into the memory of their team and propose entries for their project (0100), but the person cannot see it, decide on it, or repair it. The person wants to know what the agents will read as true, notice what is new without searching for it, and remove what is wrong or old. This change gives each project and each team a Memory tab with every entry and proposal, and checks that point at entries worth a look. The office never changes an entry by itself.

This change ships after 0100, 0097, and 0098. The page of a project or a team is the detail region as those changes leave it.

### Terms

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

### Requirements

- **0101/FR-001** (US1): WHEN the person opens the Memory tab of a project or a team, THE SYSTEM SHALL list the active entries and the waiting proposals of that scope alone, the newest change first, each with its title, kind, author, time, and its marks as text (pinned, new, changed, waiting, needs a look); SHALL offer a search by the match rule of 0100/FR-003 over all of them, the filters All, Waiting, and Needs a look, each with its number, and a switch that also shows archived and rejected entries, each with its number and its cap of 200 (0100/FR-007); WHEN the person opens one entry, SHALL show its title, text, kind, and source as plain text in visible form (0015/FR-003), the kind of each author (person, agent, or temp) apart from the name, whether the person wrote or approved the current version, its last read, its flags, its proposals, and each version with author and time; and SHALL show each change in every open window within 2 seconds.
- **0101/FR-002** (US3): THE SYSTEM SHALL let the person, in the Memory tab, add an entry and edit an active one, active at once with the person as author; pin and unpin an active entry; confirm an active entry as still right; archive an active entry, which ends its pin and rejects its waiting proposals; restore an archived or rejected entry as active; and, after a question that names the entry, delete one permanently with all its versions and proposals; under the rules of 0100/FR-001 and 0100/FR-006 for the length, the characters, the title, and the cap of 200, and under no hold and no rate limit; IF a rule refuses the action, or the entry changed after the person opened it, THEN THE SYSTEM SHALL change nothing, show the reason at the field or the entry, and keep what the person typed; and SHALL record each action with the person as actor.
- **0101/FR-003** (US2): WHEN the person opens a proposal, THE SYSTEM SHALL show its author, its time, the title, text, kind, and source of the current and of the proposed version side by side for a change, each changed field marked, and the reason for a removal, with Approve, Edit then approve (not for a removal), and Reject; WHEN the person approves, SHALL make a proposed entry active, a proposed change the current version, and a proposed removal an archived entry; WHEN the person edits then approves, SHALL keep the proposed version and the person's version after it; WHEN the person rejects, SHALL keep the proposal as rejected; IF the entry changed after the proposal was made, THEN SHALL refuse Approve, show the current version, and still offer the other two actions; IF another active entry has the title, or the scope holds 200 active entries, THEN SHALL change nothing and say why; and SHALL let only the person decide, tell no agent by a message, and record each decision.
- **0101/FR-004** (US4): WHEN the person picks "Undo an agent" in a Memory tab, an agent that wrote in this scope (a deleted one included), and a time, THE SYSTEM SHALL list first what the undo does: each entry that the agent added since that time is archived, each entry that it changed gets the version from before its first change since that time as a new version, which keeps the author, the kind of the author, and the approval mark of the version that it brings back, each of its waiting proposals that it made since that time is rejected, and so is each waiting proposal for an entry that the undo archives, and each entry that anybody else changed after the agent's first change since that time, or whose earlier title another active entry has now, stays and is named with that reason; WHEN the person confirms, SHALL do exactly the listed changes as one change with the person as actor, in this scope alone; and IF an entry of the list changed meanwhile, THEN SHALL change nothing and show the new list.
- **0101/FR-005** (US4): WHEN the person exports the memory of a scope and picks a folder, THE SYSTEM SHALL write into one new folder there, named from the id of the scope and the date, one Markdown file for each active entry, with its title, kind, scope, author, date, source, and text, and each secret placeholder, and each stored secret value, also one saved after the entry, as "[secret]" without its name (0026/FR-015); SHALL name each file from the id and the kind of its entry, never from its title or text; SHALL replace no file that exists; SHALL say how many files it wrote and where, and that proposals, archived entries, and earlier versions are not in them; and IF a write fails, THEN SHALL remove what this export wrote and show the reason.
- **0101/FR-006** (US1): WHILE a scope has a new or changed entry or a waiting proposal, THE SYSTEM SHALL show the memory mark on its row in the tree and the numbers in the memory line on its page; WHEN the list of a Memory tab has loaded, SHALL take the newest change that the list holds, not the time of the clock, as the point up to which the person has seen it, in every window and across restarts, so that nothing counts as new or changed until the next write of an agent, while the entries that were new keep their mark in this list until the person leaves the tab; SHALL keep the mark and the number of waiting proposals until the person decides them; and SHALL count no write of the person as new or changed.
- **0101/FR-007** (US2): WHEN an agent asks to remove an active entry in its reach and names the version that it read and a reason of 1 to 300 characters under the character rules of 0100/FR-006, THE SYSTEM SHALL keep a removal proposal and leave the entry active, also in the agent's own team, as a memory write under the refusals, limits, and records of 0100/FR-005 and 0100/FR-006, and in the same way for every agent program (0100/FR-010); and IF a removal proposal for the entry already waits, THEN SHALL refuse with that reason.
- **0101/FR-008** (US5): WHILE the daily check of a scope is on, which it is for each project and team until the person turns it off in the Memory tab, THE SYSTEM SHALL check the scope once a day while the background server runs, and at its start when the last check is older than 24 hours, without any agent and any model; SHALL flag each two active entries with titles that nearly match (A3), one entry for at most 5 such titles, and for the same ones at each check while the active entries and their titles stay the same, each active entry for which 90 days passed since the latest of: a read by an agent, a write of the entry by anybody, a confirm or an approval of the person, and its import, each active entry whose source is a file in the folder of the project that no longer exists there (a path that its text places outside that folder, a network path, and a link that leads out of it are not looked at), and the scope WHILE it holds 180 or more active entries; SHALL remove a flag WHEN its reason is gone, at once for a change, a read, or a confirm of the entry and otherwise at the next check; and SHALL change no entry, state, or pin because of a check, and open no source file.
- **0101/FR-009** (US6): WHEN the person picks "Review with an agent", one running or asleep agent, and Start, THE SYSTEM SHALL put one review request, with the person as sender and with a text that the office fixes, that names the memory requests that the review needs, with the search that leads to every active entry of the scope (0100/FR-003), and holds no text of any entry, into the queue of that agent (0012) and wake it when it is asleep (0018/FR-007); SHALL offer only agents that are not temps and whose reach holds the scope, and say that a review uses the plan of the agent; WHILE the review is open, SHALL keep every memory write of that agent to the scope as a proposal, also for its own team; SHALL show in the tab who reviews and since when, with End review; SHALL end the review WHEN the agent sends a `done` report after it got the request, WHEN the person ends it, WHEN the agent stops, is archived or deleted, or loses the scope from its reach, WHEN the request leaves the queue untyped, and 24 hours after its start; and SHALL allow one open review for a scope.
- **0101/FR-010** (US6): THE SYSTEM SHALL offer in the Memory tab the setting "Weekly review", off by default, with an agent, a weekday, and a time; WHEN the person turns it on, SHALL make one weekly schedule of the person (0025) that shows in the schedules view, that no agent can edit, switch, or delete, and that starts a review under FR-009 at each run with the fixed text, with the holds, missed runs, and notices of 0025; SHALL show at the setting the agent, day, and time of that schedule, a change of them in the schedules view included, where nobody changes its text; IF a review of the scope is open or the agent can no longer read the scope at a run, THEN SHALL start none and record the run with that reason; WHEN the person turns the setting off, or deletes the schedule in either place, SHALL show the setting as off and start no further run; and WHILE the schedule is off for a reason of 0025, SHALL show that reason at the setting.

This change modified, in other capabilities, whose files hold the final text: 0002/FR-008 ([Agent hierarchy and directives](../agent-hierarchy/SPEC.md)); 0040/FR-001, 0040/FR-003, 0040/FR-008 ([Organization view](../organization-view/SPEC.md)); 0025/FR-014, 0035/FR-001, 0035/FR-003 ([Scheduled directives](../scheduled-directives/SPEC.md)).

### Preserved behaviors

- **0101/PB-1:** Needs you gets no item of a new kind, and no notification is sent, because an entry or a proposal exists, changes, or waits (0008/FR-001, 0100/FR-005). A `done` report and a schedule notice show as they do today.
- **0101/PB-2:** Everything that the page of a project or a team shows and offers after 0097 and 0098 stays, under Overview (0040/FR-003).
- **0101/PB-3:** Showing, searching, filtering, and deciding in the Memory tab starts, stops, or restarts no agent (0040/PB-4) and queues no briefing update (0100/FR-009). Only a review wakes an agent.
- **0101/PB-4:** Outside an open review, the writes of agents follow the table Access of 0100, with one exception: a write to a pinned entry, or to an entry whose current version the person wrote, waits (0100/FR-005).
- **0101/PB-5:** The search, read, add, and replace requests of agents keep their fields and answers (0100/PB-7). The removal proposal is one more request and follows the same contract.
- **0101/PB-6:** The keys of the tree, the regions, and the agent tabs stay as they are (0040/FR-008, 0033/FR-001).

### User experience

The page of a project or a team gets two detail tabs, Overview and Memory. Overview shows first and holds the page of today with the memory line. Pressing the memory line opens the Memory tab. The tree shows the memory mark.

The drawings of the page, the tab, an entry, a proposed change, and the undo are in the [archived spec](../../changes/archive/0101-memory-tab-checks/SPEC.md#user-experience).

#### States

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

#### Accessibility

- The detail tabs are one stop in the Tab order. The arrow keys change the tab, as for the agent tabs, and the chosen tab is exposed as chosen.
- Each entry in the list has an accessible name with its title, kind, author, date, and its marks as words. No mark is only a color or a sign (0040/PB-5).
- Every action, the undo, the review, and the export work with the keyboard alone.
- Opening an entry moves the focus to its heading. Back returns it to the entry in the list, or to the next one when the entry left the list.
- The number of matches, each result of an action, and each refusal are announced once. New entries that arrive while the tab is open are announced as a number, not one by one.
- In the proposed change, "Now" and "Proposed" are headings, so that the two texts are told apart without the layout. In a narrow window they stand one below the other.
- Dialogs follow 0045, and the page has no sideways scrolling down to 360 CSS px (0033/FR-005).
- **No design link:** the texts above fix the content and the order, not the look.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Last opened | When the person last opened the Memory tab of a scope. | Time | One per scope, for the one person of the office. |
| Removal proposal (extends the proposals of 0100) | An agent's wish to remove an entry. | Reason, version it is based on, author, time, waiting or rejected | Belongs to one active entry; at most one waits for an entry. |
| Flag | A reason why an entry or a scope needs a look. | Reason, the other entry for nearly matching titles, time found | Made and removed only by the check; belongs to one entry or one scope. |
| Confirmation | The person's word that an entry is still right. | Time | The latest one per entry. |
| Review | One review of a scope by an agent. | Agent, start, end, why it ended, started by the person or by the schedule | At most one open per scope. |
| Check settings | What runs for a scope. | Daily check on or off, time of the last check, the weekly schedule if any | One per scope; removed with it. |

### Success criteria

- **0101/SC-001:** Without opening a tab, the person can tell from the tree which of 10 projects and teams have something new or waiting (10 of 10), and after the open of a tab with nothing waiting its mark is gone in every window within 2 seconds.
- **0101/SC-002:** In a scope with 200 entries, the person finds and opens a named entry in under 30 seconds with the keyboard alone.
- **0101/SC-003:** Of 6 proposals (2 new, 2 changes, 2 removals), each pair approved once and rejected once, 6 of 6 end in the state of FR-003, and agents find exactly the approved result.
- **0101/SC-004:** Each of 5 refused actions (a title in use, the 201st active entry, a text of 2,001 characters, an edit of an entry that changed, an approval of a change whose entry changed) changes 0 entries and keeps the typed text.
- **0101/SC-005:** In the independent test of US4, 2 added entries are archived, 1 changed entry has its earlier text, 1 entry is untouched and named, an entry that another agent changed between two changes of the first one is untouched and named too, and 0 versions are lost. An entry that the undo brings back shows the author and the approval mark of the earlier version (1 of 1).
- **0101/SC-006:** An export of 20 active entries writes 20 files that a plain text editor opens, replaces 0 files, and holds 0 secret names.
- **0101/SC-007:** A check of entries that meet each of the 4 reasons gives 4 of 4 flags, 0 flags for 10 entries that meet none, a day-old unread entry and a day-old import among them, and 0 changed entries; no agent gets any text because of it.
- **0101/SC-008:** In a review of a team memory by a member of the team, 5 of 5 writes wait as proposals, and the first write after the end of the review is active at once.
- **0101/SC-009:** In a new office 0 weekly reviews run; after the person turns one on, 1 schedule shows in the schedules view, and after the person turns it off, 0 runs follow.
- **0101/SC-010:** An automated accessibility scan finds 0 serious or critical violations in the list, an open entry, a proposed change, the undo, and the review dialog, in a wide and in a 360 CSS px window.

### Edge cases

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

### Assumptions

- **0101/A1 (stated limit):** On Windows, and wherever 0080 cannot hide the private folder, an agent process can change the stored entries directly. There the approval in this tab is no barrier, and "proposals only" in a review holds only for the requests of the agent.
- **0101/A2:** Overview is the first tab each time the person selects a project or a team, so that the page opens as it does today.
- **0101/A3:** Two titles nearly match when, after case, punctuation, and repeated spaces are ignored, they are equal, or differ in no more characters than one tenth of the length of the longer title, rounded down.
- **0101/A4:** The 90 days count from the latest of: the last read by an agent, a write of the entry by anybody, a confirm or an approval by the person, and its import. Opening an entry in the tab does not count, because a look at a flagged entry would hide its flag without a decision.
- **0101/A5:** A scope is near its cap of 200 from 180 active entries on.
- **0101/A6:** The daily check and the weekly review are set for each project and team in its own Memory tab. The Settings view does not change.
- **0101/A7:** An approved removal archives the entry, so that a wrong approval can be taken back. Only the person deletes permanently.
- **0101/A8:** An undo works in one scope. An agent that wrote in its team and in its project is undone in each tab. An undo names one agent; what its temps wrote is undone by naming each temp.
- **0101/A9:** An entry that the person approved without an edit counts as written by the agent, so the undo covers it. One that the person edited does not.
- **0101/A10:** The agent of a review keeps its cap of 20 waiting proposals (0100/FR-006), so a review gives at most 20 at a time.
- **0101/A11:** The review uses the `done` report that agents already have. When it goes to the person, it shows in Needs you as every report does.
- **0101/A12:** The person's marks of new and changed and the state of the daily check switch are not in the office backup. Pins are (0100/FR-008).

### Out of scope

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

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0100-project-team-memory - 2026-12-27 - new capability
- 0101-memory-tab-checks - 2026-12-27
