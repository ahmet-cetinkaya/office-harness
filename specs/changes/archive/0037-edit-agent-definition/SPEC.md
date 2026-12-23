---
status: shipped
shape: full
capability: agent-definition
supersedes: 0001/FR-011 (as modified by 0030 and 0035), 0002/FR-008 (as modified by 0014, 0015, 0026, 0030, and 0035), 0007/FR-007 (as modified by 0026, 0030, and 0035), 0007/FR-009 (as modified by 0026, 0030, and 0035)
approved_by: ahmet-cetinkaya
approved_at: 2026-12-11
---

# 0037: Edit the definition of an agent

## Intent

The person creates an agent with a name, a CLI command, a working folder, and an optional project (0001/FR-012). After that, only the office additions can change (0001/FR-022). A typo in the command, a moved folder, or a better name means that the person deletes the agent and creates it again, and loses its sessions, its place in the tree, and its history. This change lets the person edit the definition of an existing agent in its Settings tab: the name at any time, and the command, the working folder, and the project while the agent is not running. A CEO or team lead agent can make the same edits for the agents of its own subtree, while the person's setting allows it. The office keeps every rule of a create, and a session never continues under a command or a folder that it did not start with.

## Context

- The definition fields come from 0001/FR-012 (name, command, working folder, project) and 0010 (own worktree). The Settings tab of an agent (0031/FR-005) shows them today as text that cannot change.
- An agent is known to the office by its id. The name is a label. Later changes already plan for a rename: a schedule keeps the name of its maker at the make (0035), and a board card keeps the name of its last changer at the change (0030).
- The office continues a CLI session only when the CLI of the command supports it (0001/FR-025). A CLI can find a session only under the program and, for some CLIs, the folder that it started with.
- A CEO or team lead agent can already create, start, and stop agents of its own subtree with any command (0002/FR-008). An edit of a descendant's command, folder, or project is more than that: the next start would run the new program as the descendant, with the secrets that the person granted to it (0026/FR-005) and the environment of its office additions (0026/PB-1), which a new agent that the lead creates does not get. FR-008 therefore keeps an agent's hands off the command, folder, and project of such a descendant. The person is not limited.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term              | Meaning                                                                                                                                                                                              |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Definition        | The name, the CLI command, the working folder, and the project of an agent, and whether it has its own worktree (0010). The office additions are not part of the definition.                         |
| Effective folder  | The folder in which the agent's CLI starts: its working folder when it has one (for an agent with its own worktree, the folder inside that worktree of 0010/FR-002), else the folder of its project. |
| Program           | The program that the CLI command runs, which decides the kind of CLI (0001/FR-025).                                                                                                                  |
| Not running       | The status `stopped`, `exited`, `failed`, or `interrupted`. The status `starting`, `working`, `waiting for input`, and `asleep` are not "not running" for this change.                               |
| Definition change | A kept save of one or more definition fields, by the person or by a definition agent.                                                                                                                |
| Definition agent  | An agent whose role is CEO or team lead (0002/FR-001).                                                                                                                                               |
| Secret holder     | An agent that holds at least one secret that the person granted to it (0026/FR-005), or has at least one environment variable in its office additions (0026/PB-1).                                   |
| Own subtree       | The descendants of a definition agent in the tree of 0002. A definition agent is not in its own subtree.                                                                                             |
| Agent switch      | The office setting "Agents may edit agent definitions".                                                                                                                                              |

## User stories

### US1: The person fixes the command of an agent (Priority: P1)

Why P1: a wrong command makes an agent useless, and today the only fix is a delete and a new create, which loses the agent's sessions and its place in the tree. This is the problem that the owner hit.

Independent test: create an agent with a command that does not start a CLI, stop it, change the command in the Settings tab, start the agent, and see the new CLI run in its terminal.

1. Given a stopped agent, When the person changes its command in the Settings tab and saves, Then the Settings tab shows the new command, and the next start runs the new command.
2. Given a stopped agent, When the person changes its working folder or its project and saves, Then the next start runs in the new effective folder.
3. Given a running agent, When the person opens the Settings tab, Then the command, the working folder, and the project show as values that cannot change, with the reason "Stop the agent to change its command, folder, or project."
4. Given a stopped agent, When the person saves an empty command, Then the save is refused, the field says why, and nothing of the definition changes.

### US2: The person renames an agent (Priority: P2)

Why P2: a better name helps the person find the agent, but a wrong name does not stop the work.

Independent test: rename a working agent and see the new name in every place of every open window, while its session keeps running.

1. Given an agent in any status, When the person changes its name and saves, Then every place that shows the agent's current name, in every open window, shows the new name, and a running session keeps running.
2. Given another agent with the name "Ada", When the person saves the name "Ada" for this agent, Then the save is refused with the reason that the name is taken.
3. Given an agent with its own worktree, When the person renames it, Then its worktree and the branch of that worktree keep their names.

### US3: A session continues only where it can (Priority: P2)

Why P2: without this, a changed command or folder turns the next continue or resume into a failure that the person cannot explain.

Independent test: change the command of a stopped agent to another program, open its previous sessions, and see that they cannot be continued and why.

1. Given an agent whose program changed, When the person opens its previous sessions, Then each session that started under the old program shows that it cannot be continued, with the reason as text.
2. Given an interrupted agent whose effective folder changed, When the person resumes interrupted agents (0013), Then the list says that this agent starts in a new session, and it does.

### US4: A team lead fixes the command of a member (Priority: P3)

Why P3: the person can make every edit from the window; this saves the person a step when a lead finds a broken member.

Independent test: with the agent switch on, a team lead asks to change the command of a stopped member of its team; the member's next start runs the new command, and the person sees a notification and an action record entry.

1. Given the agent switch is on and a stopped member of a team lead, When the lead asks to change the member's command, Then the change is kept, the action record names the lead as actor, and the person gets one notification.
2. Given the agent switch is off, When a team lead asks to change any definition, Then the request is refused with the reason that the setting is off, and nothing changes.
3. Given a member agent, When it asks to change any definition, Then the request is refused and recorded.

## Requirements

### ADDED

- **FR-001** (US2): THE SYSTEM SHALL let the person change the name of an agent in any status from the agent's Settings tab, and WHEN the change is kept, SHALL show the new name in every place that shows the agent's current name, in every open window, without a reload, and SHALL keep a running session running.
- **FR-002** (US1): WHILE an agent is not running, THE SYSTEM SHALL let the person change its CLI command, its working folder, and its project from the agent's Settings tab, and SHALL use the new values from the next start.
- **FR-003** (US1): WHILE an agent is `starting`, `working`, `waiting for input`, or `asleep`, THE SYSTEM SHALL show its command, working folder, and project as values that cannot change, with the reason as text, and SHALL refuse a change of them with the same reason; WHEN an agent enters one of these statuses while the person has unsaved changes in these fields, THE SYSTEM SHALL lock the fields and show the person's unsaved values beside them until the person discards them.
- **FR-004** (US1, US2): IF a definition change would leave the agent with an empty name or a name over 64 characters, a name that another agent has when letter case is ignored, an empty command or one that cannot be read as a command, a working folder that is not an absolute path, a project that does not exist, or neither a working folder nor a project (the rules of a create, 0001/FR-012, 0001/FR-013, and the Agent entity of 0001), THEN THE SYSTEM SHALL refuse the whole save, name each field that broke a rule with the reason as text, and change no field.
- **FR-005** (US1, US2): IF the agent no longer exists at the save, THEN THE SYSTEM SHALL refuse the save and say so; and IF a save changes the command, the working folder, or the project after a start of the agent began, THEN THE SYSTEM SHALL refuse it as FR-003 says and change no field; a start SHALL use either all values before a save or all values after it, never a mix.
- **FR-006** (US1, US2): WHILE an agent has its own worktree (0010), THE SYSTEM SHALL keep its working folder, its project, its worktree, and the branch of its worktree unchanged by any definition change, and SHALL show the working folder, the project, and the own worktree as values that cannot change, with the reason as text.
- **FR-007** (US3): THE SYSTEM SHALL NOT continue or resume a session that started under another program or another effective folder than the agent has now, and SHALL show each such session as one that cannot be continued, with the reason as text; WHEN a wake (0018) or a resume of interrupted agents (0013) meets such a session, THE SYSTEM SHALL start the agent in a new session and keep the reason with the action record entry of that start; and IF the person picks such a session to continue (0001/FR-025), THEN THE SYSTEM SHALL refuse it with the reason and start nothing.
- **FR-008** (US4): WHILE the agent switch is on, THE SYSTEM SHALL let a definition agent change, on its own connection, the definition of an agent in its own subtree under FR-002 to FR-007 and FR-009, and SHALL replace each secret value in the name and the command that the agent sends as 0026/FR-012 does before it stores or sends them; WHEN such a change is kept, SHALL record it with the agent as actor (0001/FR-011) and add one notification for the person that names the agent, the target, and the changed fields, with no command value and no Needs you item; IF an agent asks to change the command, the working folder, or the project of a secret holder, THEN THE SYSTEM SHALL refuse the whole request with a reason that names the fields and does not say whether a grant or an environment variable makes the target a secret holder, as a failing field of the answer, record the refusal (0002/FR-009), and change nothing, and a change of the name alone stays allowed; and IF an agent whose role is member or that has no role asks, or the target is not in the asking agent's own subtree, or the agent switch is off, or the asking agent, the target, or the office is on hold, or the request is beyond the rate limit of agent creates by one agent (0007), THEN THE SYSTEM SHALL refuse the request, tell the agent the reason, record the refusal (0002/FR-009), and change nothing.
- **FR-009** (US1, US2): WHEN a window saves a definition, THE SYSTEM SHALL change only the fields that the person edited in that window, so that a save never puts back a value that another window or an agent changed; and WHEN a window has unsaved changes in the Settings tab and another window or an agent saves the same agent's definition, THE SYSTEM SHALL keep the unsaved changes and say as text that the definition changed elsewhere.
- **FR-010** (US4): THE SYSTEM SHALL give the person an office setting "Agents may edit agent definitions", on by default, and SHALL apply a change of it to the next agent request.

### MODIFIED

- **0001/FR-011** (US1): THE SYSTEM SHALL record each create, start, stop, and delete action with its actor, its target agent, and its time, and each delete of a board card by an agent with the agent as actor, the card's title, and its time, and each schedule change by an agent with the agent as actor, the schedule's name and id, the kind of change, the names of the fields that changed, and its time, and each definition change with its actor, its target agent, the names of the fields that changed, for a rename the old and the new name, and its time, and no command value, and SHALL show these entries in the details of the target agent, or of the actor agent for a card or a schedule. (modified by 0030, 0035, 0037)

- **0002/FR-008** (US1, US2, US4): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office ([0030/FR-001](../../../living/task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../../../living/scheduled-directives/SPEC.md)), and change the definition of an agent of its own subtree ([0037/FR-008](../../../living/agent-definition/SPEC.md)). (modified by 0014, 0015, 0026, 0030, 0035, 0037)

- **0007/FR-007** (US4): counting each kept board change by an agent, each kept schedule change by an agent, and each kept definition change of an agent by an agent (0037) as one action, and a read of the board or of schedules as none.

- **0007/FR-009** (US4): THE SYSTEM SHALL let the user change each rate limit in the office settings, the limit of reads of secrets by one agent (`limit_secret_reads_per_agent`) and the limit of board changes by one agent (`limit_board_changes_per_agent`), the limit of schedule changes by one agent (`limit_schedule_changes_per_agent`), and the cap of agent-made schedules per agent (`limit_schedules_per_agent`, 1 to 50) included, and SHALL apply a changed value to the next agent-made action, the limit of creates by one agent included, which also counts each kept definition change of an agent by an agent (0037).

### PRESERVED

- **PB-1:** The office additions stay editable in any status and apply at the next session start (0001/FR-022, 0001/FR-023).
- **PB-2:** A create keeps every rule and field it has today (0001/FR-012, 0001/FR-013, 0002/FR-003, 0010).
- **PB-3:** A name that an earlier record kept stays as it was: the maker of a schedule (0035), the last changer of a board card (0030), the creator of a temp (0034), and the entries of the action record.
- **PB-4:** The Settings tab asks before it discards unsaved changes when the person opens another agent or another tab (0031).
- **PB-5:** The place of an agent in the tree, its sessions, its task line (0011), its recent output, and its Needs you item stay with the agent through every definition change.

## User experience

The Settings tab of an agent (0031/FR-005) shows the definition as a form above the office additions:

- **Loading:** the form shows with the agent, from the same data as the agent list; the Settings tab keeps its loading and failed states for the office additions (0031).
- **Fields:** Name, Command, Working folder, and Project, each with its current value, a visible label, and a hint. Own worktree shows as text only.
- **Locked fields:** while FR-003 or FR-006 applies, the locked fields show their value as text and one line gives the reason. Name stays editable.
- **Save:** one "Save definition" button, active only when a field has a change. While the save is open the button says so and the fields do not change. A kept save shows "Definition saved." as a status line.
- **Refused or failed save:** each field that broke a rule shows its reason under it, and one line at the top names the number of problems; a failure that is not a rule (the server is not reachable) shows "The definition was not saved." with the reason, and the person's values stay in the fields.
- **Changed elsewhere:** FR-009's note ("The definition changed elsewhere.") shows above the form with the saved values; the person's unsaved values stay.
- **Agent switch:** the Safety view shows the switch "Agents may edit agent definitions" with its state as text, next to the switch of 0035/FR-008.
- **Previous sessions:** a session that FR-007 does not let continue shows "Started with another command or folder; it cannot be continued." in place of its continue action.

Accessibility: every field has a label and its hint and error are read with it; a refused save moves focus to the first field with a problem; status lines are announced; the form works with the keyboard alone; the Settings tab has no serious or critical accessibility violation.

## Key entities

- **Agent definition:** the name, CLI command, working folder, project, and own-worktree mark of one agent, identified by the agent's id. A change replaces values; the id never changes.
- **Session:** keeps the program and the effective folder that it started under, so that FR-007 can compare them with the agent's current definition.

## Success criteria

- **SC-001:** A stopped agent whose command runs no CLI is changed to a command that runs a CLI, by a change of one field and one save in its Settings tab, with no other dialog; its next start shows the CLI in its terminal, and the agent keeps its id, its place in the tree, and its list of sessions.
- **SC-002:** After a rename of a working agent with 2 windows open, the new name shows in the agent list, the agent header, the terminal label, the hierarchy view, and the office view of both windows within 2 seconds, and the agent's session process is the same before and after.
- **SC-003:** For each of 6 refused inputs (an empty name, a name over the length limit, a taken name, an empty command, a relative working folder, a deleted project), the save is refused, the field shows a reason, and 0 fields of the definition change.
- **SC-004:** For an agent in each of the 4 statuses of FR-003, the Settings tab offers 0 ways to change the command, the working folder, or the project, and shows the reason; a direct request to change them is refused 4 of 4 times.
- **SC-005:** After a change of program, 0 of the agent's earlier sessions offer a continue; an interrupted agent with a changed effective folder starts in a new session in a resume of interrupted agents, and the list said so before the confirm.
- **SC-006:** With the agent switch on, a team lead's change of a stopped member's command is kept with 1 action record entry naming the lead and 1 notification; each of these is refused, recorded, and changes nothing: a request by a member, by a lead for an agent outside its subtree, by a lead for itself, by a lead while the switch is off, and by a lead while the office is on hold. For a member that holds a secret grant, and separately for one that has an additions environment variable, a lead's change of the command, the folder, and the project is refused 6 of 6 times with the fields named, a lead's rename is kept, and the person's change of the same fields is kept. A secret value in a name or command that a lead sends never reaches the stored value, the notification, or the record. A lead's kept change reaches 2 of 2 open windows.
- **SC-007:** Each kept definition change adds exactly 1 action record entry that names its actor and the changed fields and holds no command value; a refused save adds 0 definition-change entries.
- **SC-008:** The Settings tab, with the form in its default, locked, refused, and saved states, has 0 serious or critical accessibility violations, and a person can change and save the name with the keyboard alone.
- **SC-009:** Window A renames an agent while window B changes only its command; after both saves the agent has A's name and B's command.

## Edge cases

| Case                                                                                                   | Kind         | Required behavior                                                                                                                                     |
| ------------------------------------------------------------------------------------------------------ | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| The person saves with no field changed.                                                                | Empty        | The save button is not active; nothing is sent.                                                                                                       |
| The name differs from another agent's name only in letter case.                                        | Boundary     | Refused as taken (FR-004). A rename of the same agent that changes only its letter case (Ada to ADA) is kept.                                         |
| The person changes the name and the command of a running agent in one save.                            | Invalid      | The whole save is refused (FR-003); the name does not change either, so the person can save the name alone.                                           |
| The agent starts, or a schedule wakes it, after the person opened the form.                            | Concurrent   | The fields lock with the unsaved values beside them (FR-003); FR-005 refuses a save of command, folder, or project; a save of the name alone is kept. |
| A start and a save of the command reach the office at the same moment.                                 | Concurrent   | The start uses all old or all new values; a save after the start began is refused (FR-005).                                                           |
| The project of the agent is deleted.                                                                   | Boundary     | The rules of 0001 for a project delete apply; a later save must leave a working folder or a project (FR-004).                                         |
| The agent is deleted while the form is open.                                                           | Concurrent   | The save is refused with the reason that the agent no longer exists (FR-005).                                                                         |
| The new working folder does not exist.                                                                 | Failure      | The save is kept, as at a create; the next start fails as a start in a missing folder fails today, with its reason.                                   |
| The project is changed for an agent with no working folder of its own.                                 | Boundary     | The effective folder changes to the new project's folder, so FR-007 applies.                                                                          |
| The command changes only its flags, not its program, and the effective folder stays.                   | Boundary     | Earlier sessions can still be continued.                                                                                                              |
| The agent is a temp (0020).                                                                            | Boundary     | The same rules apply; a temp with its own worktree falls under FR-006.                                                                                |
| The server is not reachable at the save.                                                               | Failure      | "The definition was not saved." with the reason; the values stay in the form.                                                                         |
| An agent asks to rename itself.                                                                        | Unauthorized | Refused and recorded: an agent is not in its own subtree (FR-008).                                                                                    |
| A lead changes the command of a member that holds a secret grant or an additions environment variable. | Unauthorized | Refused with the fields named; the same lead may rename the member (FR-008).                                                                          |
| The person grants a secret to a member after a lead changed its command.                               | Boundary     | The change stays; the grant is the person's act and the person sees the notification of the change.                                                   |
| The person removes the last grant and variable of a member.                                            | Boundary     | The member is no longer a secret holder; a later change by a lead is judged at its own time.                                                          |
| A lead changes the command of a member that is working.                                                | Invalid      | Refused as for the person (FR-003).                                                                                                                   |
| A lead changes a member's name while the person has the form open with changes.                        | Concurrent   | The person's draft stays and the note says the definition changed elsewhere (FR-009).                                                                 |
| The person switches the agent switch off while a lead's request is in flight.                          | Concurrent   | A request read after the switch is refused; one kept before stays, with its record and notification.                                                  |

## Assumptions

- **A1:** The name can change in any status; the command, the working folder, and the project only while the agent is not running (FR-002, FR-003). An asleep agent counts as running, because a schedule can wake it without the person (0025/FR-010); an interrupted agent counts as not running, because a resume of interrupted agents lists every agent and waits for the person to confirm (0013/FR-002). The owner did not object on 2026-12-11.
- **A2:** The own worktree cannot be turned on or off after a create, and an agent with its own worktree keeps its folder (FR-006). The owner did not object on 2026-12-11.
- **A3:** The person and, while the agent switch is on, CEO and team lead agents for their own subtree edit definitions; members cannot (FR-008, FR-010). The owner decided this on 2026-12-11. The switch is on by default, as the schedule switch of 0035 is. An agent's change counts toward the existing rate limit of agent creates by one agent, because it can change what a later start runs as a create can. A lead may not change the command, folder, or project of a secret holder (FR-008): decided on 2026-12-11 as the safest answer to a review finding; the owner may overturn it. A grant that the person adds after a lead changed a member's command, or between the check of the request and its write, does not undo or stop that change; this risk is accepted, and the notification of FR-008 and the action record show the change to the person.
- **A4:** Two windows that change the same field follow the rule that office additions follow today: the last save wins; a save changes only the fields edited in its window (FR-009).
- **A5:** A rename does not rename the worktree branch, because a branch may already be pushed or shared (FR-006).
- **A6:** The office does not check at a save that the new working folder exists, as a create does not; the start reports it.
- **A7:** Templates are copies (0009); a definition change changes no template.
- **A8:** A session recorded before this change ships counts as started under the agent's definition at the moment this change ships.
- **A9:** The folder check of FR-007 applies to every CLI, also to one that does not tie its sessions to a folder, so that the rule is the same for all.
- **A10:** Agents address other agents by id (0002), so a rename breaks no address. Text that the person wrote, such as a startup prompt that names another agent, is not changed by a rename.

## Clarifications

### Session 2026-12-11

- Q: May a running or asleep agent's definition change? → A: no answer; A1 adopted.
- Q: May the own worktree be turned on or off later? → A: no answer; A2 adopted.
- Q: May agents edit definitions? → A: no answer; A3 adopted.

### Session 2026-12-11 (owner reply)

- Q: Accept the four plan decisions (approval, A1, A2, A3 as person only)? → A: CEO and team lead agents should edit definitions too, under a setting. A3, FR-008, FR-010, and US4 were changed to that; A1 and A2 were not objected to.
- Independent read on 2026-12-11: effective folder aligned with 0010/FR-002; create rules listed in full; deleted agent, start race, and lock of unsaved values added; per-field saves; the person's pick of a session that cannot continue is refused; the action record change is a MODIFIED 0001/FR-011.

- Review 2026-12-11 (independent read of spec and plan): the sentence that an agent's edit gives no new power was wrong; FR-008 now keeps an agent off the command, folder, and project of a secret holder; an agent's name and command pass the secret replacement of 0026/FR-012; an agent's kept change reaches every window; FR-006 also locks the project of an agent with its own worktree.

## Out of scope

- Turning the own worktree on or off for an existing agent, and moving or renaming a worktree or its branch.
- Edits of a definition by member agents, and an agent's edit of its own definition.
- Changing the role or the parent of an agent in the tree; 0002 owns the tree.
- Saving a definition change back to a template.
- Editing a running session's command or folder in place; a change applies only at the next start.

## Deviations

- **FR-008, secret holder:** a request counts as asking to change `command`, `working_folder`, or `project_id` when it names that field, even with the value the target already has. Reason: comparing values would let an agent test guesses about the command or folder of a secret holder. The reading is stricter than the text and matches the contract ("names").
- **FR-008, answer to the agent:** the answer to an agent holds only the agent id, the name, and the changed field names. Reason: the full agent record would let a lead read the command, folder, task, and terminal line of a descendant through a request that changes nothing (0014/FR-003 keeps these out of the subtree view).
