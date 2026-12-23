---
status: shipped
shape: full
capability: server-and-terminal
supersedes: 0025/FR-013, 0035/FR-003
approved_by: ahmet-cetinkaya
approved_at: 2026-12-13
---

# 0061: Office backup and restore

## Intent

The office keeps everything the owner built in one place on one machine: agents, their hierarchy, projects, templates, schedules, the board, and settings. A lost disk, or a move to a new machine, means that all of it must be built again by hand. Today only templates can be exported (0009). This change lets the person export the whole office to one plain-text file, and import that file into an empty office, so that the same agents, hierarchy, projects, templates, schedules, board, and settings are back. The file holds no value of the secret store, no store key, no office token, no environment value, no secret name or grant (0026/FR-014), and no name inside a secret placeholder. It does hold commands, flags, startup prompts, schedule texts, and card notes as they are, so the person keeps it private. An import shows everything that it will create, including every command that it brings, and writes nothing until the person confirms. After an import, nothing runs by itself: every agent is stopped, every schedule is off until the person switches it on, and no CLI session is carried.

## Context

- This change adds to the capability `server-and-terminal` ([living spec](../../../living/server-and-terminal/SPEC.md)): the office is kept across restarts (0001/FR-003) and stays on the owner's machine (0001/FR-005). It reuses the trust rule of the template import (0009/FR-007, 0009/FR-008, 0009/FR-009) for every command that a file brings, and it keeps the secret rules of 0026 (0026/FR-004, 0026/FR-012, 0026/FR-014). It changes two rules of earlier changes (the MODIFIED entries): the person switches on an imported schedule without an edit, and an agent never switches one on.
- Two approved changes add stored office data and are not on `main` yet. **0044** (agent archive) adds the archive state of an agent. **0052** (task sessions) adds tasks and task sessions. Each adds a database script, and both script numbers are provisional: the change that merges to `main` second takes the next number. So this change names data by what it is and never by a script number, its file has its own format version that is not a database version (A2), and its build starts from `main` after both changes are merged (A1). 0044 lists "export or move of an archived agent to another machine" as out of scope; this change now covers it.
- No test and no hands-on run of this change touches the owner's real office, its data folder, or its keyring entry (Test constraint below).
- A CLI keeps its own sessions in its own storage. The office cannot move them, so no session is carried (FR-007).
- The requirements describe behavior only. The plan decides how to build them.

### Test constraint

Every test and every hands-on run of this change uses a new scratch data folder and a scratch keyring account, and a guard stops the run before any read or write when the data folder or the keyring account it resolved is the owner's. A database that ran a script of an unmerged branch is thrown away, not carried over. SC-008 measures this.

### What the file carries

| Kind of data | Carried | What the file holds |
|---|---|---|
| Projects | Yes | Name and folder. |
| Agents | Yes | Name, CLI command, working folder, project, role, place in the hierarchy, creation order, office additions (flags, startup prompt, and the names of environment variables with empty values), every hold of the agent with its reason and its actor (the person's own, and those that the office set itself, marked as such), and the archive state of 0044 (archived or not, the time, the actor, the archive set, and the last place). An agent with an own worktree (0010) is carried as its repository folder with its subfolder, as 0010 writes it for a template made from an agent, with the own worktree choice off, and with the name of its branch as plain text. |
| Teams | Yes | Name, project, lead, members, and their order. |
| Templates | Yes | Every agent template and team template of 0009, with every environment value empty. |
| Schedules | Yes | Name, text, target (an agent, or for a new temp its parent, CLI command, working folder, and own worktree choice), repeat rule, and who made it. They come in switched off, each with the off reason of FR-007. |
| Board | Yes | Each card with its title, note, column, order, project, and assignee. An assignee that is a temp is written as plain text marked "not carried" and comes in empty. |
| Office settings | Partly | Carried: the rate limits and caps, idle sleep and temp idle time, worktree dependencies, hook status, the switches that let agents manage schedules and edit definitions, the quiet period, the output line limit, and the stop grace time. Not carried: the editor command, shortcuts, terminal look, and last view, because they belong to this machine or to the desktop app. |
| Tasks and task sessions (0052) | Yes | Each task with its id, name, and first-sent time; each task session with its session name, start and last use times, last submitted text, and whether the CLI showed the name. No CLI session id: every task session comes in as "cannot be reopened". A task session of a temp is written with the temp as plain text marked "not carried" and comes in without that link. |
| Secrets and their grants | No | Never: no value, no name, no grant, no store key in any record of the secret store (0026/FR-004, 0026/FR-014). A secret placeholder (Terms) inside carried text is written as "[secret]". Other text that the person or an agent typed is written as it is (A6). |
| Environment values | No | Every value is written empty, as 0009/FR-007 does. |
| Office token, data folder files (log, lock, key, server file, hooks) | No | They belong to this machine and to its security. |
| Sessions, CLI session ids, stored terminal output | No | They belong to the CLIs and to the machine. |
| Action record, Needs you items, notifications | No | History, not the office's definition. |
| Office hold, queued directives and reports, schedule run history and change history, open task deliveries | No | State of a running office. |
| Task text, task line, and status of an agent | No | State of a session that is gone. |
| Temps and finished temp entries | No | A temp ends by itself (0020). A link to a temp is written as plain text marked "not carried". |
| Machine of an agent | No | Every imported agent takes this office's one machine. |
| Worktree folders and the branches in the repositories | No | They are files and git data, not the office. |
| Start at login, window layout, and desktop preferences | No | They belong to the OS and to the desktop app. |
| One-time upkeep marks, card and schedule revision counters | No | Internal bookkeeping; the import starts them fresh. |

## Terms

| Term | Meaning |
|---|---|
| Agent, project, CLI, office additions, startup prompt, action record | As defined in 0001. |
| Template, team template | As defined in 0009. |
| Archive state | As defined in 0044: an agent is active or archived, with its last place and its archive set. |
| Task, task session | As defined in 0052. |
| Export file | The one plain-text file that FR-001 writes. |
| Imported schedule | A schedule that an import made, off, that counts as an office-off schedule in every rule of 0025 and 0035 until the person switches it on. Its off reason is "imported" only when its target or parent, and its maker, came with the file; otherwise FR-007 gives it the off reason of the link that did not come. |
| Secret placeholder | The text "[secret " followed by a name that 0026/FR-016 accepts, followed by "]", whether or not a secret of that name still exists. "[secret]" and any text of another shape (for example one with a space inside the brackets after "secret ") is not one. |
| Format version | The number in the first record of an export file. It names the layout of the file. It is not a database version (A2). |
| Carried | Written to the export file and recreated by an import, as the table of Context says. |
| Empty office | An office that holds no agent (active, archived, or temp), project, team, template, schedule, board card, or task. Secrets, settings, holds, and the action record do not count. |
| Preview | The plain text, shown before any write, that lists what an import will create (FR-003). |
| Import | The action that recreates the contents of an export file in an empty office. |

## User stories

### US1: Export the whole office to one file (Priority: P1)

The person exports the office, and gets one file that holds everything the office needs to be rebuilt, and no stored secret.

**Why this priority:** this is the backup. Without a file, no restore exists.

**Independent test:** an office with 12 agents, 3 projects, 2 teams, 4 templates, 5 schedules, 30 cards, 3 secrets, and a changed setting is exported to a file. The file is plain text, and a search of it for the 3 secret values, the 3 secret names, and the values of 5 environment variables finds 0 matches.

**Scenarios:**

1. Given an office with agents, projects, teams, templates, schedules, cards, and settings, When the person exports and picks a file, Then the file holds each kind that the table of Context marks as carried, and the format version.
2. Given secrets, environment values, and the store key, When the person exports, Then none of them is in the file, every environment value is empty, and the person is told before the file is written what it does not hold, how many environment values it left empty, and that commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are; and every secret placeholder in a carried text is nameless; text of the person or of an agent that holds a secret that the office never replaced stays as it is, and the notice says so.
3. Given agents that run while the person exports, When the export runs, Then no agent stops, restarts, or changes, and the file shows the office as of one moment.
4. Given a disk that is full, a folder that is not writable, or an office whose file would be over the size limit, When the export fails, Then no partial file is left, a file that was there stays as it was, and the person learns the reason.
5. Given a schedule whose target agent was deleted, an agent-made schedule whose maker was deleted, and an archived member whose lead was deleted, When the person exports, Then the file is written, each such link is plain text marked "not carried", and an import of the file is not refused for them.
6. Given two names that differ only by a secret placeholder ("w [secret A]" and "w [secret B]"), When the person exports, Then the export fails before it writes, names both records, and writes no file, because the nameless names would repeat.

### US2: Restore the office from the file, safely (Priority: P1)

The person imports the file into an empty office. The person sees what it will create and confirms. Then the office is back, and nothing runs.

**Why this priority:** a backup that cannot come back is no backup, and a file is untrusted input that brings commands.

**Independent test:** the file of US1 is imported into an empty office in a scratch data folder. The preview lists all 12 agents with their commands, folders, flags, and startup prompts. After confirmation, 12 agents, 3 projects, 2 teams, 4 templates, 5 schedules, and 30 cards exist with the values of the file; 0 agents run; 0 schedules are on.

**Scenarios:**

1. Given an empty office and a valid export file, When the person picks the file, Then the preview shows every agent with its CLI command, working folder, flags, environment variable names, startup prompt, and hold; every project with its folder; every schedule with its target, text, and, for a new temp, its CLI command and folder; every template as 0009/FR-008 shows it; the number of other records; each setting that differs from the office's current value, the permission switches first; and the office is unchanged until the person confirms.
2. Given the preview, When the person cancels or closes it, Then the office is unchanged.
3. Given the preview, When the person confirms, Then the office holds the carried data of the file, every agent is stopped, every schedule is off, and the person is told what is left to do: that no secret and no grant came and how many nameless placeholders the texts hold, the environment variables without a value, and the links that did not come.
4. Given an office that is not empty, When the person picks a file, Then the office refuses it and names the kinds that exist.
5. Given a file with an unknown format version, a file that is cut or not a valid file, a file over the size limit, a text that holds a secret placeholder that has a name, a file with a field that its format version does not define, or a record that breaks a rule of the office, When the person picks it, Then the office refuses the whole file, names the reason, and writes nothing.
6. Given the server stops while an import writes, When it starts again, Then the office is empty, or the whole file is imported; never part of it.
7. Given a second window creates a project between the preview and the confirm, When the person confirms, Then the import writes nothing and says that the office is no longer empty.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person picks "Export office" and a file in the desktop app, THE SYSTEM SHALL read the office as of one moment, without stopping, starting, or changing any agent, schedule, or record except for the one action record entry of FR-008, and write one plain-text file, readable only by the OS user who owns the office (also on Windows, and also when it replaces a file), that starts with a format version and holds every kind that the table of Context marks "Yes" or "Partly", complete, with each link to an agent, temp, or team that the file does not carry written as the plain-text name that the office shows for it, marked "not carried"; and IF making the placeholders nameless would make two names of one kind repeat ignoring case, THEN THE SYSTEM SHALL write no file and name both records; and IF the file would be larger than the limit of FR-004 (an office over the limit cannot be exported), or the write fails, THEN THE SYSTEM SHALL leave no partial file, leave a file that already exists at that path unchanged, and say the reason, naming the limit and the size for the size case.
- **FR-002** (US1): THE SYSTEM SHALL NOT write into an export file any value, name, or grant that the secret store holds as its own record, the name inside any secret placeholder (Terms; every such placeholder in a startup prompt, schedule text, card note, task session text, or any other carried text is written as the nameless placeholder "[secret]"), the store key, the office token, or any environment value (every environment value is written empty), and, BEFORE it writes, SHALL tell the person in plain text which kinds the file does not hold, how many environment values it left empty, how many secret placeholders it made nameless, and that CLI commands, flags, startup prompts, schedule texts, card notes, and folders, and any text that the person typed or that an agent wrote before a secret was saved (0026/FR-012), are written as they are (0009/FR-007).
- **FR-003** (US2): WHEN the person picks a file to import, THE SYSTEM SHALL read and check the whole file before any write, and SHALL show a preview as plain text (0016/FR-009) that lists every agent with its CLI command, working folder, flags, environment variable names, startup prompt, hold, and, for an own worktree, its branch name; every project with its folder; every schedule with its target, its text, and, for a new temp target, its parent, CLI command, working folder, and own worktree choice; every template as 0009/FR-008 shows it; the number of teams, cards, tasks, and task sessions; each setting that the file sets to a value that differs from the office's current one, the switches that let agents manage schedules and edit definitions first; and SHALL NOT open, list, or contact any path of the file, and SHALL NOT check whether a working folder, project folder, or new-temp schedule folder exists (0037 reports a missing folder when the agent starts); and SHALL write nothing until the person confirms.
- **FR-004** (US2): IF the file has a format version that this build does not read, cannot be read as an export file, is larger than 32 MiB, holds a field or a kind that its format version does not define, holds a non-empty environment value or a value of a kind that the table of Context marks "No", holds a secret placeholder that has a name (exactly the shape of Terms; "[secret]" and text of another shape pass), holds a link to a record of the file that the file does not hold, or holds a record that the office would refuse to create (a folder that does not exist and a link that the file marks "not carried" are never a reason, even where the office refuses a new record for them, because the file may come from another machine or from an office that has since changed; a name that repeats ignoring case, a control character in a field where the office refuses it (a schedule name, 0025/FR-001; a card field other than the note, 0027/FR-006; a card note or a startup prompt that holds any control character but tab and line feed), a place that the tree rules of 0002/FR-001 refuse, a team template of more than 50 agents, more cards than the board cap (0027), more than 200 schedules (the top of the range of the schedule cap, 0025/FR-002), more than 50 agent-made schedules of one maker (the top of the range of the cap per agent, 0035/FR-004; a maker that the file marks "not carried" counts toward no maker, so schedules of reused names never merge into one count), a value outside the limit of its field; a count above a cap that the file sets lower than that count is not a reason, because the office lets a lowered cap stand until the next save), THEN THE SYSTEM SHALL refuse the whole file, name the record, the field, and the reason, never the value of the field, and write nothing.
- **FR-005** (US2): IF the office is not an empty office when the person picks a file, THEN THE SYSTEM SHALL refuse the import, name each kind that exists, and write nothing.
- **FR-006** (US2): WHEN the person confirms the preview, THE SYSTEM SHALL, in one step that either completes or leaves the office as it was, check again that the office is an empty office and, IF it is not, write nothing and refuse as FR-005 does; otherwise create exactly the records that the preview showed, from the one read of FR-003 and without reading the file again, with the places in the hierarchy, the teams, the projects, the assignees and projects of the cards, the targets of the schedules, every hold of an agent (the holds of the person and the holds that the office set itself, each with its reason and its actor), the archive state of 0044 with its archive sets and times, and the tasks and task sessions of 0052 as the file holds them, and set the settings that the file holds; and SHALL give each record a new identity, except a task, which keeps its task id, and SHALL leave every secret, grant, and hold that the office already holds as it was; a card assignee, a task session, or a schedule link that the file marks "not carried" comes in without that link.
- **FR-007** (US2): WHEN an import completes, THE SYSTEM SHALL leave every imported agent stopped and start none, SHALL carry no CLI session, so that each agent's first start is a new session, SHALL list each task session as "cannot be reopened", SHALL run no imported command, SHALL switch every imported schedule off, with the off reason "imported" only when its target or parent and its maker came with the file, with the off reason of 0025/FR-010 or 0034/FR-006 (which needs an edit before a switch on) when its target or parent is not carried, and with the off reason "maker gone" (0035/FR-009) when its maker is not carried, in which case it stays agent-made and shows the maker by the name that the file holds; WHEN both its target or parent and its maker are not carried, the off reason of the target or parent wins and the result names both links, and SHALL give an archived agent whose last place names an agent that the file does not carry the place that 0044/FR-006 gives a restored agent in that case.
- **FR-008** (US1, US2): THE SYSTEM SHALL record each export and each import in the action record with the person as actor and the number of records of each kind, without any command or value, and one create entry for each agent that an import creates, with the person as actor (0001/FR-011), and SHALL record a refused import with its reason; and WHEN an import completes, THE SYSTEM SHALL show the person, as plain text, that no secret and no grant came and how many nameless placeholders the texts hold, the environment variables without a value, the schedules that came in off because a target, parent, or maker is not carried, each with its off reason, the cards, task sessions, and schedules that came in without a link that the file marks "not carried", and the agents that came in held, with the holds that the office set marked as such.

### MODIFIED

- **0025/FR-013** (US1, US4): THE SYSTEM SHALL show the person, in one schedules view of the desktop app, every schedule with its name, its target, its repeat in words, its switch as text, its next due time, its last run result with its time, its last missed time, and its off reason; SHALL let the person, with the keyboard alone, make, edit, switch off and on, run now, open the history of, and delete each schedule, a delete only after one confirmation that says that the history goes, that the action record stays, and that a waiting directive stays; SHALL apply an edit and a switch at once under FR-003, where a switch on makes no run for a time the schedule was off and is refused for a once schedule whose time has passed or a schedule with an off reason until the person edits it, except that the person switches on a schedule with the off reason "imported" (0061/FR-007, which means that every link of the schedule came) without an edit, which clears that off reason, unless it is a once schedule whose time has passed, and a schedule that 0061/FR-007 switched off because its target or parent is not carried still needs an edit; and SHALL make a Run now a run under FR-007 to FR-012 that changes neither the next due time nor the switch.
- **0035/FR-003** (US1): IF a schedule agent makes or edits a schedule whose target is not a descendant of the agent, or is the agent itself, or whose new-temp parent is neither the agent nor a team lead in its subtree, THEN THE SYSTEM SHALL keep nothing and name the rule; AND IF a schedule agent asks to edit, switch, or delete a schedule that is not a subtree schedule, or asks to switch on a schedule of the person or an office-off schedule, THEN THE SYSTEM SHALL refuse the request with that reason and record the refusal; a name never decides ownership; and a schedule with the off reason "imported" (0061/FR-007) counts as an office-off schedule in every rule of 0025 and 0035 until the person switches it on.

### PRESERVED

- **PB-1:** The office sends no data to any service outside the machine (0001/FR-005). An export writes only the file that the person picks, and an import reads only that file; no path in the file is checked, opened, or contacted, so no credential or data goes to another host.
- **PB-2:** No stored value, name, or grant of a secret leaves the office (0026/FR-004, 0026/FR-014), and an import creates, changes, and deletes no secret.
- **PB-3:** The office creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021), and an export and an import touch no working folder, repository, or worktree.
- **PB-4:** The export and import of templates (0009/FR-007 to 0009/FR-009) work as before.
- **PB-5:** Every desktop app action of this change is available from the keyboard (0001/FR-028).
- **PB-6:** No agent can export or import: the agent connection offers no such request (0002/FR-008, 0002/FR-009).

## User experience

**Flow:**

1. Export: the person picks "Export office" in the office menu. The app lists what the file does not hold, the number of environment values left empty, the number of secret placeholders made nameless, and what is written as it is. The person picks a file name. The app writes the file and says how many records of each kind it wrote.
2. Import: the person picks "Import office" and a file. The app checks the file and shows the preview. The person reads it, with the keyboard or the pointer, and confirms or cancels.
3. After a confirmed import, the app shows the result of FR-008. The agents show as stopped, the schedules as off.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Export notice | What the file does not hold, the count of emptied environment values and of nameless secret placeholders, and what is written as it is. | FR-002 |
| Exported | The counts of records written and the file name. | FR-001 |
| Export failed | The reason (and the limit and size when the file is too large); no partial file, and a file that was there is unchanged. | FR-001 |
| Preview | The plain text list of FR-003 with Confirm and Cancel. | FR-003 |
| Refused file | The record, the field, and the reason (never the value), or the format version and the versions that this build reads. | FR-004 |
| Office not empty | The kinds that exist. | FR-005, FR-006 |
| Imported | The counts, and the list of what is left to do, with the links that did not come. | FR-008 |
| Import failed | The reason; the office is as it was. | FR-006 |

**Design:** no fixed design exists. The import preview follows the dialogs of 0009 and 0045; no new visual style.

**Accessibility:**

- The preview and every state are text, and a screen reader reads each record and each state; the preview scrolls and its list works by keyboard (0001/FR-028).
- A command, a flag, a folder, or a startup prompt that holds a control character or a bidirectional format character, where the office allows it in that field, shows it as a visible symbol (0016/FR-009); where the office refuses it in that field, the file is refused (FR-004).
- Text meets WCAG 2.2 AA contrast, and the dialogs reflow at 200% zoom without hiding text.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Export file | One plain-text copy of the carried data of an office. | format version, the records of each carried kind, the counts of each | Written by FR-001. Not stored by the office; the person keeps it. |
| Record in the file | One project, agent, team, template, schedule, card, task, task session, or setting. | the values of the table of Context | Refers to other records of the file by a name that is local to the file, or, for a record that the file does not carry, by plain text marked "not carried". A new identity is made at import (FR-006). |
| Import result | What an import created and what is left to do. | counts, nameless placeholders, variables without a value, links that did not come, schedules that came in off with their reasons, agents held | Shown once; recorded as counts in the action record. |

## Success criteria

- **SC-001:** An office with 12 agents (one CEO, two leads, nine members, of which one lead with two members is archived), 3 projects, 2 teams, 4 templates, 5 schedules, 30 cards, 6 task sessions, 3 secrets, and 4 changed settings is exported and imported into an empty scratch office. Every carried value of the table of Context, field by field, is equal in the new office, except identities, empty environment values, and the own worktree choice of agents that had one; 0 differences are found; the archived lead and members come back archived with their last places; and the tree shows teams and members in the same order as before.
- **SC-002:** With 3 secret values, 3 secret names, and 5 environment values that each hold a unique marker text, and with a startup prompt that an agent gave to a new agent, a schedule text, and a card note that each hold a placeholder "[secret NAME]", the export file holds 0 occurrences of any marker, of any secret name, and of the store key, and holds "[secret]" in place of each of the 3 placeholders; the action record entries of the export and the import hold 0 occurrences; before the file is written, the notice names the 5 emptied values and the 3 nameless placeholders and says that commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are.
- **SC-003:** Each of 17 invalid files (an unknown format version, a cut file, a file of 32 MiB plus 1 byte, two agent names that differ only in case, a member under a member, a schedule that targets an agent that the file lacks and does not mark "not carried", a card whose assignee the file lacks, a team template of 51 agents, 201 cards, 201 schedules, 51 agent-made schedules of one maker, a name over its limit, a schedule name with a control character, a non-empty environment value, a placeholder "[secret NAME]" that has a name, a field that the format version does not define, and a file that is not text) is refused whole with the record, the field, and the reason named, no refusal text holds the value of an environment variable or of any other field, and the office is byte for byte the same as before.
- **SC-004:** For each of 7 offices that hold exactly one of an agent, a project, a team, a template, a schedule, a card, and a task, an import is refused and names that kind; for an office that holds only secrets, settings, a hold, and action records, the import is accepted. The test seeds the office that holds only a team directly, because the product has no team without a lead.
- **SC-005:** After a confirmed import of 12 agents and 5 schedules, 0 agents run, 0 CLI processes start, 0 schedules are on, and 0 directives wait, also after a restart of the background server; the first start of each agent is a new session, and "continue" is offered for 0 agents.
- **SC-006:** With the background server stopped at 10 different moments during an import of 12 agents, 10 of 10 restarts show an empty office or the whole imported office, never a part of it.
- **SC-007:** The preview shows 100% of the agents' commands, folders, flags, environment variable names, and startup prompts, and the target and text of 100% of the schedules, with the CLI command and folder of each new-temp schedule; a cancel, a close, and a refused file leave the office byte for byte the same; and an import that confirms after another window created a record writes 0 records.
- **SC-008:** In every test and hands-on run of this change, the home, data, and keyring settings point to a new scratch folder and a scratch keyring account, and the guard refuses 10 of 10 trial runs that point to the default data folder or the default keyring account of the OS user. After a run, the owner's token, store key file, and keyring entry are byte for byte the same as before, and the owner's action record holds 0 entries from the run.
- **SC-009:** A check lists every kind of stored office data and every setting key after all database scripts ran; each is in the table of Context as carried or not carried, and one in neither makes the check fail. It passes for the data of 0044 and 0052 after both are merged, and it is a gate of the release of this change.
- **SC-010:** An export of an office of 30 agents and 200 cards completes within 5 seconds, its import and preview within 10 seconds, every action of the flow completes with the keyboard alone, and an office whose export would be larger than 32 MiB writes 0 files and names the limit and the size.
- **SC-011:** An office with a schedule whose target was deleted, a new-temp schedule whose parent was deleted, an agent-made schedule whose maker was deleted, an agent-made schedule whose target and maker were both deleted, an archived member whose lead was deleted, and a schedule that targets a temp, exports and imports with 0 refusals; each such schedule comes in off and the result names it with its reason: the ones with a deleted target or that target a temp keep the off reason of 0025/FR-010 and the one under a deleted parent keeps that of 0034/FR-006, and a switch on of each without an edit is refused; the one with both a deleted target and a deleted maker has the off reason of the target and the result names both; the one with a deleted maker stays agent-made, shows the maker by name, and has the off reason "maker gone"; "imported" is the reason of only the schedules whose every link came.
- **SC-012:** In an office where the person switched off the right of agents to edit definitions, 10 of 10 exports and imports keep it off, and the preview shows that setting first.
- **SC-013:** (removed)
- **SC-014:** For 10 of 10 exports, also those that replace a file, the file is readable by 0 other OS users on Linux, macOS, and Windows; and a failed write over an existing file leaves that file byte for byte the same, with 0 partial files.
- **SC-015:** An office with one agent held by the person, one agent held by the office for a loop, and one team lead that an ancestor's hold covers exports and imports with 2 agents held, the one that the office held marked as set by the office in the preview and the result; and a card assigned to a temp and a task session of a temp come in without that link, and the result names both.

- **SC-016:** An office whose schedule cap the person lowered to 3 and whose per-agent cap the person lowered to 1, with 5 schedules and 2 agent-made schedules of one maker, exports and imports with 0 refusals, holds the same lowered caps and the same 5 and 2 schedules after the import, and switches off and deletes none.
- **SC-017:** A text with "[secret ABC]" is refused on import (also when no secret ABC exists), and a text with "[secret]" or with "[secret two words]" is accepted; an export of two agents named "w [secret A]" and "w [secret B]" writes 0 files and names both agents.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office is empty and has no agent. | Empty | The export writes a valid file with 0 records of each kind; its import into an empty office succeeds and creates nothing. |
| All agents were deleted, but tasks of 0052 remain. | Boundary | The office is not an empty office (Terms); the import is refused and names the tasks (FR-005). The person imports into a new office. |
| The file holds a CLI command, a flag, or a startup prompt that looks dangerous. | Unauthorized | It is shown in the preview and runs only if the person starts that agent later; no imported command runs at import (FR-007). |
| A hand-edited file holds an environment variable with a value, an editor command, a switched-on schedule, or a CLI session id. | Unauthorized | The file is refused whole (FR-004). |
| A working folder in the file does not exist on this machine. | Boundary | The import does not check it; the agent is created, and its start fails as for an agent whose folder moved, until the person edits the folder (0037). |
| A text in the file holds a secret placeholder that has a name. | Unauthorized | The file is refused and names the field, not the value (FR-004). A text that the export wrote holds only "[secret]" (FR-002). |
| The export is written over a file that already exists and the write fails. | Failure | The file that was there stays unchanged and no partial file stays (FR-001). |
| The office is damaged, or holds records, and the person wants the file back in it. | Boundary | A known gap: no reset of an office exists, and changing the data folder is out of scope, so an import is refused (FR-005). The supported path outside the app is to start the office with a new empty data folder and import there; decided on the owner's behalf, owner may overturn. |
| An agent that had an own worktree. | Boundary | It comes in with its repository folder and the own worktree choice off; the preview names the branch that it had as text (FR-003), and the branch stays in the repository. |
| An agent was held by the office for a loop (an automatic hold). | Boundary | The hold is carried, marked as set by the office, and the agent comes in held; the result names it (FR-006, FR-008). |
| A card is assigned to a temp, or a task session belongs to a temp. | Boundary | The file marks the link "not carried"; the card or task session comes in without that link, and the result names it (FR-006, FR-008). |
| A schedule that targets a temp, or was made by a deleted agent. | Boundary | The file holds the target or the maker as plain text marked "not carried"; the import makes the schedule switched off with the off reason of the missing target or parent (an edit is needed) or "maker gone" (the schedule stays agent-made), and names it in the result (FR-001, FR-007, FR-008). |
| The same file is imported twice. | Concurrent | The second import is refused because the office is no longer empty (FR-005). |
| Two windows start an import together, or a window creates a record between the preview and the confirm. | Concurrent | One writes; the other is refused or finds a non-empty office (FR-005, FR-006). |
| Two names differ only by a secret placeholder. | Boundary | The export fails and names both records, because the nameless names would repeat (FR-001). |
| An agent, a card, or a schedule changes while an export runs. | Concurrent | The file shows one moment; the change is in the file or not, never half of it (FR-001). |
| The background server stops during an export or an import. | Failure | An export leaves no partial file and a file that was there stays as it was (FR-001); an import leaves the office empty or whole (FR-006). |
| The file holds a field that a later build would carry but this build does not know. | Boundary | A file with a newer format version is refused (FR-004); the person updates the app and tries again. |
| A name, command, or text in the file holds a control or a bidirectional format character. | Unauthorized | In a field where the office refuses it (a schedule name, a card field other than the note, a card note or a startup prompt except tab and line feed), the file is refused and names the field (FR-004); an agent name or project name allows it and is shown as a visible symbol. In a field where the office allows it (a command, flag, startup prompt, schedule text, card note), the preview shows it as a visible symbol and the stored text is the text of the file (FR-003). |
| The file was edited by hand. | Boundary | It is read by the same rules; a record that breaks one is refused (FR-004). |
| The file holds a team of two leads, a lead without a team, or an archived lead whose members are active. | Invalid | It is refused when the tree rules of 0002 and the archive rules of 0044 refuse it (FR-004). |
| The file reaches another person. | Unauthorized | It holds no stored secret, store key, or token, so it gives no access to the office. It can hold secrets that were typed into commands, flags, prompts, schedule texts, or notes, so the export says so (FR-002) and writes it readable only by its owner (FR-001). |
| The person imports a file made by someone else. | Unauthorized | Every command shows in the preview, and nothing runs at import (FR-003, FR-007). |
| An agent asks for an export or an import from its session. | Unauthorized | The agent connection offers none (PB-6). |

## Assumptions

- **A1:** The build of this change starts from `main` after 0044 and 0052 are merged. Both add a database script with a provisional number, and the second to merge renames its script. Starting after both removes the guess, and the plan reads the final scripts of `main` to check the coverage of the table of Context (SC-009).
- **A2:** The format version is the version of the layout of the file. It rises with every change that adds a carried kind or field, or changes the meaning of one, so that an older build refuses a file that it cannot read in full (FR-004). It is not tied to the database scripts: a database change that adds no carried data needs no new format version. Two branches that raise it in parallel must not use the same number, so the number is given when the change merges to `main`, as the database script number is. A build reads every format version up to its own and refuses a newer one. The first format version is 1.
- **A3:** The size limit of 32 MiB is a number that the build checks first, so a file that is not an export file is not read to its end. No cap limits the number of agents, the length of a startup prompt, or the task sessions, so an office can be larger than the limit; such an office cannot be exported, and the export names the limit and the size (FR-001). It is not a setting.
- **A4:** "Empty" means no agent, project, team, template, schedule, board card, or task (Terms). Tasks count because their ids are never given twice (0052). A merge into an office that holds records is out of scope, because it needs rules for the names that repeat and for the places that clash.
- **A5:** Every environment value is treated as possibly secret (0009/A6), so every one is written empty. The cost is that the person enters them again; the result tells the person which (FR-008).
- **A6:** The file is plain text so that the person can read it, keep it with notes, and check what it holds. It is not encrypted and not signed, because it holds no value of the secret store. It can hold secrets that the person typed into a command, a prompt, or a note, so the person keeps it private and the file is written readable only by its owner. Text typed by the person, and agent text stored before a secret was saved, can hold a secret that the office never replaced (0026/FR-012), so the export notice says so.
- **A7:** The import checks the structure of the file and the rules of the office. It checks no path and contacts nothing, because opening a path from an untrusted file can send the credentials of the OS user to another host, open a device, or block the preview; a missing folder never refuses a file, and 0037 reports it when the agent starts. It does not check that a command is installed or that a CLI is signed in. Those checks belong to the start of an agent (0019).
- **A8:** The import does not run git. An own worktree is not recreated: its work lives in the branch in the repository, and the person can make a new own worktree for the agent by the means of 0010.
- **A9:** Task sessions are carried as a list, so that the session names and task ids stay visible and the office never gives a task id twice. They cannot be reopened, because the CLI session ids belong to the CLI's own storage on the old machine (FR-007).
- **A10:** The permission switches (agents may manage schedules, agents may edit definitions) are carried, so that a restore never gives agents more rights than the owner had set. The preview shows them first.
- **A11:** Secret names and grants are not carried, as 0026/FR-014 requires. After a restore the person saves each secret again and grants it again; the result says so (FR-008). A change of 0026/FR-014 would need the owner's own approval and is not part of this change.
- **A12:** A secret placeholder inside agent-supplied text (0026/FR-012) is made nameless on export, because the name is a secret name that 0026/FR-014 keeps in the office. The text around it stays as it is.

## Out of scope

- Merging a file into an office that holds records, and importing a part of a file.
- Carrying secret values, secret names, grants, the store key, or the office token, and any encrypted or password-protected export.
- Carrying CLI sessions, stored terminal output, the action record, Needs you items, the office hold, queued directives, schedule run history, temps, and the files of worktrees.
- Recreating own worktrees, cloning repositories, or installing CLIs.
- An automatic or scheduled backup, a backup to a cloud service, and a restore from a point in time.
- A command line export or import without the desktop app.
- Moving the stored data folder itself, and changing the data folder of the office.
- Carrying the start at login item, window layout, desktop preferences, and the editor command.
- Mapping the folders of the old machine to folders of the new machine.

## Clarifications

### Session 2026-12-13

- Q: Does the file carry secret values? Answer: never, and it carries no secret name and no grant either, because 0026/FR-014 forbids it; the person saves and grants them again; decided on the owner's behalf, owner may overturn (FR-002, A11, PB-2).
- Q: Does the file carry environment values? Answer: no, every value is written empty, as the template export does, because 0001 has no mark that tells a secret value from another; decided on the owner's behalf, owner may overturn (FR-002, A5).
- Q: Does an import merge into an office that has records? Answer: no, only into an empty office; decided on the owner's behalf, owner may overturn (FR-005, A4).
- Q: Does an import start agents or switch schedules on? Answer: no, every agent is stopped and every schedule is off until the person acts; decided on the owner's behalf, owner may overturn (FR-007).
- Q: Are CLI sessions carried? Answer: no, and task sessions come in as a list that cannot be reopened; decided on the owner's behalf, owner may overturn (FR-007, A9).
- Q: Are own worktrees recreated? Answer: no, the agent comes in with its repository folder and own worktree off; decided on the owner's behalf, owner may overturn (A8, edge cases).
- Q: Are archived agents, tasks, and task sessions carried, and how does this change handle that 0044 and 0052 are not on `main`? Answer: yes, they are carried, and the build starts after both are merged, with a coverage check against the final scripts; decided on the owner's behalf, owner may overturn (A1, SC-009).
- Q: Which size limit does an import file have, and how are secret placeholders handled? Answer: 32 MiB, a number that the build checks first, because no cap limits the size of an office (A3; an earlier draft had 8 MiB, which a legal office can exceed); a secret placeholder is written without its name; decided on the owner's behalf, owner may overturn (A3, A12, FR-002, FR-004).
- Q: Which settings are carried? Answer: the limits, caps, timing values, and the two permission switches; not the editor command, shortcuts, terminal look, or last view, which belong to the machine or the desktop app; decided on the owner's behalf, owner may overturn (table of Context, A10).
- Q: Are holds of agents carried? Answer: every hold of each agent, the person's and those that the office set itself (marked as such), yes, so that an agent held for a loop does not come back unheld; the office hold itself, no; decided on the owner's behalf, owner may overturn (table of Context, FR-006).
- Q: Does the import check whether folders exist? Answer: no, it checks no path and contacts nothing; 0037 reports a missing folder when the agent starts; decided on the owner's behalf, owner may overturn (FR-003, A7).
- Q: Is a file exported on one system (for example Linux) accepted on another (for example Windows), where its folders are not absolute paths? Answer: yes; a folder that is absolute on some system is accepted, and a folder that is not absolute on this system comes in as it is, with a preview warning that names the record and says that no agent can start in it until the person edits it; the agent comes in stopped, as every imported agent does; decided on the owner's behalf, owner may overturn (FR-004, FR-007, A7).

## Deviations

- OD-5: a task session whose agent is a temp is not created (FR-006, SC-015). The task comes in, and the result names the session as not carried, because a task session cannot exist without its agent. Accepted by the author of the plan on the owner's behalf on 2026-12-13, and confirmed by the owner's approval of the plan.
- OD-9: the keyring part of SC-008 has no test. The owner's token file and store key file are compared by size and modification time, never read, and the owner's keyring entry is not read. Accepted with the approval of the plan.
- OD-17 and D18: the tables and setting keys that later changes add (usage, breaker, compaction, and kept-entry tables, and their keys) are classified in `data-model.md`, not in the table of Context that SC-009 names. Each table is not carried, and the office-limit keys are carried (OD-17). Accepted with the approval of the plan.
- OD-4: the two actions sit in a new section of the Settings view, not in an office menu (US1, FR-001), because the app has no office menu and a menu is a larger change than this one. Accepted with the approval of the plan.
- DV-1 (plan D1): the build started before 0044 merged, so the agent store has no archive columns and an import does not run the archive rules. An agent that the file marks archived comes in active, and the preview names each such agent in a warning before the person confirms. Until the follow-up after 0044, this changes SC-001 ("the archived lead and members come back archived") and the archive state of FR-006 and FR-007. Decided on the owner's behalf on 2026-12-13; the owner may overturn it. Closed on 2026-12-14 by the merge with 0044: the agent store reads and writes the archive columns, each archive set label of the file becomes one new set, the import runs the archive rules (only the person archives, no active agent sits under an archived one, and a team has one lead, archived or not), and the preview warning is removed. SC-001, FR-006, and FR-007 hold as written.
- DV-9: a schedule that is off with the reason "imported" keeps that reason when its target or parent is deleted, as every other office-off reason does, so an agent cannot edit in a new target and switch it on. The switch on, by the person or an agent, is refused while the target or the parent does not exist, with the refusal of 0025/FR-010 or 0034/FR-006. Decided on the owner's behalf on 2026-12-14; the owner may overturn it.
- DV-10 (plan D13): the round trip of every carried column runs inside the whole-office scenario of T12, not as a test of its own. Each carried column must hold a value other than its default in the source and the same values after the import. Link columns, environment values (written empty, A5), and texts with secret placeholders (their names removed, A12) are compared by count, and the worktree branch, which the file carries as plain text and an import does not write back (A8), is left out. Decided on the owner's behalf on 2026-12-14; the owner may overturn it.
- DV-11 (plan T12): the host scenarios run on the in-process test office of the other host tests, not on `ScratchOffice`, which only the coverage test uses. Both put the data folder under a new temporary folder, so no scenario reads or writes the owner's office. Decided on the owner's behalf on 2026-12-14; the owner may overturn it.
- DV-12 (FR-004): two limits that no other change names: a hold reason has at most 1000 characters (every reason the office writes is far shorter), and the name that a `not_carried` link keeps follows the agent name rule (1 to 64 characters), because a schedule stores it as its maker. Decided on the owner's behalf on 2026-12-14; the owner may overturn it.
- Gap: the hands-on desktop run through `scripts/scratch-desktop.sh` has not been done. It was waived as a merge blocker on the owner's behalf on 2026-12-17, because the owner uses the app daily this week; the plan and this spec are closed with the gap open, and the Windows path is tested only in CI.
- Gap: the independent reviews that T6, T8, T9, T10, and T11 ask for have no separate record; the gate review of the phase 1 pull request covers those tasks.
