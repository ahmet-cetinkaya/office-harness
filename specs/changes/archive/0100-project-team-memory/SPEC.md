---
status: shipped
shape: full
capability: project-team-memory
approved_by: Ahmet Çetinkaya
approved_at: 2026-12-23
---

# 0100: Memory of a project and a team

## Intent

What one agent learns about a project is lost to the next one: a decision, a trap in the build, or the way to run a check lives in one session and ends with it. The person then explains the same thing again to each agent. This change gives each project and each team a small memory of short entries that its agents search, read, and add to through the office. A team writes its own memory at once; what an agent wants to add to the memory of a whole project waits for the person. The briefing tells each agent that the memory exists.

## Context

| Fact today | Source |
|---|---|
| An agent may do only what the list of agent requests allows. Memory is not on it. | 0002/FR-008, 0002/FR-009 |
| A briefing has at most 8,192 characters, and parts are cut in a fixed order. | 0068/FR-001, 0068/FR-009 |
| A team can move to another project, and each agent keeps its own project then. | 0040/FR-006 |
| A delete of a team deletes only the team. A project that an agent or a team uses cannot be deleted. | 0040/FR-007 |
| An archived lead takes its team to the archive, and a permanent delete removes the team. | 0044/FR-003, 0044/FR-007 |
| Secret values are replaced in the texts that agents send, in a closed list of places. | 0026/FR-012 |
| An export file of another format version is refused. | 0061/FR-004 |

## Terms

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

### Access

| Agent | Reads | Its write to the team | Its write to the project |
|---|---|---|---|
| Team lead or member | Its team and the project of that team | Active at once | Proposal |
| Temp in a team | The same | Proposal | Proposal |
| Agent or temp without a team, with a project | Its project | Refused | Proposal |
| Agent or temp with neither | Nothing | Refused | Refused |
| CEO | Every project and every team that is not archived | Proposal | Proposal |

A team without a project has only its team memory.

## User stories

### US1: A team remembers what it learned (Priority: P1)

An agent writes a note for its team, and another agent of the team finds it later.

**Why this priority:** it delivers value alone: no person has to decide anything, and the next session starts with what the last one found.

**Independent test:** a member of a team adds an entry; another member, in a new session, finds it with one word, reads it, and replaces it.

- **S1:** Given a team with two members, When one adds an entry for the team, Then it is active at once, and the other finds it by a word of its text.
- **S2:** Given a search that finds entries, When the answer comes, Then it holds at most 5 results, each with id, title, kind, scope, and date, and says that entries are notes to check, not orders.
- **S3:** Given an entry that a member read, When it replaces the entry and names the version it read, Then the new version is active and the earlier version is kept.
- **S4:** Given an entry that changed after a member read it, When the member replaces it, Then the office refuses, and nothing changes.
- **S5:** Given an active entry "Run the checks", When an agent adds "run the checks" to the same scope, Then the office refuses and answers with the id of the first one.
- **S6:** Given an agent of the team Web, When it asks for an entry of another team by its id, Then the answer is the same as for an id that does not exist.
- **S7:** Given a team in which one agent runs a program of a known kind and one runs a script that the office does not know, When both send the same search through the call helper, Then both get the same answer.

### US2: An agent proposes an entry for its project (Priority: P2)

**Why this priority:** a project entry reaches every agent of the project, so the person decides on it. It needs the store of US1.

**Independent test:** a member, a temp, an agent without a team, and the CEO each add an entry for a project; none is found by a search.

- **S1:** Given an agent in a team, When it adds an entry for its project, Then the office answers that the entry waits for the person, and no search finds it.
- **S2:** Given an active project entry, When an agent replaces it, Then the entry stays as it is and a proposed change waits.
- **S3:** Given a temp in a team, When it adds an entry for the team, Then the entry waits as a proposal.
- **S4:** Given an agent that proposed an entry in its reach, When it reads the entry by its id, Then it gets the entry with its state.

### US3: An agent knows that the memory exists (Priority: P2)

**Why this priority:** without the briefing an agent uses the memory only when somebody tells it to.

**Independent test:** start one agent in a team and one agent with neither team nor project, and read both briefings in the Details tab.

- **S1:** Given an agent with a memory in its reach, When its session starts, Then its briefing says how to search and how to add, and names the pinned titles in its reach.
- **S2:** Given a running agent, When entries are added, changed, or pinned, Then no briefing update goes into its queue.
- **S3:** Given a briefing that passes 8,192 characters, When the office cuts it, Then the pinned titles go first.

### US4: The memory follows the office (Priority: P3)

**Why this priority:** moves, deletes, and restores are rare, but a wrong result shows notes to the wrong agents or loses them.

**Independent test:** move a team with entries to another project, export and import the office, and delete the team.

- **S1:** Given a team with entries and a waiting project proposal, When the team moves to another project, Then its team entries go with it, its agents read the new project, and the proposal stays with the old project.
- **S2:** Given a team with 12 entries, When the person deletes it, Then the question names 12 memory entries, and after the confirm they are gone.
- **S3:** Given an office with entries, When the person exports it and imports it into an empty office, Then each project and team has its entries.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL keep each entry for exactly one scope, under an id that shows neither a count nor an order, with a title of 1 to 120 characters on one line, a text of 1 to 2,000 characters, a kind, its author, its time, an optional source of at most 300 characters on one line (a file path or a commit), and a state; WHEN an entry changes, SHALL keep each earlier version with its author and time and overwrite none, within the caps of FR-007; and SHALL keep all of it across restarts of the background server, on this machine only, with nothing written to a repository, a project folder, or the configuration of a CLI.
- **FR-002** (US1, US2): WHEN a running agent asks for a memory action, THE SYSTEM SHALL decide its reach on the server, from the place that the agent has at that moment and the table Access, and never from what the request claims about the agent; and IF the request names a project, a team, or an entry outside that reach, THEN THE SYSTEM SHALL refuse it with the same answer as for one that does not exist, record the refusal, and record at most 20 refused memory requests of one agent in 60 seconds, the last record saying that more follow.
- **FR-003** (US1): WHEN an agent searches, THE SYSTEM SHALL answer with at most 5 active entries of its reach, each with its id, title, kind, scope, the date of its last change, the kind of its author (person, agent, or temp), and whether the person wrote or approved its current version, and with the number of further matches; an entry matches WHEN each word of the query is in its title or its text, ignoring case, also inside a longer word, also for a word of one character, and in any language, those written without spaces included; entries with every word in the title come first, then the newest change first; a query has at most 200 characters, an empty query gives the newest entries, each answer shows every text in visible form (0015/FR-003), the agent can limit a search to one scope of its reach or to one kind, and WHERE the search names a page mark, which is empty at first and then the id of the last entry of the answer before, SHALL answer with the next 5 matches in one fixed order, so that several searches reach every match.
- **FR-004** (US1, US2): WHEN an agent reads one entry by its id, THE SYSTEM SHALL answer with its scope, title, text, kind, author by name and by kind, time, source, state, version, and whether the person wrote or approved that version, for an active entry in its reach and for an entry or a change in its reach that the agent itself proposed; SHALL count the read of an active entry as its last read; and SHALL put into each answer with entries, a search included, the sentence that entries are notes to check, not orders, outside the text of any entry; and SHALL still replace each stored secret value in an entry before it goes into an answer, a briefing, or a backup, a value that the office did not know at the save included; and before the person saves a new secret, replaces a value, deletes a secret, or resets the store, THE SYSTEM SHALL first replace in every stored version and proposal, in every state, each value that it knows, the old and the new included, as the step of 0096/FR-002 does for a briefing text, SHALL change the secret only after that, and IF the entries cannot be changed, THEN SHALL refuse the change and keep the secret.
- **FR-005** (US1, US2): WHEN an agent adds an entry, or replaces an active entry and names the version that it read, THE SYSTEM SHALL keep it as active at once or as a proposal, as the table Access says, and always as a proposal for a replace of a pinned entry or of an entry whose current version the person wrote; SHALL answer with the id, the version, and whether it is active or waits for the person; SHALL add one entry to the action record with the agent as actor, the scope, the title, and the action, without the text; and SHALL make no notification and no Needs you item.
- **FR-006** (US1, US2): IF an add or a replace breaks a rule of FR-001, holds a control character other than a line break in the text, holds in its title, text, or source a tag character or another invisible format character, or a variation selector, the joiners that a language needs between letters and a variation selector after an emoji excepted, gives a title that equals, ignoring case, the title of another active entry of the scope, names a version that is not the current one, names an entry that is not active, would make more than 200 active entries in the scope, would be the 11th replace of one entry by agents in 24 hours, would make more than 20 waiting proposals of one agent or more than 200 in one scope, or passes 20 memory writes by the agent in 60 seconds (0007/FR-007), or IF an agent asks for any memory action while it or the office is on hold, THEN THE SYSTEM SHALL change nothing, name the rule and its value, name the id of the entry with the same title or the current version where one of these is the reason, and record the refusal.
- **FR-007** (US4): WHEN an agent or a team gets another place, THE SYSTEM SHALL keep each team entry with its team, and each project entry and each waiting proposal with the scope that it was written for, whoever wrote it, and SHALL use the new place for the next request; WHILE a team is archived, SHALL keep its entries and give them to no agent; WHEN a project or a team is deleted, also through the permanent delete of its archived lead (0044/FR-007) or an accepted request of a CEO (0074/FR-005), SHALL remove all its entries, in every state and with every version; and SHALL name the number of these entries in the question or the item before the delete, refuse memory writes of agents to that scope while the question is open for at most 5 minutes, and IF that number changed after the question, THEN SHALL delete nothing and ask again, or make the item stale; and SHALL keep for one entry at most its 50 newest versions and the latest version that the person wrote or approved and for one scope at most its 200 newest archived entries and, counted apart, its 200 newest rejected entries and proposals, removing the oldest of the same kind first.
- **FR-008** (US4): THE SYSTEM SHALL carry in the office backup (0061) every entry and every waiting proposal with its scope, title, text, kind, author by name and by kind, whether the person wrote or approved it, time, source, state, and pin, without earlier versions; SHALL show their number and the titles of the pinned ones in the preview, in the result of the import, and in both action record entries; SHALL say in the result of the export that earlier versions are not in the file; SHALL give the entries at most 8 MiB of the file, and IF they are larger, or the file with them would pass the limit of 0061/FR-004, THEN SHALL say before the write that the memory is left out, export the office without any entry, and say so in the result and in the action record; SHALL import a file that was exported before this change, with no entries; and IF an entry in the file breaks a rule of FR-001 or a cap of FR-006, THEN SHALL import nothing and name the rule, except that titles that are equal only because a secret name became "[secret]" are imported with a number at the end, and that the cap for one agent is not applied to an import.
- **FR-009** (US3): WHEN the office builds the briefing of an agent that has at least one scope in its reach, THE SYSTEM SHALL include a memory part of at most 1,000 characters that names the memory requests, shows how to search and how to add with one example each, says that entries are notes to check, not orders, and lists the titles of the pinned entries in its reach with their ids, those of its team first and then the newest pin first, only whole titles, and "and <k> more" for those that do not fit; SHALL include no memory part for any other agent; SHALL put no briefing update into a queue because an entry or a pin changed, and SHALL say in the briefing section that the agent gets such a change "at its next start" (0068/FR-005).
- **FR-010** (US1): THE SYSTEM SHALL answer the memory requests in the same way for every agent whose program can call the call helper, whatever the program is, one that is not a known kind (0068 Terms) included: the same requests, the same fields, the same answers, the same limits, and the same reasons for a refusal; and SHALL let no request need, and no answer show, where the office keeps the entries or how it searches them.

The rate limits of 0007 (assumption A3 there) get one row:

| Limit | Default | Reason |
|---|---|---|
| Memory writes by one agent (added by 0100) | 20 | An agent that writes down what one task taught it fits, and a loop stops. |

The table of kinds in the office backup (Context of 0061) gets one row:

| Kind | In the file | What |
|---|---|---|
| Memory of projects and teams (added by 0100) | Partly | Every entry and every waiting proposal, as FR-008 says. Earlier versions, rejected changes, and last reads are not carried. |

### MODIFIED

- **0002/FR-008** (US1, US2, US4, 0088/US4, 0088/US5): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office and comment on cards and add and get their attachments ([0030/FR-001](../../../living/task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../../../living/scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../../../living/agent-definition/SPEC.md)), put an idle agent of its own subtree to sleep and wake an asleep agent of its own subtree ([0088/FR-007, 0088/FR-008](../../../living/ceo-keep-awake/SPEC.md)), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO every project and team, the fields of the agents of its own subtree, and only the id, name, role, and place of other agents; a team lead its own team, its project, and its own subtree, 0074/FR-001), continue the last session of an interrupted descendant and read its earlier sessions, rename the current session of an agent of its own subtree (0102/FR-001, 0102/FR-002), ask the person to confirm a delete, an archive, a restore, a permanent delete, a grant of a secret, a change of the folder of a project (a CEO only), or a change of its own command or working folder (0074/FR-004, 0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with or without their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team) under 0074/FR-002 and 0074/FR-003, and, for any agent, list the cards of which it is the assignee, read such a card, and comment on it and add and get its attachments ([0090/FR-008](../../../living/task-page/SPEC.md)), and, for any agent with a project or a team in its reach, search, read, and add to the memory of the projects and teams in its reach and propose changes of it (0100/FR-002 to 0100/FR-006). (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088, 0090, 0097, 0098, 0100, 0102)
- **0007/FR-007** (US3): IF an agent's agent-made action would exceed one of the rate limits in the table under Assumption A3, with the row added by 0015, the row added by 0026, the row added by 0030, the row added by 0035, the row added by 0074, and the row added by 0100, THEN THE SYSTEM SHALL refuse the action with a reason that names the limit and its value, counting each kept board change by an agent, each kept comment, each kept attachment, and each copy of an attachment that an agent gets from a card (0090), each kept schedule change by an agent, each kept definition change of an agent by an agent (0037), and each kept structure change by an agent, each kept rename of a session by an agent (0102), each kept change of CLI settings by an agent, each request for a confirmed action (0074), and each memory write (0100) as one action, except one that 0107/FR-002 refuses, and a read of the board, of a card, of schedules, of the structure, or of the memory as none. (modified by 0026, 0030, 0035, 0037, 0074, 0090, 0100, 0102, 0107)
- **0007/FR-009** (US3): THE SYSTEM SHALL let the user change each rate limit in the office settings, the limit of reads of secrets by one agent (`limit_secret_reads_per_agent`) and the limit of board changes by one agent (`limit_board_changes_per_agent`), the limit of schedule changes by one agent (`limit_schedule_changes_per_agent`), the limit of structure changes by one agent (`limit_structure_changes_per_agent`, 1 to 100), the limit of memory writes by one agent (1 to 100), and the cap of agent-made schedules per agent (`limit_schedules_per_agent`, 1 to 50) included, and SHALL apply a changed value to the next agent-made action, the limit of creates by one agent included, which also counts each kept definition change of an agent by an agent (0037). (modified by 0026, 0030, 0035, 0037, 0074, 0100)
- **0026/FR-012** (US5): BEFORE the office stores or sends agent-supplied text, THE SYSTEM SHALL replace each exact occurrence of any stored secret value, also an occurrence that is split across two chunks of terminal output, by the placeholder `[secret NAME]`. This covers every place below, and no place is left to a caller's judgment:
  - (a) stored recent output of a session and the replay shown when the person attaches;
  - (b) action record texts, including the entries of the 0017 sweep and the entries of directives, reports, refusals, and reads;
  - (c) the stored display text of every process identity and every helper identity (0017), where the hash of the whole command line is computed from the original command line before the replacement, so that the sweep still matches the process;
  - (d) notification texts, Needs you items, and reports (0015), including the report line typed into a parent's terminal;
  - (e) the stored task text of an agent (0011);
  - (f) a directive (0012): its entry in a target's queue, the text typed into the target's terminal, and its record entries;
  - (g) the name, objective, and startup prompt that an agent gives to a new agent or a temp (0002, 0020), as stored and as typed, and the finished temp records (0020);
  - (h) events and answers that the office sends to a client and that carry text from (a) to (g), (i), (j), or (k);
  - (i) the title and the body of a card, a comment, and the name of an attachment that an agent sends (0030, 0090), and the old and new values of the activity entries made from them;
  - (j) the content and the file name of a document of a Needs you item, and the choices of a report, before the office keeps them and again each time before it shows them (0107/FR-004);
  - (k) the title, the text, and the source of each version of a memory entry and of each proposal (0100), also when the person typed them.

  It does not cover the live stream to an attached terminal (A3), text that the person typed in the desktop app other than a briefing text (0096/FR-001, 0096/FR-002) and (k), the content of an attachment file (0090/FR-012), or text other than a briefing text that the office stored before the secret was saved (A13). (modified by 0090, 0096, 0100, 0107)
- **0040/FR-007** (US3): THE SYSTEM SHALL open each row action menu on a secondary click on its row, from a menu sign on the row that is for the pointer only, adds no tab stop, and is not an accessible control inside the tree item, and from the keys of FR-008; SHALL offer in a project row's menu New team, New agent, From template, Rename, and Delete project; in a team row's menu Add lead WHILE the team has none, Add member, From template, Rename, Move to, Change lead WHILE the team has a lead, and Delete team; in an active agent row's menu (the CEO row included, which also offers New team) Open, Rename, Move to, Make lead, and Change lead where FR-006 allows them, Start WHILE the agent is not running and not asleep, Wake WHILE it is asleep, Stop (End temp for a temp) WHILE it is running, with the question of 0002/FR-007 for an agent with agents below it, and Archive with the question of 0044/FR-001 for an agent that is not a temp, each with the confirmations that it has today; and in an archived agent row's menu Open, Restore, and Delete permanently with the count of 0002/FR-006 and the worktree question of 0010/FR-005 (0044/FR-005, 0044/FR-007). WHEN the person deletes a team and confirms a question that names the number of agents that lose their team and the number of memory entries of the team, THE SYSTEM SHALL delete only the team and its memory entries (0100/FR-007), keep every agent with its status, show its lead and members as agents without a role in the No team group of their own project, each temp under its parent, and apply the new tree at once, with the holds, as FR-006 says for a change of place. IF the agents that an archive, a permanent delete, or a stop with descendants would affect differ from those that its question named, or a delete of a project or a team would remove another number of memory entries than its question named, THEN THE SYSTEM SHALL change nothing and ask again with the current agents. IF the person deletes a project that an agent or a team uses, archived ones included, THEN THE SYSTEM SHALL refuse, name the agents and the teams that use it with each archived one marked as archived, and change nothing. (modified by 0044, 0098, 0100)
- **0068/FR-001** (US1): WHEN the office gives an agent a briefing, THE SYSTEM SHALL build it from the current tree and definition and, for its memory part, from the pinned entries (0100), and include, in this order: the agent's system prompt (0079/FR-001); then the office facts, which are the agent's name, role (CEO, team lead, member, "temp" for a temp, and "no role" for an agent without a role), team ("no team" when it has none) and project; its lead's name and role, or that its lead is the person; the names and roles of its direct members, at most 20, and "and <k> more" after them, or that it has no members and cannot send directives; that the office channel is the only path to other agents of the office; the call helper and the request names, with one example each, to ask who it is and who it can reach (FR-008), to read the state of its subtree, to send a directive to a descendant, and to send a report to its lead or to the person; the names of the environment variables that the call helper reads, never their values; the language line of 0099/FR-002; and the memory part of 0100/FR-009 WHERE the agent has a project or a team in its reach; and last its persona when it has one; SHALL show each name of an agent, team, and project, each pinned title, the system prompt, and the persona in visible form (0015/FR-003); THE SYSTEM SHALL NOT put a call credential, a hook secret, or the value of an environment variable of the office additions into a briefing, SHALL replace each stored secret value in it as 0026/FR-012 does, and SHALL keep a briefing at most 8,192 characters long under FR-009, with the system prompt counted in. (modified by 0073, 0079, 0099, 0100)
- **0068/FR-009** (US1): WHEN the briefing that FR-001 builds, after the replacement of secret values, passes 8,192 characters, THE SYSTEM SHALL cut parts in this order and stop as soon as the briefing, with the note of this requirement, fits: first the pinned titles of the memory part, one at a time from the end of the list, each counted in "and <k> more"; then the listed names of direct members, one at a time from the end of the list, each counted in "and <k> more"; then the example of each request, those of the memory part included, keeping the request names; then the end of the persona, down to no persona; then the end of the system prompt, down to no system prompt; THE SYSTEM SHALL never cut the agent's name, role, team, or project, its lead, the number of its direct members, whether it may send directives, the office channel rule, the rule about the CLI's own messaging, the call helper, the request names, those of the memory part included, the names of the environment variables, or the language line; and SHALL end a shortened briefing with the note "This briefing was shortened (<cut parts>). Ask the office who you are for the rest.", where the cut parts are "pinned titles", "member names", "request examples", "persona", and "system prompt" as they apply. (modified by 0073, 0079, 0099, 0100)
- **0068/SC-009:** Of 6 briefings built with parts that pass 8,192 characters, one for each stop of FR-009 (after pinned titles, after member names, after request examples, inside the persona, at no persona, inside the system prompt), 6 of 6 are at most 8,192 characters, hold every part that FR-009 never cuts, cut only in the order of FR-009, and end with the note that names the cut parts; 1 of 1 briefing under the limit has nothing cut and no note. (modified by 0073, 0079, 0100)
- **0106, term Part** (US3): the text of the term becomes: "One of: the system prompt; the agent's name, role, team, and project; its lead; its direct members; the office channel rules with the names of the environment variables; the request names with their examples; the language line (0099); the memory part (0100/FR-009); the persona." A change note that the agent gets anyway, after it got its first project or team or another one included, then holds the memory part when that part changed, and so does the note at the start of a continued session; a changed entry or pin alone queues nothing (0100/FR-009). (modified by 0100)
- **0099/SC-006:** A briefing that is cut at each stop of 0068/SC-009 holds the whole language line (6 of 6). (modified by 0100)
- **0079/FR-002** (US1): THE SYSTEM SHALL generate the office facts of each briefing from the current tree and definition and the agent language, and, for the memory part, from the pinned entries (0100/FR-009), SHALL put them into every briefing whatever the system prompt says and whether Expert mode is on or off for the agent, and SHALL NOT let the person or an agent edit, hide, or remove any of them, except that a change of an entry or of a pin changes the pinned titles of the memory part; the office facts are the parts of 0068/FR-001 that its text names between the system prompt and the persona (the agent's name, role, team, and project; its lead; its direct members; that the office channel is the only path to other agents; the call helper and the request names with one example each; the names of the environment variables; the language line of 0099/FR-002; the memory part) and the rule about the CLI's own messaging of 0068/FR-003. (modified by 0099, 0100)
- **0061/FR-003** (US2): WHEN the person picks a file to import, THE SYSTEM SHALL read and check the whole file before any write, and SHALL show a preview as plain text (0016/FR-009) that lists every agent with its CLI command, working folder, flags, environment variable names, startup prompt, hold, and, for an own worktree, its branch name; every project with its folder; every schedule with its target, its text, and, for a new temp target, its parent, CLI command, working folder, and own worktree choice; every template as 0009/FR-008 shows it; the number of teams, cards, tasks, task sessions, and memory entries (0100/FR-008), with the titles of the pinned ones; each setting that the file sets to a value that differs from the office's current one, the switches that let agents manage schedules and edit definitions first; and SHALL NOT open, list, or contact any path of the file, and SHALL NOT check whether a working folder, project folder, or new-temp schedule folder exists (0037 reports a missing folder when the agent starts); and SHALL write nothing until the person confirms. (modified by 0100)
- **0061/FR-004** (US2): IF the file has a format version that this build does not read, cannot be read as an export file, is larger than 32 MiB, holds a field or a kind that its format version does not define, holds a non-empty environment value or a value of a kind that the table of Context marks "No", holds a secret placeholder that has a name (exactly the shape of Terms; "[secret]" and text of another shape pass), holds a link to a record of the file that the file does not hold, or holds a record that the office would refuse to create (a folder that does not exist and a link that the file marks "not carried" are never a reason, even where the office refuses a new record for them, because the file may come from another machine or from an office that has since changed; a name that repeats ignoring case, a control character in a field where the office refuses it (a schedule name, 0025/FR-001; a card field other than the note, 0027/FR-006; a card note or a startup prompt that holds any control character but tab and line feed), a place that the tree rules of 0002/FR-001 refuse, a team template of more than 50 agents, more cards than the board cap (0027), more than 200 schedules (the top of the range of the schedule cap, 0025/FR-002), more than 50 agent-made schedules of one maker (the top of the range of the cap per agent, 0035/FR-004; a maker that the file marks "not carried" counts toward no maker, so schedules of reused names never merge into one count), a value outside the limit of its field; a memory entry that breaks a rule of 0100/FR-001 or a cap of 0100/FR-006 as 0100/FR-008 says; a count above a cap that the file sets lower than that count is not a reason, because the office lets a lowered cap stand until the next save), THEN THE SYSTEM SHALL refuse the whole file, name the record, the field, and the reason, never the value of the field, and write nothing. (modified by 0100)
- **0044/FR-007** (US3): WHEN the person deletes an archived agent permanently and confirms, THE SYSTEM SHALL do what a delete does before this change for that agent and for every archived agent of its archive set below it, with the count question of 0002/FR-006 and the worktree questions of 0010/FR-005 and 0010/FR-006; SHALL remove its archived team with it and the memory entries of that team, their number named in the same question (0100/FR-007); and SHALL keep the action record entries and the finished temp entries. THE SYSTEM SHALL offer Delete permanently only for an archived agent. IF the person asks to delete a project that an archived agent or an archived team uses, THEN THE SYSTEM SHALL refuse as 0040/FR-007 does and name each archived one as archived. (modified by 0100)
- **0074/FR-005** (US3): WHEN a CEO asks to delete or archive a project or a team of its own subtree, to change the folder of a project, to archive an agent of its own subtree, to restore or permanently delete an archived agent whose last place was in its own subtree (the asking agent names it by the id it knew before the archive, and the office never lists an archived agent to an agent), or to grant a secret to an agent of its own subtree, or a team lead asks the same for an agent of its own subtree, or either asks for an own change (FR-004), THE SYSTEM SHALL change nothing and put one confirmation item in Needs you that shows the asking agent, the action, each target by name, and every agent that the action also ends, removes, or restores (as the person's own confirmation shows it, 0044/FR-001, 0044/FR-006, 0044/FR-007), the number of memory entries that a delete removes (0100/FR-007), and, for a change of the folder of a project, its folder now, the new folder, and each folder agent (0097 Terms), and, for a grant, the secret name and never its value, and the content of FR-010, and, WHERE the request names a document that keeps the rules of 0107/FR-002, that document below the actions, which changes nothing in what the office shows or runs; IF the document breaks one of those rules, THEN THE SYSTEM SHALL refuse the request and make no item; THE SYSTEM SHALL run exactly the shown action as the person's confirmed action only when the person accepts that item, and SHALL check again every rule of the person's action when the person accepts (the target exists, the switches and holds, 0044, 0026/FR-005) and refuse a failed check with its reason; IF the agents that the action would also end, remove, or restore at acceptance differ from those that the item shows, THEN THE SYSTEM SHALL change nothing and make the item stale (0040/FR-007); every request SHALL need its own acceptance each time, so that no earlier acceptance, no setting, and no "always allow" lets a later request pass; a newer request for the same action and target SHALL make the earlier item stale; THE SYSTEM SHALL keep at most 10 open confirmation items per asking agent and refuse a further request with the reason until the person answers one; THE SYSTEM SHALL tell the asking agent when its item is accepted and done, declined, stale, or refused at acceptance, with the reason; an agent SHALL NOT accept, decline, or dismiss an item; the notification of the item SHALL carry no secret value and no command value; THE SYSTEM SHALL refuse at request time, with the reason that only an archived agent is deleted permanently, tell the asking agent the reason, record the refusal, and make no item for a request to delete permanently an agent that is not archived; and a revoke of a grant of an agent of its own subtree SHALL need no item. (modified by 0097, 0100, 0107)
- **0061/FR-001** (US1): WHEN the person picks "Export office" and a file in the desktop app, THE SYSTEM SHALL read the office as of one moment, without stopping, starting, or changing any agent, schedule, or record except for the one action record entry of FR-008, and write one plain-text file, readable only by the OS user who owns the office (also on Windows, and also when it replaces a file), that starts with a format version and holds every kind that the table of Context marks "Yes" or "Partly", complete, memory entries excepted when 0100/FR-008 leaves them out, with each link to an agent, temp, or team that the file does not carry written as the plain-text name that the office shows for it, marked "not carried"; and IF making the placeholders nameless would make two names of one kind repeat ignoring case, THEN THE SYSTEM SHALL write no file and name both records, memory entries excepted, which 0100/FR-008 imports with a number; and IF the file would be larger than the limit of FR-004 (an office over the limit cannot be exported), or the write fails, THEN THE SYSTEM SHALL leave no partial file, leave a file that already exists at that path unchanged, and say the reason, naming the limit and the size for the size case. (modified by 0100)

### PRESERVED

- **PB-1:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021), and no office data leaves the machine (0001/FR-005).
- **PB-2:** The other requests of the agent channel keep their rules, the structure switch included: a CEO reads the memory of every team but still reads only the id, name, role, and place of agents outside its subtree (0074/FR-001).
- **PB-3:** A delete of a team keeps every agent, and a delete of a project that an agent or a team uses is refused (0040/FR-007).
- **PB-4:** The changes that give a running agent a briefing update stay the ones that 0068/FR-004 lists.
- **PB-5:** A change of place starts, stops, or restarts no agent and types nothing into a terminal (0040/FR-006).
- **PB-6:** An export file holds no secret name and no secret value: a placeholder in an entry is written as "[secret]" (0061/FR-002).
- **PB-7 (contract of the requests, new here and kept from now on):** What an agent sends and receives for a search, a read, an add, and a replace is fixed by FR-002 to FR-006 and FR-010 alone. A later change of the place where entries are kept, of the search, or a later use of an outside memory program changes no request, no field, no id, no limit, and no reason that an agent sees.

## User experience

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

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Memory entry | One note of a project or a team. | Title, text, kind, source, state, author, time of the last change, current version, pinned or not, last read | An id that never changes and is never used again. Belongs to exactly one scope, and keeps that scope for life. |
| Version | One earlier or current form of an entry. | Number, title, text, kind, source, author, time | Belongs to one entry. Removed with it, or as the oldest past the cap of FR-007. |
| Proposed change | A replace of an active entry that waits for the person. | The new title, text, kind, and source; the version it is based on; author; time; waiting or rejected | Belongs to one active entry. |
| Author | Who wrote a version: the person or an agent. | Name at the time of the write, and whether it was a temp | Stays readable after the agent is renamed, archived, or deleted. |

## Success criteria

- **SC-001:** For the 5 agents of the table Access and one team and one project scope each, 5 of 5 reads and 10 of 10 writes give the result of the table.
- **SC-002:** An agent of one team that asks for 10 entries of another team by id, by search, and by a false claim about its team gets 0 of them, and each answer equals the answer for an unknown id.
- **SC-003:** For 10 searches in 5 languages, two of them written without spaces, each with a word that stands inside a longer word, 10 of 10 find the expected entry.
- **SC-004:** With 200 active entries in each of 10 scopes, 95 of 100 searches of an agent are answered within 1 second.
- **SC-005:** When two agents replace the same version of an entry at the same moment, 1 replace is kept, 1 is refused with the current version, and the earlier version is still there (5 of 5 runs). A replace by a team member of a pinned entry of its team, and of one whose current version the person wrote, waits for the person (2 of 2).
- **SC-006:** Each refusal of FR-006 (a title of 121 characters, a text of 2,001, an unknown kind, a control character, the same title in other case, an old version, an archived entry, the 201st active entry, the 21st waiting proposal of one agent, the 21st write in 60 seconds, a hold, an invisible tag character, the 11th replace of one entry in 24 hours) changes 0 entries, names its reason, and is recorded (13 of 13).
- **SC-007:** A stored secret value in the title, the text, and the source of an entry shows in 0 of the stored entry, the answers, the briefing, and the action record. For a value that was saved after the entry, a search for a part of it finds 0 entries, and after its replacement the old value shows 0 times, except that a line of the action record that was written before the secret was saved keeps its title (0026/A13).
- **SC-008:** After the move of a team, its agents find the entries of the team and of the new project and 0 of the old project; after an export and an import, each scope has the same entries, states, and pins as before (2 of 2). Every file that an export writes can be imported, one with two titles that differ only in a secret name included.
- **SC-009:** In a run in which 3 agents add, replace, and search 50 times, 0 files change in the project folder, the worktrees, and the configuration folders of the CLIs, and 0 briefing updates are queued.
- **SC-010:** Of 5 briefings (a lead, a member, a temp, a CEO, an agent with neither team nor project), 4 hold a memory part of at most 1,000 characters and 1 holds none.
- **SC-011:** The same sequence of 6 requests (add, search, read, replace, a refused replace of an old version, a refused read outside the reach) from one agent of each of the 5 known kinds and from one script that is not a known kind gives, apart from ids, names, and times, the same 6 answers (6 of 6 agents).
- **SC-012:** The descriptions of the memory requests and the answers of SC-011 name the place where entries are kept, the way of the search, or a memory program 0 times.

## Edge cases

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

## Assumptions

- **A1 (stated limit):** On Windows, and wherever 0080 cannot hide the private folder, an agent process can read or change the stored entries directly. There the approval of the person is no barrier, only an order of work. The documentation shipped with the app says so.
- **A2:** 0100 and 0101 go into the same release. In a build with 0100 alone, team memory works, project proposals only wait, and no entry is pinned, because the person decides and pins in 0101.
- **A3:** The project of an agent in a team is the project of the team, not its own project, because the team entries and the reads must change together when the team moves (0040/FR-006 keeps the own project of each agent).
- **A4:** Waiting proposals have caps of their own (20 for one agent, 200 for one scope), because the cap of 200 active entries does not stop a loop of proposals.
- **A5:** Stored secret values are also replaced in the entries that the person writes (0101), because every entry goes to agents. 0026/FR-012 leaves out what the person types, so its text changes here.
- **A6:** A hold refuses reads of the memory too, as it does for the board (0030/FR-002).
- **A7:** A write of an agent to a pinned entry, or to an entry whose current version the person wrote, waits for the person, also in the agent's own team. Otherwise an agent could put its own words under a mark of the person, into the briefing of others.
- **A8:** The default texts of the roles and the CEO guide do not change (0079/FR-003, 0073/FR-001). The memory part names the requests for every role.
- **A9:** With the longest default text, persona, and member list a briefing already passes its limit. The memory part then takes up to 1,000 characters more, and the cut removes the pinned titles and then more member names.
- **A10:** Earlier versions are not in the backup, so that long histories cannot push an export over its 32 MiB (0061/FR-004).
- **A11:** Memory reads are not recorded, as reads of the board are not counted. The office keeps only the last read time of an entry, which 0101 uses.
- **A12:** The texts here start from the living specs, which hold 0096, 0097, 0098, 0099, 0102, 0106, and 0107. In 0026/FR-012 the memory is item (k), after the item (j) of 0107. 0106 lists the parts of a change note, so its term Part gets the memory part.

## Out of scope

- The Memory tab of the person, the decision on proposals, pins, checks, and the removal of entries: 0101.
- Search by meaning, and any model that the office runs or calls for the memory.
- A memory for the whole office beyond the projects and teams.
- Syncing memory between machines.
- Memory files in the repository, and reading or writing the memories that the CLI programs keep themselves.
- Finding secrets that the office does not know.
- An outside memory program. This change integrates none; PB-7 only keeps the requests the same when a later change does.
- Moving an entry to another scope. An agent or the person adds it there.
- Split: proposed "memory store and requests" and "memory part of the briefing"; kept as one, because the request for this spec set its content, and an agent does not use a memory that nothing tells it about.
