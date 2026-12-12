---
status: draft
shape: full
capability: server-and-terminal
supersedes:
---

# 0061: Office backup and restore

## Intent

The office keeps everything the owner built in one place on one machine: agents, their hierarchy, projects, templates, schedules, the board, and settings. A lost disk, or a move to a new machine, means that all of it must be built again by hand. Today only templates can be exported (0009). This change lets the person export the whole office to one plain-text file, and import that file into an empty office, so that the same agents, hierarchy, projects, templates, schedules, board, and settings are back. The file holds no value of the secret store, no store key, no office token, no environment value, and no secret name or grant (0026/FR-014). It does hold commands, flags, startup prompts, schedule texts, and card notes as they are, so the person keeps it private. An import shows everything that it will create, including every command that it brings, and writes nothing until the person confirms. After an import, nothing runs by itself: every agent is stopped, every schedule is off, and no CLI session is carried.

## Context

- This change adds to the capability `server-and-terminal` ([living spec](../../server-and-terminal/SPEC.md)): the office is kept across restarts (0001/FR-003) and stays on the owner's machine (0001/FR-005). It reuses the trust rule of the template import (0009/FR-007, 0009/FR-008, 0009/FR-009) for every command that a file brings, and it keeps the secret rules of 0026 (0026/FR-004, 0026/FR-014).
- Two approved changes add stored office data and are not on `main` yet. **0044** (agent archive) adds the archive state of an agent. **0052** (task sessions) adds tasks and task sessions. Each adds a database script, and both script numbers are provisional: the change that merges to `main` second takes the next number. So this change names data by what it is and never by a script number, its file has its own format version that is not a database version (A2), and its build starts from `main` after both changes are merged (A1). 0044 lists "export or move of an archived agent to another machine" as out of scope; this change now covers it.
- No test and no hands-on run of this change touches the owner's real office, its data folder, or its keyring entry (Test constraint below).
- A CLI keeps its own sessions in its own storage. The office cannot move them, so no session is carried (FR-008).
- The requirements describe behavior only. The plan decides how to build them.

### Test constraint

Every test and every hands-on run of this change uses a new scratch data folder and a scratch keyring account, and a guard stops the run before any read or write when the data folder or the keyring account it resolved is the owner's. A database that ran a script of an unmerged branch is thrown away, not carried over. SC-008 measures this.

### What the file carries

| Kind of data | Carried | What the file holds |
|---|---|---|
| Projects | Yes | Name and folder. |
| Agents | Yes | Name, CLI command, working folder, project, role, place in the hierarchy, creation order, office additions (flags, startup prompt, and the names of environment variables with empty values), the person's own hold with its reason, and the archive state of 0044 (archived or not, the time, the actor, the archive set, and the last place). An agent with an own worktree (0010) is carried as its repository folder with its subfolder, as 0010 writes it for a template made from an agent, with the own worktree choice off, and with the name of its branch as plain text. |
| Teams | Yes | Name, project, lead, members, and their order. |
| Templates | Yes | Every agent template and team template of 0009, with every environment value empty. |
| Schedules | Yes | Name, text, target (an agent, or for a new temp its parent, CLI command, working folder, and own worktree choice), repeat rule, and who made it. They come in switched off (FR-008). |
| Board | Yes | Each card with its title, note, column, order, project, and assignee. |
| Office settings | Partly | Carried: the rate limits and caps, idle sleep and temp idle time, worktree dependencies, hook status, the switches that let agents manage schedules and edit definitions, the quiet period, the output line limit, and the stop grace time. Not carried: the editor command, shortcuts, terminal look, and last view, because they belong to this machine or to the desktop app. |
| Tasks and task sessions (0052) | Yes | Each task with its id, name, and first-sent time; each task session with its session name, start and last use times, last submitted text, and whether the CLI showed the name. No CLI session id: every task session comes in as "cannot be reopened". |
| Secrets and their grants | No | Never: no value, no name, no grant, no store key (0026/FR-004, 0026/FR-014). |
| Environment values | No | Every value is written empty, as 0009/FR-007 does. |
| Office token, data folder files (log, lock, key, server file, hooks) | No | They belong to this machine and to its security. |
| Sessions, CLI session ids, stored terminal output | No | They belong to the CLIs and to the machine. |
| Action record, Needs you items, notifications | No | History, not the office's definition. |
| Office hold, holds that the office set itself, queued directives and reports, schedule run history and change history, open task deliveries | No | State of a running office. |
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
| Format version | The number in the first record of an export file. It names the layout of the file. It is not a database version (A2). |
| Carried | Written to the export file and recreated by an import, as the table of Context says. |
| Empty office | An office that holds no agent (active, archived, or temp), project, team, template, schedule, board card, or task. Secrets, settings, holds, and the action record do not count. |
| Preview | The plain text, shown before any write, that lists what an import will create (FR-004). |
| Import | The action that recreates the contents of an export file in an empty office. |

## User stories

### US1: Export the whole office to one file (Priority: P1)

The person exports the office, and gets one file that holds everything the office needs to be rebuilt, and no stored secret.

**Why this priority:** this is the backup. Without a file, no restore exists.

**Independent test:** an office with 12 agents, 3 projects, 2 teams, 4 templates, 5 schedules, 30 cards, 3 secrets, and a changed setting is exported to a file. The file is plain text, and a search of it for the 3 secret values, the 3 secret names, and the values of 5 environment variables finds 0 matches.

**Scenarios:**

1. Given an office with agents, projects, teams, templates, schedules, cards, and settings, When the person exports and picks a file, Then the file holds each kind that the table of Context marks as carried, and the format version.
2. Given secrets, environment values, and the store key, When the person exports, Then none of them is in the file, every environment value is empty, and the person is told before the file is written what it does not hold, how many environment values it left empty, and that commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are.
3. Given agents that run while the person exports, When the export runs, Then no agent stops, restarts, or changes, and the file shows the office as of one moment.
4. Given a disk that is full, a folder that is not writable, or an office whose file would be over the size limit, When the export fails, Then no file is left, and the person learns the reason.
5. Given a schedule whose target agent was deleted, an agent-made schedule whose maker was deleted, and an archived member whose lead was deleted, When the person exports, Then the file is written, each such link is plain text marked "not carried", and an import of the file is not refused for them.

### US2: Restore the office from the file, safely (Priority: P1)

The person imports the file into an empty office. The person sees what it will create and confirms. Then the office is back, and nothing runs.

**Why this priority:** a backup that cannot come back is no backup, and a file is untrusted input that brings commands.

**Independent test:** the file of US1 is imported into an empty office in a scratch data folder. The preview lists all 12 agents with their commands, folders, flags, and startup prompts. After confirmation, 12 agents, 3 projects, 2 teams, 4 templates, 5 schedules, and 30 cards exist with the values of the file; 0 agents run; 0 schedules are on.

**Scenarios:**

1. Given an empty office and a valid export file, When the person picks the file, Then the preview shows every agent with its CLI command, working folder, flags, environment variable names, startup prompt, and hold; every project with its folder; every schedule with its target, text, and, for a new temp, its CLI command and folder; every template as 0009/FR-008 shows it; the number of other records; each setting that differs from the office's current value, the permission switches first; and each working folder that this machine lacks; and the office is unchanged until the person confirms.
2. Given the preview, When the person cancels or closes it, Then the office is unchanged.
3. Given the preview, When the person confirms, Then the office holds the carried data of the file, every agent is stopped, every schedule is off, and the person is told what is left to do: the secrets to save and grant again, the environment variables without a value, and the folders that this machine lacks.
4. Given an office that is not empty, When the person picks a file, Then the office refuses it and names the kinds that exist.
5. Given a file with an unknown format version, a file that is cut or not a valid file, a file over the size limit, a file with a field that its format version does not define, or a record that breaks a rule of the office, When the person picks it, Then the office refuses the whole file, names the reason, and writes nothing.
6. Given the server stops while an import writes, When it starts again, Then the office is empty, or the whole file is imported; never part of it.
7. Given a second window creates a project between the preview and the confirm, When the person confirms, Then the import writes nothing and says that the office is no longer empty.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person picks "Export office" and a file in the desktop app, THE SYSTEM SHALL write one plain-text file, readable only by the OS user who owns the office where the OS supports that, that starts with a format version and holds every kind that the table of Context marks "Yes" or "Partly", complete, with each link to an agent, temp, or team that the file does not carry written as the plain-text name that the office shows for it, marked "not carried"; and IF the file would be larger than the limit of FR-005, or the write fails, THEN THE SYSTEM SHALL leave no file and say the reason, naming the limit and the size for the first case.
- **FR-002** (US1): THE SYSTEM SHALL NOT write into an export file any value of the secret store, any secret name or grant, the store key, the office token, or any environment value (every environment value is written empty), and, BEFORE it writes, SHALL tell the person in plain text which kinds the file does not hold, how many environment values it left empty, and that CLI commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are (0009/FR-007).
- **FR-003** (US1): THE SYSTEM SHALL read the office for an export as of one moment, and SHALL NOT stop, start, or change any agent, schedule, or record for it, except for the one action record entry of FR-009.
- **FR-004** (US2): WHEN the person picks a file to import, THE SYSTEM SHALL read and check the whole file before any write, and SHALL show a preview as plain text (0016/FR-009) that lists every agent with its CLI command, working folder, flags, environment variable names, startup prompt, hold, and, for an own worktree, its branch name; every project with its folder; every schedule with its target, its text, and, for a new temp target, its parent, CLI command, working folder, and own worktree choice; every template as 0009/FR-008 shows it; the number of teams, cards, tasks, and task sessions; each setting that the file sets to a value that differs from the office's current one, the switches that let agents manage schedules and edit definitions first; and each working folder that this machine lacks; and SHALL write nothing until the person confirms.
- **FR-005** (US2): IF the file has a format version that this build does not read, cannot be read as an export file, is larger than 8 MiB, holds a field or a kind that its format version does not define, holds a non-empty environment value or a value of a kind that the table of Context marks "No", holds a link to a record of the file that the file does not hold, or holds a record that the office would refuse to create (a name that repeats ignoring case, a place that the tree rules of 0002/FR-001 refuse, a team template of more than 50 agents, more cards than the board cap (0027), more schedules than the schedule cap that the file sets, more schedules of one agent than the per-agent cap that the file sets, a value outside the limit of its field), THEN THE SYSTEM SHALL refuse the whole file, name the record and the reason, and write nothing.
- **FR-006** (US2): IF the office is not an empty office when the person picks a file, THEN THE SYSTEM SHALL refuse the import, name each kind that exists, and write nothing.
- **FR-007** (US2, US3): WHEN the person confirms the preview, THE SYSTEM SHALL, in one step that either completes or leaves the office as it was, check again that the office is an empty office and, IF it is not, write nothing and refuse as FR-006 does; otherwise create exactly the records that the preview showed, from the one read of FR-004 and without reading the file again, with the places in the hierarchy, the teams, the projects, the assignees and projects of the cards, the targets of the schedules, the holds, the archive state of 0044 with its archive sets and times, and the tasks and task sessions of 0052 as the file holds them, and set the settings that the file holds; and SHALL give each record a new identity, except a task, which keeps its task id, and SHALL leave every secret, grant, and hold that the office already holds as it was.
- **FR-008** (US2): WHEN an import completes, THE SYSTEM SHALL leave every imported agent stopped and start none, SHALL carry no CLI session, so that each agent's first start is a new session, SHALL list each task session as "cannot be reopened", SHALL run no imported command, SHALL switch every imported schedule off with the off reason "imported" that only the person clears by switching it on, and SHALL give an archived agent whose last place names an agent that the file does not carry the place that 0044/FR-006 gives a restored agent in that case.
- **FR-009** (US1, US2): THE SYSTEM SHALL record each export and each import in the action record with the person as actor and the number of records of each kind, without any command or value, and one create entry for each agent that an import creates, with the person as actor (0001/FR-011); and SHALL record a refused import with its reason.
- **FR-010** (US2): WHEN an import completes, THE SYSTEM SHALL show the person, as plain text, the secrets to save and grant again, the environment variables without a value, the folders that this machine lacks, the schedules that came in off because a target, parent, or maker is not carried, and the agents that came in held.

### PRESERVED

- **PB-1:** The office sends no data to any service outside the machine (0001/FR-005). An export writes only the file that the person picks, and an import reads only that file, and checks only whether each working folder and project folder in it exists.
- **PB-2:** No stored value, name, or grant of a secret leaves the office (0026/FR-004, 0026/FR-014), and an import creates, changes, and deletes no secret.
- **PB-3:** The office creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021), and an export and an import touch no working folder, repository, or worktree.
- **PB-4:** The export and import of templates (0009/FR-007 to 0009/FR-009) work as before.
- **PB-5:** Every desktop app action of this change is available from the keyboard (0001/FR-028).
- **PB-6:** No agent can export or import: the agent connection offers no such request (0002/FR-008, 0002/FR-009).

## User experience

**Flow:**

1. Export: the person picks "Export office" in the office menu. The app lists what the file does not hold, the number of environment values left empty, and what is written as it is. The person picks a file name. The app writes the file and says how many records of each kind it wrote.
2. Import: the person picks "Import office" and a file. The app checks the file and shows the preview. The person reads it, with the keyboard or the pointer, and confirms or cancels.
3. After a confirmed import, the app shows the result of FR-010. The agents show as stopped, the schedules as off.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Export notice | What the file does not hold, the count of emptied environment values, and what is written as it is. | FR-002 |
| Exported | The counts of records written and the file name. | FR-001 |
| Export failed | The reason (and the limit and size when the file is too large); no file. | FR-001 |
| Preview | The plain text list of FR-004 with Confirm and Cancel. | FR-004 |
| Refused file | The record and the reason, or the format version and the versions that this build reads. | FR-005 |
| Office not empty | The kinds that exist. | FR-006, FR-007 |
| Imported | The counts, and the list of what is left to do. | FR-010 |
| Import failed | The reason; the office is as it was. | FR-007 |

**Design:** no fixed design exists. The import preview follows the dialogs of 0009 and 0045; no new visual style.

**Accessibility:**

- The preview and every state are text, and a screen reader reads each record and each state; the preview scrolls and its list works by keyboard (0001/FR-028).
- A command, a flag, a folder, or a startup prompt that holds a control character or a bidirectional format character shows it as a visible symbol (0016/FR-009).
- Text meets WCAG 2.2 AA contrast, and the dialogs reflow at 200% zoom without hiding text.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Export file | One plain-text copy of the carried data of an office. | format version, the records of each carried kind, the counts of each | Written by FR-001. Not stored by the office; the person keeps it. |
| Record in the file | One project, agent, team, template, schedule, card, task, task session, or setting. | the values of the table of Context | Refers to other records of the file by a name that is local to the file, or, for a record that the file does not carry, by plain text marked "not carried". A new identity is made at import (FR-007). |
| Import result | What an import created and what is left to do. | counts, secrets to save again, variables without a value, missing folders, schedules that came in off, agents held | Shown once; recorded as counts in the action record. |

## Success criteria

- **SC-001:** An office with 12 agents (one CEO, two leads, nine members, of which one lead with two members is archived), 3 projects, 2 teams, 4 templates, 5 schedules, 30 cards, 6 task sessions, 3 secrets, and 4 changed settings is exported and imported into an empty scratch office. Every carried value of the table of Context, field by field, is equal in the new office, except identities, empty environment values, and the own worktree choice of agents that had one; 0 differences are found; the archived lead and members come back archived with their last places; and the tree shows teams and members in the same order as before.
- **SC-002:** With 3 secret values, 3 secret names, and 5 environment values that each hold a unique marker text, the export file holds 0 occurrences of any marker and of the store key, and the action record entries of the export and the import hold 0 occurrences; before the file is written, the notice names the 5 emptied values and says that commands, flags, startup prompts, schedule texts, card notes, and folders are written as they are.
- **SC-003:** Each of 14 invalid files (an unknown format version, a cut file, a file of 8 MiB plus 1 byte, two agent names that differ only in case, a member under a member, a schedule that targets an agent that the file lacks and does not mark "not carried", a card whose assignee the file lacks, a team template of 51 agents, 201 cards, more schedules than the cap, a name over its limit, a non-empty environment value, a field that the format version does not define, and a file that is not text) is refused whole with the record and the reason named, and the office is byte for byte the same as before.
- **SC-004:** For each of 7 offices that hold exactly one of an agent, a project, a team, a template, a schedule, a card, and a task, an import is refused and names that kind; for an office that holds only secrets, settings, a hold, and action records, the import is accepted.
- **SC-005:** After a confirmed import of 12 agents and 5 schedules, 0 agents run, 0 CLI processes start, 0 schedules are on, and 0 directives wait, also after a restart of the background server; the first start of each agent is a new session, and "continue" is offered for 0 agents.
- **SC-006:** With the background server stopped at 10 different moments during an import of 12 agents, 10 of 10 restarts show an empty office or the whole imported office, never a part of it.
- **SC-007:** The preview shows 100% of the agents' commands, folders, flags, environment variable names, and startup prompts, and the target and text of 100% of the schedules, with the CLI command and folder of each new-temp schedule; a cancel, a close, and a refused file leave the office byte for byte the same; and an import that confirms after another window created a record writes 0 records.
- **SC-008:** In every test and hands-on run of this change, the home, data, and keyring settings point to a new scratch folder and a scratch keyring account, and the guard refuses 10 of 10 trial runs that point to the default data folder or the default keyring account of the OS user. After a run, the owner's token, store key file, and keyring entry are byte for byte the same as before, and the owner's action record holds 0 entries from the run.
- **SC-009:** A check lists every kind of stored office data and every setting key after all database scripts ran; each is in the table of Context as carried or not carried, and one in neither makes the check fail. It passes for the data of 0044 and 0052 after both are merged, and it is a gate of the release of this change.
- **SC-010:** An export of an office of 30 agents and 200 cards completes within 5 seconds, its import and preview within 10 seconds, every action of the flow completes with the keyboard alone, and an office whose export would be larger than 8 MiB writes 0 files and names the limit and the size.
- **SC-011:** An office with a schedule whose target was deleted, an agent-made schedule whose maker was deleted, an archived member whose lead was deleted, and a schedule that targets a temp, exports and imports with 0 refusals; each such schedule comes in off with the off reason "imported", and the result names it.
- **SC-012:** In an office where the person switched off the right of agents to edit definitions, 10 of 10 exports and imports keep it off, and the preview shows that setting first.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office is empty and has no agent. | Empty | The export writes a valid file with 0 records of each kind; its import into an empty office succeeds and creates nothing. |
| All agents were deleted, but tasks of 0052 remain. | Boundary | The office is not an empty office (Terms); the import is refused and names the tasks (FR-006). The person imports into a new office. |
| The file holds a CLI command, a flag, or a startup prompt that looks dangerous. | Unauthorized | It is shown in the preview and runs only if the person starts that agent later; no imported command runs at import (FR-008). |
| A hand-edited file holds an environment variable with a value, an editor command, a switched-on schedule, or a CLI session id. | Unauthorized | The file is refused whole (FR-005). |
| A working folder in the file does not exist on this machine. | Boundary | The preview and the result name it; the agent is created, and its start fails as for an agent whose folder moved, until the person edits the folder (0037). |
| An agent that had an own worktree. | Boundary | It comes in with its repository folder and the own worktree choice off; the preview names the branch that it had as text (FR-004), and the branch stays in the repository. |
| A schedule that targets a temp, or was made by a deleted agent. | Boundary | The file holds the target or the maker as plain text marked "not carried"; the import makes the schedule switched off and names it in the result (FR-001, FR-008, FR-010). |
| The same file is imported twice. | Concurrent | The second import is refused because the office is no longer empty (FR-006). |
| Two windows start an import together, or a window creates a record between the preview and the confirm. | Concurrent | One writes; the other is refused or finds a non-empty office (FR-006, FR-007). |
| An agent, a card, or a schedule changes while an export runs. | Concurrent | The file shows one moment; the change is in the file or not, never half of it (FR-003). |
| The background server stops during an export or an import. | Failure | An export leaves no file (FR-001); an import leaves the office empty or whole (FR-007). |
| The file holds a field that a later build would carry but this build does not know. | Boundary | A file with a newer format version is refused (FR-005); the person updates the app and tries again. |
| A name, command, or text in the file holds a control or a bidirectional format character. | Unauthorized | The preview shows it as a visible symbol; the stored text is the text of the file (FR-004). |
| The file was edited by hand. | Boundary | It is read by the same rules; a record that breaks one is refused (FR-005). |
| The file holds a team of two leads, a lead without a team, or an archived lead whose members are active. | Invalid | It is refused when the tree rules of 0002 and the archive rules of 0044 refuse it (FR-005). |
| The file reaches another person. | Unauthorized | It holds no stored secret, store key, or token, so it gives no access to the office. It can hold secrets that were typed into commands, flags, prompts, schedule texts, or notes, so the export says so (FR-002) and writes it readable only by its owner (FR-001). |
| The person imports a file made by someone else. | Unauthorized | Every command shows in the preview, and nothing runs at import (FR-004, FR-008). |
| An agent asks for an export or an import from its session. | Unauthorized | The agent connection offers none (PB-6). |

## Assumptions

- **A1:** The build of this change starts from `main` after 0044 and 0052 are merged. Both add a database script with a provisional number, and the second to merge renames its script. Starting after both removes the guess, and the plan reads the final scripts of `main` to check the coverage of the table of Context (SC-009).
- **A2:** The format version is the version of the layout of the file. It rises with every change that adds a carried kind or field, or changes the meaning of one, so that an older build refuses a file that it cannot read in full (FR-005). It is not tied to the database scripts: a database change that adds no carried data needs no new format version. A build reads every format version up to its own and refuses a newer one. The first format version is 1.
- **A3:** The size limit of 8 MiB is a number that the build checks first, so a file that is not an export file is not read to its end. It is far above the size of an office of 30 agents. It is not a setting.
- **A4:** "Empty" means no agent, project, team, template, schedule, board card, or task (Terms). Tasks count because their ids are never given twice (0052). A merge into an office that holds records is out of scope, because it needs rules for the names that repeat and for the places that clash.
- **A5:** Every environment value is treated as possibly secret (0009/A6), so every one is written empty. The cost is that the person enters them again; the result tells the person which (FR-010).
- **A6:** The file is plain text so that the person can read it, keep it with notes, and check what it holds. It is not encrypted and not signed, because it holds no value of the secret store. It can hold secrets that the person typed into a command, a prompt, or a note, so the person keeps it private and the file is written readable only by its owner.
- **A7:** The import checks the structure of the file, the rules of the office, and whether each working folder and project folder exists, so that it can list the missing ones; a missing folder never refuses a file. It does not check that a command is installed or that a CLI is signed in. Those checks belong to the start of an agent (0019).
- **A8:** The import does not run git. An own worktree is not recreated: its work lives in the branch in the repository, and the person can make a new own worktree for the agent by the means of 0010.
- **A9:** Task sessions are carried as a list, so that the session names and task ids stay visible and the office never gives a task id twice. They cannot be reopened, because the CLI session ids belong to the CLI's own storage on the old machine (FR-008).
- **A10:** The permission switches (agents may manage schedules, agents may edit definitions) are carried, so that a restore never gives agents more rights than the owner had set. The preview shows them first.
- **A11:** Secret names and grants are not carried, as 0026/FR-014 requires. After a restore the person saves each secret again and grants it again; the result says so (FR-010). A change of 0026/FR-014 would need the owner's own approval and is not part of this change.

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
- Q: Does an import merge into an office that has records? Answer: no, only into an empty office; decided on the owner's behalf, owner may overturn (FR-006, A4).
- Q: Does an import start agents or switch schedules on? Answer: no, every agent is stopped and every schedule is off until the person acts; decided on the owner's behalf, owner may overturn (FR-008).
- Q: Are CLI sessions carried? Answer: no, and task sessions come in as a list that cannot be reopened; decided on the owner's behalf, owner may overturn (FR-008, A9).
- Q: Are own worktrees recreated? Answer: no, the agent comes in with its repository folder and own worktree off; decided on the owner's behalf, owner may overturn (A8, edge cases).
- Q: Are archived agents, tasks, and task sessions carried, and how does this change handle that 0044 and 0052 are not on `main`? Answer: yes, they are carried, and the build starts after both are merged, with a coverage check against the final scripts; decided on the owner's behalf, owner may overturn (A1, SC-009).
- Q: Which size limit does an import file have? Answer: 8 MiB; decided on the owner's behalf, owner may overturn (A3, FR-005).
- Q: Which settings are carried? Answer: the limits, caps, timing values, and the two permission switches; not the editor command, shortcuts, terminal look, or last view, which belong to the machine or the desktop app; decided on the owner's behalf, owner may overturn (table of Context, A10).
- Q: Are holds of agents carried? Answer: the person's own hold of each agent, yes; the office hold and holds that the office set, no; decided on the owner's behalf, owner may overturn (table of Context).

## Deviations

None.
