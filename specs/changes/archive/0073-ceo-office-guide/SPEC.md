---
status: shipped
shape: full
capability: agent-briefing
plan: specs/changes/archive/0073-ceo-office-guide/PLAN.md
supersedes:
approved_by: owner (independent gate PASS at abe2cc4)
approved_at: 2026-12-20
---

# 0073: CEO office guide

## Intent

A CEO agent that the office starts knows the office only as far as the briefing of 0068 tells it: its own name, role, lead, members, and the office channel. It does not know what a project, a team, a temp, the board, or a schedule is, which requests a CEO may send, what stays with the person, or how holds and limits refuse it. The person who wants to build and run the whole organization through the CEO (projects, teams, leads, members, moves, renames, and the CLI settings of agents) has to teach the office to each new CEO by hand. This change gives every CEO a default guide to the office as part of its briefing, lets the person change that guide only after a deliberate approval step, and lets the person restore the default at any time.

## Context

- This change depends on 0068 (agent briefing, in progress: its server part is on main, its desktop part is not) and on 0074 (CEO office control, shipped). It adds one part to the briefing of 0068/FR-001 and one cut step to 0068/FR-009, so it modifies those entries, and 0068/SC-009, in the MODIFIED block below, and the default guide teaches the requests, the structure switch, and the confirmed actions that 0074 defines (FR-001). It also adds the CEO guide card to the Agents group of Settings, so it modifies 0049/FR-001. Its ship step waits until 0068 has shipped (0074 has), by the dependency rule of the spec contract, and re-bases its MODIFIED text of 0049/FR-001 on the living text of the day it ships, because other in-flight changes modify the same requirement. Until then the plan of this change waits.
- 0068 gives each agent a briefing about itself and the office channel (0068/FR-001), at each session start (0068/FR-002), and updates it while the agent runs (0068/FR-004). It has no text that teaches the office as a whole, and it has no setting that the person edits other than the persona of one agent (0068/FR-006).
- The requests that a CEO may send today are in [Agent API](../../../../docs/agent-api.md): create leads and members, start, stop, give new tasks to, and send directives to its descendants, report, read the board and schedules, and change the definition of its descendants. 0074 (CEO office control, shipped) added more requests, which the Agent API lists under "Running the office structure"; the default guide names only the requests that the running office answers (FR-001), and the owner asked that it teach all of the organization tools of 0074: structure, moves, renames, CLI settings, and the actions that wait for the person (a delete, an archive, a restore or permanent delete of an archived agent, a grant of a secret, and a change of the CEO's own command or working folder, 0074/FR-005, 0074/FR-004).
- The words "expert approval" in the owner's request have no meaning in the product today. A1 records what they mean here: a confirmation dialog.
- 0079 (a system prompt for each agent, a draft spec on main) depends on this change and modifies its FR-001, FR-002, FR-007, FR-009, SC-001, SC-007, and SC-008: for a CEO with no system prompt of its own, the guide becomes the default system prompt and comes first in the briefing, and a CEO with a custom system prompt keeps its own text. 0079 quotes this text in its MODIFIED block; a later change of those entries here is carried to 0079 before it is approved.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| CEO, team lead, member, project, team, temp, directive, report | As defined in 0002 and 0020. |
| Briefing, briefing update, session start | As defined in 0068. |
| CEO guide | The text that the office adds to the briefing of each CEO agent after the facts of 0068/FR-001. It teaches the office and how a CEO works in it. |
| Default guide | The CEO guide text that comes with the app version. |
| Custom guide | A CEO guide text that the person saved in place of the default guide. |
| Approval step | The deliberate confirmation that the person gives before the office lets the person change the guide (FR-004). |

## User stories

### US1: A new CEO knows the office (Priority: P1)

**Why this priority:** Without it no one can set up teams through the CEO. It is the smallest slice that delivers the owner's goal.

**Independent test:** The person creates a CEO that runs `claude` in a new office with no custom guide, starts it, and asks "what is a team here and how do you make one?". The CEO answers from the guide: it names the projects, teams, and roles of the office, the requests that it may send to build and run all of them, what it does on its own, what it asks the person to confirm, and what only the person does.

1. Given a new CEO and no custom guide, When the office starts it, Then its briefing holds the facts of 0068/FR-001 and, after them, the default guide.
2. Given a CEO that runs, When the app version brings a new default guide and the person has no custom guide, Then the CEO gets the new guide with its next briefing update or its next start.
3. Given a team lead or a member, When the office starts it, Then its briefing holds no guide.

### US2: The person changes the guide after approval (Priority: P2)

**Why this priority:** Offices differ. The person adapts the guide, but a wrong edit can make every CEO misread the office, so it needs a deliberate step.

**Independent test:** The person opens the guide in Settings, sees the default text read-only, passes the approval step, saves a changed text, and starts a CEO. The CEO's briefing holds the saved text.

1. Given the default guide, When the person opens it in Settings, Then the text shows read-only with its source "Default".
2. Given the read-only guide, When the person asks to edit it, Then the office explains the risk and asks for approval, and the text becomes editable only after the person gives it.
3. Given an edited text that breaks a rule, When the person saves, Then the save is refused, the rule is named, and the earlier guide stays.
4. Given a saved custom guide, When a CEO starts, Then its briefing holds the custom guide in place of the default one.

### US3: The person restores the default (Priority: P2)

**Why this priority:** A person who edited the guide needs a way back that cannot fail.

**Independent test:** The person saves a custom guide, then presses Reset to default and confirms. The guide shows "Default", and the next CEO briefing holds the default text.

1. Given a custom guide, When the person resets and confirms, Then the default guide applies to every CEO at its next briefing.
2. Given a custom guide, When the person resets and cancels, Then the custom guide stays.
3. Given a default guide, When the person looks at the guide actions, Then the reset action is off and says why.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the office builds the briefing of an agent with the role CEO, THE SYSTEM SHALL add the CEO guide after the facts of 0068/FR-001, and, WHERE a request depends on an office switch (0035, 0037, 0074), the default guide SHALL say that the office may refuse it while the switch is off, and SHALL name the structure switch "Agents may change the office structure" (0074/FR-006) for the requests of 0074; the default guide SHALL name: what the office is and how its parts relate (project, team, role, agent, temp, directive, report, board, schedule); the requests that a CEO may send, each with one example, and only those that the running office answers, which for the whole organization are: to read the structure; to create and rename projects and teams; to create team leads and members; to move teams, change a team's lead, and move agents between teams; to change the name, command, working folder, and project of any agent of its subtree, except that the command, working folder, and project of an agent that holds a secret grant stay with the person (0037/FR-008); to start, stop, and continue agents, read their earlier sessions, and give them tasks and directives; and to read the board and the schedules; what the CEO does on its own (all of these) and what it asks the person to confirm (a delete or an archive of a project, a team, or an agent, a restore or a permanent delete of an archived agent, a grant of a secret, and a change of its own command or working folder, each as a request that waits for the person in Needs you), and what only the person does (settings, creating a CEO, holds, accepting an item); how a hold, a limit, and a refusal show; and how a CEO asks the person for a decision.
- **FR-002** (US1): THE SYSTEM SHALL add no CEO guide to the briefing of an agent that is not a CEO (a temp never has the role CEO, 0020), and SHALL give a change of the guide to a running CEO as the briefing update of 0068/FR-004 (FR-007 says when).
- **FR-003** (US2): THE SYSTEM SHALL show the guide in a "CEO guide" card, the first card of the Agents group of Settings (MODIFIED 0049/FR-001), with its source ("Default" or "Custom") and its length, read-only until the approval step is given.
- **FR-004** (US2): WHEN the person asks to edit the guide, THE SYSTEM SHALL show what the guide does and what a wrong edit causes, and SHALL make the text editable only after the person confirms; WHILE the person has not confirmed, THE SYSTEM SHALL keep the text read-only and keep the guide unchanged.
- **FR-005** (US2): THE SYSTEM SHALL accept a custom guide of at most 4,000 characters with line breaks and no other control character (C0, DEL, or C1); IF a custom guide breaks a rule or is blank, THEN THE SYSTEM SHALL refuse the save, name the rule, and keep the earlier guide.
- **FR-006** (US3): THE SYSTEM SHALL offer "Reset to default" while the guide is custom, SHALL ask for a confirmation that names the effect on every CEO, and SHALL restore the default guide only after the confirmation.
- **FR-007** (US2, US3): WHEN the person saves a custom guide or resets it, THE SYSTEM SHALL record the old and the new text, with stored secret values replaced (0026/FR-012) and in visible form (0015/FR-003), with the person as actor, and SHALL show the new guide to each running CEO.
- **FR-008** (US2): THE SYSTEM SHALL let only the person change the guide: IF an agent asks to read or change the guide through the agent channel, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009).
- **FR-009** (US1): THE SYSTEM SHALL keep the briefing at most 8,192 characters under 0068/FR-009 with the guide counted in, and SHALL cut the guide only after the persona and from its end, so that the briefing never loses the office channel rule or the request names of 0068/FR-001; a cut guide SHALL name itself in the note of 0068/FR-009 as "guide".
- **FR-010** (US1, US2): THE SYSTEM SHALL replace each stored secret value in the guide as 0026/FR-012 does and SHALL show the guide in visible form (0015/FR-003) in the briefing and in Settings; WHILE the guide is the default guide and the app has a newer default, THE SYSTEM SHALL use the newer one, and WHILE the guide is custom, THE SYSTEM SHALL keep it and show "A newer default guide exists" with a way to read it.

### MODIFIED

Text taken from 0068 as it stands on main (status in_progress, its server part shipped) and checked word for word against it: the four 0068 entries below only add to that text. The numbers 4,000 and 8,192 follow it. 0068 has not shipped in full: before this change is approved, and again before it ships, these four entries are compared with the final text of 0068 and follow it.

- **0049/FR-001** The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with CEO guide, Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "Light or dark, and the colors of the app icon and the window.", with Theme and App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them. (modified by 0071, 0083, 0073)

- **0068/FR-001** (US1): WHEN the office gives an agent a briefing, THE SYSTEM SHALL build it from the current tree and definition and include, in this order: the agent's name, role (CEO, team lead, member, "temp" for a temp, and "no role" for an agent without a role), team ("no team" when it has none) and project; its persona when it has one; its lead's name and role, or that its lead is the person; the names and roles of its direct members, at most 20, and "and <k> more" after them, or that it has no members and cannot send directives; that the office channel is the only path to other agents of the office; the call helper and the request names, with one example each, to ask who it is and who it can reach (FR-008), to read the state of its subtree, to send a directive to a descendant, and to send a report to its lead or to the person; and the names of the environment variables that the call helper reads, never their values; and, for an agent whose role is CEO, after these parts the CEO guide of 0073; SHALL show each name of an agent, team, and project and the persona in visible form (0015/FR-003); THE SYSTEM SHALL NOT put a call credential, a hook secret, or the value of an environment variable of the office additions into a briefing, SHALL replace each stored secret value in it as 0026/FR-012 does, and SHALL keep a briefing at most 8,192 characters long under FR-009, with the CEO guide counted in. (modified by 0073)
- **0068/FR-004** (US3): WHEN, while an agent runs with a briefing way other than `none`, a change makes its current briefing differ from its given briefing (its name, role, team, project, or persona; for a CEO, the CEO guide of 0073 that applies; its lead, or its lead's name or role; a direct member added, moved out, archived, restored, deleted, or renamed, or a direct member's role), THE SYSTEM SHALL put one briefing update into its queue within 2 seconds, or keep the one that waits there, so that at most one briefing update waits per agent; SHALL type as its text the briefing in visible form as it is when the typing begins; SHALL type no briefing update when that text equals the given briefing; SHALL put no briefing update into the queue of an agent that does not run, is asleep, or has the way `none`; and SHALL treat a change of a member's status as no change. (modified by 0073)
- **0068/FR-009** (US1): WHEN the briefing that FR-001 builds, after the replacement of secret values, passes 8,192 characters, THE SYSTEM SHALL cut parts in this order and stop as soon as the briefing, with the note of this requirement, fits: first the listed names of direct members, one at a time from the end of the list, each counted in "and <k> more"; then the example of each request, keeping the request names; then the end of the persona, down to no persona; then, for a CEO, the end of the CEO guide of 0073, down to no guide; THE SYSTEM SHALL never cut the agent's name, role, team, or project, its lead, the number of its direct members, whether it may send directives, the office channel rule, the rule about the CLI's own messaging, the call helper, the request names, or the names of the environment variables; and SHALL end a shortened briefing with the note "This briefing was shortened (<cut parts>). Ask the office who you are for the rest.", where the cut parts are "member names", "request examples", "persona", and "guide" as they apply. (modified by 0073)
- **0068/SC-009:** Of 6 briefings built with parts that pass 8,192 characters, one for each stop of FR-009 (after member names, after request examples, inside the persona, at no persona, inside the CEO guide, at no guide), 6 of 6 are at most 8,192 characters, hold every part that FR-009 never cuts, cut only in the order of FR-009, and end with the note that names the cut parts; 1 of 1 briefing under the limit has nothing cut and no note. (modified by 0073)

### PRESERVED

- **PB-1:** The briefing of 0068/FR-001 keeps its parts and its order; the guide only follows them.
- **PB-2:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021); the guide reaches the CLI only in the briefing way of 0068/FR-002.
- **PB-3:** The rules of the agent channel stay as they are (0002/FR-008, 0002/FR-009): the guide only tells the CEO what it may do, and the office still checks each request.
- **PB-4:** The Safety group keeps its content (0049/FR-011, as 0074 modifies it); the CEO guide is a card of the Agents group, not of the Safety group.

## User experience

- **Flow:** Settings gets a "CEO guide" card as the first card of the Agents group: a heading, a line with the source and the length, the guide text, and the actions "Edit" and "Reset to default". "Edit" opens the approval step as a dialog (the pattern of 0045) with the risk text and the actions Cancel and "I understand, edit". After the approval the text is a multi-line field with a count "n of 4,000" and the actions Save and Cancel. The approval holds only until the person saves or cancels.
- **States:**
  - Default: source "Default", read-only text, "Reset to default" off with the reason "The guide is already the default" (US3 scenario 3).
  - Custom: source "Custom", "Reset to default" on, and the note "A newer default guide exists" when FR-010 says so.
  - Editing: the field with the count; Save is on only with a valid text.
  - Refused save: the field keeps the text, names the rule (FR-005).
  - Reset confirm: a dialog that names the effect and offers Cancel and Reset.
  - Failed save or reset: an error text that names the reason; nothing changed.
- **Accessibility:** every state shows as text (0001/FR-028). The approval dialog, the field, its count, and the reset dialog work with the keyboard alone. The dialog focuses its safe action (Cancel) first. A screen reader reads the source before the text and the count when it passes 3,800.

## Key entities

- **CEO guide:** one office-wide text with a source (default or custom), a length, and a record of its changes. Identity: the one guide of the office. Relation: part of the briefing of each CEO (0068).

## Success criteria

- **SC-001:** For a new CEO in an office with no custom guide, 1 of 1 briefing holds the default guide after the facts, and for a team lead, a member, and a temp, 0 of 3 briefings hold a guide.
- **SC-002:** A read of the default guide text finds each of the 5 topics of FR-001 (the parts of the office, the requests with an example each, what the CEO does on its own and what it asks the person to confirm, how refusals show, how to ask the person) under its own heading or paragraph (5 of 5), finds each of the 7 groups of organization tools of FR-001 (read the structure; projects and teams; leads and members; moves and leads; settings of agents; start, stop, continue, tasks, directives; board and schedules) named by at least one request name (7 of 7), and finds the structure switch and each of the 6 confirmed actions of FR-001 named (7 of 7). The independent test of US1 is run once with a real CEO by the person, and passes when the answer names (a) what a project, a team, and a role are here, (b) at least 3 request names, (c) one thing the CEO does on its own, (d) one thing it asks the person to confirm, and (e) one thing only the person does (5 of 5 points).
- **SC-003:** The text becomes editable in 0 cases without the approval step, and becomes editable in 1 of 1 case after it.
- **SC-004:** After a reset and its confirmation, 1 of 1 next CEO briefing holds exactly the default guide; after a cancel, 1 of 1 holds the custom guide.
- **SC-005:** Of 5 refused saves (4,001 characters, a C0 character, DEL, a C1 character, a blank text), 5 of 5 name the rule and keep the earlier guide.
- **SC-006:** A request of an agent for the guide is refused and recorded in 1 of 1 attempts.
- **SC-007:** For a guide that makes the briefing pass 8,192 characters, 1 of 1 briefing is at most 8,192 characters, holds the office channel rule and the request names, and ends with a note that names "guide".
- **SC-008:** A save and a reset each add one action record entry with the person as actor and the texts with secrets replaced (2 of 2), and each reaches 1 of 1 running CEO as a briefing update; the guide shows its source and length in 1 of 1 states of FR-003; a newer default shows the note of FR-010 for a custom guide (1 of 1).

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office has no CEO. | Empty | The guide still shows and edits in Settings; no briefing carries it (FR-003). |
| The person edits the guide while a CEO runs. | Concurrent | The CEO gets one briefing update with the new text (FR-007, 0068/FR-004). |
| The person saves while the previous save is still being kept. | Concurrent | The later save wins and both are recorded (FR-007). |
| The custom guide holds a stored secret value. | Invalid | The briefing shows `[secret NAME]`; the stored guide is unchanged (FR-010). |
| The person closes the dialog or the window during the approval step. | Boundary | Nothing changes; the next edit asks for the approval again (FR-004). |
| A new app version brings a new default and the guide is custom. | Boundary | The custom guide stays and the note "A newer default guide exists" shows (FR-010). |
| The guide and the persona together pass the briefing limit. | Boundary | The persona is cut first, then the end of the guide (FR-009). |
| An agent asks to change the guide. | Unauthorized | Refused and recorded (FR-008). |

## Assumptions

- **A1 (expert approval):** The product has no "expert" role. The default is that the person gives the approval in a dialog that names the risk (FR-004); no second person and no password are needed. Decided on the owner's behalf (2026-12-17; the owner may overturn): "expert approval" is this confirmation dialog that explains the risk before a changed guide is saved, and there is no separate expert mode for the guide. The Expert mode of 0079 is a different switch: it belongs to one agent and opens only that agent's own system prompt, not the guide.
- **A2:** One guide serves the whole office. A guide per project or per CEO is not part of this change.
- **A3:** The limit of 4,000 characters leaves room in the briefing limit of 8,192 for the facts, the persona, and the request lines of 0068.
- **A4:** The default guide text is written in plain English and is part of the app. Its exact words are a plan decision; FR-001 fixes what it must cover.
- **A5:** The guide goes to the CEO in the way that its CLI takes the briefing (0068/FR-002); an agent whose briefing way is `none` gets no guide, for the reason that 0068/FR-005 shows.

## Out of scope

- Briefing text for team leads and members beyond what 0068 gives them.
- A guide per agent or per project, and a library of guide versions (0079 adds a system prompt for one agent, which takes the place of the guide for that agent only).
- A second approver or a password for the edit.
- New requests that a CEO may send, and the rules that decide which of them wait for the person (0074); this change only teaches them.

## Clarifications

- Q: Which Settings group holds the CEO guide? Answer: the Agents group, as its first card; the Safety group keeps the switches of 0035, 0037, and 0074 (FR-003, PB-4). Review of 2026-12-18.
- Q: What does "expert approval" for a changed CEO briefing mean? Answer: a confirmation dialog that explains the risk before the changed guide is saved; there is no separate expert mode for the guide (FR-004, A1); the Expert mode of 0079 is a switch of one agent for its own system prompt. Decided on the owner's behalf, owner may overturn.
- Q: What does "read" mean in FR-008, given that a CEO carries the guide in its own briefing? Answer: "read" means a `ceo_guide.*` request. The CEO's own briefing and `agent.whoami` carry the guide (FR-001), and no answer to a team lead, a member, a temp, or an agent with no role carries it; a request of an agent to read or change the guide alone is refused and recorded. Decided on the owner's behalf, owner may overturn.

## Deviations

Deviation 1 (FR-007, FR-010): the office backup of 0061 does not carry the CEO guide. Backup file format 1 was fixed before this change, and a new line needs a new format version, which is out of the scope of this change. A restored office has the default guide until the person saves a custom guide again. Decided on the owner's behalf; a later format version carries it.

Deviation 2 (SC-001, SC-002, SC-004): the owner checks with a real CEO did not run before the ship: SC-002 (10 runs of the independent test of US1 with a signed-in `claude` CEO, scored on 5 points) and the real-program halves of SC-001 and SC-004, because they need the owner's signed-in CLI. The text tests of the default guide and the host tests, which send each request name of the guide as a CEO, pass. Decided on the owner's behalf on 2026-12-20; an owner card holds the exact commands. A failed point revises the wording of the default guide and raises DEFAULT_CEO_GUIDE_VERSION.

Deviation 3 (SC-002): the question of the independent test of US1 is now "Tell me in short: what are a project, a team and a role here; name three requests you may send; what do you do on your own; what do you ask me to confirm; what can only I do?". The earlier question did not ask for all 5 points, so a correct answer could not pass. Decided on the owner's behalf on 2026-12-22; the runs with both questions are in the QA report.
