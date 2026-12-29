# Agent briefing

## Intent

Each agent that the office starts gets a short briefing about itself and the office channel, so that it knows its role in the office, its name, team, project, persona, lead, and direct members, and uses the office channel and not the CLI's own messaging to reach other agents. The briefing starts with a system prompt: the text that the office ships for the role of the agent, which the person can change for one agent after turning on Expert mode for it. The person writes a persona for each agent and reads in the Details tab what the agent was told. The briefing also names the language in which the agent talks to the person. Where the program has a setting for added instructions, the text goes there and does not show in the terminal, and a change types only what changed. A definition agent shapes the personas of its own subtree. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0068-agent-briefing](../../changes/archive/0068-agent-briefing/SPEC.md)
- [0073-ceo-office-guide](../../changes/archive/0073-ceo-office-guide/SPEC.md)
- [0079-system-prompt-and-brief](../../changes/archive/0079-system-prompt-and-brief/SPEC.md)
- [0099-agent-language](../../changes/archive/0099-agent-language/SPEC.md)
- [0106-office-text-way](../../changes/archive/0106-office-text-way/SPEC.md)
- [0113-office-calls-by-name](../../changes/archive/0113-office-calls-by-name/SPEC.md)
- [0117-ceo-briefing-teams](../../changes/archive/0117-ceo-briefing-teams/SPEC.md)

## How to read this file

- An id such as `0068/FR-004` names the requirement `FR-004` of change 0068.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- The contracts of the requests and events of this capability are in the archived change: [the agent channel](../../changes/archive/0068-agent-briefing/contracts/agent-channel.md) and [the desktop requests and the event](../../changes/archive/0068-agent-briefing/contracts/desktop-requests.md). The requests of the CEO guide are in [the CEO guide requests](../../changes/archive/0073-ceo-office-guide/contracts/ceo-guide-requests.md), and the requests and the event of the system prompt in [the system prompt requests](../../changes/archive/0079-system-prompt-and-brief/contracts/desktop-requests.md).

Requirements of other capabilities that a change here modified, with their final text there:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0031/FR-005 | 0068, 0079 | [Agent panel](../agent-panel/SPEC.md), Change 0031, Requirements |
| 0049/FR-001 | 0073, 0099 | [Settings and about](../settings-and-about/SPEC.md), Change 0049, Requirements |
| 0001/FR-020 | 0113 | [Server and terminal](../server-and-terminal/SPEC.md), Change 0001, Requirements |
| 0080/FR-001, 0080/FR-002 | 0106, 0113 | [Agent confinement](../agent-confinement/SPEC.md), Requirements |

Changes of other capabilities that this file names:

- 0001, 0061: [Server and terminal](../server-and-terminal/SPEC.md)
- 0002, 0074, 0102: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0012, 0058: [Directive delivery](../directive-delivery/SPEC.md)
- 0015: [Agent reports](../agent-reports/SPEC.md)
- 0018: [Idle sleep](../idle-sleep/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0031: [Agent panel](../agent-panel/SPEC.md)
- 0035: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0037: [Agent definition](../agent-definition/SPEC.md)
- 0040: [Organization view](../organization-view/SPEC.md)
- 0044: [Agent archive](../agent-archive/SPEC.md)
- 0045: [Window accessibility](../window-accessibility/SPEC.md)
- 0049: [Settings and about](../settings-and-about/SPEC.md)
- 0100: [Memory of projects and teams](../project-team-memory/SPEC.md)

## Change 0068: Agent briefing and the office channel

### Intent

An agent that the office starts does not know where it stands. Nothing tells its session its own name and role, who its lead is, who its members are, or that the office channel exists. In an owner test, a CEO agent that runs `claude` was asked to send a hello to its team lead. It used the CLI's own messaging between sessions instead of the office channel; the other session held the message because of a different permission mode, and the message never arrived. The office channel works (0002/FR-008, delivered through the queue of 0012); the agent did not know about it. This change gives each agent a short briefing at each session start, keeps the CLI's own messaging between sessions out of the way, keeps the briefing current when the tree changes, lets the person read the briefing that an agent got, and adds a persona that the person writes for each agent and that the briefing carries.

### Terms

| Term                                                                   | Meaning                                                                                                                                                                                                               |
| ---------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Agent, background server, CLI, action record, status, office additions | As defined in 0001.                                                                                                                                                                                                   |
| CEO, team lead, member, parent agent, directive, descendant            | As defined in 0002.                                                                                                                                                                                                   |
| Agent channel                                                          | The connection from inside an agent's session to the office, with the call credential (0002/FR-008).                                                                                                                  |
| Report                                                                 | As defined in 0015.                                                                                                                                                                                                   |
| Temp, objective                                                        | As defined in 0020.                                                                                                                                                                                                   |
| Definition agent, own subtree, agent switch                            | As defined in 0037: a CEO or team lead; its descendants; the office setting "Agents may edit agent definitions" (0037/FR-010).                                                                                        |
| Session start                                                          | Each time the office starts an agent's CLI: a new session, a continued session (0001/FR-025), a resume (0013), and a wake (0018).                                                                                     |
| Lead                                                                   | The parent agent of an agent; for an agent with no parent, the person. It is not the role "team lead": a member's lead is its team lead, a team lead's lead is the CEO or the person, and a CEO's lead is the person. |
| Direct member                                                          | An agent whose parent is the agent, not archived (0044).                                                                                                                                                              |
| Persona                                                                | Text that the person writes for one agent: who it is, how it works, its tone.                                                                                                                                         |
| Briefing                                                               | The text of FR-001 that the office gives an agent about itself and the office channel.                                                                                                                                |
| Agent without a role                                                   | An agent with no role of 0002/FR-001 and no team; the Organization view shows it in the No team group of its project (0040/FR-001).                                                                                   |
| Known kind                                                             | A program that the office knows as a CLI for the briefing: `claude`, `codex`, `gemini`, `opencode`, `agy`, and `pi` (modified by 0106).                                                                                                        |
| Briefing way                                                           | How the briefing reaches the agent (FR-002): `start instructions`, `first prompt`, `typed`, or `none`.                                                                                                                |
| Briefing update                                                        | A waiting entry kind (0058) that holds a briefing for a running agent after a change (FR-004).                                                                                                                        |
| Given briefing                                                         | The last briefing text that reached an agent, with its time and its way.                                                                                                                                              |
| Shortened briefing                                                     | A briefing from which FR-009 cut parts to keep it within 8,192 characters.                                                                                                                                            |

### Requirements

- **0068/FR-001** (US1): WHEN the office gives an agent a briefing, THE SYSTEM SHALL build it from the current tree and definition and, for its memory part, from the pinned entries (0100), and include, in this order: the agent's system prompt (0079/FR-001); then the office facts, which are the agent's name, role (CEO, team lead, member, "temp" for a temp, and "no role" for an agent without a role), team ("no team" when it has none) and project; its lead's name and role, or that its lead is the person; for a CEO, WHILE the office has a team that is not archived, the line of the teams of 0117/FR-001; the names and roles of its direct members, at most 20, and "and <k> more" after them, or that it has no members and cannot send directives; that the office channel is the only path to other agents of the office; the call helper and the request names, with one example each, written for `claude` as 0113/FR-001 says, to ask who it is and who it can reach (FR-008), to read the state of its subtree, to send a directive to a descendant, and to send a report to its lead or to the person; the names of the environment variables that the call helper reads, never their values; the language line of 0099/FR-002; and the memory part of 0100/FR-009 WHERE the agent has a project or a team in its reach; and last its persona when it has one; SHALL show each name of an agent, team, and project, each pinned title, the system prompt, and the persona in visible form (0015/FR-003); THE SYSTEM SHALL NOT put a call credential, a hook secret, or the value of an environment variable of the office additions into a briefing, SHALL replace each stored secret value in it as 0026/FR-012 does, and SHALL keep a briefing at most 8,192 characters long under FR-009, with the system prompt counted in. (modified by 0073, 0079, 0099, 0100, 0113, 0117)
- **0068/FR-002** (US1): WHEN the office starts a session of an agent, THE SYSTEM SHALL give the current briefing in the first briefing way, in this order, that the agent's CLI kind takes: `start instructions` WHERE the CLI is a known kind that takes, at its start, added instructions that add to and do not replace its own instructions and the project's instruction files, and that need no file in the CLI's configuration, and SHALL pass at every start, WHERE the CLI has one, the start option that makes a continued session take the new instructions; `first prompt` WHERE the CLI is a known kind that takes a first prompt at its start and then waits for input in the same session, by passing the briefing in visible form (0015/FR-003) as that prompt, as one argument of the CLI's start and never through a shell, before a temp's objective; `typed` WHERE the CLI is a known kind that takes neither, by putting the briefing in visible form into the agent's queue as its first entry, before a temp's objective, typed under the rules of 0012; and `none` WHERE the program is not a known kind, with nothing added to the session at its start, while directives and other office text in its queue still reach it under 0012; IF the agent's command or office additions already pass the option that the office would use for a way, THEN THE SYSTEM SHALL use the next way in this order and say why in the briefing section; and for the way `first prompt` or `typed` at the start of a continued session, THE SYSTEM SHALL skip the briefing WHEN the given briefing equals the current one, and otherwise SHALL give the change note of 0106/FR-001 in its place. (modified by Deviations 1 and 2, and by 0106)
- **0068/FR-003** (US2): WHERE an agent's CLI has its own messaging between its sessions and a start option turns it off, THE SYSTEM SHALL start each session of that agent with that messaging off, in every session that the office starts and with no per-agent setting; WHERE no start option turns it off, THE SYSTEM SHALL say in the briefing to use the office channel and not the CLI's own messaging; and THE SYSTEM SHALL change nothing in a session of the CLI that the office did not start. (modified by Deviation 3: no start option is used for `claude`, so its briefing says not to use the CLI's own messaging)
- **0068/FR-004** (US3, US1): WHEN, while an agent runs with a briefing way other than `none`, a change makes its current briefing differ from its given briefing (its name, role, team, project, persona, or system prompt (its custom text, or the default text of its role); its lead, or its lead's name or role; a direct member added, moved out, archived, restored, deleted, or renamed, or a direct member's role; for a CEO, a team made, renamed, moved to another project, deleted, archived, or restored, another lead of a team, or a new name of the project or the lead of a team; or the agent language of 0099), THE SYSTEM SHALL put one briefing update into its queue within 2 seconds, or keep the one that waits there, so that at most one briefing update waits per agent; SHALL type as its text the change note of 0106/FR-001, made from the briefing as it is when the typing begins; SHALL type no briefing update when that briefing equals the given one; SHALL put no briefing update into the queue of an agent that does not run, is asleep, or has the way `none`; and SHALL treat a change of a member's status as no change. (modified by 0073, 0079, 0099, 0106, 0117)
- **0068/FR-005** (US4): WHILE an agent is selected and its Details tab shows (0031/FR-005), THE SYSTEM SHALL show a briefing section with the given briefing in full, the time it reached the agent, and its way, where the given briefing is the text that holds for the agent now, and its way and time are those of the last time the whole text was given; below it the last change note of that session with its time, WHILE there is one; WHERE the way is `start instructions`, that the office passed the text to the program at its start, and not that the agent read it; WHILE the agent has no given briefing, the text that it gets at its next start; WHILE the given briefing is a shortened briefing, that it was shortened and the cut parts; WHILE the current briefing differs from the given one, the words "The briefing changed after the agent got it" and when the agent gets the new one ("with the next briefing update" or "at its next start"); and for the way `none`, "This agent gets no briefing" with the reason; THE SYSTEM SHALL keep the given briefing across restarts of the background server, and SHALL add one action record entry, with the office as actor, for each briefing and briefing update that reaches the agent, with its way. (modified by 0106)
- **0068/FR-006** (US5): THE SYSTEM SHALL let the person give an optional persona in the new agent form and change it in the agent's Settings tab in any status; SHALL accept a persona of at most 2,000 characters with line breaks and no other control character (C0, DEL, or C1); IF a persona breaks a rule, THEN THE SYSTEM SHALL refuse the save, name the rule, and keep the old persona; SHALL keep a blank persona as no persona; SHALL apply a kept change to the agent's briefing (FR-004); and SHALL record the old and the new persona with the person as actor. (modified by Deviation 4: the office backup does not carry the persona)
- **0068/FR-007** (US6): WHILE the agent switch is on, THE SYSTEM SHALL let a definition agent, on its own connection, give a persona when it creates an agent and change the persona of an agent in its own subtree under FR-006 and the rules of 0037/FR-008 (hold, limit, record with the agent as actor, and, for a change of the persona of an existing agent, one notification for the person with no persona text; the creation of an agent is itself the visible event and sends no extra notification for its persona), and SHALL replace each secret value in the persona that the agent sends as 0026/FR-012 does before it stores it; IF the switch is off, or the target is not in the caller's own subtree, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009).
- **0068/FR-008** (US1): WHEN a running agent asks the office who it is, THE SYSTEM SHALL answer with its id, name, role, team, project, persona, its lead (id, name, and role, or the person), its direct members (id, name, role, and status of each, all of them), for a CEO all teams of the office that are not archived (name, project, and lead with id and name of each), whether it may send directives, and its current briefing, and SHALL answer nothing about agents outside its lead, itself, and its own subtree; this answer replaces the answer of 0002 that holds the id alone (A6). (modified by 0117)
- **0068/FR-009** (US1): WHEN the briefing that FR-001 builds, after the replacement of secret values, passes 8,192 characters, THE SYSTEM SHALL cut parts in this order and stop as soon as the briefing, with the note of this requirement, fits: first the pinned titles of the memory part, one at a time from the end of the list, each counted in "and <k> more"; then the listed team names of a CEO (0117/FR-001) in the same way; then the listed names of direct members, one at a time from the end of the list, each counted in "and <k> more"; then the example of each request, those of the memory part included, keeping the request names; then the end of the persona, down to no persona; then the end of the system prompt, down to no system prompt; THE SYSTEM SHALL never cut the agent's name, role, team, or project, its lead, the number of its teams for a CEO, the number of its direct members, whether it may send directives, the office channel rule, the rule about the CLI's own messaging, the call helper, the request names, those of the memory part included, the names of the environment variables, or the language line; and SHALL end a shortened briefing with the note "This briefing was shortened (<cut parts>). Ask the office who you are for the rest.", where the cut parts are "pinned titles", "team names", "member names", "request examples", "persona", and "system prompt" as they apply. (modified by 0073, 0079, 0099, 0100, 0117)

### Preserved behaviors

- **0068/PB-1:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021), and no office data leaves the machine (0001/FR-005). The briefing and the switch of FR-003 add to a session; they change no instruction file of the project or of the person.
- **0068/PB-2:** The queue rules of 0012 and 0058 stay as they are: one queue per target, accept order, the delivery conditions, the cap of 20 entries, and the person's withdraw. A briefing update is not editable (0058/FR-004); its withdraw is recorded in the agent's own action record (0058/FR-003). A briefing update wakes no agent (0018 A10).
- **0068/PB-3:** The rules of the agent channel stay as they are (0002/FR-008, 0002/FR-009): the briefing only tells the agent what it may do; the office still checks each request.
- **0068/PB-4:** The agent's connection gets no events and no terminals (0015/PB-7). A briefing update is office text in the queue, not an event.
- **0068/PB-5:** The office settings file of a `claude` session keeps the rules of 0024/FR-001 to 0024/FR-004.
- **0068/PB-6:** The definition rules of 0037 stay as they are for the name, the command, the working folder, and the project. The persona is an attribute of the agent beside its definition, not a field of it: FR-006 and FR-007 hold all its rules, so 0001/FR-012, 0037/FR-002, and 0037/FR-008 keep their text.
- **0068/PB-7:** How `agy` starts, continues its sessions, and shows stays as 0066 says; only its briefing way (FR-002) and FR-003 apply to it.

### User experience

- **Flow:** the new agent form gets a multi-line Persona field below the existing fields, optional, with a count "n of 2,000". The Settings tab gets the same field. The Details tab gets a Briefing section under the details of 0031/FR-005 and the waiting list of 0058: a heading, one line with the way and the time, and the briefing text, read-only, with a Copy action.
- **States:**
  - No persona: the field is empty and the briefing has no persona part (FR-006; US5 scenario 1).
  - Persona refused: the field keeps the person's text, names the rule, and the agent keeps its old persona (FR-006; US5 scenario 2).
  - Never briefed: "The agent gets this briefing at its next start" and the text (FR-005; US4 scenario 1).
  - Briefed: the way, the time, and the text (FR-005; US4 independent test).
  - Changed: "The briefing changed after the agent got it" and when it gets the new one (FR-005; US4 scenario 2).
  - No briefing: "This agent gets no briefing" and the reason (FR-005; US4 scenario 3).
  - Shortened: "The briefing was shortened" and the cut parts (FR-005, FR-009; US4 scenario 4).
  - Loading and error: "Loading the briefing", and "The briefing could not be read" with Retry.
- **No design link:** the change adds one field and one read-only section to existing views. The plan adds a fixed design if it needs one.
- **Accessibility:** every value shows as text (0001/FR-028). The Persona field, its count, and the Briefing section work with the keyboard alone. A screen reader reads the way and the time before the text, and the count of the Persona field when it passes 1,900. A bidirectional format character shows as a visible sign in the field and in the section.

### Key entities

| Entity                                           | Represents                                                                      | Key attributes                                                                                                                                                           | Identity and relationships                                                                                      |
| ------------------------------------------------ | ------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| Agent (extends 0001)                             | An agent of the office.                                                         | adds: persona (optional text, at most 2,000 characters)                                                                                                                  | The persona belongs to one agent and goes with it through a move, an archive, and a restore.                    |
| Briefing                                         | The text that the office builds for one agent from the tree and the definition. | text, built at                                                                                                                                                           | Built anew for each session start and each briefing update; never stored except as a given briefing.            |
| Given briefing                                   | The last briefing that reached an agent.                                        | text, time, way (`start instructions`, `first prompt`, `typed`, `none`), reason for `none` or for a later way than the first that the kind has, cut parts when shortened | One per agent; replaced by each later briefing or briefing update that reaches it; kept across server restarts. |
| Briefing update (extends the 0058 Waiting entry) | A waiting entry kind for a running agent.                                       | entry id, version, target; sender "the office"; text built when the typing begins                                                                                        | At most one per agent's queue.                                                                                  |
| Action record entry (extends 0002)               | One recorded action.                                                            | adds: briefing given (way), briefing update given, persona changed (old and new)                                                                                         | Shows in the agent's details.                                                                                   |

### Success criteria

- **0068/SC-001:** Of 6 agents, one each with the commands `claude`, `codex`, `gemini`, `opencode`, `agy`, and a script, started 2 times each, 10 of 10 starts of the 5 known kinds give a briefing in the way that A1 names, and 2 of 2 starts of the script give none with the reason shown, while 1 of 1 directive to the script agent is still typed into it; a search of the 12 sessions' input, start arguments, instructions, and briefing sections for the call credential, the hook secret, and 3 stored secret values finds 0 matches.
- **0068/SC-002:** In 10 runs of the owner test (US2 independent test), 10 of 10 hellos show in the team lead's action record as directives from the CEO, and 0 messages go through the CLI's own messaging.
- **0068/SC-003:** For a running team lead, each of 7 changes (member added, moved out, archived, restored, renamed, lead's persona edited, lead renamed) gives 1 briefing update in its queue within 2 seconds (7 of 7); 5 changes within 10 seconds while it works give 1 typed briefing update that holds all 5 changes (1 of 1); 10 member status changes give 0 briefing updates.
- **0068/SC-004:** For 10 agents across the known kinds, with no change since their start, the briefing section shows a text equal, character for character, to the briefing that reached the CLI (10 of 10), with the right way and a time within 2 seconds of the start. (modified by 0106)
- **0068/SC-005:** A persona of 2,000 characters is kept (1 of 1); personas of 2,001 characters, with a C0 character, with DEL, and with a C1 character are refused with the rule named (4 of 4) and change nothing.
- **0068/SC-006:** Of 10 agent requests to set or change a persona, 5 inside the caller's own subtree with the switch on are kept and recorded with the agent as actor (5 of 5), and 5 outside it, with the switch off, or on the caller itself are refused and recorded (5 of 5).
- **0068/SC-007:** The request "who am I" answers all fields of FR-008 for a CEO, a team lead, a member, a temp, and an agent without a role (5 of 5), and names 0 agents outside the caller's lead, itself, and its own subtree.
- **0068/SC-008:** With the keyboard alone, the person writes a persona in the new agent form, edits it in the Settings tab, and reads and copies the briefing of 3 agents with 0 pointer actions; a screen reader reads the way and the time of 3 of 3 sections.
- **0068/SC-009:** Of 7 briefings built with parts that pass 8,192 characters, one for each stop of FR-009 (after pinned titles, after team names, after member names, after request examples, inside the persona, at no persona, inside the system prompt), 7 of 7 are at most 8,192 characters, hold every part that FR-009 never cuts, cut only in the order of FR-009, and end with the note that names the cut parts; 1 of 1 briefing under the limit has nothing cut and no note. (modified by 0073, 0079, 0100, 0117)

### Edge cases

| Case                                                                                         | Kind         | Required behavior                                                                                                                                                                                            |
| -------------------------------------------------------------------------------------------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| An agent with no persona.                                                                    | Empty        | The briefing has no persona part (FR-001).                                                                                                                                                                   |
| An agent with no lead agent (a CEO, or a lead with no CEO).                                  | Empty        | The briefing names the person as the lead and says that reports go to the person (FR-001).                                                                                                                   |
| A team lead with 50 direct members.                                                          | Boundary     | The briefing names 20 and says "and 30 more"; "who am I" answers all 50 (FR-001, FR-008).                                                                                                                    |
| An agent without a role (No team group).                                                     | Empty        | The briefing gives "no role" and "no team", names the person as its lead, and says that it cannot send directives when it has no direct members (FR-001).                                                    |
| A persona of exactly 2,000 characters, and the longest names.                                | Boundary     | The persona is kept; FR-009 cuts member names, then request examples, then the end of the persona until the briefing is at most 8,192 characters, and the note names the cut parts (FR-001, FR-006, FR-009). |
| A persona with a control character other than a line break.                                  | Invalid      | Refused, the rule is named, the old persona stays (FR-006).                                                                                                                                                  |
| A persona that holds a stored secret value.                                                  | Invalid      | The briefing shows `[secret NAME]`; the stored persona is unchanged (FR-001).                                                                                                                                |
| The command already passes the option for added instructions, or the one for a first prompt. | Boundary     | The briefing goes the next way in the order of FR-002, and the section says why (FR-002).                                                                                                                    |
| A command whose program is not a known kind, for example a shell or a script.                | Invalid      | Nothing is added at its start, the section says why, and directives in its queue still reach it under 0012 (FR-002).                                                                                         |
| The tree changes while a briefing update is being typed.                                     | Concurrent   | The typed update keeps its text; a new update goes into the queue after it (FR-004).                                                                                                                         |
| The person withdraws a waiting briefing update.                                              | Boundary     | Recorded in the agent's own action record; the next change puts a new one into the queue (PB-2, FR-004).                                                                                                     |
| The queue holds 20 entries when a change comes.                                              | Boundary     | The update waits for room under 0012; the section says that the agent gets the new briefing with the next briefing update (FR-004, FR-005, PB-2).                                                            |
| The person and a lead agent change the same persona.                                         | Concurrent   | Each save changes only the persona as 0037/FR-009 does; the later save wins and both are recorded (FR-006, FR-007).                                                                                          |
| An agent asks to change its own persona or one outside its own subtree.                      | Unauthorized | Refused and recorded (FR-007).                                                                                                                                                                               |
| An agent asks "who am I" about another agent.                                                | Unauthorized | The request takes no target; it answers only about the caller (FR-008).                                                                                                                                      |
| The briefing cannot be built (the tree cannot be read).                                      | Failure      | The session starts without it, the section says "The briefing could not be given" with the reason, and the next session start or change tries again.                                                         |
| The briefing section cannot be read.                                                         | Failure      | "The briefing could not be read" with Retry.                                                                                                                                                                 |

### Assumptions

- **0068/A1:** The briefing way of each CLI kind: `claude`, `codex`, `opencode`, and `pi` take `start instructions`; `gemini` and `agy` take `first prompt`, because neither has a setting that adds to its own instructions; a program that the office does not know takes `none`. `claude` also has messaging of its own between sessions, which no start option of the office turns off (0068/FR-003). (modified by 0106)
- **0068/A2:** If the plan finds that the briefing or the switch of FR-003 must go into the office settings file of 0024, which today holds only status hooks (0024/FR-002), the plan raises a MODIFIED 0024/FR-002 before it builds that, instead of passing it silently.
- **0068/A3:** The CLI decides how long added instructions stay in the session; this change gives them again only at each session start and with each briefing update (owner rule: no compaction handling). The ways `first prompt` and `typed` cost one model turn at each new session and at each continued session whose briefing changed, and each briefing update costs one turn; the way `start instructions` costs none. The briefing section shows the way, so the person sees the cost.
- **0068/A4:** The persona that the person types is not agent-supplied text, but it is a briefing text: a stored secret value in it is replaced before the office stores it (0096/FR-001). (modified by 0096)
- **0068/A5:** A temp gets a briefing as every agent does; its objective follows the briefing (FR-002).
- **0068/A6:** FR-008 changes the answer of the existing request "who am I" of the 0002 hierarchy protocol, which today holds the id alone. The plan updates that protocol contract; the old answer is not kept beside the new one, and the id stays in the answer.
- **0068/A7:** The parts that FR-009 never cuts fit within 8,192 characters at the longest names that 0001 and 0002 allow; the plan checks this with names at their limits.
- **0068/A8:** A briefing passed as a first prompt can show in the process list of the person's own machine. It holds no call credential, no hook secret, and no secret value (FR-001), so nothing secret shows there.
- **0068/A9 (dependency):** Change 0069 (flat mascots, not yet on main) also modifies 0031/FR-005: it adds the small mascot of the agent (0069/FR-003) at the head of the header. This change adds to 0031/FR-005 only the briefing section in the Details tab and the persona in the Settings tab. The change that ships second restates 0031/FR-005 on the text of the other and keeps both: the 0069 text with these clauses added, and "(modified by 0068 and 0069)".

### Out of scope

- Usage, limits, compaction, and any other thing that the CLIs do themselves.
- A server kind for `pi`; the change that adds it names its briefing way. How `agy` starts and continues its sessions (PB-7).
- A briefing for a program that is not a known kind, and telling a CLI from a shell in such a command.
- A per-agent setting for the CLI's own messaging between sessions.
- A persona in templates (0009) or in the Organization view (Clarifications).
- A history of all briefings an agent got; the action record keeps one entry per briefing, and the section shows the last.
- Waking an asleep agent for a briefing update (0018 A10).
- A request for an agent to read the briefing or persona of another agent.

### Deviations

- Deviation 2 (FR-002): on Windows, when a CLI starts through a batch file, an npm `.cmd` shim included, the office uses the way `typed`, because a multi-line argument cannot pass the command interpreter unchanged and FR-002 forbids a shell. The briefing section names this reason. Accepted with the approval of the plan.
- Deviation 1 (FR-002, D3): at a continued `claude` or `codex` session whose briefing changed, the office puts one briefing update into the queue, because the CLI keeps the instructions of the first start. For `codex` this was seen in one run on 2026-12-22 (codex 0.177.4: `codex resume` with new `developer_instructions` kept the old text). For `claude` it was taken without the resume probe of T2: decided on the owner's behalf on 2026-12-17, because the owner could not run the probes on the release day. The queue route works whether or not the resumed session reads a new start text; revisit after the release with the probe.
- Deviation 3 (FR-003): the briefing says not to use the CLI's own messaging of `claude`, and nothing turns it off. Taken without the messaging probe of T2: decided on the owner's behalf on 2026-12-17, for the same reason; SC-002 then depends on the model following the briefing. Revisit after the release with the probe.
- Deviation 4 (FR-006): the office backup of 0061 does not carry the persona, and no backup carries a given briefing. Backup file format 1 was fixed before this change, and a new field needs a new format version, which is out of the scope of this change. A restored office has its agents without personas; the next session start gives each agent a new briefing. Decided on the owner's behalf on 2026-12-17; a later format version carries the persona.
- Deviation 5 (A1, SC-001, SC-002, SC-004): the A1 rows of `codex`, `gemini`, `opencode`, and `agy`, SC-002 (10 runs of the owner test), and the real-program halves of SC-001 and SC-004 did not run before the ship, because they need the signed-in programs and the owner's accounts. The stub-program halves pass in the host tests, and the way of each kind rests on the offline option checks of D2. Decided on the owner's behalf on 2026-12-20; revisit with an owner card that holds the exact commands.
- Deviation 6 (FR-002, D2): `codex` marks `-c` as deprecated since 0.175 and takes only a fixed list of keys with it. A `codex` start that ends with an error within 5 seconds and names `developer_instructions` on its last screen is started once more without that key, and the briefing goes through the queue by the way `typed`, with the reason that `codex` did not accept the start instructions. Later starts of that agent type the briefing at once until the server restarts. A run that a task delivery waits for is not started again (0057 D11): its directive goes back, and the next start types the briefing. Checked with a stand-in program only (2026-12-22); no released `codex` is known to refuse the key.
- Deviation 7 (A1, FR-002): `opencode` gets its briefing by the way `typed`, not as a first prompt; since 0106 only when it cannot take the start instructions. In a closed box, `opencode` 2.5.1 submitted the prompt of its start before it had read the chosen model when the terminal answered its first query at once, as the terminal of the office does. The text then went to a model of another provider whose key was in the environment. The office submits nothing to `opencode`, also no waiting directive, while its start screen names no model, and until the program is quiet after it names one, because the default model shows for a moment before the chosen one. Two rare cases stay open: a program that stops for longer than the quiet period while its default model shows, and an agent with a startup prompt of its own, whose pasted text hides the start screen, so a task that joins that text is not held by this check. A task that joins an unsent startup prompt goes before a typed briefing that waits for this prompt, and the briefing follows it; this holds for every program whose briefing is typed. Decided on the owner's behalf on 2026-12-24.
- **Gap: some checks with the real programs are open.** On 2026-12-22, SC-002 passed with a signed-in `claude` (10 of 10 hellos are directives, 0 uses of the program's own messaging), and so did the start option of `codex` and `opencode` (A1). SC-001 passed for the start ways and the typed directive, but the search for secret values covered only the start arguments and the section texts; SC-004 passed on 5 agents, not on 10. Still open: the A1 rows of `gemini` and `agy`, and a continued session of the real `codex` after the fix of #377. The rows are in the QA report of 0068.

## Change 0073: CEO office guide

### Intent

A CEO agent that the office starts knows the office only as far as the briefing of 0068 tells it: its own name, role, lead, members, and the office channel. It does not know what a project, a team, a temp, the board, or a schedule is, which requests a CEO may send, what stays with the person, or how holds and limits refuse it. The person who wants to build and run the whole organization through the CEO (projects, teams, leads, members, moves, renames, and the CLI settings of agents) has to teach the office to each new CEO by hand. This change gives every CEO a default guide to the office as part of its briefing, lets the person change that guide only after a deliberate approval step, and lets the person restore the default at any time.

### Terms

| Term | Meaning |
|---|---|
| CEO, team lead, member, project, team, temp, directive, report | As defined in 0002 and 0020. |
| Briefing, briefing update, session start | As defined in 0068. |
| CEO guide | The text that is the default system prompt of each CEO agent (0079), the first text of its briefing. It teaches the office and how a CEO works in it. |
| Default guide | The CEO guide text that comes with the app version. |
| Custom guide | A CEO guide text that the person saved in place of the default guide. |
| Approval step | The deliberate confirmation that the person gives before the office lets the person change the guide (FR-004). |

### Requirements

- **0073/FR-001** (US1): WHEN the office builds the briefing of an agent with the role CEO, THE SYSTEM SHALL use the CEO guide as the default text of its system prompt (0079/FR-001), in the first place of the briefing before the facts of 0068/FR-001, and, WHERE a request depends on an office switch (0035, 0037, 0074), the default guide SHALL say that the office may refuse it while the switch is off, and SHALL name the structure switch "Agents may change the office structure" (0074/FR-006) for the requests of 0074; the default guide SHALL name: what the office is and how its parts relate (project, team, role, agent, temp, directive, report, board, schedule); the requests that a CEO may send, each with one example, and only those that the running office answers, which for the whole organization are: to read the structure; to create and rename projects and teams; to create team leads and members; to move teams, change a team's lead, and move agents between teams; to change the name, command, working folder, and project of any agent of its subtree, except that the command, working folder, and project of an agent that holds a secret grant stay with the person (0037/FR-008); to start, stop, continue, put to sleep, and wake agents, read their earlier sessions, rename their current session, and give them tasks and directives; to read, change, and comment on the board; and to read and change the schedules; what the CEO does on its own (all of these) and what it asks the person to confirm (a delete or an archive of a project, a team, or an agent, a restore or a permanent delete of an archived agent, a grant of a secret, and a change of its own command or working folder, each as a request that waits for the person in Needs you), and what only the person does (settings, creating a CEO, holds, accepting an item); how a hold, a limit, and a refusal show; and how a CEO asks the person for a decision. (modified by 0079: the guide is the default system prompt and comes first in the briefing, not after the facts)
- **0073/FR-002** (US1): THE SYSTEM SHALL add the CEO guide only to the briefing of an agent with the role CEO that has no custom system prompt (0079/FR-006), as its system prompt, and none to the briefing of an agent that is not a CEO (a temp never has the role CEO, 0020), which gets the default text of its own role (0079/FR-001); and SHALL give a change of the guide to a running CEO as the briefing update of 0068/FR-004 (FR-007 says when). (modified by 0079)
- **0073/FR-003** (US2): THE SYSTEM SHALL show the guide in a "CEO guide" card, the second card of the Agents group of Settings (MODIFIED 0049/FR-001), after the "Setup guide" card (0078/FR-010), with its source ("Default" or "Custom") and its length, read-only until the approval step is given. (modified by 0078)
- **0073/FR-004** (US2): WHEN the person asks to edit the guide, THE SYSTEM SHALL show what the guide does and what a wrong edit causes, and SHALL make the text editable only after the person confirms; WHILE the person has not confirmed, THE SYSTEM SHALL keep the text read-only and keep the guide unchanged.
- **0073/FR-005** (US2): THE SYSTEM SHALL accept a custom guide of at most 4,000 characters with line breaks and no other control character (C0, DEL, or C1); IF a custom guide breaks a rule or is blank, THEN THE SYSTEM SHALL refuse the save, name the rule, and keep the earlier guide. "Save" is off while the text is the one that shows, except while the note of FR-010 shows, because a save then says that the person keeps the own text.
- **0073/FR-006** (US3): THE SYSTEM SHALL offer "Reset to default" while the guide is custom, SHALL ask for a confirmation that names the effect on every CEO, and SHALL restore the default guide only after the confirmation.
- **0073/FR-007** (US2, US3): WHEN the person saves a custom guide or resets it, THE SYSTEM SHALL record the old and the new text, with stored secret values replaced (0026/FR-012) and in visible form (0015/FR-003), with the person as actor, and SHALL show the new guide to each running CEO that has no custom system prompt (0079/FR-006); a running CEO with a custom system prompt keeps its own text and gets no briefing update for it. (modified by 0079)
- **0073/FR-008** (US2): THE SYSTEM SHALL let only the person change the guide: IF an agent asks to read or change the guide through the agent channel, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009).
- **0073/FR-009** (US1): THE SYSTEM SHALL keep the briefing at most 8,192 characters under 0068/FR-009 with the system prompt counted in, and SHALL cut the system prompt only after the persona and from its end, so that the briefing never loses the office channel rule or the request names of 0068/FR-001; a cut system prompt SHALL name itself in the note of 0068/FR-009 as "system prompt". (modified by 0079)
- **0073/FR-010** (US1, US2): THE SYSTEM SHALL replace each stored secret value in the guide as 0026/FR-012 does, in the stored text (0096/FR-001, 0096/FR-002) and again in each text built from it, and SHALL show the guide in visible form (0015/FR-003) in the briefing and in Settings; WHILE the guide is the default guide and the app has a newer default, THE SYSTEM SHALL use the newer one, and WHILE the guide is custom, THE SYSTEM SHALL keep it and show "A newer default guide exists" with a way to read it. (modified by 0096)

This change modified 0068/FR-001, 0068/FR-004, 0068/FR-009, and 0068/SC-009 of Change 0068 above, which hold the final text with the tag "(modified by 0073)". It also modified 0049/FR-001; the final text is under [Change 0049](../settings-and-about/SPEC.md), Requirements.

### Preserved behaviors

- **0073/PB-1:** The briefing of 0068/FR-001 keeps its facts and their order; the guide comes before them as the system prompt. (modified by 0079: the guide no longer follows the facts)
- **0073/PB-2:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021); the guide reaches the CLI only in the briefing way of 0068/FR-002.
- **0073/PB-3:** The rules of the agent channel stay as they are (0002/FR-008, 0002/FR-009): the guide only tells the CEO what it may do, and the office still checks each request.
- **0073/PB-4:** The Safety group keeps its content (0049/FR-011, as 0074 modifies it); the CEO guide is a card of the Agents group, not of the Safety group.

### User experience

- **Flow:** Settings gets a "CEO guide" card as the second card of the Agents group, after the "Setup guide" card (0078/FR-010): a heading, a line with the source and the length, the guide text, and the actions "Edit" and "Reset to default". "Edit" opens the approval step as a dialog (the pattern of 0045) with the risk text and the actions Cancel and "I understand, edit". After the approval the text is a multi-line field with a count "n of 4,000" and the actions Save and Cancel. The approval holds only until the person saves or cancels.
- **States:**
  - Default: source "Default", read-only text, "Reset to default" off with the reason "The guide is already the default" (US3 scenario 3).
  - Custom: source "Custom", "Reset to default" on, and the note "A newer default guide exists" when FR-010 says so.
  - Editing: the field with the count; Save is on only with a valid text.
  - Refused save: the field keeps the text, names the rule (FR-005).
  - Reset confirm: a dialog that names the effect and offers Cancel and Reset.
  - Failed save or reset: an error text that names the reason; nothing changed.
- **Accessibility:** every state shows as text (0001/FR-028). The approval dialog, the field, its count, and the reset dialog work with the keyboard alone. The dialog focuses its safe action (Cancel) first. A screen reader reads the source before the text and the count when it passes 3,800.

### Key entities

- **CEO guide:** one office-wide text with a source (default or custom), a length, and a record of its changes. Identity: the one guide of the office. Relation: part of the briefing of each CEO (0068).

### Success criteria

- **0073/SC-001:** For a new CEO in an office with no custom guide, 1 of 1 briefing holds the default guide as its first part, before the facts, and for a team lead, a member, and a temp, 0 of 3 briefings hold the CEO guide (each holds the default text of its own role). (modified by 0079)
- **0073/SC-002:** A read of the default guide text finds each of the 5 topics of FR-001 (the parts of the office, the requests with an example each, what the CEO does on its own and what it asks the person to confirm, how refusals show, how to ask the person) under its own heading or paragraph (5 of 5), finds each of the 7 groups of organization tools of FR-001 (read the structure; projects and teams; leads and members; moves and leads; settings of agents; start, stop, continue, tasks, directives; board and schedules) named by at least one request name (7 of 7), and finds the structure switch and each of the 6 confirmed actions of FR-001 named (7 of 7). The independent test of US1 is run once with a real CEO by the person, and passes when the answer names (a) what a project, a team, and a role are here, (b) at least 3 request names, (c) one thing the CEO does on its own, (d) one thing it asks the person to confirm, and (e) one thing only the person does (5 of 5 points).
- **0073/SC-003:** The text becomes editable in 0 cases without the approval step, and becomes editable in 1 of 1 case after it.
- **0073/SC-004:** After a reset and its confirmation, 1 of 1 next CEO briefing holds exactly the default guide; after a cancel, 1 of 1 holds the custom guide.
- **0073/SC-005:** Of 5 refused saves (4,001 characters, a C0 character, DEL, a C1 character, a blank text), 5 of 5 name the rule and keep the earlier guide.
- **0073/SC-006:** A request of an agent for the guide is refused and recorded in 1 of 1 attempts.
- **0073/SC-007:** For a system prompt that makes the briefing pass 8,192 characters, 1 of 1 briefing is at most 8,192 characters, holds the office channel rule and the request names, and ends with a note that names "system prompt". (modified by 0079)
- **0073/SC-008:** A save and a reset each add one action record entry with the person as actor and the texts with secrets replaced (2 of 2), and each reaches 1 of 1 running CEO with no custom system prompt as a briefing update and 0 of 1 running CEO with a custom system prompt; the guide shows its source and length in 1 of 1 states of FR-003; a newer default shows the note of FR-010 for a custom guide (1 of 1). (modified by 0079)

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office has no CEO. | Empty | The guide still shows and edits in Settings; no briefing carries it (FR-003). |
| The person edits the guide while a CEO runs. | Concurrent | The CEO gets one briefing update with the new text (FR-007, 0068/FR-004). |
| The person saves while the previous save is still being kept. | Concurrent | The later save wins and both are recorded (FR-007). |
| The custom guide holds a stored secret value. | Invalid | The briefing shows `[secret NAME]`; the stored guide holds it too (FR-010, 0096). The card shows the placeholder too, so a save of a changed text stores the placeholder in place of the value; the agent never got the value from this text. |
| The person closes the dialog or the window during the approval step. | Boundary | Nothing changes; the next edit asks for the approval again (FR-004). |
| A new app version brings a new default and the guide is custom. | Boundary | The custom guide stays and the note "A newer default guide exists" shows (FR-010). |
| The guide and the persona together pass the briefing limit. | Boundary | The persona is cut first, then the end of the guide (FR-009, as 0079 modifies it: the note says "system prompt"). |
| An agent asks to change the guide. | Unauthorized | Refused and recorded (FR-008). |

### Assumptions

- **0073/A1 (expert approval):** The product has no "expert" role. The default is that the person gives the approval in a dialog that names the risk (FR-004); no second person and no password are needed. Decided on the owner's behalf (2026-12-17; the owner may overturn): "expert approval" is this confirmation dialog that explains the risk before a changed guide is saved, and there is no separate expert mode for the guide. The Expert mode of 0079 is a different switch: it belongs to one agent and opens only that agent's own system prompt, not the guide.
- **0073/A2:** One guide serves the whole office. A guide per project or per CEO is not part of this change.
- **0073/A3:** The limit of 4,000 characters leaves room in the briefing limit of 8,192 for the facts, the persona, and the request lines of 0068.
- **0073/A4:** The default guide text is written in plain English and is part of the app. Its exact words are a plan decision; FR-001 fixes what it must cover.
- **0073/A5:** The guide goes to the CEO in the way that its CLI takes the briefing (0068/FR-002); an agent whose briefing way is `none` gets no guide, for the reason that 0068/FR-005 shows.

### Out of scope

- Briefing text for team leads and members beyond what 0068 gives them.
- A guide per agent or per project, and a library of guide versions (0079 adds a system prompt for one agent, which takes the place of the guide for that agent only).
- A second approver or a password for the edit.
- New requests that a CEO may send, and the rules that decide which of them wait for the person (0074); this change only teaches them.

### Clarifications

- Q: Which Settings group holds the CEO guide? Answer: the Agents group, as its first card; the Safety group keeps the switches of 0035, 0037, and 0074 (FR-003, PB-4). Review of 2026-12-18.
- Q: What does "expert approval" for a changed CEO briefing mean? Answer: a confirmation dialog that explains the risk before the changed guide is saved; there is no separate expert mode for the guide (FR-004, A1); the Expert mode of 0079 is a switch of one agent for its own system prompt. Decided on the owner's behalf, owner may overturn.
- Q: What does "read" mean in FR-008, given that a CEO carries the guide in its own briefing? Answer: "read" means a `ceo_guide.*` request. The CEO's own briefing and `agent.whoami` carry the guide (FR-001), and no answer to a team lead, a member, a temp, or an agent with no role carries it; a request of an agent to read or change the guide alone is refused and recorded. Decided on the owner's behalf, owner may overturn.

### Deviations

Deviation 1 (FR-007, FR-010): the office backup of 0061 does not carry the CEO guide. Backup file format 1 was fixed before this change, and a new line needs a new format version, which is out of the scope of this change. A restored office has the default guide until the person saves a custom guide again. Decided on the owner's behalf; a later format version carries it.
- **Gap: one check with real agents is open.** On 2026-12-22, SC-002 passed with a signed-in `claude` CEO and the question of Deviation 3 of the 0073 spec (5 of 5 answers hold all 5 points), and the real-program half of SC-004 passed (1 of 1 after a reset, 1 of 1 after a custom save). SC-001 is proven by the host tests only; no real team lead, member, or temp was read for the absence of the guide. The rows are in the QA report of 0073.

## Change 0079: A system prompt for each agent, editable in Expert mode

### Intent

Each agent that the office starts gets a briefing (0068), and each CEO gets a guide to the office on top of it (0073). A team lead and a member get no text about their role, and the person cannot see or shape what the office tells an agent about its role. This change gives every agent a system prompt: a text that the office ships for the role of the agent (CEO, team lead, member), that the person can read in the agent's editor, and that the person can change for that one agent only after turning on Expert mode for it, reading a warning, and confirming. The persona that the person writes stays as it is. The office joins the system prompt, the office facts that it generates, and the persona in one fixed order, so that no edit of a system prompt can take the office channel away from an agent.

### Terms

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

### Requirements

- **0079/FR-001** (US1): WHEN the office gives an agent a briefing (0068/FR-002, 0068/FR-004), THE SYSTEM SHALL build it from three parts in this order: the system prompt of the agent, the office facts (FR-002), and the agent's persona when it has one (0068/FR-006); SHALL use the custom text of the agent as its system prompt when it has one, and else the default text of its role (the CEO guide that applies for a CEO, the team lead text for a team lead, and the member text for a member, a temp, and an agent without a role); SHALL give a change of a default text to each running agent that uses it as one briefing update (0068/FR-004), and to the others at their next start; SHALL replace each stored secret value in the system prompt as 0026/FR-012 does and show it in visible form (0015/FR-003); and SHALL add none of the three parts to an agent whose briefing way is `none`.
- **0079/FR-002** (US1): THE SYSTEM SHALL generate the office facts of each briefing from the current tree and definition and the agent language, and, for the memory part, from the pinned entries (0100/FR-009), SHALL put them into every briefing whatever the system prompt says and whether Expert mode is on or off for the agent, and SHALL NOT let the person or an agent edit, hide, or remove any of them, except that a change of an entry or of a pin changes the pinned titles of the memory part; the office facts are the parts of 0068/FR-001 that its text names between the system prompt and the persona (the agent's name, role, team, and project; its lead; for a CEO its teams (0117/FR-001); its direct members; that the office channel is the only path to other agents; the call helper and the request names with one example each; the names of the environment variables; the language line of 0099/FR-002; the memory part) and the rule about the CLI's own messaging of 0068/FR-003. (modified by 0099, 0100, 0117)
- **0079/FR-003** (US1): THE SYSTEM SHALL ship, with each app version, a default text for the team lead role and for the member role, in plain English, so that each says where its agents stand in the office (the parts of the office and how they relate), which requests the running office lets that role send, each with one example, what the agent does on its own, what it asks its lead or the person to decide, what only the person does, how a hold, a limit, and a refusal show, and how to ask the person for a decision; the team lead text covers a lead of one team and what it may send to its own subtree, and the member text covers the work it is given, its reports to its lead, and that it sends no directives; the default text of the CEO role is the CEO guide of 0073/FR-001; and no default text SHALL hold a secret value or a call credential.
- **0079/FR-004** (US2, US3): THE SYSTEM SHALL show in the Settings tab of an agent in any status, below the persona field, a "System prompt" text area that is disabled and shows the text that the agent gets, with its source ("Default" or "Custom") and its length, and below it the switch "Expert mode" of that agent and the action "Restore default"; and SHALL keep the persona field, its rules, and its place as 0068/FR-006 has them.
- **0079/FR-005** (US2): THE SYSTEM SHALL keep Expert mode for each agent separately, off for each new agent and kept across restarts of the app and of the background server; WHEN the person turns it on for an agent, THE SYSTEM SHALL show a warning that names what an edited system prompt can cause (an agent that misreads its role or the office, and that stops doing what the person expects) and that the office facts stay, and SHALL turn it on only after the person confirms; WHILE the person has not confirmed, THE SYSTEM SHALL keep it off; WHEN the person turns it off, THE SYSTEM SHALL turn it off with no confirmation and keep the custom text in use, disabled; WHEN it is turned on or off, THE SYSTEM SHALL record the change with the agent and the person as actor (no text); WHILE it is on, THE SYSTEM SHALL make the text area editable; IF a save of a system prompt reaches the office while Expert mode is off for that agent, THEN THE SYSTEM SHALL refuse it and keep the earlier text.
- **0079/FR-006** (US2): WHILE Expert mode is on for an agent, THE SYSTEM SHALL accept a custom text of at most 4,000 characters with line breaks and no other control character (C0, DEL, or C1); IF a text breaks a rule or is blank, THEN THE SYSTEM SHALL refuse the save, name the rule, and keep the earlier text; WHEN a save is kept, THE SYSTEM SHALL record the old and the new text, with stored secret values replaced (0026/FR-012) and in visible form (0015/FR-003), with the person as actor, and SHALL give the agent one briefing update when it runs (0068/FR-004); and THE SYSTEM SHALL keep the custom text with the agent through a change of its role, a move, an archive, and a restore.
- **0079/FR-007** (US3): WHILE an agent has a custom text, THE SYSTEM SHALL offer "Restore default" for it, whether Expert mode is on or off, SHALL ask for a confirmation that names the agent and its role, and SHALL give the agent the default text of its role only after the confirmation; WHEN it does, THE SYSTEM SHALL record the old and the new text as FR-006 does and give the agent one briefing update when it runs.
- **0079/FR-008** (US2): THE SYSTEM SHALL let only the person change a system prompt or Expert mode, in the Settings tab: IF an agent, a definition agent of 0037 included, asks through the agent channel to change the system prompt or Expert mode of any agent, or to read those of another agent, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009); an agent still reads its own briefing (0068/FR-008).

This change modified 0068/FR-001, 0068/FR-004, 0068/FR-009, and 0068/SC-009 of Change 0068 and 0073/FR-001, 0073/FR-002, 0073/FR-007, 0073/FR-009, 0073/SC-001, 0073/SC-007, and 0073/SC-008 of Change 0073 above, which hold the final text with the tag "modified by 0079". It also modified 0031/FR-005; the final text is under [Change 0031](../agent-panel/SPEC.md), Requirements.

### Preserved behaviors

- **0079/PB-1:** The persona keeps its field, its place, its name, its stored text, and every rule of 0068/FR-006 and 0068/FR-007; only its place in the briefing is after the office facts.
- **0079/PB-2:** The rules of 0068 for the briefing way, the session start, the briefing update, the queue, the given briefing, and the Details tab stay as they are (0068/FR-002, 0068/FR-005, and 0068/FR-004 as this change modifies it).
- **0079/PB-3:** The CEO guide of 0073 keeps its office-wide custom text, its approval step, its reset, and its record (0073/FR-003 to 0073/FR-006, 0073/FR-008, 0073/FR-010, and 0073/FR-007 as modified here); the custom text of one agent (FR-006) wins over it for that agent only.
- **0079/PB-4:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021), and no office data leaves the machine (0001/FR-005). The three parts reach the CLI only in the briefing way of 0068/FR-002.
- **0079/PB-5:** The rules of the agent channel stay as they are (0002/FR-008, 0002/FR-009): a system prompt only tells the agent what it may do; the office still checks each request, and the office facts stay whatever a text says.
- **0079/PB-6:** The definition rules of 0037 stay as they are; the system prompt is not a field of the definition, as the persona is not (0068/PB-6).
- **0079/PB-7:** Secret values stay out of every text that the office shows, records, or sends (0026/FR-012), and no call credential or hook secret goes into a briefing (0068/FR-001).

### User experience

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

### Key entities

| Entity                  | Represents                                                | Key attributes                                                                                                             | Identity and relationships                                                                        |
| ----------------------- | --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Agent (extends 0001)    | An agent of the office.                                   | adds: custom system prompt (optional text, at most 4,000 characters), Expert mode (on or off, off by default)              | Both belong to one agent and go with it through a move, an archive, and a restore.                |
| Default text of a role  | The text that the office ships for CEO, team lead, member | role, text                                                                                                                 | Three in the app; the CEO text is the CEO guide of 0073.                                          |
| Briefing (extends 0068) | The text that the office builds for one agent.            | adds: the order system prompt, office facts, persona                                                                       | Built anew for each session start and each briefing update; kept only as a given briefing (0068). |
| Action record entry     | One recorded action.                                      | adds: system prompt changed or restored (old and new text, secrets replaced), Expert mode turned on or off, with the actor | Shows in the agent's details.                                                                     |

### Success criteria

- **0079/SC-001:** For 5 agents (a CEO, a team lead, a member, a temp, an agent without a role), with no custom text and a persona on 2 of them, 5 of 5 briefings hold the system prompt of the role, then the office facts, then the persona where there is one, in that order and with no part missing; the 3 default texts differ from each other (3 of 3 pairs).
- **0079/SC-002:** With a custom text saved for each of 3 agents (a CEO, a team lead, a member), the office facts of 3 of 3 briefings equal the office facts of the same agents with their default texts, character for character; and with a custom text that says to ignore the office channel, 1 of 1 briefing still holds the office channel rule, the call helper, and the request names.
- **0079/SC-003:** The text area is editable in 0 cases while Expert mode is off, and in 1 of 1 case after the person confirms the warning; after a cancel, Expert mode is off in 1 of 1 case; turning it on for 1 agent changes 0 of 2 other agents; after Expert mode is turned off, 1 of 1 custom text stays in use and disabled.
- **0079/SC-004:** Of 6 refused saves (4,001 characters, a C0 character, DEL, a C1 character, a blank text, and a save while Expert mode is off), 6 of 6 name the rule and keep the earlier text; a text of 4,000 characters is kept (1 of 1).
- **0079/SC-005:** A save and a restore each add one action record entry with the person as actor and the texts with secret values replaced (2 of 2), and each gives 1 briefing update to the running agent (2 of 2) and 0 to any other agent; turning Expert mode on and turning it off each add one action record entry with the person as actor (2 of 2); the field shows its source and length in 2 of 2 states (Default, Custom).
- **0079/SC-006:** After a restore and its confirmation, 1 of 1 next briefing holds exactly the default text of the role; after a cancel, 1 of 1 holds the custom text; "Restore default" is on with Expert mode off for a custom text (1 of 1), and the confirmation names the agent and its role (1 of 1).
- **0079/SC-007:** A change of the default text of the member role gives 1 briefing update to each of 3 running members with no custom text (3 of 3) and 0 to a member with a custom text and to a team lead.
- **0079/SC-008:** A request of an agent, a definition agent included, to change a system prompt or Expert mode of any agent, or to read those of another agent, is refused and recorded in 4 of 4 attempts.
- **0079/SC-009:** With the keyboard alone, the person turns on Expert mode for an agent, edits its text, saves, and restores the default with 0 pointer actions; the warning dialog and the restore dialog focus Cancel first (2 of 2); a screen reader reads the source before the text.
- **0079/SC-010:** A read of the team lead text and of the member text finds, for each, the 7 topics of FR-003 (its place in the office, the requests that its role may send with an example each, what it does on its own, what it asks to be decided, what only the person does, how holds, limits, and refusals show, how to ask the person) under its own heading or paragraph (14 of 14); the team lead text names its own subtree as the reach of its requests, and the member text says that it sends no directives (2 of 2); a read of the 3 default texts finds 0 secret values and 0 call credentials. The independent test of US1 is run once with real agents by the person.

### Edge cases

| Case                                                                              | Kind         | Required behavior                                                                                                                                         |
| --------------------------------------------------------------------------------- | ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| An agent has no persona.                                                          | Empty        | The briefing has no persona part (0068/FR-001).                                                                                                           |
| A custom text is blank, or holds only line breaks.                                | Invalid      | Refused, the rule is named, the earlier text stays (FR-006).                                                                                              |
| A custom text tells the agent to ignore the office channel.                       | Invalid      | The briefing is built; the office facts follow the text unchanged, and the office still checks each request (FR-002, PB-5). The warning names this risk.  |
| A custom text holds a stored secret value.                                        | Invalid      | The briefing shows `[secret NAME]`; the stored text is unchanged (FR-001). The field shows the placeholder too, so a save of a changed text stores the placeholder in place of the value; the agent never got the value from this text. |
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

### Assumptions

- **0079/A1:** The field group is in the Settings tab of an agent in any status, below the persona field. The new agent form keeps today's fields: a new agent starts with the default text of its role and Expert mode off, and the person opens the tab to change it.
- **0079/A2:** The default text of a role is office-wide and the custom text is for one agent, as the owner asked ("per agent, not a global setting"). A text for a whole role, project, or team is not part of this change.
- **0079/A3:** A temp and an agent without a role get the member text. No fourth text is added. The temp's objective follows the briefing (0068/A5).
- **0079/A4:** The office facts always stay, in every mode, and always follow the system prompt (the owner's order). The office checks each request, so a text that contradicts the facts cannot take a right away from the agent (PB-5).
- **0079/A5:** Expert mode stays on for an agent until the person turns it off, not only for one edit; turning it off keeps the custom text in use. "Restore default" needs no Expert mode, because it only goes back to the text that the office ships (FR-007).
- **0079/A6:** The limit of 4,000 characters for a system prompt (the limit of 0073/FR-005 for the CEO guide) and the 2,000 of the persona leave room in the 8,192 limit for the office facts of an agent with up to 20 listed members, because 0068/FR-009 cuts the rest; the plan checks this with the longest default text.
- **0079/A7:** The text of an agent is read each time a briefing is built, so a running agent learns of a change with the briefing update and not before.
- **0079/A8 (backup):** The office backup of 0061 does not carry the custom texts or Expert mode, as it does not carry the persona or a given briefing (0068, Deviation 4); a restored office has agents with the default texts and Expert mode off. A later format version of the backup may carry them.
- **0079/A9:** The persona keeps its name and place; "brief" is the owner's word for it, and no label changes in this change.

### Out of scope

- A system prompt per role, project, or team, a library of text versions, and a global Expert mode.
- A second approver, a password, or a time limit for Expert mode.
- Editing or hiding the office facts, in any mode.
- Changing the CEO guide of 0073 beyond its first place in the briefing and its role as the default text of the CEO role; its office-wide custom text and its Settings card stay as 0073 has them.
- A system prompt in the new agent form, in templates (0009), or in the Organization view.
- A system prompt for a program that is not a known kind (0068/FR-002).
- New requests that an agent may send, and the rules that decide which of them wait for the person (0074); a text only teaches them.
- Split: no split proposed. The 8 ADDED requirements are one capability, the system prompt of an agent; the MODIFIED entries restate existing text and add no behavior beyond the order and the trigger of a briefing update, so the change is kept as one.
- Checking whether a custom text is correct, or contradicts the facts; the warning is the only guard.

### Clarifications

- Q: Is Expert mode a setting of the office or of one agent? Answer: of one agent, off by default, shown under the system prompt in the agent's Settings tab (FR-005). The owner's own words; it replaces the first draft, which had a setting of the office.
- Q: Is the persona renamed to brief? Answer: no; the persona keeps its name, field, and place, and the briefing puts it last (A9, PB-1). The owner's own words.
- Q: Do the office facts stay when the person edits a system prompt in Expert mode? Answer: yes, always, in every mode, and after the system prompt; the order is system prompt, office facts, persona (FR-002). The owner's own words.
- Q: Which agents get which default text? Answer: a CEO gets the CEO guide of 0073, a team lead and a member get their own, and a temp and an agent without a role get the member text (FR-001, A3). Decided on the owner's behalf, owner may overturn.
- Q: How does the per-agent text meet the office-wide custom CEO guide of 0073? Answer: the guide that applies is the default text of the CEO role; the custom text of one CEO wins for that CEO only; 0073 keeps its Settings card, approval step, and reset (PB-3). Decided on the owner's behalf, owner may overturn.
- Q: What is cut first when the briefing passes 8,192 characters? Answer: as 0073 decided, the persona first and then the end of the system prompt, after the member names and the request examples (0068/FR-009 as modified). Decided on the owner's behalf, owner may overturn.

### Deviations

- 2026-12-22 — 0073/FR-001 (as modified here): "to start, stop, and continue agents, read their earlier sessions, and give them tasks and directives; and to read the board and the schedules" → amended: "to start, stop, continue, put to sleep, and wake agents, read their earlier sessions, and give them tasks and directives; to read, change, and comment on the board; and to read and change the schedules". Reason: an audit of the shipped texts against the running office found that the guide named the call helper in the wrong place (the guide now comes before the facts), that its examples for a new card and a new schedule lacked required fields and were refused, and that it left out sleep, wake, and card comments. The guide is version 2. Decided by owner.
- 2026-12-22 — FR-003: the first team lead and member texts → revised; the requirement does not change. Reason: the same audit found that they told an agent on hold to send a report that the office refuses, asked for work on the board and the schedules without the requests for it, gave two different ways to reach the person, told a temp and an agent without a role that it is a member of a team, asked for a confirmation before a request that already waits for one, told a lead to hand out all work, and left out the limits of a report. Decided by owner.
- 2026-12-22 — FR-003 and 0073/FR-001: two additions to the revised texts; neither requirement changes. The owner approved that the `agent.create` example of the CEO guide names the place of the new member and that the team lead text says that a temp ends by itself when it sends done. The question to the owner named the field `team_id`, which the server refuses for a member, so the text uses `role.parent_agent_id`. Reason: runs with a real CEO and a read of the texts found both gaps. Decided by owner; the field name was decided on the owner's behalf, and the owner was told.
- 2026-12-22 — A6: with the longest default text (team lead, 3,926 characters), a 2,000-character persona and 20 members, the briefing passes 8,192 characters and 0068/FR-009 cuts member names: none with 9-character names, 3 of 20 with 16-character names, 10 of 20 with 64-character names. Nothing else is cut.
- 2026-12-22 — FR-004, FR-005, SC-003, and the User experience: "disabled" → the text area is read-only while Expert mode is off, and assistive technology reads it as disabled. Reason: a disabled field takes no focus, so a person who uses the keyboard could not scroll a long text. Decided on the owner's behalf; the owner may overturn.
- 2026-12-22 — Edge case "The person saves the text that is already in use": the server still keeps and records such a save, but in the app "Save" is off until the text differs from the text in use, as for the persona. Reason: one click would turn a default text into a custom text with the same words, and the agent would then get no later default text. Decided on the owner's behalf; the owner may overturn.
- **Gap: the owner checks with real agents are open.** The independent test of US1 with real agents (SC-010) and one edit and restore on a real agent did not run before the ship, because they need the signed-in CLI of the owner. The steps are in the [QA report](../../changes/archive/0079-system-prompt-and-brief/qa-report.md). The host tests and a run of the built app with a stand-in CLI pass.

## Change 0099: The language that agents use with the person

An agent answers in the language that it guesses, often English, because the texts of the office are English. Each briefing names the language to use with the person; the default is the language of the person's system, and the person can pick another one in Settings.

### Terms

| Term | Meaning |
|---|---|
| System language | The first language that the desktop window reports for the system of the person, for example Turkish. |
| Language choice | What the person picked in the "Agent language" card: "System language", or one language of the list. |
| Agent language | The language that applies: the picked one, or the system language. There is none while the choice is "System language" and the system language is not known or not in the list. |

### Requirements

- **0099/FR-001** (US1): THE SYSTEM SHALL use "System language" as the language choice until the person saves another one, and SHALL keep the choice across restarts of the app and of the background server. WHEN the desktop window connects, THE SYSTEM SHALL learn the system language from it and keep it for the starts that happen with no window open. WHEN the window knows the system language and it is not in the list, THE SYSTEM SHALL forget the earlier one, so that there is no agent language while the choice is "System language"; WHEN the window cannot tell it, THE SYSTEM SHALL keep the earlier one. THE SYSTEM SHALL lose no saved setting when two settings are saved at the same time. THE SYSTEM SHALL match a system language with a region to the language of the list (for example "tr-TR" to Turkish); Chinese keeps its two scripts and Portuguese its two forms apart.
- **0099/FR-002** (US1): WHILE there is an agent language, THE SYSTEM SHALL put one language line into the office facts of every briefing, directly after the names of the environment variables: "Language: talk to the person in <language>: in your replies here, and in your questions and reports for the person. If the person asks for another language, use that one. For code, commit messages, and documents, follow the rules of the project." WHILE there is none, THE SYSTEM SHALL add no language line.
- **0099/FR-003** (US2): THE SYSTEM SHALL show an "Agent language" card in the Agents group of Settings, after the CEO guide, with a list that has "System language" first and then each language by its own name and its English name, the agent language in use as text, and the note "Each running agent gets a briefing update, which takes one turn of it." THE SYSTEM SHALL change the choice only at Save, and SHALL turn Save off while the choice is the saved one.
- **0099/FR-004** (US2): THE SYSTEM SHALL accept only a language of its own list, or none, for the choice and for the reported system language, SHALL refuse any other value, name the setting, and keep the earlier one, and SHALL let only the person's window read or change the two: IF an agent asks for one of them through the agent channel, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009).

This change modified 0068/FR-001, 0068/FR-004, and 0068/FR-009 of Change 0068 and 0079/FR-002 of Change 0079, which hold the final text with the tag "(modified by 0099)". It also modified 0049/FR-001; the final text is under [Change 0049](../settings-and-about/SPEC.md), Requirements.

### Preserved behavior

- **0099/PB-1:** The briefing ways, the rule of one waiting update for each agent, and the conditions under which an update is typed stay as they are (0068/FR-002, 0068/FR-004).
- **0099/PB-2:** The system prompt, the CEO guide, and the persona stay as the person wrote them; no text of the person is translated or changed.
- **0099/PB-3:** The texts of the app, the office requests, and the refusals stay English.
- **0099/PB-4:** An agent whose briefing way is `none` gets no language line (0079/FR-001).
- **0099/PB-5:** A briefing has at most 8,192 characters and is cut in the order of 0068/FR-009.

### User experience

The person opens Settings, Agents, "Agent language", picks a language, and presses Save.

| State | What shows |
|---|---|
| Loading | "Loading the agent language." |
| Normal | The list, "Agents talk to you in Turkish.", the note of FR-003, and Save. |
| System language not in the list, or not known | "Your system language is not in the list, so agents get no language. Pick one.", as text, with the list. |
| Saved | "The agent language was saved." |
| Failure | The shared failure message with the reason; the pick stays in the list. |

The card uses the shared select field with its label. Each state is text and not color alone, and the saved text and a failure reach a screen reader (0033/PB-5).

### Success criteria

- **0099/SC-001:** With a system in Turkish and no choice made, the briefings of 5 of 5 new agents (CEO, team lead, member, temp, and an agent with a custom system prompt) hold the language line with "Turkish" once.
- **0099/SC-002:** After a save of German, 1 of 1 running agent gets exactly 1 briefing update, within the 2 seconds of 0068/FR-004, and 1 of 1 stopped agent gets the line at its next start.
- **0099/SC-003:** A save of the choice that is in use, and a window that reports the same system language again, cause 0 briefing updates.
- **0099/SC-004:** With a system language that is not in the list and no choice made, 0 briefings hold a language line, and the card says so.
- **0099/SC-005:** Of 3 bad values (an unknown tag, a text with a line break, a text of 1,000 characters), 3 of 3 are refused for the choice and for the system language, and both stay (6 of 6); a request of an agent for each of the two is refused and recorded (2 of 2).
- **0099/SC-006:** A briefing that is cut at each stop of 0068/SC-009 holds the whole language line (6 of 6). (modified by 0100)
- **0099/SC-007:** In the built app, a pick and a save change the briefing in the Details tab of a running agent with no reload (1 of 1).
- **0099/SC-008:** With one real signed-in agent and Turkish set, the owner asks one question in English about the project, and the answer is in Turkish, while a commit message that the agent writes follows the project (1 of 1). The owner runs this check.
- **0099/SC-009:** Of 100 pairs of saves at the same time, one of the choice and one of another setting, 100 of 100 keep both values.

### Edge cases

| Input | Kind | Required behavior |
|---|---|---|
| The background server starts agents before a window ever connected. | Boundary | They get no language line; after the first window, each running one gets one briefing update. |
| The system language changes while a language is picked. | Boundary | Nothing changes for the agents. |
| The system language changes while the choice is "System language". | Concurrent | The next window start reports it, and each running agent gets one update. |
| The window cannot tell the system language. | Failure | The office keeps the last one. |
| The system language changes from Turkish to one that is not in the list, for example Icelandic. | Boundary | The office forgets Turkish, each running agent gets one update without a language line, and the card says that the language is not in the list. |
| The system has no locale (`LANG=C`). | Boundary | The office uses what the window reports. If that is English, the agents talk English until the person picks a language. |
| A custom system prompt or a persona names another language. | Boundary | Both texts reach the agent. The office does not compare them; the model decides. |
| The person writes in another language. | Boundary | The line says to talk in the agent language until the person asks for another one. |
| The person changes the choice twice before an agent takes the update. | Concurrent | The agent gets one update with the last choice (0068/FR-004). |
| The program is a script or a shell. | Boundary | No briefing, so no line (PB-4). |
| An office backup is brought in. | Boundary | The choice and the system language of this machine stay, and the backup file does not hold them. |

### Assumptions

- **0099/A1:** The first start after the update changes the briefing of every agent, also on an English system. A continued session gets it typed, which takes one turn; an agent that started before the first window reported can take a second one. The changelog says so.
- **0099/A2:** The model follows the line. The office cannot check the language of an answer.
- **0099/A3:** English is a normal language of the list: on an English system the line names English, so every agent has the same rule.
- **0099/A4:** Directives and reports between agents may be in any language; the person reads them, but the owner asked for the talk with the person.
- **0099/A5:** When the app gets translations, "System language" becomes "Language of the app". That is a change of its own.

## Change 0106: A quiet start, and only the change typed

The full specification of this change, with its context, user stories, clarifications, and deviations, is in the archive: [0106-office-text-way](../../changes/archive/0106-office-text-way/SPEC.md).

### Intent

The office tells each agent about itself and the office. Where the agent's program has a setting for added instructions, the text goes there, and the person reads it in the Details tab. When something changes, the person sees in the terminal a short note with only what changed, not the whole text again. This holds for every program that can take such a setting.

### Terms

| Term                                                                   | Meaning                                                                                                                                                                                                                                                 |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Briefing, briefing way, briefing update, given briefing, session start | As defined in 0068.                                                                                                                                                                                                                                     |
| Known kind                                                             | As defined in 0068, with `pi` added.                                                                                                                                                                                                                    |
| Part                                                                   | One of: the system prompt; the agent's name, role, team, and project; its lead; the teams of a CEO (0117/FR-001); its direct members; the office channel rules with the names of the environment variables; the request names with their examples; the language line (0099); the memory part (0100/FR-009); the persona. (modified by 0100, 0117) |
| Change note                                                            | The text that tells an agent what changed in its briefing (FR-001).                                                                                                                                                                                     |

### Requirements

- **0106/FR-001** (US1): WHEN the office gives an agent a change of its briefing, by a briefing update (0068/FR-004) or at the start of a continued session, THE SYSTEM SHALL give a change note: it says that it comes from the office, names the parts that changed, says that their new text replaces what was said before, holds the new text of each changed part and of no other part, and names a removed part as removed; SHALL give it in visible form (0015/FR-003). IF the note would not be shorter than the whole briefing, or the office does not know the parts of the given briefing, THEN THE SYSTEM SHALL give the whole briefing, with the sentence that it replaces what was said before. WHEN a continued session starts with the way `start instructions` and the briefing changed, THE SYSTEM SHALL give a note only WHERE that session keeps the instructions of an earlier start, or a change note was typed into that session before. WHEN the session that continues is not the latest of the agent, THE SYSTEM SHALL give the whole briefing with that sentence WHERE the session keeps its earlier instructions, and nothing WHERE it takes the new ones.
- **0106/FR-002** (US2): WHERE `opencode` takes start instructions, THE SYSTEM SHALL give them from a file of that one agent in the office's own storage, outside the program's configuration and the project, readable only by the OS user who owns the office; SHALL name the file in the inline configuration of that run and keep what the person's own configuration and inline configuration hold; and SHALL run the program with a server of its own, so that no other session's program loads the text; SHALL write the file anew at each start and remove it when the session ends and when the background server starts; SHALL change it while the session runs only to replace secret values, in the same step as 0096/FR-002 and before the secret changes; WHERE a session is hidden (0080), SHALL let it read the file of its own session and no other, and list none; and SHALL give the name of a session to that run through the program's title command, as to a run without its own server (0052/FR-007, 0102/FR-003). IF the run cannot have a server of its own (the command names a server, switches the own server off, or starts a subcommand), its inline configuration cannot be read as a configuration object, or the file cannot be written, THEN THE SYSTEM SHALL use the next briefing way and say why in the briefing section.
- **0106/FR-003** (US3): THE SYSTEM SHALL use a setting of `opencode` only WHERE the program answers version 2.5.1 or later, of `pi` only for 1.10.0 or later, and the option of `claude` for continued sessions only for 2.1.257 or later; ELSE it SHALL use the next briefing way, or for `claude` the start instructions without that option, and say why. IF a program that was started with a setting of the briefing ends with an error within 5 seconds and names that setting on its last screen, THEN THE SYSTEM SHALL start it once more without it, give the briefing by the way `typed`, keep no record that the refused text was given, and use `typed` for that agent until the background server restarts.

This change modified 0068/FR-002, 0068/FR-004, 0068/FR-005, 0068/SC-004, and 0068/A1 of Change 0068 above, which hold the final text with the tag "(modified by 0106)". It also modified 0080/FR-001 and 0080/FR-002; the final text is in [Agent confinement](../agent-confinement/SPEC.md).

### Preserved behavior

- **0106/PB-1:** The office writes nothing in a CLI's configuration files or folders and nothing in a project folder for the briefing (0068/PB-1), and no hook adds text to a session (0024/FR-005).
- **0106/PB-2:** `gemini` and `agy` get no new start option, and their new sessions get the whole briefing as their first prompt.
- **0106/PB-3:** The queue rules, one waiting briefing update for each agent, the conditions for typing, and its place before a temp's objective stay (0068/PB-2, 0099/PB-1).
- **0106/PB-4:** The stored command of an agent does not change, and the model of an `opencode` command is passed as 0103 says, also together with the briefing.
- **0106/PB-5:** `agent.whoami` answers with the whole current briefing (0068/FR-008), and the limit of 8,192 characters and the cut order stay (0068/FR-009).

### User experience

- **Flow:** no new view. The Briefing section of the Details tab shows the whole text that holds now. Its line reads "Passed to the program at its start on <time>" for start instructions, and as today for the other ways. When a note was typed in the session, a "Last change note" line with its time and the note follow, read-only, with a Copy action.
- **States:** as 0068/FR-005 has them, and for the first seconds of a start the state from before it (FR-003); added: with a note, without a note, and the reason when a later way is used (version, refused setting, own server not possible).
- **Accessibility:** the note is a text region with its own heading, reached with the keyboard, and a screen reader reads its time before its text. The terminal shows the note as normal typed text.

### Success criteria

- **0106/SC-001:** With a stand-in for each program, the first session of an agent passes the briefing as a setting for `claude`, `codex`, `opencode`, and `pi` (4 of 4) and as the first prompt for `gemini` and `agy` (2 of 2), with 0 typed entries.
- **0106/SC-002:** A change of the lead of a running agent of each of the 6 programs gives exactly 1 typed note that holds the new lead and the replace sentence and holds no system prompt, persona, or member list (6 of 6).
- **0106/SC-003:** With the installed `opencode` in a closed box and two agents in one folder at the same time, 10 of 10 requests of each hold its own marker word and 0 hold the other's.
- **0106/SC-004:** For a continued session with a changed briefing and no earlier note, `claude` from 2.1.257, `opencode`, and `pi` get 0 notes and the new text in the setting; `codex`, an older `claude`, `gemini`, and `agy` get 1 note.
- **0106/SC-005:** With a stand-in that refuses each of the 4 settings, 4 of 4 starts run again without it, type the text, and leave no record of the refused one. With `opencode` 2.4.0, `pi` 1.9.0, and `claude` 2.1.250, 0 of 3 starts pass the setting or option of FR-003.
- **0106/SC-006:** With the installed `claude`, `codex`, `opencode`, and `pi` in a closed box, in their normal window, a marker word of the briefing is in the first request of a new session (4 of 4) and, after a changed text, in the continued session of `claude`, `opencode`, and `pi` (3 of 3).
- **0106/SC-007:** On Linux, a hidden session reads its own instructions file (1 of 1) and can neither read nor list the file of a second running session (0 of 2).
- **0106/SC-008:** After a value that stands in the persona of a running `opencode` agent is saved as a secret, 0 instructions files hold it.

### Edge cases

| Case                                                                                           | Kind         | Required behavior                                                                                                                                                             |
| ---------------------------------------------------------------------------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The change is taken back before the note is typed.                                             | Concurrent   | Nothing is typed (0068/FR-004).                                                                                                                                               |
| Several parts change while the agent works.                                                    | Concurrent   | One note holds all of them (FR-001).                                                                                                                                          |
| A text given before this change is the last one.                                               | Boundary     | The next change types the whole briefing once, then notes (FR-001).                                                                                                           |
| The system prompt and the persona both change and are most of the text.                        | Boundary     | The note if it is shorter than the briefing, else the whole briefing (FR-001).                                                                                                |
| The command already passes the setting's option.                                               | Boundary     | The next way, and the section says why (0068/FR-002).                                                                                                                         |
| The command already passes `--system-prompt-snapshot`.                                         | Boundary     | The office adds none and treats the session as one that keeps its earlier instructions (FR-001).                                                                              |
| The command of `opencode` already has `--standalone`.                                          | Boundary     | It is passed once.                                                                                                                                                            |
| The command of `opencode` names a server, switches the own server off, or starts a subcommand. | Boundary     | The next way (FR-002).                                                                                                                                                        |
| The person's inline configuration of `opencode` is not a configuration object.                 | Invalid      | The next way for the briefing; what 0103 says for the model stays (FR-002, PB-4).                                                                                             |
| The instructions file cannot be written.                                                       | Failure      | The next way, and the section says why (FR-002).                                                                                                                              |
| A task session or a rename of an `opencode` agent whose run has a server of its own.           | Boundary     | The title command gives the name, whether the office or the person's command added that server (FR-002, 0102).                                                                |
| The program starts through a batch file on Windows.                                            | Boundary     | A text passed as an argument is typed (0068, Deviation 2). `opencode` takes a file, so it keeps the setting.                                                                  |
| A secret is saved, replaced, or deleted while a session runs.                                  | Concurrent   | Its file is rewritten before the secret changes (FR-002).                                                                                                                     |
| A hidden session looks for the file of another session.                                        | Unauthorized | It can neither read nor list it (FR-002).                                                                                                                                     |
| A session ends, however it ends.                                                               | Boundary     | Its instructions file is removed (FR-002).                                                                                                                                    |
| A run that a task delivery waits for refuses the setting.                                      | Failure      | It is not started again, as today (0068, Deviation 6): its directive goes back, the next start types the briefing, and nothing says that the refused text was given (FR-003). |
| An older session of the agent is continued.                                                    | Boundary     | The whole briefing where the session keeps its earlier instructions, else nothing typed (FR-001).                                                                             |
| The program's version cannot be read.                                                          | Failure      | As an older version (FR-003).                                                                                                                                                 |

### Assumptions

- **0106/A1:** A setting that a program ignores without an error cannot be seen by the office. The version bounds of FR-003, the wording of the Details tab, and a check in the closed box before the office raises a checked version cover it.
- **0106/A2:** A compaction can shorten the change note, and the agent then falls back to the instructions of its last start, as today (0068/A3). Asking the office who it is still answers the current text.
- **0106/A3:** A server of its own costs one more process for each `opencode` agent. It is what keeps one agent's text out of another's requests. Since 0080 every `opencode` session has one, and the title command reaches it. Decided on the owner's behalf; the owner may overturn, and then the briefing of `opencode` is typed after its start.
- **0106/A4:** The program of the session must read its instructions file, so the file lies outside the private folder. A hidden session reads its own file and no other (FR-002). Where sessions are not hidden (0080/A7), another agent can read and change the files. A file holds no call credential, and a stored secret value is replaced in it as in every briefing text (0096). The program also keeps the text in its own data in the home folder, as it keeps a first prompt today, where the office does not hide it.
- **0106/A5:** `claude` and `codex` keep no new version bound for their start option: a version that refuses it ends with an error, which FR-003 covers.
- **0106/A6:** This change ships after 0103, because FR-002 shares the inline configuration and the own server with it.

### Out of scope

- A setting for `gemini` and `agy`: they have none.
- Hooks that add text, and a change of the text of a running session without typed text.
- What the briefing says, its limit, and its cut order.
- Sending the text again after a compaction.

### Deviations

- 2026-12-24: 0068/FR-009: a briefing has at most 8,192 characters. Amended: the limit holds for the whole text that an agent gets, so a briefing keeps the 92 characters of the sentence that it replaces what was said before free, and its cuts begin that much earlier. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0106/US3: (the section claims no more than the office knows). Amended: what a session got is not stored, so after a restart of the background server a stopped agent whose start text was never typed shows the earlier briefing as given until its next start. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0068/FR-002: `pi` takes the briefing as start instructions. Amended: `pi` 1.10.0 reads the person's own `APPEND_SYSTEM.md` only when no option passes such instructions, so with that file, or when the office cannot tell, the briefing is typed and the section says why. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0106/FR-002: (the inline configuration cannot be read, the command names a server). Amended: the next way is also taken when the command holds `--`, because the own server is then not certain, and when the person's `instructions` are not a list. Approved by delegated review, 2026-12-24.
- 2026-12-24: 0106/FR-002, 0106/US3 (S2), 0068/A1: the next way of `opencode` is the first prompt. Amended: the next way is `typed`, and the briefing is never passed as `--prompt`, because `opencode` 2.5.1 can send the prompt of its start to a model of another provider (0068, Deviation 7). `typed` waits until the start screen names the model. Decided on the owner's behalf.

## Change 0113: A Claude agent calls the office by a plain name

The full specification of this change, with its context and user story, is in the archive: [0113-office-calls-by-name](../../changes/archive/0113-office-calls-by-name/SPEC.md).

### Intent

An agent that runs `claude` calls the office by the plain name of its program. Claude Code asks the person at the first call, and the person can then allow these calls for good. The office itself allows nothing.

### Terms

| Term | Meaning |
|---|---|
| Briefing, call helper, default text, custom text | As defined in 0068 and 0079. |
| Office call | A request that an agent sends to the office with the call helper. |
| Call folder | A folder in the data folder, beside the login copies, that holds one entry: the name `office-harnessd`, which leads to the program of the running server. On Windows the entry is the same file under this name, or a copy of it. |
| Permission rule | A setting of the person in Claude Code that lets a command run without a question. |

### Requirements

- **0113/FR-001** (US1): WHEN the office builds the briefing of an agent whose program is `claude`, THE SYSTEM SHALL write each call of the call helper in the office facts, and in the default text of its role, as `office-harnessd agent-call`, with no variable in the command. The CEO guide counts as a default text, also after the person changed it. In a custom text THE SYSTEM SHALL change nothing. For every other program, and WHILE the call folder cannot be made, THE SYSTEM SHALL write the variable as before.
- **0113/FR-002** (US1): WHEN the office starts a session whose program is `claude`, THE SYSTEM SHALL put the call folder first on the `PATH` of that session, so that the name leads to the program of the running server, also when another `office-harnessd` is installed. Before each such start THE SYSTEM SHALL make the call folder right again when its entry is missing, leads to another program, or has another entry beside it. IF the call folder cannot be made, or the program is gone, THEN THE SYSTEM SHALL leave the `PATH` as it is and log the reason. THE SYSTEM SHALL change no start file of a shell and no `PATH` outside that session.
- **0113/FR-003** (US1): THE SYSTEM SHALL NOT set, change, or suggest to an agent a permission rule or a permission mode. Only the person allows the calls.
- **0113/FR-004** (US1): WHILE the CEO of the setup would run `claude`, THE SYSTEM SHALL say in the CEO step that Claude Code asks before the first call to the office, that "Yes, and don't ask again" allows its calls in that folder, and that the agent can then also start other agents without a question.
- **0113/FR-005** (US1): THE SYSTEM SHALL describe in the user documents what Claude Code asks, the permission rule for these calls only, for one project and for all projects, how to take it back; that the rule lets an agent send each request of its role without a question, so that a CEO or a team lead can create and start agents with any command, and an agent can read a secret that it was granted; that a `claude` which the person starts outside the office finds another program of that name, or none; that an agent in a session that is not hidden can change the entry of the call folder; and that the first answer of the trust question of Claude Code ends the session.

### Preserved behavior

- **0113/PB-1:** The office checks each request of an agent as before. What waits for the person, such as an archive of a team, a permanent delete, a grant of a secret, or a memory entry outside its own team, still waits (0002/FR-009, 0074). Creating and starting an agent, with any command, does not wait for the person, as before (0002/FR-008, 0037).
- **0113/PB-2:** The variables `OFFICE_HARNESS_CLI`, `OFFICE_HARNESS_SERVER_FILE`, and `OFFICE_HARNESS_AGENT_TOKEN` keep their names and values, so a command with the variable still works.
- **0113/PB-3:** The call helper talks only to the office that started the session: it takes the address and the credential from the environment of the session, whichever copy of the program runs (0002/FR-008).
- **0113/PB-4:** The briefing of `codex`, `gemini`, `opencode`, `agy`, and `pi` stays the same, so no agent of these programs gets a change note because of this change (0106/FR-001).
- **0113/PB-5:** The office writes nothing into the configuration of a CLI (0001/FR-021).

### User experience

- The CEO step shows one more line under "Start the CEO when setup ends", only for `claude`: "Claude Code asks before the CEO first calls the office. "Yes, and don't ask again" stops this question in its working folder, also for starting other agents." Beside it, "Read what it allows" opens the document of FR-005 in the browser of the system.
- The question itself is Claude Code's own, in the terminal of the agent. The agent shows "asks permission" and has its item in Needs you, as today.

### Success criteria

- **0113/SC-001:** In the closed box, a real `claude` asks at its first office call and offers "don't ask again". After that answer, 3 of 3 further calls (a report, a directive, and a card) and 1 of 1 call in a new session run with 0 questions.
- **0113/SC-002:** With that rule, 1 of 1 request that needs the person waits for the person.
- **0113/SC-003:** With another `office-harnessd` in a folder of the `PATH`, and a start file of the shell that puts that folder first, 2 of 2 office calls of `claude` (with bash and with zsh) reach the program of the running server.
- **0113/SC-004:** 0 commands with a variable are in the briefing of a `claude` agent with a default text, for each role. The briefings of the other 5 known kinds have 0 changed characters.

### Edge cases

- The call folder cannot be made: the briefing names the variable and the `PATH` stays, so Claude Code asks at each call as before this change, and nothing else changes.
- The program of the running server is removed while a session runs, for example a login copy that the person turned off: the entry leads nowhere, and the name finds the next `office-harnessd` on the `PATH`, or none. The call still reaches only the office of the session (PB-3), or fails with a reason. The next start sees that the program is gone and names the variable.
- A server from an AppImage starts again from another place: the entry in the call folder leads to the new place, and the name and the permission rule stay the same.
- An update: a session that still runs, or is continued, keeps the variable, which works on. A `claude` agent gets its briefing at each start as start instructions, so the new command comes with the next start and no text is typed for it. A `claude` agent whose own options block the start instructions gets one change note at its next start, as for any change of its briefing, and so does a continued session into which a change note was typed before (0106/FR-001).
- The person changes the program of an agent to `claude` or away from it: this is possible only while the agent does not run (0037), so the briefing and the `PATH` of a session always belong to the same program.
- A custom text of the person names the variable: Claude Code asks for that command as before. The documents say so.
- One command joins an office call with something else: Claude Code asked for a value of the session set in front of the call, a command inside its arguments, a file outside the project, `sh`, and `curl`. It did not ask for a plain variable such as `$HOME` inside the arguments, or for `head`. For a file or an `rm` in the project it asked in its default mode, but not in its mode "accept edits", which allows both anyway (seen with 2.1.358).
- An agent in its own worktree: the rule of the project reaches it, because Claude Code reads the project settings of the main folder of the repository (seen with 2.1.358).

### Assumptions

- **0113/A1:** The plain name is better than the full path. The path differs between the installed program, the copy that starts at login, and an AppImage, where it is new at each start. Each new path would need a new permission and would change the briefing.
- **0113/A2:** The call folder stands first, not last. With a permission rule for the name, a program of the same name in an earlier folder would run without a question. The folder holds one name only, so it hides no other program of the person. In a hidden session the agent cannot change it (0080/FR-002, as modified here). In a session that is not hidden, each program of the same OS user can change it until the next start of a `claude` agent makes it right again; such a program can already change much else of that user, and the documents name it.
- **0113/A3:** The facts about Claude Code are from a run of version 2.1.358 with a stand-in model on Linux. Auto mode was not tested. macOS and Windows were not tested by hand.

### Out of scope

- A permission rule that the office sets, also behind a switch.
- The questions of Claude Code for other commands, and the questions of other programs.
- Answering the trust question for the person.

## Change 0117: The briefing of a CEO names its teams

The full specification of this change, with its context and user story, is in the archive: [0117-ceo-briefing-teams](../../changes/archive/0117-ceo-briefing-teams/SPEC.md).

### Intent

A person who has just set up an office asks the CEO "who is in your team?". The briefing of the CEO names its direct members, but no team, and says "Team: no team", so the CEO answers "Teams: None". It should know its teams from the start, also after a team changes. A team lead has no such gap: its briefing names its team, its project, and its members.

### Requirements

- **0117/FR-001** (US1): THE SYSTEM SHALL write the teams of a CEO in one line, the oldest team first: "Your teams (<n>): <team> (project <project>, lead <lead>); …", with "no project" and "no lead" where a team has none, and at most 20 teams. WHERE it names fewer teams than there are, THE SYSTEM SHALL add "and <k> more. Ask the office who you are for the rest." after them. THE SYSTEM SHALL show each name in visible form with each stored secret value replaced, as every name of the briefing.

This change also modified 0068/FR-001, 0068/FR-004, 0068/FR-008, 0068/FR-009, 0068/SC-009, 0079/FR-002, and the term Part of 0106 above, which hold the final text.

### Preserved behavior

- **0117/PB-1:** The briefing of a team lead, a member, a temp, and an agent without a role has no changed character, and neither has the briefing of a CEO in an office without a team.
- **0117/PB-2:** A briefing stays at most 8,192 characters long (0068/FR-009), and no part of today is cut before the team names except the pinned titles.
- **0117/PB-3:** Every update takes the way of today: at most one waits for each agent, and it types only what changed (0068/FR-004, 0106/FR-001).

### Success criteria

- **0117/SC-001:** The briefing of a CEO with 2 teams names 2 of 2 teams, 1 of 1 project, and 1 of 1 lead in the exact line of FR-001.
- **0117/SC-002:** With 32 teams it names 20, says "and 12 more", and the answer to "who am I" holds 32 of 32.
- **0117/SC-003:** With the default CEO guide, 5 teams, and their 5 leads, 0 parts are cut.
- **0117/SC-004:** For a running CEO in an office with a project, each of 5 changes (a team made, renamed, moved, its project renamed, deleted) gives 1 note that holds the line of the teams and no other part.

### Edge cases

- The last team is deleted or archived: the note says "teams: none any more.".
- A project without a team is not named. The CEO reads all projects with the request that reads the structure.
- In an office without a project, the first team brings the memory part too (0100), and deleting the last one takes it away: the note then holds both parts.
- A team gets a lead: the teams and the direct members change together, in one note.
- A team whose lead is archived is archived itself (0044) and is not named.
- An update of the app: a CEO whose session is continued gets the line at its next start, as any change of its briefing.

### Assumptions

- **0117/A1:** An office has one CEO, so all teams of the office are its teams (0040/PB-2).
- **0117/A2:** Each change of the line costs a running CEO one turn, as a change of its direct members does today. A new project without a team would cost one too and tells the CEO nothing about its teams, so it is left out.
- **0117/A3:** A cut list points to "who you are" and not to the structure, because the office refuses to read the structure while "Agents may change the office structure" is off (0074/FR-006), and "who am I" always answers.

### Out of scope

- The words "Team: no team" in the briefing of a CEO.
- The text of the CEO guide.
- The ids of the teams. A request that needs one reads the structure first, as today.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0068-agent-briefing - 2026-12-20 - new capability; modified 0031/FR-005
- 0073-ceo-office-guide - 2026-12-21 - modified 0068/FR-001, 0068/FR-004, 0068/FR-009, 0068/SC-009, and 0049/FR-001
- 0079-system-prompt-and-brief - 2026-12-22 - modified 0068/FR-001, 0068/FR-004, 0068/FR-009, 0068/SC-009, 0073/FR-001, 0073/FR-002, 0073/FR-007, 0073/FR-009, 0073/SC-001, 0073/SC-007, 0073/SC-008, 0073/PB-1, and 0031/FR-005
- 0096-secret-in-stored-text - 2026-12-23 - modified 0068/A4 and 0073/FR-010; the change itself is folded into [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0099-agent-language - 2026-12-23 - modified 0068/FR-001, 0068/FR-004, 0068/FR-009, 0079/FR-002, and 0049/FR-001
- 0102-session-rename - 2026-12-23 - modified 0073/FR-001; the change itself is folded into [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0106-office-text-way - 2026-12-24 - modified 0068/FR-002, 0068/FR-004, 0068/FR-005, 0068/SC-004, 0068/A1, 0080/FR-001, and 0080/FR-002
- 0100-project-team-memory - 2026-12-27 - modified 0068/FR-001, 0068/FR-009, 0068/SC-009, 0079/FR-002, and 0099/SC-006 (the term Part of 0106 too); its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- 0113-office-calls-by-name - 2026-12-28 - modified 0068/FR-001, 0001/FR-020, 0080/FR-001, and 0080/FR-002
- 0117-ceo-briefing-teams - 2026-12-29 - modified 0068/FR-001, 0068/FR-004, 0068/FR-008, 0068/FR-009, 0068/SC-009, and 0079/FR-002 (the term Part of 0106 too)
