---
status: draft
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
| An agent with its own worktree works in that worktree, whatever the folder of its project is. | 0037/FR-006 |
| A project folder must be an absolute path. An import may bring a path of another system. | 0001/FR-013, 0061 |

## Terms

| Term | Meaning |
|---|---|
| Folder agent | An agent of the project, archived ones and temps included, that has neither a working folder of its own nor its own worktree, so it starts in the folder of the project. |

## User stories

### US1: The person points a project at another folder (Priority: P1)

The person changes the folder in the detail region and knows which agents it touches.

**Why this priority:** without it a moved folder makes every folder agent fail at its start.

**Independent test:** a project with one stopped and one running folder agent and one agent with its own folder; change the folder of the project and start or restart each agent.

- **S1:** Given the detail region of a project, When the person presses "Change folder", picks a folder with the folder picker, and presses "Save folder", Then the detail region shows the new folder in every window within 2 seconds.
- **S2:** Given a running folder agent, When the person saves the new folder, Then its session goes on in the old folder, and its next start is a new session in the new folder with the reason.
- **S3:** Given the dialog, When it opens, Then it names each folder agent with its status, and says that an agent with its own folder or its own worktree does not change.
- **S4:** Given a relative path or a folder that does not exist, When the person saves, Then the dialog stays open with the reason at the field and nothing changes.

### US2: A CEO asks for the change (Priority: P2)

**Why this priority:** the CEO already makes projects, but this change moves the work of many agents at once, so the person decides.

**Independent test:** a CEO sends the request; the person accepts it once and declines it once.

- **S1:** Given the structure switch is on, When a CEO asks to change the folder of a project, Then one item in Needs you shows the project, its folder now, the new folder, and the folder agents, and nothing changes before the person accepts.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person activates "Change folder" in the detail region of a project, THE SYSTEM SHALL open a dialog with the folder of the project in a folder field with the choose-folder button of 0041, the folder agents by name with their status, and the sentences of the User experience that apply; WHEN the person saves, THE SYSTEM SHALL change the folder of the project and no other value, start, stop, or restart no agent, move or change no file, show the new folder in every window within 2 seconds, and add one entry to the action record of each folder agent with the old folder, the new folder, and the actor; and IF the new path is not absolute, does not name an existing folder, or the folder of the project changed after the dialog opened, THEN THE SYSTEM SHALL change nothing and show the reason at the field, with the newer folder in the last case.
- **FR-002** (US1): WHILE a folder agent runs in a session that started before the change, THE SYSTEM SHALL keep the folder of that session for everything that belongs to the running session (its terminal and its Files tab), and SHALL use the new folder from the next start of the agent.
- **FR-003** (US1): WHILE the folder of a project does not exist on this machine, THE SYSTEM SHALL say so as text beside the folder in the detail region, with "Change folder" as the way out.

### MODIFIED

- **0040/FR-003** (US1, US2): WHEN the person clicks a project or team row or presses Space on it, THE SYSTEM SHALL make it the selected item and show in the agent region, as the detail region: for a project, its name with Rename, its folder as text with Change folder (0097/FR-001), its counts of FR-001, its teams, and the actions New team, New agent, From template, and Delete project; for a team, its name with Rename, its project with Move to, its lead with its status and Change lead, its counts, and the actions New member, From template, and Delete team; WHILE a project or a team is the selected item, THE SYSTEM SHALL show its detail in the agent region and no agent terminal and no agent tab, and SHALL keep every agent running as before; WHILE the three regions show, THE SYSTEM SHALL keep keyboard focus on the row, and WHILE one region shows at a time, SHALL show the detail region with Back and move keyboard focus to its heading, where Back returns focus to the row. WHEN the person presses Enter on a project, team, or group row, THE SYSTEM SHALL expand or collapse it; a click or Space on a group row changes no selection. WHEN the person opens or selects an agent by any route (0031/FR-004), THE SYSTEM SHALL make that agent the selected item in place of a team or project. WHEN an item becomes the selected item by any route, THE SYSTEM SHALL expand the rows above it once, keep a later collapse by the person, and scroll its row into view; and WHILE the Organization view shows the selected item's row, SHALL mark it as selected with a sign that is not color alone. THE SYSTEM SHALL keep a selected agent in the last view and SHALL NOT keep a selected team or project there. (modified by 0097)
- **0074/FR-005** (US3): WHEN a CEO asks to delete or archive a project or a team of its own subtree, to change the folder of a project, to archive an agent of its own subtree, to restore or permanently delete an archived agent whose last place was in its own subtree (the asking agent names it by the id it knew before the archive, and the office never lists an archived agent to an agent), or to grant a secret to an agent of its own subtree, or a team lead asks the same for an agent of its own subtree, or either asks for an own change (FR-004), THE SYSTEM SHALL change nothing and put one confirmation item in Needs you that shows the asking agent, the action, each target by name, and every agent that the action also ends, removes, or restores (as the person's own confirmation shows it, 0044/FR-001, 0044/FR-006, 0044/FR-007), and, for a change of the folder of a project, its folder now, the new folder, and each folder agent (0097 Terms), and, for a grant, the secret name and never its value, and the content of FR-010; THE SYSTEM SHALL run exactly the shown action as the person's confirmed action only when the person accepts that item, and SHALL check again every rule of the person's action when the person accepts (the target exists, the switches and holds, 0044, 0026/FR-005) and refuse a failed check with its reason; IF the agents that the action would also end, remove, or restore at acceptance differ from those that the item shows, THEN THE SYSTEM SHALL change nothing and make the item stale (0040/FR-007); every request SHALL need its own acceptance each time, so that no earlier acceptance, no setting, and no "always allow" lets a later request pass; a newer request for the same action and target SHALL make the earlier item stale; THE SYSTEM SHALL keep at most 10 open confirmation items per asking agent and refuse a further request with the reason until the person answers one; THE SYSTEM SHALL tell the asking agent when its item is accepted and done, declined, stale, or refused at acceptance, with the reason; an agent SHALL NOT accept, decline, or dismiss an item; the notification of the item SHALL carry no secret value and no command value; THE SYSTEM SHALL refuse at request time, with the reason that only an archived agent is deleted permanently, tell the asking agent the reason, record the refusal, and make no item for a request to delete permanently an agent that is not archived; and a revoke of a grant of an agent of its own subtree SHALL need no item. (modified by 0097)
- **0002/FR-008** (US1, US2, US4, 0088/US4, 0088/US5): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office and comment on cards and add and get their attachments ([0030/FR-001](../task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../agent-definition/SPEC.md)), put an idle agent of its own subtree to sleep and wake an asleep agent of its own subtree ([0088/FR-007, 0088/FR-008](../ceo-keep-awake/SPEC.md)), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO every project and team, the fields of the agents of its own subtree, and only the id, name, role, and place of other agents; a team lead its own team, its project, and its own subtree, 0074/FR-001), continue the last session of an interrupted descendant and read its earlier sessions, ask the person to confirm a delete, an archive, a restore, a permanent delete, a grant of a secret, a change of the folder of a project (a CEO only), or a change of its own command or working folder (0074/FR-004, 0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team) under 0074/FR-002 and 0074/FR-003, and, for any agent, list the cards of which it is the assignee, read such a card, and comment on it and add and get its attachments ([0090/FR-008](../task-page/SPEC.md)). (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088, 0090, 0097)

### PRESERVED

- **PB-1:** An agent with a working folder of its own, and an agent with its own worktree, start in the same folder before and after the change (0037/FR-006).
- **PB-2:** A session that started in another folder is not continued: a wake or a resume starts a new session with the reason, and a pick of that session is refused (0037/FR-007).
- **PB-3:** The working folder of an agent itself still changes only while the agent is not running (0037/FR-003).
- **PB-4:** The new project form keeps its fields, checks, and messages (0040/FR-004).

## User experience

- Entry: "Change folder" beside the folder in the detail region of a project. The row action menu of a project does not get it.
- States: open, saving (the button is off), refused (reason at the field, announced), saved (the dialog closes, focus goes back to "Change folder", and the window announces "Folder of Site changed.").
- The list of folder agents scrolls inside the dialog when it is long.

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
| 3 agents start in this folder:                        |
|   Bo, working       keeps the old folder until its    |
|                     next start                        |
|   Cy, stopped                                         |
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
  Affects: Bo (working), Cy (stopped), Di (archived)
  [Accept] [Decline]
```

## Success criteria

- **SC-001:** After a change, a stopped folder agent and a restarted folder agent start in the new folder (2 of 2), and an agent with its own folder and one with its own worktree start in their old folder (2 of 2).
- **SC-002:** While a folder agent runs, a change of the folder leaves the same process and session (1 of 1), its Files tab shows the old folder until the session ends (1 of 1), and its next start is a new session with the reason (1 of 1).
- **SC-003:** Each of 4 refused saves (a relative path, a path that does not exist, a path that is a file, a folder changed in another window) changes 0 values and shows its reason.
- **SC-004:** A request of a CEO changes 0 values before accept and the shown folder after accept (1 of 1); the same request of a team lead, a member, and a temp is refused and recorded (3 of 3).
- **SC-005:** An automated accessibility scan finds 0 serious or critical violations in the open dialog, and the person reaches and saves the change with the keyboard alone.

## Edge cases

- The new folder is the current one: the save closes the dialog and records nothing.
- An asleep folder agent: a wake starts a new session with the reason (0037/FR-007). The dialog lists it as asleep.
- A folder agent starts between the opening of the dialog and the save: the start uses either the old or the new folder, never a mix (0037/FR-005).
- The project is deleted in another window: the dialog closes with the message that a delete dialog gives today.
- The path came from another system through an import: it shows as text with the sentence of FR-003, and the person picks a folder of this machine.
- The folder agents differ at acceptance from those that the item of a CEO shows: the item is stale and changes nothing (0074/FR-005).

## Assumptions

- **A1:** The change is allowed while folder agents run. A lock would make the person stop a whole project for a change that only the next start uses.
- **A2:** A folder that does not exist is refused here, although the new project form takes one: here agents already depend on the folder.
- **A3:** The CEO needs the person for this change, because it touches agents that hold secret grants, whose folder a CEO may not change alone (0037/FR-008).
- **A4:** 0098 also changes 0040/FR-003 and 0002/FR-008. The change that ships second takes the text of the first one with its own clause.

## Out of scope

- Moving or copying files from the old folder to the new one.
- A new worktree, or a move of a worktree, when the new folder is another repository.
- More than one folder for a project.
- Attachments for a folder agent: the office refuses them today, because its row records no working folder (0090), and that stays.
