# Agent briefing

## Intent

Each agent that the office starts gets a short briefing about itself and the office channel, so that it knows its name, role, team, project, persona, lead, and direct members, and uses the office channel and not the CLI's own messaging to reach other agents. The person writes a persona for each agent and reads in the Details tab what the agent was told. A definition agent shapes the personas of its own subtree. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0068-agent-briefing](../changes/archive/0068-agent-briefing/SPEC.md)

## How to read this file

- An id such as `0068/FR-004` names the requirement `FR-004` of change 0068.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- The contracts of the requests and events of this capability are in the archived change: [the agent channel](../changes/archive/0068-agent-briefing/contracts/agent-channel.md) and [the desktop requests and the event](../changes/archive/0068-agent-briefing/contracts/desktop-requests.md).

Requirements of other capabilities that a change here modified, with their final text there:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0031/FR-005 | 0068 | [Agent panel](agent-panel.md), Change 0031, Requirements |

Changes of other capabilities that this file names:

- 0001: [Server and terminal](server-and-terminal.md)
- 0002, 0074: [Agent hierarchy and directives](agent-hierarchy.md)
- 0012, 0058: [Directive delivery](directive-delivery.md)
- 0015: [Agent reports](agent-reports.md)
- 0018: [Idle sleep](idle-sleep.md)
- 0020: [Temporary agents](temporary-agents.md)
- 0026: [Secrets that reach running agents](agent-secrets.md)
- 0031: [Agent panel](agent-panel.md)
- 0037: [Agent definition](agent-definition.md)
- 0040: [Organization view](organization-view.md)
- 0044: [Agent archive](agent-archive.md)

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
| Known kind                                                             | A program that the office knows as a CLI for the briefing: `claude`, `codex`, `gemini`, `opencode`, and `agy`.                                                                                                        |
| Briefing way                                                           | How the briefing reaches the agent (FR-002): `start instructions`, `first prompt`, `typed`, or `none`.                                                                                                                |
| Briefing update                                                        | A waiting entry kind (0058) that holds a briefing for a running agent after a change (FR-004).                                                                                                                        |
| Given briefing                                                         | The last briefing text that reached an agent, with its time and its way.                                                                                                                                              |
| Shortened briefing                                                     | A briefing from which FR-009 cut parts to keep it within 8,192 characters.                                                                                                                                            |

### Requirements

- **0068/FR-001** (US1): WHEN the office gives an agent a briefing, THE SYSTEM SHALL build it from the current tree and definition and include, in this order: the agent's name, role (CEO, team lead, member, "temp" for a temp, and "no role" for an agent without a role), team ("no team" when it has none) and project; its persona when it has one; its lead's name and role, or that its lead is the person; the names and roles of its direct members, at most 20, and "and <k> more" after them, or that it has no members and cannot send directives; that the office channel is the only path to other agents of the office; the call helper and the request names, with one example each, to ask who it is and who it can reach (FR-008), to read the state of its subtree, to send a directive to a descendant, and to send a report to its lead or to the person; and the names of the environment variables that the call helper reads, never their values; SHALL show each name of an agent, team, and project and the persona in visible form (0015/FR-003); THE SYSTEM SHALL NOT put a call credential, a hook secret, or the value of an environment variable of the office additions into a briefing, SHALL replace each stored secret value in it as 0026/FR-012 does, and SHALL keep a briefing at most 8,192 characters long under FR-009.
- **0068/FR-002** (US1): WHEN the office starts a session of an agent, THE SYSTEM SHALL give the current briefing in the first briefing way, in this order, that the agent's CLI kind takes: `start instructions` WHERE the CLI is a known kind that takes, at its start, added instructions that add to and do not replace its own instructions and the project's instruction files, and that need no file in the CLI's configuration; `first prompt` WHERE the CLI is a known kind that takes a first prompt at its start and then waits for input in the same session, by passing the briefing in visible form (0015/FR-003) as that prompt, as one argument of the CLI's start and never through a shell, before a temp's objective; `typed` WHERE the CLI is a known kind that takes neither, by putting the briefing in visible form into the agent's queue as its first entry, before a temp's objective, typed under the rules of 0012; and `none` WHERE the program is not a known kind, with nothing added to the session at its start, while directives and other office text in its queue still reach it under 0012; IF the agent's command or office additions already pass the option that the office would use for a way, THEN THE SYSTEM SHALL use the next way in this order and say why in the briefing section; and for the way `first prompt` or `typed` at the start of a continued session, THE SYSTEM SHALL skip the briefing WHEN the given briefing equals the current one. (modified by Deviations 1 and 2)
- **0068/FR-003** (US2): WHERE an agent's CLI has its own messaging between its sessions and a start option turns it off, THE SYSTEM SHALL start each session of that agent with that messaging off, in every session that the office starts and with no per-agent setting; WHERE no start option turns it off, THE SYSTEM SHALL say in the briefing to use the office channel and not the CLI's own messaging; and THE SYSTEM SHALL change nothing in a session of the CLI that the office did not start. (modified by Deviation 3: no start option is used for `claude`, so its briefing says not to use the CLI's own messaging)
- **0068/FR-004** (US3): WHEN, while an agent runs with a briefing way other than `none`, a change makes its current briefing differ from its given briefing (its name, role, team, project, or persona; its lead, or its lead's name or role; a direct member added, moved out, archived, restored, deleted, or renamed, or a direct member's role), THE SYSTEM SHALL put one briefing update into its queue within 2 seconds, or keep the one that waits there, so that at most one briefing update waits per agent; SHALL type as its text the briefing in visible form as it is when the typing begins; SHALL type no briefing update when that text equals the given briefing; SHALL put no briefing update into the queue of an agent that does not run, is asleep, or has the way `none`; and SHALL treat a change of a member's status as no change.
- **0068/FR-005** (US4): WHILE an agent is selected and its Details tab shows (0031/FR-005), THE SYSTEM SHALL show a briefing section with the given briefing in full, the time it reached the agent, and its way; WHILE the agent has no given briefing, the text that it gets at its next start; WHILE the given briefing is a shortened briefing, that it was shortened and the cut parts; WHILE the current briefing differs from the given one, the words "The briefing changed after the agent got it" and when the agent gets the new one ("with the next briefing update" or "at its next start"); and for the way `none`, "This agent gets no briefing" with the reason; THE SYSTEM SHALL keep the given briefing across restarts of the background server, and SHALL add one action record entry, with the office as actor, for each briefing and briefing update that reaches the agent, with its way.
- **0068/FR-006** (US5): THE SYSTEM SHALL let the person give an optional persona in the new agent form and change it in the agent's Settings tab in any status; SHALL accept a persona of at most 2,000 characters with line breaks and no other control character (C0, DEL, or C1); IF a persona breaks a rule, THEN THE SYSTEM SHALL refuse the save, name the rule, and keep the old persona; SHALL keep a blank persona as no persona; SHALL apply a kept change to the agent's briefing (FR-004); and SHALL record the old and the new persona with the person as actor. (modified by Deviation 4: the office backup does not carry the persona)
- **0068/FR-007** (US6): WHILE the agent switch is on, THE SYSTEM SHALL let a definition agent, on its own connection, give a persona when it creates an agent and change the persona of an agent in its own subtree under FR-006 and the rules of 0037/FR-008 (hold, limit, record with the agent as actor, and, for a change of the persona of an existing agent, one notification for the person with no persona text; the creation of an agent is itself the visible event and sends no extra notification for its persona), and SHALL replace each secret value in the persona that the agent sends as 0026/FR-012 does before it stores it; IF the switch is off, or the target is not in the caller's own subtree, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009).
- **0068/FR-008** (US1): WHEN a running agent asks the office who it is, THE SYSTEM SHALL answer with its id, name, role, team, project, persona, its lead (id, name, and role, or the person), its direct members (id, name, role, and status of each, all of them), whether it may send directives, and its current briefing, and SHALL answer nothing about agents outside its lead, itself, and its own subtree; this answer replaces the answer of 0002 that holds the id alone (A6).
- **0068/FR-009** (US1): WHEN the briefing that FR-001 builds, after the replacement of secret values, passes 8,192 characters, THE SYSTEM SHALL cut parts in this order and stop as soon as the briefing, with the note of this requirement, fits: first the listed names of direct members, one at a time from the end of the list, each counted in "and <k> more"; then the example of each request, keeping the request names; then the end of the persona, down to no persona; THE SYSTEM SHALL never cut the agent's name, role, team, or project, its lead, the number of its direct members, whether it may send directives, the office channel rule, the rule about the CLI's own messaging, the call helper, the request names, or the names of the environment variables; and SHALL end a shortened briefing with the note "This briefing was shortened (<cut parts>). Ask the office who you are for the rest.", where the cut parts are "member names", "request examples", and "persona" as they apply.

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
- **0068/SC-004:** For 10 agents across the 4 known kinds, the briefing section shows a text equal, character for character, to the briefing that reached the CLI (10 of 10), with the right way and a time within 2 seconds of the start.
- **0068/SC-005:** A persona of 2,000 characters is kept (1 of 1); personas of 2,001 characters, with a C0 character, with DEL, and with a C1 character are refused with the rule named (4 of 4) and change nothing.
- **0068/SC-006:** Of 10 agent requests to set or change a persona, 5 inside the caller's own subtree with the switch on are kept and recorded with the agent as actor (5 of 5), and 5 outside it, with the switch off, or on the caller itself are refused and recorded (5 of 5).
- **0068/SC-007:** The request "who am I" answers all fields of FR-008 for a CEO, a team lead, a member, a temp, and an agent without a role (5 of 5), and names 0 agents outside the caller's lead, itself, and its own subtree.
- **0068/SC-008:** With the keyboard alone, the person writes a persona in the new agent form, edits it in the Settings tab, and reads and copies the briefing of 3 agents with 0 pointer actions; a screen reader reads the way and the time of 3 of 3 sections.
- **0068/SC-009:** Of 4 briefings built with parts that pass 8,192 characters, one for each stop of FR-009 (after member names, after request examples, inside the persona, at no persona), 4 of 4 are at most 8,192 characters, hold every part that FR-009 never cuts, cut only in the order of FR-009, and end with the note that names the cut parts; 1 of 1 briefing under the limit has nothing cut and no note.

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

- **0068/A1:** The briefing way of each CLI kind, which the plan checks against each real program, signed in, as 0066 A1 did for `agy`:

  | Program             | Briefing way                                                                                                           | Its own messaging between sessions                                              |
  | ------------------- | ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
  | `claude`            | `start instructions`                                                                                                   | Has it; a start option turns it off (FR-003).                                   |
  | `codex`             | The first way of FR-002 that the plan finds the program takes: `start instructions`, else `first prompt`, else `typed` | The plan checks; if it has it and no option turns it off, the briefing says so. |
  | `gemini`            | as `codex`                                                                                                             | as `codex`                                                                      |
  | `opencode`          | as `codex`                                                                                                             | as `codex`                                                                      |
  | `agy`               | as `codex`                                                                                                             | as `codex`                                                                      |
  | `pi`                | Not in this change; the change that adds its kind names its way under FR-002.                                          | Not in this change.                                                             |
  | Every other program | `none` (not a known kind)                                                                                              | Not touched.                                                                    |

- **0068/A2:** If the plan finds that the briefing or the switch of FR-003 must go into the office settings file of 0024, which today holds only status hooks (0024/FR-002), the plan raises a MODIFIED 0024/FR-002 before it builds that, instead of passing it silently.
- **0068/A3:** The CLI decides how long added instructions stay in the session; this change gives them again only at each session start and with each briefing update (owner rule: no compaction handling). The ways `first prompt` and `typed` cost one model turn at each new session and at each continued session whose briefing changed, and each briefing update costs one turn; the way `start instructions` costs none. The briefing section shows the way, so the person sees the cost.
- **0068/A4:** The persona that the person types is not agent-supplied text, so it is stored as typed (0058 A5); only the briefing replaces secret values (FR-001).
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
- Deviation 1 (FR-002, D3): at a continued `claude` session the office puts one briefing update into the queue, because the CLI keeps the instructions of the first start. Taken without the resume probe of T2: decided on the owner's behalf on 2026-12-17, because the owner could not run the probes on the release day. The queue route works whether or not the resumed session reads a new start text; revisit after the release with the probe.
- Deviation 3 (FR-003): the briefing says not to use the CLI's own messaging of `claude`, and nothing turns it off. Taken without the messaging probe of T2: decided on the owner's behalf on 2026-12-17, for the same reason; SC-002 then depends on the model following the briefing. Revisit after the release with the probe.
- Deviation 4 (FR-006): the office backup of 0061 does not carry the persona, and no backup carries a given briefing. Backup file format 1 was fixed before this change, and a new field needs a new format version, which is out of the scope of this change. A restored office has its agents without personas; the next session start gives each agent a new briefing. Decided on the owner's behalf on 2026-12-17; a later format version carries the persona.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0068-agent-briefing - 2026-12-20 - new capability; modified 0031/FR-005
