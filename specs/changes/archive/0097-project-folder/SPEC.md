---
status: shipped
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-23
shape: full
capability: organization-view
---

# 0097: Change the folder of a project

## Intent

A project has a name and a folder. The person can rename it, but its folder is read-only text: when the folder moves on the disk, or was wrong from the start, the only way out is to make the project again and move every agent. This change lets the person pick another folder for a project where its folder shows, and says before the save what that does to the agents that work there.

## Context

| Fact today | Source |
|---|---|
| The detail region of a project shows its folder as read-only text. No request changes it. | 0040/FR-003 |
| An agent without a working folder of its own starts in the folder of its project. | 0001/FR-012 |
| A session that started in another folder is not continued; the next start is a new session with the reason. | 0037/FR-007 |
| A directive or a report to an asleep agent whose last session cannot be continued is refused. The person's wake, a schedule, and the CEO's wake start a new session instead. | 0059/FR-001, 0018/FR-007, 0025/FR-010, 0088/FR-008 |
| "Open with editor" opens the folder of the project of the agent, also when the Files tab shows another folder. | 0043/FR-005 |
| A CEO reads the id and the name of each project, not its folder. | 0074/FR-001 |
| An agent with its own worktree works in that worktree, whatever the folder of its project is. | 0037/FR-006 |
| A project folder must be an absolute path. An import may bring a path of another system. | 0001/FR-013, 0061 |

## Terms

| Term | Meaning |
|---|---|
| Folder agent | An agent of the project, archived ones and temps included, that has neither a working folder of its own nor its own worktree, so it starts in the folder of the project. An agent made from a template without a working folder is one. |
| Moved session | The last session of a folder agent, when it started in another folder than the folder of the project now. |

## User stories

### US1: The person points a project at another folder (Priority: P1)

The person changes the folder in the detail region and knows which agents it touches.

**Why this priority:** without it a moved folder makes every folder agent fail at its start.

**Independent test:** a project with one stopped and one running folder agent and one agent with its own folder; change the folder of the project and start or restart each agent.

- **S1:** Given the detail region of a project, When the person presses "Change folder", picks a folder with the folder picker, and presses "Save folder", Then the detail region shows the new folder in every window within 2 seconds.
- **S2:** Given a running folder agent, When the person saves the new folder, Then its session goes on in the old folder, and its next start is a new session in the new folder with the reason.
- **S3:** Given the dialog, When it opens, Then it names each folder agent with its status, and says that an agent with its own folder or its own worktree does not change.
- **S4:** Given an asleep folder agent whose project got another folder, When a directive, a report, a schedule, its CEO, or the person wakes it for the first time, Then it starts in a new session in the new folder with the reason, and the directive or report is typed there under the conditions of 0012/FR-002.
- **S5:** Given a relative path or a folder that does not exist, When the person saves, Then the dialog stays open with the reason at the field and nothing changes.

### US2: A CEO asks for the change (Priority: P2)

**Why this priority:** the CEO already makes projects, but this change moves the work of many agents at once, so the person decides.

**Independent test:** a CEO sends the request; the person accepts it once and declines it once.

- **S1:** Given the structure switch is on, When a CEO asks to change the folder of a project, Then one item in Needs you shows the project, its folder now, the new folder, and the folder agents, and nothing changes before the person accepts.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person activates "Change folder" in the detail region of a project, THE SYSTEM SHALL open a dialog with the folder of the project in a folder field with the choose-folder button of 0041, the folder agents by name with their status, and the sentences of the User experience that apply; WHEN the person saves, THE SYSTEM SHALL change the folder of the project and no other value, start, stop, or restart no agent, move or change no file, show the new folder in every window within 2 seconds, and add one entry to the action record of each folder agent with the old folder, the new folder, and the actor; and IF the new path is not absolute, does not name an existing folder, or the folder of the project changed after the dialog opened, THEN THE SYSTEM SHALL change nothing and show the reason at the field, with the newer folder in the last case.
- **FR-002** (US1): WHILE a folder agent runs in a session that started before the change, THE SYSTEM SHALL keep the folder of that session for everything that belongs to the running session (its terminal, its Files tab, and the "Open with editor" button of that tab), and SHALL use the new folder from the next start of the agent.
- **FR-003** (US1): WHILE the folder of a project does not exist on this machine, THE SYSTEM SHALL say so as text beside the folder in the detail region, with "Change folder" as the way out.
- **FR-004** (US1): WHEN a directive or a report wakes an asleep folder agent whose last session is a moved session, THE SYSTEM SHALL start the agent in a new session in the folder of the project now, as the person's wake does (0018/FR-007), with the reason in the wake entry, and SHALL refuse nothing for that reason; the same SHALL hold for an agent that is going to sleep and for an agent that ran during the change and fell asleep later.

### MODIFIED

- **0040/FR-003** (US1, US2): WHEN the person clicks a project or team row or presses Space on it, THE SYSTEM SHALL make it the selected item and show in the agent region, as the detail region: for a project, its name with Rename, its folder as text with Change folder (0097/FR-001), its counts of FR-001, its teams, and the actions New team, New agent, From template, and Delete project; for a team, its name with Rename, its project with Move to, its lead with its status and Change lead, its counts, and the actions New member, From template, and Delete team; WHILE a project or a team is the selected item, THE SYSTEM SHALL show its detail in the agent region and no agent terminal and no agent tab, and SHALL keep every agent running as before; WHILE the three regions show, THE SYSTEM SHALL keep keyboard focus on the row, and WHILE one region shows at a time, SHALL show the detail region with Back and move keyboard focus to its heading, where Back returns focus to the row. WHEN the person presses Enter on a project, team, or group row, THE SYSTEM SHALL expand or collapse it; a click or Space on a group row changes no selection. WHEN the person opens or selects an agent by any route (0031/FR-004), THE SYSTEM SHALL make that agent the selected item in place of a team or project. WHEN an item becomes the selected item by any route, THE SYSTEM SHALL expand the rows above it once, keep a later collapse by the person, and scroll its row into view; and WHILE the Organization view shows the selected item's row, SHALL mark it as selected with a sign that is not color alone. THE SYSTEM SHALL keep a selected agent in the last view and SHALL NOT keep a selected team or project there. (modified by 0097)
- **0074/FR-005** (US3): WHEN a CEO asks to delete or archive a project or a team of its own subtree, to change the folder of a project, to archive an agent of its own subtree, to restore or permanently delete an archived agent whose last place was in its own subtree (the asking agent names it by the id it knew before the archive, and the office never lists an archived agent to an agent), or to grant a secret to an agent of its own subtree, or a team lead asks the same for an agent of its own subtree, or either asks for an own change (FR-004), THE SYSTEM SHALL change nothing and put one confirmation item in Needs you that shows the asking agent, the action, each target by name, and every agent that the action also ends, removes, or restores (as the person's own confirmation shows it, 0044/FR-001, 0044/FR-006, 0044/FR-007), and, for a change of the folder of a project, its folder now, the new folder, and each folder agent (0097 Terms), and, for a grant, the secret name and never its value, and the content of FR-010; THE SYSTEM SHALL run exactly the shown action as the person's confirmed action only when the person accepts that item, and SHALL check again every rule of the person's action when the person accepts (the target exists, the switches and holds, 0044, 0026/FR-005) and refuse a failed check with its reason; IF the agents that the action would also end, remove, or restore at acceptance differ from those that the item shows, THEN THE SYSTEM SHALL change nothing and make the item stale (0040/FR-007); every request SHALL need its own acceptance each time, so that no earlier acceptance, no setting, and no "always allow" lets a later request pass; a newer request for the same action and target SHALL make the earlier item stale; THE SYSTEM SHALL keep at most 10 open confirmation items per asking agent and refuse a further request with the reason until the person answers one; THE SYSTEM SHALL tell the asking agent when its item is accepted and done, declined, stale, or refused at acceptance, with the reason; an agent SHALL NOT accept, decline, or dismiss an item; the notification of the item SHALL carry no secret value and no command value; THE SYSTEM SHALL refuse at request time, with the reason that only an archived agent is deleted permanently, tell the asking agent the reason, record the refusal, and make no item for a request to delete permanently an agent that is not archived; and a revoke of a grant of an agent of its own subtree SHALL need no item. (modified by 0097)
- **0002/FR-008** (US1, US2, US4, 0088/US4, 0088/US5): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office and comment on cards and add and get their attachments ([0030/FR-001](../../../living/task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../../../living/scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../../../living/agent-definition/SPEC.md)), put an idle agent of its own subtree to sleep and wake an asleep agent of its own subtree ([0088/FR-007, 0088/FR-008](../../../living/ceo-keep-awake/SPEC.md)), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO every project and team, the fields of the agents of its own subtree, and only the id, name, role, and place of other agents; a team lead its own team, its project, and its own subtree, 0074/FR-001), continue the last session of an interrupted descendant and read its earlier sessions, ask the person to confirm a delete, an archive, a restore, a permanent delete, a grant of a secret, a change of the folder of a project (a CEO only), or a change of its own command or working folder (0074/FR-004, 0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team) under 0074/FR-002 and 0074/FR-003, and, for any agent, list the cards of which it is the assignee, read such a card, and comment on it and add and get its attachments ([0090/FR-008](../../../living/task-page/SPEC.md)). (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088, 0090, 0097)
- **0059/FR-001** (US1, US2): WHEN the system accepts a directive (a task directive included) or a report to a parent whose receiver is asleep, after every check at sending has passed (the descendant and role rules of 0002/FR-008, the text rules of a directive (0002 Terms, refused as 0002/FR-009 says) or of a report (0015/FR-001), holds (0007/FR-002, 0007/FR-004), rate limits (0007/FR-007, 0015/FR-006), and queue room (0012/FR-004, 0015/FR-010)), THE SYSTEM SHALL put the entry in the receiver's queue, SHALL answer the sender that the entry waits, with its place in the queue, and that the receiver is asleep and is being woken, SHALL wake the receiver by continuing its last session as 0018/FR-007 continues it, with the sign-in check of 0019/FR-001 and without the fallback of 0013/FR-004 or the hold of 0013/FR-005, and SHALL add one wake entry to the receiver's action record with the sender as the actor and the reason "a directive from <sender name>" or "a report from <sender name>"; IF the last session of the receiver is a moved session (0097 Terms), THEN THE SYSTEM SHALL wake the receiver in a new session with the reason (0097/FR-004) in place of the continue; IF the receiver's CLI cannot continue its last session for any other reason (0001/FR-025), THEN THE SYSTEM SHALL refuse the directive or the report with the reason that the receiver is asleep and its session cannot be continued, record the refusal as 0002/FR-011 and 0015/FR-009 require, and start nothing; WHILE a wake of the receiver runs or waits, for any cause, THE SYSTEM SHALL start no second wake: a later directive or report, or a run of a schedule (0025/FR-010), that finds such a wake starts none, and its entry joins the waiting entries of that wake behind the earlier ones; and WHEN the person's Wake (0018/FR-006) or an answer (0055/FR-003) finds a wake on directive of the receiver, THE SYSTEM SHALL start no second wake, SHALL make that wake the person's wake from that moment, with one added wake entry that names the person as actor, so that the checks of FR-004 before the start and its not-continued clause no longer apply to it, and the fallback of 0013/FR-004 and the hold of 0013/FR-005 apply as to the person's wake, and SHALL show the person that wake's result. (modified by 0097)
- **0059/FR-004** (US2): WHEN a wake on directive is about to start the receiver's CLI, THE SYSTEM SHALL first withdraw the waiting entries of each sender that an office hold (0007/FR-002) or an agent hold (0007/FR-004) now covers, with the reason of that hold, and IF no waiting entry of the wake remains, or such a hold covers the receiver, THEN THE SYSTEM SHALL start nothing, withdraw the remaining entries with the reason of the receiver's hold, and leave the receiver `asleep` with the same last session, SHALL show the wake result `not continued` with that reason, and SHALL add no notification; IF the continued session of a wake on directive, or its new session of 0097/FR-004, ends by itself within the check period, does not start, or the sign-in check refuses its start (0019/FR-002, 0019/FR-005), THEN THE SYSTEM SHALL start no further session for that wake, SHALL show the wake result `not continued` with the reason, SHALL leave the receiver with the status that its ended or not-started CLI, or 0019/FR-002, set, SHALL withdraw every waiting entry of the wake without typing any part of it, with the wake's reason, and SHALL add no notification of its own: the exit or failure notification of 0003/FR-006, or that of 0019/FR-005, is the one notification for that wake; IF any other wake that has waiting entries ends `on hold` or its session does not start, THEN THE SYSTEM SHALL withdraw every waiting entry of that wake without typing any part of it, with the wake's reason, and SHALL add no notification of its own; and THE SYSTEM SHALL record each withdrawal of this requirement once, with the entry text and the reason, as the rules of each entry kind record a withdrawal (0012/FR-005, 0015/FR-009, 0058/FR-003), and SHALL NOT withdraw or record the same entry again under another condition of 0012/FR-005. (modified by 0097)
- **0018/FR-005** (US4): WHILE an agent is going to sleep or asleep, THE SYSTEM SHALL accept a directive to it and a report to it as 0059/FR-001 and 0059/FR-002 say, SHALL answer the sender that the receiver is asleep and is being woken, with the place of the entry in the queue, and SHALL record the directive or the report, and each refusal at sending, as 0002/FR-011 and 0015/FR-009 require; IF the agent's CLI cannot continue its last session for another reason than a moved session (0097/FR-004), THEN THE SYSTEM SHALL refuse the directive or the report with the reason that the receiver is asleep and its session cannot be continued (0059/FR-001); and WHEN a directive or a report still waits in the queue of an agent that is going to sleep, THE SYSTEM SHALL keep it in its place instead of withdrawing it, SHALL wake the agent once it is asleep (0059/FR-002), and SHALL record a withdrawal of it, when 0059/FR-004 or 0012/FR-005 withdraws it, as 0012/FR-005 requires. (modified by 0059, 0097)
- **0043/FR-005** (US1): THE SYSTEM SHALL show an "Open with editor" button in the header of the file view, and WHEN the person presses it, THE SYSTEM SHALL open the editor folder: the folder that the file view shows for a folder agent (0097 Terms), which is the folder of its running session, else the folder of its project; for every other agent the folder of its project, or the agent's root when it has no project; and SHALL keep the button disabled while the editor folder or the code editor setting is not known yet. (modified by 0097)
- **0043/FR-007** (US1, US3): IF the editor folder is a network path (`\\host\share`), is not a project folder, an agent's working or worktree folder, or the folder of a running session that the office records, or is not an absolute path to an existing folder, THEN THE SYSTEM SHALL start no program and show "The folder did not open." with the reason. (modified by 0097)
- **0074/FR-001** (US1, US2): WHILE the structure switch is on, THE SYSTEM SHALL answer a read of the structure from a CEO with every project and its folder, every team (its project and lead), the id, name, role, status, command, working folder, and project of every agent of its own subtree, with stored secret values replaced (0026/FR-012) and no environment value, and only the id, name, role, and place of every other agent; from a team lead with its own team, its project, and the same fields of the agents of its own subtree; and SHALL refuse the read from a member, an agent without a role, and a temp that is neither, and record the refusal. (modified by 0097)
- **0009/FR-002** (US1): WHEN the user creates an agent from an agent template at a place in the tree, with an optional project, THE SYSTEM SHALL create one agent with the template's values, a name from the name pattern that is unique in the office, and, when the template has no working folder, no working folder of its own, so that it starts in the project's folder. (modified by 0097; the office works like this today)

### PRESERVED

- **PB-1:** An agent with a working folder of its own, and an agent with its own worktree, start in the same folder before and after the change (0037/FR-006).
- **PB-2:** A session that started in another folder is not continued: a wake or a resume starts a new session with the reason, and a pick of that session is refused (0037/FR-007).
- **PB-3:** The working folder of an agent itself still changes only while the agent is not running (0037/FR-003).
- **PB-4:** The new project form keeps its fields, checks, and messages (0040/FR-004).

## User experience

- Entry: "Change folder" beside the folder in the detail region of a project. The row action menu of a project does not get it.
- States: open, saving (the button is off), refused (reason at the field, announced), saved (the dialog closes, focus goes back to "Change folder", and the window announces "Folder of Site changed.").
- The list of folder agents is a list for a screen reader too, with the status of each agent as text. When it is long, it scrolls inside the dialog, and the keyboard reaches and scrolls it.
- "This folder does not exist on this machine." is the description of the "Change folder" button, so a screen reader reads it with the button. It is not announced on its own when it appears.

The project in the detail region:

```text
[folder icon] Project Site
Name     Site
Folder   /work/site                 [Change folder]
         This folder does not exist on this machine.     (only when it is so)
Agents   4 agents, 1 running
```

The dialog, with a running and a stopped folder agent:

```text
+-- Change folder of Site -------------------------- x -+
| Folder                                                |
| [/work/site-new                      ] [Choose]       |
|                                                       |
| 4 agents start in this folder:                        |
|   Bo, working       keeps the old folder until its    |
|                     next start                        |
|   Cy, stopped                                         |
|   Ed, asleep        the next wake, also by a          |
|                     directive, starts a new session   |
|   Di, archived                                        |
| Their next start is a new session: a session from the |
| old folder cannot be continued.                       |
| Agents with their own folder or worktree do not       |
| change. No file is moved.                             |
|-------------------------------------------------------|
| [Save folder] [Cancel]                                |
+-------------------------------------------------------+
```

With no folder agent, the dialog says "No agent starts in this folder." in place of the list.

The item in Needs you for a CEO:

```text
Ada (CEO) asks to change the folder of project Site
  from  /work/site
  to    /work/site-new
  Affects: Bo (working), Cy (stopped), Ed (asleep), Di (archived)
  [Accept] [Decline]
```

## Success criteria

- **SC-001:** After a change, a stopped folder agent and a restarted folder agent start in the new folder (2 of 2), and an agent with its own folder and one with its own worktree start in their old folder (2 of 2).
- **SC-002:** While a folder agent runs, a change of the folder leaves the same process and session (1 of 1), its Files tab shows the old folder until the session ends (1 of 1), and its next start is a new session with the reason (1 of 1).
- **SC-003:** Each of 4 refused saves (a relative path, a path that does not exist, a path that is a file, a folder changed in another window) changes 0 values and shows its reason.
- **SC-004:** A request of a CEO changes 0 values before accept and the shown folder after accept (1 of 1); the same request of a team lead, a member, and a temp is refused and recorded (3 of 3).
- **SC-005:** After a change, the first wake of an asleep folder agent by each of 5 wakers (the person, a directive, a report, a schedule, its CEO) starts a new session in the new folder with the reason (5 of 5), 0 of them is refused, and, for an agent without a startup prompt, the directive, the report, and the scheduled directive are typed there (3 of 3); a directive to an asleep agent whose session cannot be continued for another reason is refused as today (1 of 1).
- **SC-006:** While a folder agent runs, "Open with editor" opens the folder that its Files tab shows (1 of 1), and the folder that a CEO reads in the structure is accepted as the current folder of its request (1 of 1).
- **SC-007:** An automated accessibility scan finds 0 serious or critical violations in the open dialog, and the person reaches and saves the change with the keyboard alone.

## Edge cases

- The new folder is the current one: the save closes the dialog and records nothing.
- An asleep folder agent: the first wake by anyone starts a new session with the reason (FR-004). The dialog lists it as asleep and says so before the save.
- An asleep folder agent with a startup prompt: the new session shows that prompt without Enter, and a waiting directive or report waits behind it, as in every new session (0012/FR-002). It is withdrawn after 10 minutes with the reason, unless the person sends or clears the prompt before that (0012/FR-005).
- An answer from Needs you wakes such an agent: the answer is withdrawn, because the agent started a new session (0055/FR-003).
- The new session of such a wake ends by itself in the check period: nothing starts again, and the waiting entries are withdrawn with the reason (0059/FR-004).
- A folder agent starts between the opening of the dialog and the save: the start uses either the old or the new folder, never a mix (0037/FR-005).
- The project is deleted in another window: the dialog closes with the message that a delete dialog gives today.
- The path came from another system through an import: it shows as text with the sentence of FR-003, and the person picks a folder of this machine.
- The folder agents differ at acceptance from those that the item of a CEO shows: the item is stale and changes nothing (0074/FR-005).

## Assumptions

- **A1:** The change is allowed while folder agents run. A lock would make the person stop a whole project for a change that only the next start uses.
- **A2:** A folder that does not exist is refused here, although the new project form takes one: here agents already depend on the folder.
- **A3:** The CEO needs the person for this change, because it touches agents that hold secret grants, whose folder a CEO may not change alone (0037/FR-008).
- **A4:** 0098 also changes 0040/FR-003 and 0002/FR-008. The change that ships second takes the text of the first one with its own clause.

- **A5:** Only a moved session gets a new session from a directive or a report. Every other reason why a session cannot be continued keeps the refusal of 0059, because there the person or the CLI has something to repair.

## Out of scope

- Moving or copying files from the old folder to the new one.
- A new worktree, or a move of a worktree, when the new folder is another repository.
- More than one folder for a project.
- Attachments for a folder agent: the office refuses them today, because its row records no working folder (0090), and that stays.
