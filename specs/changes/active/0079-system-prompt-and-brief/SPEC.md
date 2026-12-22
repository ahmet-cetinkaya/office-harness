---
status: in_progress
shape: full
capability: agent-briefing
supersedes:
approved_by: owner (plan gate, owner proxy)
approved_at: 2026-12-20
---

# 0079: A system prompt for each agent, editable in Expert mode

## Intent

Each agent that the office starts gets a briefing (0068), and each CEO gets a guide to the office on top of it (0073, draft). A team lead and a member get no text about their role, and the person cannot see or shape what the office tells an agent about its role. This change gives every agent a system prompt: a text that the office ships for the role of the agent (CEO, team lead, member), that the person can read in the agent's editor, and that the person can change for that one agent only after turning on Expert mode for it, reading a warning, and confirming. The persona that the person writes stays as it is. The office joins the system prompt, the office facts that it generates, and the persona in one fixed order, so that no edit of a system prompt can take the office channel away from an agent.

## Context

- This change depends on 0068 (agent briefing, in progress, not merged) and on 0073 (CEO office guide, draft, not merged). It modifies entries of both; its ship step waits until both have shipped (the dependency rule of the spec contract). Until then the plan of this change waits.
- 0068 builds each briefing from the tree and the definition (0068/FR-001), gives it in the way that the CLI takes (0068/FR-002), keeps it current while the agent runs (0068/FR-004), and shows it in the Details tab (0068/FR-005). It carries one text that the person writes for one agent, the persona (0068/FR-006, 0068/FR-007). The owner also calls it the brief. This change keeps the persona, its field, and its rules as they are.
- 0073 adds the CEO guide: one office-wide text for each CEO, after the facts of the briefing, that the person may change after a confirmation (0073/FR-003 to 0073/FR-008). This change keeps that and moves the guide: for a CEO the guide is the default system prompt, and it comes first in the briefing. One line of mapping: where this change says "the default text of the CEO role", it means the CEO guide that applies (0073: the default guide, or the custom guide that the person saved).
- The owner asked for it in these words: every new CEO, team lead, and agent gets a start briefing like the CEO; below the persona field of the agent editor, a System prompt text area that is disabled and shows the default text of the role; under it, an Expert mode switch of that agent, which needs a warning and a confirmation before the text becomes editable; a Restore default action; and the order system prompt, generated office facts (always present, never editable), persona.
- The agent editor is the Settings tab of an agent (0031/FR-005, 0068/FR-006). A switch that the person seldom uses shows its state as text, and a warning is a dialog of 0045.
- Agents get no events from the office (0015/PB-7). A change of a system prompt reaches a running agent as the briefing update of 0068/FR-004.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term                                                   | Meaning                                                                                                                                                                                                                                                                    |
| ------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| CEO, team lead, member, project, team, temp            | As defined in 0002 and 0020.                                                                                                                                                                                                                                               |
| Briefing, briefing way, briefing update, session start | As defined in 0068.                                                                                                                                                                                                                                                        |
| Persona                                                | The text that the person writes for one agent (0068/FR-006); the owner also calls it the brief.                                                                                                                                                                            |
| System prompt                                          | The text that comes first in the briefing of one agent: the custom text of the agent when it has one, else the default text of its role.                                                                                                                                   |
| Default text of a role                                 | The text that the office ships for CEO, team lead, or member. For the CEO it is the CEO guide that applies (0073). A temp and an agent without a role use the member text.                                                                                                 |
| Custom text                                            | A system prompt that the person saved for one agent in place of the default text of its role.                                                                                                                                                                              |
| Office facts                                           | The parts of the briefing that the office generates from the tree and the definition: the agent's name, role, team, and project; its lead; its direct members; the office channel rule; the call helper and the request names; and the names of the environment variables. |
| Expert mode                                            | A switch of one agent that is off until the person turns it on after a warning and a confirmation (FR-005). While it is off, the system prompt of that agent cannot be changed.                                                                                            |

## User stories

### US1: Every agent starts with a system prompt, the office facts, and its persona (Priority: P1)

At each session start, and with each briefing update, the briefing of every agent holds its system prompt, then the office facts, then its persona.

**Why this priority:** it is the owner's request in one slice: a role text for every role, the generated facts that keep the office channel working, and the person's own text, in an order that never changes.

**Independent test:** the person creates a CEO, a team lead under it, and a member under the lead, each running `claude`, gives the member the persona "Answer in one short paragraph.", and starts the 3 agents. In the Details tab of each agent, the briefing section shows the system prompt of its role first, then the office facts, and for the member the persona last. The 3 system prompts differ.

**Scenarios:**

1. Given a CEO with no persona, When the office starts it, Then its briefing holds the CEO guide as its system prompt, then the office facts, and no persona part.
2. Given a team lead with a persona, When the office starts it, Then its briefing holds the default text of the team lead role, the office facts, and the persona, in that order.
3. Given a member, a temp, and an agent without a role, When the office starts each, Then each briefing holds the default text of the member role.
4. Given an agent with a custom text, When the office starts it, Then its briefing holds the custom text first and the office facts after it, unchanged.
5. Given an agent whose briefing way is `none` (0068/FR-002), When the office starts it, Then nothing of the three parts is added to its session.
6. Given a running agent with no custom text, When the default text of its role changes (a new app version, or a change of the CEO guide of 0073), Then it gets one briefing update, or the new text at its next start.

### US2: The person edits the system prompt of one agent after turning on Expert mode (Priority: P2)

Offices differ and agents differ. The person adapts the text of one agent, but a wrong edit can make that agent misread its role or the office, so the edit needs a deliberate step.

**Why this priority:** the shipped texts serve most agents; the edit is for the person who wants more for one agent, and it must not happen by accident.

**Independent test:** in the Settings tab of a member, the person finds below the persona field the System prompt text area, disabled, with the default text of the member role, and the Expert mode switch off. The person turns the switch on, reads the warning, cancels, and sees it still off. The person turns it on again, confirms, edits the text, and saves. The member's next briefing holds the saved text first, then the office facts, then its persona.

**Scenarios:**

1. Given an agent with Expert mode off, When the person opens its Settings tab, Then the System prompt text area is disabled and shows the text that the agent gets, with its source ("Default" or "Custom"), and the switch is off.
2. Given the switch is off, When the person turns it on and cancels the warning, Then it stays off.
3. Given the warning, When the person confirms, Then Expert mode is on for that agent and the text area is editable; the other agents are not changed.
4. Given an edited text that breaks a rule, When the person saves, Then the save is refused, the rule is named, and the earlier text stays.
5. Given a custom text, When the person turns Expert mode off, Then the custom text stays in use and shows disabled.
6. Given a running agent, When the person saves a custom text, Then the agent gets one briefing update with the new text.

### US3: The person restores the default text (Priority: P2)

A person who changed a text needs a way back that cannot fail.

**Why this priority:** the way back must work for the person who turned Expert mode off again and finds a text that no longer works.

**Independent test:** the person saves a custom text for a team lead, turns Expert mode off, presses "Restore default", and confirms. The source shows "Default", and the next briefing of that team lead holds the default text of the team lead role.

**Scenarios:**

1. Given a custom text, When the person restores and confirms, Then the agent gets the default text of its role with its next briefing.
2. Given a custom text, When the person restores and cancels, Then the custom text stays.
3. Given an agent with no custom text, When the person looks at the actions, Then "Restore default" is off and says why.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the office gives an agent a briefing (0068/FR-002, 0068/FR-004), THE SYSTEM SHALL build it from three parts in this order: the system prompt of the agent, the office facts (FR-002), and the agent's persona when it has one (0068/FR-006); SHALL use the custom text of the agent as its system prompt when it has one, and else the default text of its role (the CEO guide that applies for a CEO, the team lead text for a team lead, and the member text for a member, a temp, and an agent without a role); SHALL give a change of a default text to each running agent that uses it as one briefing update (0068/FR-004), and to the others at their next start; SHALL replace each stored secret value in the system prompt as 0026/FR-012 does and show it in visible form (0015/FR-003); and SHALL add none of the three parts to an agent whose briefing way is `none`.
- **FR-002** (US1): THE SYSTEM SHALL generate the office facts of each briefing from the current tree and definition, SHALL put them into every briefing whatever the system prompt says and whether Expert mode is on or off for the agent, and SHALL NOT let the person or an agent edit, hide, or remove any of them; the office facts are the parts of 0068/FR-001 that its text names between the system prompt and the persona (the agent's name, role, team, and project; its lead; its direct members; that the office channel is the only path to other agents; the call helper and the request names with one example each; the names of the environment variables) and the rule about the CLI's own messaging of 0068/FR-003.
- **FR-003** (US1): THE SYSTEM SHALL ship, with each app version, a default text for the team lead role and for the member role, in plain English, so that each says where its agents stand in the office (the parts of the office and how they relate), which requests the running office lets that role send, each with one example, what the agent does on its own, what it asks its lead or the person to decide, what only the person does, how a hold, a limit, and a refusal show, and how to ask the person for a decision; the team lead text covers a lead of one team and what it may send to its own subtree, and the member text covers the work it is given, its reports to its lead, and that it sends no directives; the default text of the CEO role is the CEO guide of 0073/FR-001; and no default text SHALL hold a secret value or a call credential.
- **FR-004** (US2, US3): THE SYSTEM SHALL show in the Settings tab of an agent in any status, below the persona field, a "System prompt" text area that is disabled and shows the text that the agent gets, with its source ("Default" or "Custom") and its length, and below it the switch "Expert mode" of that agent and the action "Restore default"; and SHALL keep the persona field, its rules, and its place as 0068/FR-006 has them.
- **FR-005** (US2): THE SYSTEM SHALL keep Expert mode for each agent separately, off for each new agent and kept across restarts of the app and of the background server; WHEN the person turns it on for an agent, THE SYSTEM SHALL show a warning that names what an edited system prompt can cause (an agent that misreads its role or the office, and that stops doing what the person expects) and that the office facts stay, and SHALL turn it on only after the person confirms; WHILE the person has not confirmed, THE SYSTEM SHALL keep it off; WHEN the person turns it off, THE SYSTEM SHALL turn it off with no confirmation and keep the custom text in use, disabled; WHEN it is turned on or off, THE SYSTEM SHALL record the change with the agent and the person as actor (no text); WHILE it is on, THE SYSTEM SHALL make the text area editable; IF a save of a system prompt reaches the office while Expert mode is off for that agent, THEN THE SYSTEM SHALL refuse it and keep the earlier text.
- **FR-006** (US2): WHILE Expert mode is on for an agent, THE SYSTEM SHALL accept a custom text of at most 4,000 characters with line breaks and no other control character (C0, DEL, or C1); IF a text breaks a rule or is blank, THEN THE SYSTEM SHALL refuse the save, name the rule, and keep the earlier text; WHEN a save is kept, THE SYSTEM SHALL record the old and the new text, with stored secret values replaced (0026/FR-012) and in visible form (0015/FR-003), with the person as actor, and SHALL give the agent one briefing update when it runs (0068/FR-004); and THE SYSTEM SHALL keep the custom text with the agent through a change of its role, a move, an archive, and a restore.
- **FR-007** (US3): WHILE an agent has a custom text, THE SYSTEM SHALL offer "Restore default" for it, whether Expert mode is on or off, SHALL ask for a confirmation that names the agent and its role, and SHALL give the agent the default text of its role only after the confirmation; WHEN it does, THE SYSTEM SHALL record the old and the new text as FR-006 does and give the agent one briefing update when it runs.
- **FR-008** (US2): THE SYSTEM SHALL let only the person change a system prompt or Expert mode, in the Settings tab: IF an agent, a definition agent of 0037 included, asks through the agent channel to change the system prompt or Expert mode of any agent, or to read those of another agent, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009); an agent still reads its own briefing (0068/FR-008).

### MODIFIED

Text taken from 0068 as it stands on its branch (status in_progress, 2026-12-18) and from 0073 as it stands on its branch (draft, 2026-12-18), each checked word for word against its source: the entries below change only what this change changes, which is the first place of the system prompt in the briefing, the cut part named "system prompt", the change of a system prompt as a cause of a briefing update, and who gets a change of the CEO guide. 0068 and 0073 are not merged: before this change is approved, and again before it ships, these entries are compared with the final text of both and follow it.

- **0068/FR-001** (US1): WHEN the office gives an agent a briefing, THE SYSTEM SHALL build it from the current tree and definition and include, in this order: the agent's system prompt (0079/FR-001); then the office facts, which are the agent's name, role (CEO, team lead, member, "temp" for a temp, and "no role" for an agent without a role), team ("no team" when it has none) and project; its lead's name and role, or that its lead is the person; the names and roles of its direct members, at most 20, and "and <k> more" after them, or that it has no members and cannot send directives; that the office channel is the only path to other agents of the office; the call helper and the request names, with one example each, to ask who it is and who it can reach (FR-008), to read the state of its subtree, to send a directive to a descendant, and to send a report to its lead or to the person; and the names of the environment variables that the call helper reads, never their values; and last its persona when it has one; SHALL show each name of an agent, team, and project, the system prompt, and the persona in visible form (0015/FR-003); THE SYSTEM SHALL NOT put a call credential, a hook secret, or the value of an environment variable of the office additions into a briefing, SHALL replace each stored secret value in it as 0026/FR-012 does, and SHALL keep a briefing at most 8,192 characters long under FR-009, with the system prompt counted in. (modified by 0073, 0079)
- **0068/FR-004** (US3, US1): WHEN, while an agent runs with a briefing way other than `none`, a change makes its current briefing differ from its given briefing (its name, role, team, project, persona, or system prompt (its custom text, or the default text of its role); its lead, or its lead's name or role; a direct member added, moved out, archived, restored, deleted, or renamed, or a direct member's role), THE SYSTEM SHALL put one briefing update into its queue within 2 seconds, or keep the one that waits there, so that at most one briefing update waits per agent; SHALL type as its text the briefing in visible form as it is when the typing begins; SHALL type no briefing update when that text equals the given briefing; SHALL put no briefing update into the queue of an agent that does not run, is asleep, or has the way `none`; and SHALL treat a change of a member's status as no change. (modified by 0079)
- **0068/FR-009** (US1): WHEN the briefing that FR-001 builds, after the replacement of secret values, passes 8,192 characters, THE SYSTEM SHALL cut parts in this order and stop as soon as the briefing, with the note of this requirement, fits: first the listed names of direct members, one at a time from the end of the list, each counted in "and <k> more"; then the example of each request, keeping the request names; then the end of the persona, down to no persona; then the end of the system prompt, down to no system prompt; THE SYSTEM SHALL never cut the agent's name, role, team, or project, its lead, the number of its direct members, whether it may send directives, the office channel rule, the rule about the CLI's own messaging, the call helper, the request names, or the names of the environment variables; and SHALL end a shortened briefing with the note "This briefing was shortened (<cut parts>). Ask the office who you are for the rest.", where the cut parts are "member names", "request examples", "persona", and "system prompt" as they apply. (modified by 0073, 0079)
- **0068/SC-009:** Of 5 briefings built with parts that pass 8,192 characters, one for each stop of FR-009 (after member names, after request examples, inside the persona, at no persona, inside the system prompt), 5 of 5 are at most 8,192 characters, hold every part that FR-009 never cuts, cut only in the order of FR-009, and end with the note that names the cut parts; 1 of 1 briefing under the limit has nothing cut and no note. (modified by 0073, 0079)
- **0073/FR-001** (US1): WHEN the office builds the briefing of an agent with the role CEO, THE SYSTEM SHALL use the CEO guide as the default text of its system prompt (0079/FR-001), in the first place of the briefing before the facts of 0068/FR-001, and, WHERE a request depends on an office switch (0035, 0037, 0074), the default guide SHALL say that the office may refuse it while the switch is off, and SHALL name the structure switch "Agents may change the office structure" (0074/FR-006) for the requests of 0074; the default guide SHALL name: what the office is and how its parts relate (project, team, role, agent, temp, directive, report, board, schedule); the requests that a CEO may send, each with one example, and only those that the running office answers, which for the whole organization are: to read the structure; to create and rename projects and teams; to create team leads and members; to move teams, change a team's lead, and move agents between teams; to change the name, command, working folder, and project of any agent of its subtree, except that the command, working folder, and project of an agent that holds a secret grant stay with the person (0037/FR-008); to start, stop, continue, put to sleep, and wake agents, read their earlier sessions, and give them tasks and directives; to read, change, and comment on the board; and to read and change the schedules; what the CEO does on its own (all of these) and what it asks the person to confirm (a delete or an archive of a project, a team, or an agent, a restore or a permanent delete of an archived agent, a grant of a secret, and a change of its own command or working folder, each as a request that waits for the person in Needs you), and what only the person does (settings, creating a CEO, holds, accepting an item); how a hold, a limit, and a refusal show; and how a CEO asks the person for a decision. (modified by 0079: the guide is the default system prompt and comes first in the briefing, not after the facts)
- **0073/FR-002** (US1): THE SYSTEM SHALL add the CEO guide only to the briefing of an agent with the role CEO that has no custom system prompt (0079/FR-006), as its system prompt, and none to the briefing of an agent that is not a CEO (a temp never has the role CEO, 0020), which gets the default text of its own role (0079/FR-001); and SHALL give a change of the guide to a running CEO as the briefing update of 0068/FR-004 (FR-007 says when). (modified by 0079)
- **0073/FR-007** (US2, US3): WHEN the person saves a custom guide or resets it, THE SYSTEM SHALL record the old and the new text, with stored secret values replaced (0026/FR-012) and in visible form (0015/FR-003), with the person as actor, and SHALL show the new guide to each running CEO that has no custom system prompt (0079/FR-006); a running CEO with a custom system prompt keeps its own text and gets no briefing update for it. (modified by 0079)
- **0073/FR-009** (US1): THE SYSTEM SHALL keep the briefing at most 8,192 characters under 0068/FR-009 with the system prompt counted in, and SHALL cut the system prompt only after the persona and from its end, so that the briefing never loses the office channel rule or the request names of 0068/FR-001; a cut system prompt SHALL name itself in the note of 0068/FR-009 as "system prompt". (modified by 0079)
- **0073/SC-001:** For a new CEO in an office with no custom guide, 1 of 1 briefing holds the default guide as its first part, before the facts, and for a team lead, a member, and a temp, 0 of 3 briefings hold the CEO guide (each holds the default text of its own role). (modified by 0079)
- **0073/SC-007:** For a system prompt that makes the briefing pass 8,192 characters, 1 of 1 briefing is at most 8,192 characters, holds the office channel rule and the request names, and ends with a note that names "system prompt". (modified by 0079)
- **0073/SC-008:** A save and a reset each add one action record entry with the person as actor and the texts with secrets replaced (2 of 2), and each reaches 1 of 1 running CEO with no custom system prompt as a briefing update and 0 of 1 running CEO with a custom system prompt; the guide shows its source and length in 1 of 1 states of FR-003; a newer default shows the note of FR-010 for a custom guide (1 of 1). (modified by 0079)

### PRESERVED

- **PB-1:** The persona keeps its field, its place, its name, its stored text, and every rule of 0068/FR-006 and 0068/FR-007; only its place in the briefing is after the office facts.
- **PB-2:** The rules of 0068 for the briefing way, the session start, the briefing update, the queue, the given briefing, and the Details tab stay as they are (0068/FR-002, 0068/FR-005, and 0068/FR-004 as this change modifies it).
- **PB-3:** The CEO guide of 0073 keeps its office-wide custom text, its approval step, its reset, and its record (0073/FR-003 to 0073/FR-006, 0073/FR-008, 0073/FR-010, and 0073/FR-007 as modified here); the custom text of one agent (FR-006) wins over it for that agent only.
- **PB-4:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021), and no office data leaves the machine (0001/FR-005). The three parts reach the CLI only in the briefing way of 0068/FR-002.
- **PB-5:** The rules of the agent channel stay as they are (0002/FR-008, 0002/FR-009): a system prompt only tells the agent what it may do; the office still checks each request, and the office facts stay whatever a text says.
- **PB-6:** The definition rules of 0037 stay as they are; the system prompt is not a field of the definition, as the persona is not (0068/PB-6).
- **PB-7:** Secret values stay out of every text that the office shows, records, or sends (0026/FR-012), and no call credential or hook secret goes into a briefing (0068/FR-001).

## User experience

- **Flow:** the Settings tab of an agent shows, in this order below the fields of today: the persona field, unchanged; a "System prompt" text area, disabled, with the text that the agent gets, a line with its source and its length; a switch "Expert mode" with its state as text and a one-line hint; and the action "Restore default". Turning Expert mode on opens a warning dialog (the pattern of 0045) with the risk text and the actions Cancel and "Turn on Expert mode". With Expert mode on, the text area is editable with a count "n of 4,000" and the actions Save and Cancel. "Restore default" opens a confirmation dialog that names the agent and its role, with the actions Cancel and "Restore default".
- **States:**
  - Expert mode off: the text area is disabled and shows the text; the hint says "Turn on Expert mode to edit this text" (FR-004, FR-005; US2 scenario 1).
  - Expert mode on: the text area is editable (FR-005; US2 scenario 3).
  - Default text: source "Default", "Restore default" off with the reason "The text is already the default" (FR-004, FR-007; US3 scenario 3).
  - Custom text: source "Custom", "Restore default" on (FR-007; US3 scenario 1).
  - Refused save: the field keeps the text and names the rule (FR-006; US2 scenario 4).
  - Failed save, restore, or switch: an error text that names the reason; nothing changed.
  - Loading and error: "Loading the system prompt", and "The system prompt could not be read" with Retry.
- **Accessibility:** every state shows as text (0001/FR-028). The switch, the text area, its count, and the dialogs work with the keyboard alone. The warning dialog and the restore dialog focus Cancel first. A screen reader reads the source before the text, the state of Expert mode with its switch, and the count when it passes 3,800.
- **No design link:** the change adds one field group to an existing tab. The plan adds a fixed design if it needs one.

## Key entities

| Entity                  | Represents                                                | Key attributes                                                                                                             | Identity and relationships                                                                        |
| ----------------------- | --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Agent (extends 0001)    | An agent of the office.                                   | adds: custom system prompt (optional text, at most 4,000 characters), Expert mode (on or off, off by default)              | Both belong to one agent and go with it through a move, an archive, and a restore.                |
| Default text of a role  | The text that the office ships for CEO, team lead, member | role, text                                                                                                                 | Three in the app; the CEO text is the CEO guide of 0073.                                          |
| Briefing (extends 0068) | The text that the office builds for one agent.            | adds: the order system prompt, office facts, persona                                                                       | Built anew for each session start and each briefing update; kept only as a given briefing (0068). |
| Action record entry     | One recorded action.                                      | adds: system prompt changed or restored (old and new text, secrets replaced), Expert mode turned on or off, with the actor | Shows in the agent's details.                                                                     |

## Success criteria

- **SC-001:** For 5 agents (a CEO, a team lead, a member, a temp, an agent without a role), with no custom text and a persona on 2 of them, 5 of 5 briefings hold the system prompt of the role, then the office facts, then the persona where there is one, in that order and with no part missing; the 3 default texts differ from each other (3 of 3 pairs).
- **SC-002:** With a custom text saved for each of 3 agents (a CEO, a team lead, a member), the office facts of 3 of 3 briefings equal the office facts of the same agents with their default texts, character for character; and with a custom text that says to ignore the office channel, 1 of 1 briefing still holds the office channel rule, the call helper, and the request names.
- **SC-003:** The text area is editable in 0 cases while Expert mode is off, and in 1 of 1 case after the person confirms the warning; after a cancel, Expert mode is off in 1 of 1 case; turning it on for 1 agent changes 0 of 2 other agents; after Expert mode is turned off, 1 of 1 custom text stays in use and disabled.
- **SC-004:** Of 6 refused saves (4,001 characters, a C0 character, DEL, a C1 character, a blank text, and a save while Expert mode is off), 6 of 6 name the rule and keep the earlier text; a text of 4,000 characters is kept (1 of 1).
- **SC-005:** A save and a restore each add one action record entry with the person as actor and the texts with secret values replaced (2 of 2), and each gives 1 briefing update to the running agent (2 of 2) and 0 to any other agent; turning Expert mode on and turning it off each add one action record entry with the person as actor (2 of 2); the field shows its source and length in 2 of 2 states (Default, Custom).
- **SC-006:** After a restore and its confirmation, 1 of 1 next briefing holds exactly the default text of the role; after a cancel, 1 of 1 holds the custom text; "Restore default" is on with Expert mode off for a custom text (1 of 1), and the confirmation names the agent and its role (1 of 1).
- **SC-007:** A change of the default text of the member role gives 1 briefing update to each of 3 running members with no custom text (3 of 3) and 0 to a member with a custom text and to a team lead.
- **SC-008:** A request of an agent, a definition agent included, to change a system prompt or Expert mode of any agent, or to read those of another agent, is refused and recorded in 4 of 4 attempts.
- **SC-009:** With the keyboard alone, the person turns on Expert mode for an agent, edits its text, saves, and restores the default with 0 pointer actions; the warning dialog and the restore dialog focus Cancel first (2 of 2); a screen reader reads the source before the text.
- **SC-010:** A read of the team lead text and of the member text finds, for each, the 7 topics of FR-003 (its place in the office, the requests that its role may send with an example each, what it does on its own, what it asks to be decided, what only the person does, how holds, limits, and refusals show, how to ask the person) under its own heading or paragraph (14 of 14); the team lead text names its own subtree as the reach of its requests, and the member text says that it sends no directives (2 of 2); a read of the 3 default texts finds 0 secret values and 0 call credentials. The independent test of US1 is run once with real agents by the person.

## Edge cases

| Case                                                                              | Kind         | Required behavior                                                                                                                                         |
| --------------------------------------------------------------------------------- | ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| An agent has no persona.                                                          | Empty        | The briefing has no persona part (0068/FR-001).                                                                                                           |
| A custom text is blank, or holds only line breaks.                                | Invalid      | Refused, the rule is named, the earlier text stays (FR-006).                                                                                              |
| A custom text tells the agent to ignore the office channel.                       | Invalid      | The briefing is built; the office facts follow the text unchanged, and the office still checks each request (FR-002, PB-5). The warning names this risk.  |
| A custom text holds a stored secret value.                                        | Invalid      | The briefing shows `[secret NAME]`; the stored text is unchanged (FR-001).                                                                                |
| The system prompt, the facts, and the persona together pass 8,192 characters.     | Boundary     | 0068/FR-009 cuts member names, request examples, the end of the persona, then the end of the system prompt, and the note names the cut parts.             |
| The role of an agent changes (a move that makes it a team lead, for example).     | Boundary     | An agent with no custom text gets the default text of its new role with its next briefing update; a custom text stays (FR-006, FR-001).                   |
| The CEO guide of 0073 changes (a new default, or a saved custom guide).           | Boundary     | A CEO with no custom text gets it as FR-001 says; a CEO with a custom text keeps its own (PB-3).                                                          |
| Expert mode is turned off in another window while the person edits the text.      | Concurrent   | The save is refused with the reason, and the earlier text stays (FR-005).                                                                                 |
| The person saves a text while the previous save is still being kept.              | Concurrent   | The later save wins and both are recorded (FR-006).                                                                                                       |
| The person closes the warning dialog or the window.                               | Boundary     | Expert mode stays off; the next try shows the warning again (FR-005).                                                                                     |
| The person saves the text that is already in use.                                 | Boundary     | The save is kept and recorded; no briefing update is typed when the text equals the given briefing (0068/FR-004).                                         |
| The queue of a running agent holds 20 entries when a text changes.                | Boundary     | The update waits for room under 0012; the Details tab says that the agent gets the new briefing with the next briefing update (0068/FR-004, 0068/FR-005). |
| An agent asks to change a system prompt or Expert mode, or to read another one's. | Unauthorized | Refused and recorded (FR-008).                                                                                                                            |
| An agent with a custom text is archived.                                          | Boundary     | The custom text and Expert mode stay with it and return with a restore (FR-006).                                                                          |
| The text or the setting cannot be read or kept.                                   | Failure      | The tab shows an error that names the reason; the earlier text stays in use and the briefing is built from it.                                            |

## Assumptions

- **A1:** The field group is in the Settings tab of an agent in any status, below the persona field. The new agent form keeps today's fields: a new agent starts with the default text of its role and Expert mode off, and the person opens the tab to change it.
- **A2:** The default text of a role is office-wide and the custom text is for one agent, as the owner asked ("per agent, not a global setting"). A text for a whole role, project, or team is not part of this change.
- **A3:** A temp and an agent without a role get the member text. No fourth text is added. The temp's objective follows the briefing (0068/A5).
- **A4:** The office facts always stay, in every mode, and always follow the system prompt (the owner's order). The office checks each request, so a text that contradicts the facts cannot take a right away from the agent (PB-5).
- **A5:** Expert mode stays on for an agent until the person turns it off, not only for one edit; turning it off keeps the custom text in use. "Restore default" needs no Expert mode, because it only goes back to the text that the office ships (FR-007).
- **A6:** The limit of 4,000 characters for a system prompt (the limit of 0073/FR-005 for the CEO guide) and the 2,000 of the persona leave room in the 8,192 limit for the office facts of an agent with up to 20 listed members, because 0068/FR-009 cuts the rest; the plan checks this with the longest default text.
- **A7:** The text of an agent is read each time a briefing is built, so a running agent learns of a change with the briefing update and not before.
- **A8 (backup):** The office backup of 0061 does not carry the custom texts or Expert mode, as it does not carry the persona or a given briefing (0068, Deviation 4); a restored office has agents with the default texts and Expert mode off. A later format version of the backup may carry them.
- **A9:** The persona keeps its name and place; "brief" is the owner's word for it, and no label changes in this change.

## Out of scope

- A system prompt per role, project, or team, a library of text versions, and a global Expert mode.
- A second approver, a password, or a time limit for Expert mode.
- Editing or hiding the office facts, in any mode.
- Changing the CEO guide of 0073 beyond its first place in the briefing and its role as the default text of the CEO role; its office-wide custom text and its Settings card stay as 0073 has them.
- A system prompt in the new agent form, in templates (0009), or in the Organization view.
- A system prompt for a program that is not a known kind (0068/FR-002).
- New requests that an agent may send, and the rules that decide which of them wait for the person (0074); a text only teaches them.
- Split: no split proposed. The 8 ADDED requirements are one capability, the system prompt of an agent; the MODIFIED entries restate existing text and add no behavior beyond the order and the trigger of a briefing update, so the change is kept as one.
- Checking whether a custom text is correct, or contradicts the facts; the warning is the only guard.

## Clarifications

### Session 2026-12-18

- Q: Is Expert mode a setting of the office or of one agent? Answer: of one agent, off by default, shown under the system prompt in the agent's Settings tab (FR-005). The owner's own words; it replaces the first draft, which had a setting of the office.
- Q: Is the persona renamed to brief? Answer: no; the persona keeps its name, field, and place, and the briefing puts it last (A9, PB-1). The owner's own words.
- Q: Do the office facts stay when the person edits a system prompt in Expert mode? Answer: yes, always, in every mode, and after the system prompt; the order is system prompt, office facts, persona (FR-002). The owner's own words.
- Q: Which agents get which default text? Answer: a CEO gets the CEO guide of 0073, a team lead and a member get their own, and a temp and an agent without a role get the member text (FR-001, A3). Decided on the owner's behalf, owner may overturn.
- Q: How does the per-agent text meet the office-wide custom CEO guide of 0073? Answer: the guide that applies is the default text of the CEO role; the custom text of one CEO wins for that CEO only; 0073 keeps its Settings card, approval step, and reset (PB-3). Decided on the owner's behalf, owner may overturn.
- Q: What is cut first when the briefing passes 8,192 characters? Answer: as 0073 decided, the persona first and then the end of the system prompt, after the member names and the request examples (0068/FR-009 as modified). Decided on the owner's behalf, owner may overturn.

## Deviations

- 2026-12-22 — 0073/FR-001 (as modified here): "to start, stop, and continue agents, read their earlier sessions, and give them tasks and directives; and to read the board and the schedules" → amended: "to start, stop, continue, put to sleep, and wake agents, read their earlier sessions, and give them tasks and directives; to read, change, and comment on the board; and to read and change the schedules". Reason: an audit of the shipped texts against the running office found that the guide named the call helper in the wrong place (the guide now comes before the facts), that its examples for a new card and a new schedule lacked required fields and were refused, and that it left out sleep, wake, and card comments. The guide is version 2. Decided by owner.
- 2026-12-22 — FR-003: the first team lead and member texts → revised; the requirement does not change. Reason: the same audit found that they told an agent on hold to send a report that the office refuses, asked for work on the board and the schedules without the requests for it, gave two different ways to reach the person, told a temp and an agent without a role that it is a member of a team, asked for a confirmation before a request that already waits for one, told a lead to hand out all work, and left out the limits of a report. Decided by owner.
