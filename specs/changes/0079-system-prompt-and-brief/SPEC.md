---
status: draft
shape: full
capability: agent-briefing
supersedes: 0073/FR-002, 0073/FR-003, 0073/FR-004, 0073/FR-005, 0073/FR-006, 0073/FR-007, 0073/FR-008, 0073/FR-009, 0073/FR-010
approved_by:
approved_at:
---

# 0079: A system prompt per role and a brief per agent

## Intent

Each agent that the office starts gets a briefing (0068), and each CEO is meant to get a guide to the office on top of it (0073, draft). A team lead and a member get no text about their role, the CEO guide has one text and one way to change it, and the one text that the person writes for an agent, the persona, mixes who the agent is with what the person wants from it. This change gives every agent a briefing made of two texts that the person can tell apart. The system prompt is a text per role (CEO, team lead, member) that the office ships; the person sees it, but cannot change it until the person turns on a new setting, Expert mode, reads a warning, and confirms. The brief is free text for one agent that the person changes at any time. The office joins them with the facts that it generates, in one fixed order, so that no edit of a text can take the office channel away from an agent.

## Context

- This change depends on 0068 (agent briefing, in progress, not merged) and on 0073 (CEO office guide, draft, not merged). It modifies entries of both, and 0073 also leaves most of its entries to this change (the MODIFIED and REMOVED blocks). Its ship step waits until 0068 and 0073 have shipped (the dependency rule of the spec contract). Until then the plan of this change waits. A plan of 0073 should build only what this change leaves of it; the two changes are best planned together.
- 0068 builds each briefing from the tree and the definition (0068/FR-001), gives it in the way that the CLI takes (0068/FR-002), keeps it current while the agent runs (0068/FR-004), and shows it in the Details tab (0068/FR-005). It carries one text that the person writes for one agent, the persona (0068/FR-006, 0068/FR-007). This change keeps all of that and changes what the briefing holds and in which order.
- 0073 adds the CEO guide: a default text for each CEO, changed only after a confirmation dialog (0073/A1: "there is no separate expert mode"). This change makes the guide one of three system prompts, turns the confirmation dialog into Expert mode, and adds two more role texts. 0073/A1 does not hold after this change.
- The owner asked for it in these words: every new CEO, team lead, and agent gets a start briefing like the CEO; the briefing has a system prompt per role, shown but disabled, editable only after the person turns on Expert mode, sees a warning, and confirms, with a way to restore the default; and a brief that the person edits at any time. Where the persona and the custom CEO guide go is decided here (Terms, FR-004, A1).
- Settings shows five groups (0049/FR-001, as modified by 0071 and 0073). A form that the person seldom uses opens in a dialog from a button (0049), and every dialog is the shared dialog of 0045.
- Agents get no events from the office (0015/PB-7). A change of a text reaches a running agent as the briefing update of 0068/FR-004.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term                                                   | Meaning                                                                                                                                                                                                                                                                             |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| CEO, team lead, member, project, team, temp            | As defined in 0002 and 0020.                                                                                                                                                                                                                                                        |
| Briefing, briefing way, briefing update, session start | As defined in 0068.                                                                                                                                                                                                                                                                 |
| System prompt                                          | The text that the office ships for one role, and that comes first in the briefing of each agent of that role. There are three: CEO, team lead, member. The CEO system prompt is the CEO guide of 0073.                                                                              |
| Default text, custom text                              | The system prompt that comes with the app version, and a system prompt that the person saved in its place. The source of a system prompt is "Default" or "Custom".                                                                                                                  |
| Office facts                                           | The parts of the briefing that the office generates from the tree and the definition: the agent's name, role, team, and project; its lead; its direct members; the office channel rule; the call helper and the request names; and the names of the environment variables (FR-002). |
| Brief                                                  | The text that the person writes for one agent: who it is, how it works, its tone. It is the persona of 0068/FR-006 under a new name; every rule and every stored text of the persona stays.                                                                                         |
| Expert mode                                            | A setting of the office that is off until the person turns it on after a warning (FR-006). While it is off, no system prompt can be changed.                                                                                                                                        |

## User stories

### US1: Every agent starts with a system prompt, the office facts, and its brief (Priority: P1)

At each session start, and with each briefing update, the briefing of every agent holds the system prompt of its role, then the office facts, then its brief.

**Why this priority:** it is the owner's request in one slice: a role text for every role, the generated facts that keep the office channel working, and the person's own text, in an order that never changes.

**Independent test:** the person creates a CEO, a team lead under it, and a member under the lead, each running `claude`, gives the member the brief "Answer in one short paragraph.", and starts the 3 agents. In the Details tab of each agent, the briefing section shows the system prompt of its role first, then the office facts, and for the member the brief last. The 3 system prompts differ.

**Scenarios:**

1. Given a CEO with no brief, When the office starts it, Then its briefing holds the CEO system prompt, then the office facts, and no brief part.
2. Given a team lead with a brief, When the office starts it, Then its briefing holds the team lead system prompt, the office facts, and the brief, in that order.
3. Given a member, a temp, and an agent without a role, When the office starts each, Then each briefing holds the member system prompt.
4. Given a custom text for the member role, When the office starts a member, Then its briefing holds the custom text first and the office facts after it, unchanged.
5. Given an agent whose briefing way is `none` (0068/FR-002), When the office starts it, Then nothing of the three parts is added to its session.

### US2: The person writes a brief for each agent (Priority: P1)

The person writes a brief when creating an agent or later, in any status, and the agent gets it at the end of its briefing.

**Why this priority:** the person shapes each agent's work and tone in one place, and this is where the persona of 0068 lives on.

**Independent test:** the person creates an agent with a 300-character brief and starts it. The briefing section shows the brief after the office facts. The person edits the brief while the agent runs, and one briefing update with the new brief goes into its queue.

**Scenarios:**

1. Given the new agent form, When the person leaves the brief empty, Then the agent is created with no brief, and its briefing has no brief part.
2. Given the Settings tab of an agent in any status, When the person saves a brief of 2,000 characters, Then it is kept; When the person saves 2,001 characters or a control character other than a line break, Then the save is refused, the rule is named, and the old brief stays.
3. Given an agent that has a persona from before this change, When the person opens its Settings tab, Then the field is named Brief and holds the same text.
4. Given the switch "Agents may edit agent definitions" is on, When a team lead sets the brief of a member of its own subtree, Then the brief is kept under the rules of 0068/FR-007.

### US3: The person edits a system prompt after turning on Expert mode (Priority: P2)

Offices differ, and the person adapts a role text, but a wrong edit can make every agent of a role misread the office, so the edit needs a deliberate step.

**Why this priority:** the shipped texts serve most offices; the edit is for the person who wants more, and it must not happen by accident.

**Independent test:** in Settings, the person finds the 3 system prompts read-only and "Edit" off. The person turns on Expert mode, reads the warning, cancels, and sees Expert mode still off. The person turns it on again, confirms, edits the member text, and saves. A member that starts after it has the saved text first, then the office facts, then its brief.

**Scenarios:**

1. Given Expert mode is off, When the person opens the System prompts card, Then each of the 3 texts shows read-only with its source and length, and "Edit" is off with the reason "Turn on Expert mode to edit".
2. Given Expert mode is off, When the person turns it on and cancels the warning, Then it stays off.
3. Given the warning, When the person confirms, Then Expert mode is on and "Edit" is on for each role.
4. Given an edited text that breaks a rule, When the person saves, Then the save is refused, the rule is named, and the earlier text stays.
5. Given Expert mode is on and a custom text is saved, When the person turns Expert mode off, Then the custom text stays in use and shows read-only.
6. Given 3 running members, When the person saves a custom member text, Then each of the 3 gets one briefing update with the new text, and no team lead or CEO does.

### US4: The person restores a default (Priority: P2)

A person who changed a text needs a way back that cannot fail and does not need Expert mode.

**Why this priority:** the way back must work for the person who turned Expert mode off again and finds a text that no longer works.

**Independent test:** the person saves a custom team lead text, turns Expert mode off, presses "Restore default", and confirms. The text shows "Default", and the next briefing of a team lead holds the default text.

**Scenarios:**

1. Given a custom text, When the person restores and confirms, Then the default text applies to each agent of the role with its next briefing.
2. Given a custom text, When the person restores and cancels, Then the custom text stays.
3. Given a default text, When the person looks at the actions, Then "Restore default" is off and says why.
4. Given a custom text and a newer default in the app, When the person opens the card, Then it shows "A newer default text exists" with a way to read it.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the office gives an agent a briefing (0068/FR-002, 0068/FR-004), THE SYSTEM SHALL build it from three parts in this order: the system prompt of the agent's role, the office facts (FR-002), and the agent's brief when it has one (FR-004); SHALL use the CEO system prompt for an agent whose role is CEO, the team lead system prompt for a team lead, and the member system prompt for a member, a temp, and an agent without a role; SHALL replace each stored secret value in the system prompt and in the brief as 0026/FR-012 does, and show both in visible form (0015/FR-003); and SHALL add none of the three parts to an agent whose briefing way is `none`.
- **FR-002** (US1): THE SYSTEM SHALL generate the office facts of each briefing from the current tree and definition, SHALL put them into every briefing whatever the system prompt says and whether Expert mode is on or off, and SHALL NOT let the person or an agent edit, hide, or remove any of them; the office facts are the parts of 0068/FR-001 that it names (the agent's name, role, team, and project; its lead; its direct members; that the office channel is the only path to other agents; the call helper and the request names with one example each; the names of the environment variables) and the rule about the CLI's own messaging of 0068/FR-003.
- **FR-003** (US1): THE SYSTEM SHALL ship, with each app version, a default text for each of the 3 system prompts, in plain English, so that the default text of every role says where its agents stand in the office (the parts of the office and how they relate), which requests the running office lets that role send, each with one example, what the agent does on its own, what it asks its lead or the person to decide, what only the person does, how a hold, a limit, and a refusal show, and how to ask the person for a decision; the CEO text covers what 0073/FR-001 requires, the team lead text covers a lead of one team and what it may send to its own subtree, and the member text covers the work it is given, its reports to its lead, and that it sends no directives; and no default text SHALL hold a secret value or a call credential.
- **FR-004** (US2): THE SYSTEM SHALL give each agent an optional brief; SHALL let the person write it in the new agent form and change it in the Settings tab of the agent in any status; SHALL keep every rule of the persona for it (0068/FR-006: at most 2,000 characters, line breaks and no other control character, a refusal that names the rule, a blank text as no brief, a record of the old and the new text with the person as actor; and 0068/FR-007 for a definition agent); SHALL name it "Brief" in every place where the app shows the persona; SHALL keep, as the brief, the text of each persona stored before this change; and SHALL put it last in the briefing (FR-001).
- **FR-005** (US3, US4): THE SYSTEM SHALL show a "System prompts" card, the first card of the Agents group of Settings (MODIFIED 0049/FR-001), with the state of Expert mode as text and its switch, and, for each of the roles CEO, team lead, and member in that order, the source of its text ("Default" or "Custom"), its length, the text read-only, and the actions "Edit" and "Restore default"; THE SYSTEM SHALL keep "Edit" off, with the reason, while Expert mode is off, and "Restore default" off, with the reason, while the text is the default text.
- **FR-006** (US3): THE SYSTEM SHALL keep a setting "Expert mode", off in a new office and kept across restarts of the app and of the background server; WHEN the person turns it on, THE SYSTEM SHALL show a warning that names what an edited system prompt can cause (an agent that misreads its role or the office, and agents of a role that stop doing what the person expects) and that the office facts stay, and SHALL turn it on only after the person confirms; WHILE the person has not confirmed, THE SYSTEM SHALL keep it off; WHEN the person turns it off, THE SYSTEM SHALL turn it off with no confirmation and keep each custom text in use, read-only; IF a save of a system prompt reaches the office while Expert mode is off, THEN THE SYSTEM SHALL refuse it and keep the earlier text.
- **FR-007** (US3): WHILE Expert mode is on, THE SYSTEM SHALL let the person change the text of one role at a time and SHALL accept a text of at most 4,000 characters with line breaks and no other control character (C0, DEL, or C1); IF a text breaks a rule or is blank, THEN THE SYSTEM SHALL refuse the save, name the rule, and keep the earlier text; WHEN a save is kept, THE SYSTEM SHALL record the old and the new text, with stored secret values replaced (0026/FR-012) and in visible form (0015/FR-003), with the person as actor, and SHALL give each running agent of that role one briefing update (0068/FR-004) and no agent of another role.
- **FR-008** (US4): WHILE the text of a role is custom, THE SYSTEM SHALL offer "Restore default" for it, whether Expert mode is on or off, SHALL ask for a confirmation that names the role and the number of agents of that role, and SHALL restore the default text only after the confirmation; WHEN the default text is restored, THE SYSTEM SHALL record the old and the new text as FR-007 does and give each running agent of the role one briefing update.
- **FR-009** (US4): WHILE the text of a role is the default text and the app has a newer default text, THE SYSTEM SHALL use the newer one for each agent of the role with its next briefing or briefing update; WHILE the text is custom, THE SYSTEM SHALL keep it and show "A newer default text exists" with a way to read the newer text.
- **FR-010** (US3): THE SYSTEM SHALL let only the person change a system prompt or Expert mode: IF an agent asks through the agent channel to read or change a system prompt or Expert mode, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009).

### MODIFIED

Text taken from 0068 as it stands on its branch (status in_progress, 2026-12-18) and from 0073 as it stands on its branch (draft, 2026-12-18), each checked word for word against its source: the entries below change only what this change changes, the order of the parts, the system prompt, and the name Brief. 0068 and 0073 are not merged: before this change is approved, and again before it ships, these entries are compared with the final text of both and follow it.

- **0068/FR-001** (US1): WHEN the office gives an agent a briefing, THE SYSTEM SHALL build it from the current tree and definition and include, in this order: the system prompt of the agent's role (0079/FR-001); then the office facts, which are the agent's name, role (CEO, team lead, member, "temp" for a temp, and "no role" for an agent without a role), team ("no team" when it has none) and project; its lead's name and role, or that its lead is the person; the names and roles of its direct members, at most 20, and "and <k> more" after them, or that it has no members and cannot send directives; that the office channel is the only path to other agents of the office; the call helper and the request names, with one example each, to ask who it is and who it can reach (FR-008), to read the state of its subtree, to send a directive to a descendant, and to send a report to its lead or to the person; and the names of the environment variables that the call helper reads, never their values; and last the agent's brief, which is its persona (FR-006), when it has one; SHALL show each name of an agent, team, and project, the system prompt, and the brief in visible form (0015/FR-003); THE SYSTEM SHALL NOT put a call credential, a hook secret, or the value of an environment variable of the office additions into a briefing, SHALL replace each stored secret value in it as 0026/FR-012 does, and SHALL keep a briefing at most 8,192 characters long under FR-009, with the system prompt counted in. (modified by 0073, 0079)
- **0068/FR-009** (US1): WHEN the briefing that FR-001 builds, after the replacement of secret values, passes 8,192 characters, THE SYSTEM SHALL cut parts in this order and stop as soon as the briefing, with the note of this requirement, fits: first the listed names of direct members, one at a time from the end of the list, each counted in "and <k> more"; then the example of each request, keeping the request names; then the end of the brief, down to no brief; then the end of the system prompt, down to no system prompt; THE SYSTEM SHALL never cut the agent's name, role, team, or project, its lead, the number of its direct members, whether it may send directives, the office channel rule, the rule about the CLI's own messaging, the call helper, the request names, or the names of the environment variables; and SHALL end a shortened briefing with the note "This briefing was shortened (<cut parts>). Ask the office who you are for the rest.", where the cut parts are "member names", "request examples", "brief", and "system prompt" as they apply. (modified by 0073, 0079)
- **0068/SC-009:** Of 5 briefings built with parts that pass 8,192 characters, one for each stop of FR-009 (after member names, after request examples, inside the brief, at no brief, inside the system prompt), 5 of 5 are at most 8,192 characters, hold every part that FR-009 never cuts, cut only in the order of FR-009, and end with the note that names the cut parts; 1 of 1 briefing under the limit has nothing cut and no note. (modified by 0073, 0079)
- **0073/FR-001** (US1): THE SYSTEM SHALL write the default text of the CEO system prompt, the CEO guide, so that, WHERE a request depends on an office switch (0035, 0037, 0074), it says that the office may refuse the request while the switch is off, and so that it names the structure switch "Agents may change the office structure" (0074/FR-006) for the requests of 0074; the default text SHALL name: what the office is and how its parts relate (project, team, role, agent, temp, directive, report, board, schedule); the requests that a CEO may send, each with one example, and only those that the running office answers, which for the whole organization are: to read the structure; to create and rename projects and teams; to create team leads and members; to move teams, change a team's lead, and move agents between teams; to change the name, command, working folder, and project of any agent of its subtree, except that the command, working folder, and project of an agent that holds a secret grant stay with the person (0037/FR-008); to start, stop, and continue agents, read their earlier sessions, and give them tasks and directives; and to read the board and the schedules; what the CEO does on its own (all of these) and what it asks the person to confirm (a delete or an archive of a project, a team, or an agent, a restore or a permanent delete of an archived agent, a grant of a secret, and a change of its own command or working folder, each as a request that waits for the person in Needs you), and what only the person does (settings, creating a CEO, holds, accepting an item); how a hold, a limit, and a refusal show; and how a CEO asks the person for a decision. (modified by 0079: the text is the CEO system prompt and comes first in the briefing, not after the facts)
- **0049/FR-001** The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with System prompts, Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "How the app icon and the accent color look.", with App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them. (modified by 0071, 0073, 0079)

### REMOVED

- **0073/FR-002:** replaced by 0079/FR-001, which gives each role its own system prompt and so also a team lead and a member.
- **0073/FR-003:** replaced by 0079/FR-005 (the card shows all 3 system prompts and Expert mode).
- **0073/FR-004:** replaced by 0079/FR-006 (Expert mode with a warning replaces the approval step).
- **0073/FR-005:** replaced by 0079/FR-007 (the same limit and rules for each of the 3 texts).
- **0073/FR-006:** replaced by 0079/FR-008 (Restore default per role).
- **0073/FR-007:** replaced by 0079/FR-007 and 0079/FR-008 (the record and the briefing update).
- **0073/FR-008:** replaced by 0079/FR-010 (the same rule for all 3 texts and Expert mode).
- **0073/FR-009:** replaced by 0068/FR-009 as modified here (the cut order is one rule for all roles).
- **0073/FR-010:** replaced by 0079/FR-001 (secret values and visible form) and 0079/FR-009 (newer default text).
- **0073/SC-001, 0073/SC-003, 0073/SC-004, 0073/SC-005, 0073/SC-006, 0073/SC-007, 0073/SC-008:** replaced, in that order, by 0079/SC-001, 0079/SC-004, 0079/SC-007, 0079/SC-005, 0079/SC-008, 0068/SC-009 as modified here, and 0079/SC-006. 0073/SC-002 stays, and applies to the default CEO text.

### PRESERVED

- **PB-1:** The rules of 0068 for the briefing way, the session start, the briefing update, the queue, the given briefing, and the Details tab stay as they are (0068/FR-002, 0068/FR-004, 0068/FR-005). The briefing only holds one part more, and the order of its parts changes.
- **PB-2:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021), and no office data leaves the machine (0001/FR-005). The three parts reach the CLI only in the briefing way of 0068/FR-002.
- **PB-3:** The rules of the agent channel stay as they are (0002/FR-008, 0002/FR-009): a system prompt or a brief only tells the agent what it may do; the office still checks each request, and the office facts stay whatever a text says.
- **PB-4:** The definition rules of 0037 stay as they are, and the brief is not a field of the definition, as the persona was not (0068/PB-6). A persona stored before this change keeps its text.
- **PB-5:** The Safety group keeps its content (0049/FR-011, as 0074 modifies it), and the System prompts card is a card of the Agents group.
- **PB-6:** Secret values stay out of every text that the office shows, records, or sends (0026/FR-012), and no call credential or hook secret goes into a briefing (0068/FR-001).

## User experience

- **Flow:** Settings gets a "System prompts" card as the first card of the Agents group. It shows a line "Expert mode: Off" with a switch, then one row for each of CEO, Team lead, and Member with the source ("Default" or "Custom"), the length, a disclosure "Show text" that opens the text read-only (closed when the view opens), and the actions "Edit" and "Restore default". Turning Expert mode on opens a warning dialog (the pattern of 0045) with the risk text and the actions Cancel and "Turn on Expert mode". "Edit" opens a dialog with the text in a multi-line field, a count "n of 4,000", and the actions Save and Cancel. "Restore default" opens a confirmation dialog that names the role and the number of agents of that role, with the actions Cancel and "Restore default". The new agent form and the Settings tab of an agent show a multi-line field "Brief" with a count "n of 2,000" and the hint "The office adds this after its own facts."
- **States:**
  - Expert mode off: the line says "Off", "Edit" is off with the reason "Turn on Expert mode to edit" (FR-005, FR-006; US3 scenario 1).
  - Expert mode on: the line says "On" and "Edit" is on for each role (FR-006; US3 scenario 3).
  - Default text: source "Default", "Restore default" off with the reason "The text is already the default" (FR-005; US4 scenario 3).
  - Custom text: source "Custom", "Restore default" on, and the note "A newer default text exists" when FR-009 says so (FR-009; US4 scenario 4).
  - Refused save: the field keeps the text and names the rule (FR-007; US3 scenario 4).
  - Failed save, restore, or switch: an error text that names the reason; nothing changed.
  - Brief refused: the field keeps the text and names the rule (FR-004; US2 scenario 2).
  - No brief: the field is empty and the briefing has no brief part (FR-004; US2 scenario 1).
- **Accessibility:** every state shows as text (0001/FR-028). The switch, the disclosures, the dialogs, the fields, and their counts work with the keyboard alone. The warning dialog and the restore dialog focus Cancel first. A screen reader reads the source before the text, the state of Expert mode with its switch, and the count of the brief when it passes 1,900 and of a system prompt when it passes 3,800.
- **No design link:** the change adds one card and renames one field of existing views. The plan adds a fixed design if it needs one.

## Key entities

| Entity                  | Represents                                      | Key attributes                                                                                 | Identity and relationships                                                                 |
| ----------------------- | ----------------------------------------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| System prompt           | The role text of one role.                      | role (CEO, team lead, member), source (default or custom), text, length, record of its changes | Three in the office, one per role. Part of the briefing of each agent of the role (0068).  |
| Expert mode             | The setting that lets the person change a text. | on or off                                                                                      | One in the office.                                                                         |
| Brief (the persona)     | The text that the person writes for one agent.  | text, at most 2,000 characters                                                                 | Belongs to one agent and goes with it through a move, an archive, and a restore (0068).    |
| Briefing (extends 0068) | The text that the office builds for one agent.  | adds: the order system prompt, office facts, brief                                             | Built anew for each session start and each briefing update; kept only as a given briefing. |

## Success criteria

- **SC-001:** For 5 agents (a CEO, a team lead, a member, a temp, an agent without a role), with no custom text and a brief on 2 of them, 5 of 5 briefings hold the system prompt of the role, then the office facts, then the brief where there is one, in that order and with no part missing; the 3 default texts differ from each other (3 of 3 pairs).
- **SC-002:** With a custom text saved for each of the 3 roles, the office facts of 3 of 3 briefings equal the office facts of the same agents with the default texts, character for character; and with a custom text that says to ignore the office channel, 1 of 1 briefing still holds the office channel rule, the call helper, and the request names.
- **SC-003:** A brief of 2,000 characters is kept (1 of 1); briefs of 2,001 characters, with a C0 character, with DEL, and with a C1 character are refused with the rule named (4 of 4) and change nothing; 1 of 1 persona stored before this change shows as the brief with the same text.
- **SC-004:** The text of a role becomes editable in 0 cases while Expert mode is off, and in 1 of 1 case after the person confirms the warning; after a cancel, Expert mode is off in 1 of 1 case; after Expert mode is turned off, 3 of 3 custom texts stay in use and read-only.
- **SC-005:** Of 6 refused saves (4,001 characters, a C0 character, DEL, a C1 character, a blank text, and a save while Expert mode is off), 6 of 6 name the rule and keep the earlier text.
- **SC-006:** A save and a restore each add one action record entry with the person as actor and the texts with secret values replaced (2 of 2), and each gives 1 briefing update to each of 3 running agents of the role (3 of 3) and 0 to agents of other roles; a custom text shows its source and length in 1 of 1 states of FR-005, and a newer default text shows the note of FR-009 for a custom text (1 of 1).
- **SC-007:** After a restore and its confirmation, 1 of 1 next briefing of the role holds exactly the default text; after a cancel, 1 of 1 holds the custom text; "Restore default" is on with Expert mode off for a custom text (1 of 1), and the confirmation names the role and the number of agents (1 of 1).
- **SC-008:** A request of an agent to read or to change a system prompt or Expert mode is refused and recorded in 4 of 4 attempts (read and change, for a system prompt and for Expert mode).
- **SC-009:** With the keyboard alone, the person turns on Expert mode, edits the member text, and writes a brief of one agent with 0 pointer actions; the warning dialog and the restore dialog focus Cancel first (2 of 2); a screen reader reads the source before the text in 3 of 3 rows.
- **SC-010:** A read of the team lead text and of the member text finds, for each, the 5 topics of FR-003 (its place in the office, the requests that its role may send with an example each, what it does on its own and what it asks to be decided, how holds, limits, and refusals show, how to ask the person) under its own heading or paragraph (10 of 10); a read of the 3 default texts finds 0 secret values and 0 call credentials. The independent test of US1 is run once with real agents by the person.

## Edge cases

| Case                                                                            | Kind         | Required behavior                                                                                                                                         |
| ------------------------------------------------------------------------------- | ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The office has no CEO, or a role has no agent.                                  | Empty        | The card still shows and edits; the restore confirmation says that no agent of the role runs (FR-005, FR-008).                                            |
| A custom text is blank, or holds only line breaks.                              | Invalid      | Refused, the rule is named, the earlier text stays (FR-007).                                                                                              |
| A custom text tells the agent to ignore the office channel.                     | Invalid      | The briefing is built; the office facts follow the text unchanged, and the office still checks each request (FR-002, PB-3). The warning names this risk.  |
| A custom text or a brief holds a stored secret value.                           | Invalid      | The briefing shows `[secret NAME]`; the stored text is unchanged (FR-001).                                                                                |
| The system prompt, the facts, and the brief together pass 8,192 characters.     | Boundary     | 0068/FR-009 cuts member names, request examples, the end of the brief, then the end of the system prompt, and the note names the cut parts.               |
| A new app version brings a new default text.                                    | Boundary     | A default text is replaced by the newer one; a custom text stays and shows the note (FR-009).                                                             |
| Expert mode is turned off in another window while the edit dialog is open.      | Concurrent   | The save is refused with the reason, and the earlier text stays (FR-006).                                                                                 |
| The person saves a text while the previous save is still being kept.            | Concurrent   | The later save wins and both are recorded (FR-007).                                                                                                       |
| The person closes the warning dialog or the window.                             | Boundary     | Expert mode stays off; the next try shows the warning again (FR-006).                                                                                     |
| The person saves the text that is already in use.                               | Boundary     | The save is kept and recorded; no briefing update is typed when the text equals the given briefing (0068/FR-004).                                         |
| The queue of a running agent holds 20 entries when a text changes.              | Boundary     | The update waits for room under 0012; the Details tab says that the agent gets the new briefing with the next briefing update (0068/FR-004, 0068/FR-005). |
| An agent asks to read or change a system prompt or Expert mode.                 | Unauthorized | Refused and recorded (FR-010).                                                                                                                            |
| The setting or a text cannot be read or kept.                                   | Failure      | The card shows an error that names the reason; the earlier texts stay in use and the briefing is built from them.                                         |
| A restore is confirmed while the person has already restored in another window. | Concurrent   | The default text applies once; both actions are recorded.                                                                                                 |

## Assumptions

- **A1 (mapping):** The persona of 0068 is the brief: one text per agent, the same limit and rules, the same stored text, a new name in the app (FR-004). The custom CEO guide of 0073 is the custom CEO system prompt: one text per role, changed only in Expert mode (FR-007). The default CEO guide of 0073 is the default CEO system prompt (0073/FR-001 as modified). Decided on the owner's behalf; the owner may overturn.
- **A2:** One text serves the whole office for each role. A text per project or per agent is the brief, not a system prompt.
- **A3:** A temp and an agent without a role get the member system prompt; no fourth text is added. The temp's objective follows the briefing (0068/A5).
- **A4:** The office facts always stay, in every mode, and always follow the system prompt (the owner's default of this change). The office checks each request, so a text that contradicts the facts cannot take a right away from the agent (PB-3).
- **A5:** Expert mode is a setting that stays on until the person turns it off, not a state that ends after one edit; turning it off keeps each custom text in use. This follows from the owner's words (turn it on, see a warning, confirm) and is cheaper for the person who edits 3 texts.
- **A6:** "Restore default" needs no Expert mode, because it only goes back to the text that the office ships (FR-008).
- **A7:** The limit of 4,000 characters for a system prompt and of 2,000 for a brief leave room in the 8,192 limit for the office facts of an agent with up to 20 listed members, because FR-009 of 0068 cuts the rest; the plan checks this with the longest default text.
- **A8:** The text of a role is read from the shipped default or from the custom text each time a briefing is built, so a running agent learns of a change with the briefing update (FR-007) and not before.
- **A9 (backup):** The office backup of 0061 does not carry the custom texts or the state of Expert mode, as it does not carry the persona or a given briefing (0068, Deviation 4); a restored office has the default texts and Expert mode off. A later format version of the backup may carry them.
- **A10:** The disclosure "Show text" is closed when the view opens, as the Shortcuts disclosure is (0049/A5), so that three long texts do not fill the card; the text is one press away.
- **A11 (dependency):** 0078 (setup wizard, draft) and 0049 name the CEO guide and the card. The words "CEO guide" in 0078 mean the CEO system prompt, and the card that 0078/FR-007 points to is the System prompts card; 0078 is edited in its own draft. Both 0078 and this change modify 0049/FR-001; the change that ships second restates it on the text of the other and keeps both.

## Out of scope

- A system prompt per project, per team, or per agent, and a library of text versions.
- A second approver, a password, or a time limit for Expert mode.
- Editing or hiding the office facts, in any mode.
- A system prompt for the setup wizard, and a text for a program that is not a known kind (0068/FR-002).
- New requests that an agent may send, and the rules that decide which of them wait for the person (0074); a text only teaches them.
- A brief in templates (0009), in the Organization view, or in the office backup (A9).
- Checking whether a custom text is correct, or contradicts the facts; the warning is the only guard.

## Clarifications

### Session 2026-12-18

- Q: Where do the persona of 0068 and the custom CEO guide of 0073 go? Answer: the persona becomes the brief, and the custom CEO guide becomes the custom CEO system prompt (A1, FR-004, FR-007). Decided on the owner's behalf, owner may overturn.
- Q: Do the office facts stay when the person edits a system prompt in Expert mode? Answer: yes, always, in every mode, and after the system prompt; the order is system prompt, office facts, brief (FR-002). Default set for the owner, owner may overturn.
- Q: Which agents get which role text? Answer: a CEO, a team lead, and a member get their own; a temp and an agent without a role get the member text (FR-001, A3). Decided on the owner's behalf, owner may overturn.
- Q: Does turning Expert mode off remove the custom texts? Answer: no, they stay in use and read-only; the person restores a default with "Restore default" (FR-006, FR-008). Decided on the owner's behalf, owner may overturn.
- Q: What is cut first when the briefing passes 8,192 characters? Answer: as 0073 decided, the brief first and then the end of the system prompt, after the member names and the request examples; the office facts that 0068/FR-009 never cuts stay (0068/FR-009 as modified). Decided on the owner's behalf, owner may overturn.
- Q: Does 0073 stay a change of its own? Answer: yes, with its default CEO text (0073/FR-001) and 0073/SC-002; this change replaces the other entries of 0073 (REMOVED). Folding the two into one change is open to the owner.

## Deviations

None.
