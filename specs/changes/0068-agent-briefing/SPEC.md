---
status: draft
shape: full
capability: agent-briefing
plan:
supersedes:
---

# 0068: Agent briefing and the office channel

## Intent

An agent that the office starts does not know where it stands. Nothing tells its session its own name and role, who its lead is, who its members are, or that the office channel exists. In an owner test, a CEO agent that runs `claude` was asked to send a hello to its team lead. It used the CLI's own messaging between sessions instead of the office channel; the other session held the message because of a different permission mode, and the message never arrived. The office channel works (0002/FR-008, delivered through the queue of 0012); the agent did not know about it. This change gives each agent a short briefing at each session start, keeps the CLI's own messaging between sessions out of the way, keeps the briefing current when the tree changes, lets the person read the briefing that an agent got, and adds a persona that the person writes for each agent and that the briefing carries.

## Context

- This change starts a new capability, `agent-briefing`. It builds on the tree and the agent channel of 0002, the safe queue of 0012, the reports of 0015, the temps of 0020, the definition edits of 0037, and the archive of 0044.
- The agent channel answers a small set of requests (0002/FR-008). Today the request "who am I" answers only the agent's id, so an agent cannot ask for its own name, role, lead, or members. FR-008 extends that answer.
- The office already gives each agent session the call credential and the place of the call helper in its environment (0002), and gives each `claude` session an office settings file (0024/FR-001). Neither tells the agent what the channel is for.
- The office never writes into a CLI's configuration files or folders (0001/FR-021, 0024/FR-002). So the briefing reaches an agent only through what the CLI takes at its start, or as office text in the agent's queue (0012).
- The server knows four CLI kinds by program: `claude`, `codex`, `gemini`, and `opencode`. Every other program, including `agy` (0066 A1), `pi`, and `aider`, runs as a general command, whose input the office cannot read as a prompt: it may be a shell.
- Agents never get events from the office; office text in the queue and the answer to a request are what they get (0015/PB-7). A briefing update (FR-004) is office text in the queue, as the end notice of a temp is (0020/FR-007).
- The owner rule: the office adds nothing that a CLI already does itself (usage, limits, compaction).

## Terms

| Term | Meaning |
|---|---|
| Agent, background server, CLI, action record, status, office additions | As defined in 0001. |
| CEO, team lead, member, parent agent, directive, descendant | As defined in 0002. |
| Agent channel | The connection from inside an agent's session to the office, with the call credential (0002/FR-008). |
| Report | As defined in 0015. |
| Temp, objective | As defined in 0020. |
| Definition agent, own subtree, agent switch | As defined in 0037: a CEO or team lead; its descendants; the office setting "Agents may edit agent definitions" (0037/FR-010). |
| Session start | Each time the office starts an agent's CLI: a new session, a continued session (0001/FR-025), a resume (0013), and a wake (0018). |
| Lead | The parent agent of an agent; for an agent with no parent, the person. |
| Direct member | An agent whose parent is the agent, not archived (0044). |
| Persona | Text that the person writes for one agent: who it is, how it works, its tone. |
| Briefing | The text of FR-001 that the office gives an agent about itself and the office channel. |
| Briefing way | How the briefing reaches the agent (FR-002): `start instructions`, `typed`, or `none`. |
| Briefing update | A waiting entry kind (0058) that holds a briefing for a running agent after a change (FR-004). |
| Given briefing | The last briefing text that reached an agent, with its time and its way. |

## User stories

### US1: The agent knows where it stands (Priority: P1)

At each session start, the agent gets a briefing with its name, role, persona, lead, direct members, and how to use the office channel.

**Why this priority:** without it, agents guess, and the owner test shows that a guess loses messages.

**Independent test:** the person creates a CEO that runs `claude` and one team lead under it, and starts the CEO. The person asks the CEO "who is your lead and who are your members, and how do you reach them?". The CEO names the person as its lead, the team lead by name as its member, and the directive request of the office channel as the way down.

**Scenarios:**

1. Given a team lead with a persona, a CEO, and 2 members, When the office starts the lead, Then the lead's briefing holds its name, the role "team lead", its team, its persona, the CEO's name and role as its lead, the 2 members' names and roles, the request for a directive to a descendant, the request for a report to its lead or to the person, and the requests to ask who it is and who it can reach.
2. Given a member, When the office starts it, Then its briefing says that it has no members and cannot send directives.
3. Given a CEO, When the office starts it, Then its briefing names the person as its lead and says that its reports go to the person.
4. Given an agent whose command runs `aider`, When the office starts it, Then nothing is typed or added to its session, and its briefing view says why.
5. Given any agent, When the office gives it a briefing, Then the briefing holds no call credential, no hook secret, and no secret value.

### US2: Office sessions use only the office channel (Priority: P1)

In a session that the office started, the CLI's own messaging between sessions is not the path; the office channel is.

**Why this priority:** it is the cause of the lost message in the owner test.

**Independent test:** the person repeats the owner test 10 times: a CEO that runs `claude` is asked to send a hello to its team lead. 10 of 10 hellos show in the lead's action record as directives from the CEO, and 0 go through the CLI's own messaging.

**Scenarios:**

1. Given a CEO that runs `claude`, When the office starts it, Then the CLI's own messaging between sessions is off in that session, and the briefing says to use the office channel.
2. Given the person runs `claude` outside the office, When the session starts, Then the office changes nothing in it.
3. Given an agent whose CLI has its own messaging between sessions that no start option turns off, When the office starts it, Then the briefing says to use the office channel and not the CLI's own messaging.

### US3: The briefing stays current (Priority: P2)

When the tree around an agent changes, the agent learns of it without a restart.

**Why this priority:** a lead that does not know about a new member cannot direct it, and a directive to a moved member is refused.

**Independent test:** a team lead runs and waits for input. The person adds a member to its team. Within 2 seconds the lead's waiting list shows one briefing update, and when it is typed, it names the new member.

**Scenarios:**

1. Given a running team lead, When the person adds a member to its team, moves a member out, archives a member, renames a member, or edits the lead's persona, Then one briefing update with the new briefing goes into the lead's queue.
2. Given 5 such changes within 10 seconds while the lead works on a turn, When the lead waits for input, Then one briefing update is typed, with the briefing as it is when the typing begins.
3. Given a stopped or asleep agent, When its tree changes, Then nothing goes into its queue, and its next session start gives the current briefing.
4. Given a running agent, When the status of one of its members changes, Then no briefing update goes into its queue.

### US4: The person sees what the agent was told (Priority: P2)

The person reads the briefing that an agent got, when, and how.

**Why this priority:** without it, the person cannot tell a wrong briefing from a wrong agent.

**Independent test:** the person starts an agent and opens its Details tab. The briefing section shows the same text, character for character, that reached the CLI, the start time, and the way.

**Scenarios:**

1. Given an agent that never ran, When the person opens its Details tab, Then the briefing section shows the text that the agent gets at its next start.
2. Given an agent that got a briefing, When its tree changes, Then the section shows that the current briefing differs from the given one and when the agent gets the new one.
3. Given an agent of the way `none`, When the person opens the section, Then it says "This agent gets no briefing" and the reason.

### US5: The person gives an agent a persona (Priority: P2)

The person writes a persona when creating an agent or later, and the agent gets it in its briefing.

**Why this priority:** the person shapes each agent's work and tone in one place, without editing files of the CLI or of the project.

**Independent test:** the person creates an agent with a 300-character persona and starts it. The briefing section shows the persona inside the briefing. The person edits the persona while the agent runs; one briefing update with the new persona goes into its queue.

**Scenarios:**

1. Given the new agent form, When the person leaves the persona empty, Then the agent is created with no persona, and its briefing has no persona part.
2. Given the Settings tab of an agent in any status, When the person saves a persona of 2,000 characters, Then it is kept; When the person saves 2,001 characters or a control character other than a line break, Then the save is refused, the rule is named, and the old persona stays.
3. Given a persona that holds a stored secret value, When the office builds the briefing, Then the briefing shows `[secret NAME]` in its place, and the stored persona is unchanged.

### US6: A lead agent shapes its team's personas (Priority: P3)

A definition agent sets and changes the personas of its own subtree through the office channel.

**Why this priority:** a CEO that creates a team can give each member a role, but the person keeps control through the agent switch.

**Independent test:** with the agent switch on, a team lead changes the persona of its member. The member's Settings tab shows the new persona, the action record shows the lead as actor, and the person gets one notification.

**Scenarios:**

1. Given the agent switch is on, When a team lead creates a member with a persona, or changes a member's persona, Then the persona is kept and recorded with the lead as actor.
2. Given the agent switch is off, or the target is not in the caller's own subtree, When an agent asks to set a persona, Then the request is refused and recorded.
3. Given an agent asks to change its own persona, Then the request is refused, because an agent is not in its own subtree.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the office gives an agent a briefing, THE SYSTEM SHALL build it from the current tree and definition and include, in this order: the agent's name, role (CEO, team lead, member, and "temp" for a temp), team and project; its persona when it has one; its lead's name and role, or that its lead is the person; the names and roles of its direct members, at most 20, and "and <k> more" after them, or that it has no members and cannot send directives; that the office channel is the only path to other agents of the office; the call helper and the request names, with one example each, to ask who it is and who it can reach (FR-008), to read the state of its subtree, to send a directive to a descendant, and to send a report to its lead or to the person; and the names of the environment variables that the call helper reads, never their values; THE SYSTEM SHALL NOT put a call credential, a hook secret, or the value of an environment variable of the office additions into a briefing, SHALL replace each stored secret value in it as 0026/FR-012 does, and SHALL keep a briefing at most 8,192 characters long.
- **FR-002** (US1): WHEN the office starts a session of an agent, THE SYSTEM SHALL give the current briefing in the briefing way of the agent's CLI kind: `start instructions` WHERE the CLI takes, at its start, added instructions that add to and do not replace its own instructions and the project's instruction files, and that need no file in the CLI's configuration; `typed` WHERE the CLI kind is one of the four known kinds and takes no such instructions, by putting the briefing in visible form (0015/FR-003) into the agent's queue as its first entry, before a temp's objective, typed under the rules of 0012; and `none` for a general command, with nothing added to the session; IF the agent's command or office additions already pass the option that the office would use for `start instructions`, THEN THE SYSTEM SHALL give the briefing `typed` and say why in the briefing section; and for the way `typed` at the start of a continued session, THE SYSTEM SHALL skip the briefing WHEN the given briefing equals the current one.
- **FR-003** (US2): WHERE an agent's CLI has its own messaging between its sessions and a start option turns it off, THE SYSTEM SHALL start each session of that agent with that messaging off; WHERE no start option turns it off, THE SYSTEM SHALL say in the briefing to use the office channel and not the CLI's own messaging; and THE SYSTEM SHALL change nothing in a session of the CLI that the office did not start.
- **FR-004** (US3): WHEN, while an agent runs with the briefing way `start instructions` or `typed`, a change makes its current briefing differ from its given briefing (its name, role, team, project, or persona; its lead, or its lead's name or role; a direct member added, moved out, archived, restored, deleted, or renamed, or a direct member's role), THE SYSTEM SHALL put one briefing update into its queue within 2 seconds, or keep the one that waits there, so that at most one briefing update waits per agent; SHALL type as its text the briefing in visible form as it is when the typing begins; SHALL type no briefing update when that text equals the given briefing; SHALL put no briefing update into the queue of an agent that does not run, is asleep, or has the way `none`; and SHALL treat a change of a member's status as no change.
- **FR-005** (US4): WHILE an agent is selected and its Details tab shows (0031/FR-005), THE SYSTEM SHALL show a briefing section with the given briefing in full, the time it reached the agent, and its way; WHILE the agent has no given briefing, the text that it gets at its next start; WHILE the current briefing differs from the given one, the words "The briefing changed after the agent got it" and when the agent gets the new one ("with the next briefing update" or "at its next start"); and for the way `none`, "This agent gets no briefing" with the reason; THE SYSTEM SHALL keep the given briefing across restarts of the background server, and SHALL add one action record entry, with the office as actor, for each briefing and briefing update that reaches the agent, with its way.
- **FR-006** (US5): THE SYSTEM SHALL let the person give an optional persona in the new agent form and change it in the agent's Settings tab in any status; SHALL accept a persona of at most 2,000 characters with line breaks and no other control character (C0, DEL, or C1); IF a persona breaks a rule, THEN THE SYSTEM SHALL refuse the save, name the rule, and keep the old persona; SHALL keep a blank persona as no persona; SHALL apply a kept change to the agent's briefing (FR-004); and SHALL record the old and the new persona with the person as actor.
- **FR-007** (US6): WHILE the agent switch is on, THE SYSTEM SHALL let a definition agent, on its own connection, give a persona when it creates an agent and change the persona of an agent in its own subtree under FR-006 and the rules of 0037/FR-008 (hold, limit, record with the agent as actor, one notification for the person with no persona text), and SHALL replace each secret value in the persona that the agent sends as 0026/FR-012 does before it stores it; IF the switch is off, or the target is not in the caller's own subtree, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009).
- **FR-008** (US1): WHEN a running agent asks the office who it is, THE SYSTEM SHALL answer with its id, name, role, team, project, persona, its lead (id, name, and role, or the person), its direct members (id, name, role, and status of each, all of them), whether it may send directives, and its current briefing, and SHALL answer nothing about agents outside its lead, itself, and its own subtree.

### PRESERVED

- **PB-1:** The office writes nothing in a CLI's configuration files or folders (0001/FR-021), and no office data leaves the machine (0001/FR-005). The briefing and the switch of FR-003 add to a session; they change no instruction file of the project or of the person.
- **PB-2:** The queue rules of 0012 and 0058 stay as they are: one queue per target, accept order, the delivery conditions, the cap of 20 entries, and the person's withdraw. A briefing update is not editable (0058/FR-004); its withdraw is recorded in the agent's own action record (0058/FR-003). A briefing update wakes no agent (0018 A10).
- **PB-3:** The rules of the agent channel stay as they are (0002/FR-008, 0002/FR-009): the briefing only tells the agent what it may do; the office still checks each request.
- **PB-4:** The agent's connection gets no events and no terminals (0015/PB-7). A briefing update is office text in the queue, not an event.
- **PB-5:** The office settings file of a `claude` session keeps the rules of 0024/FR-001 to 0024/FR-004.
- **PB-6:** The definition rules of 0037 stay as they are for the name, the command, the working folder, and the project.

## User experience

- **Flow:** the new agent form gets a multi-line Persona field below the existing fields, optional, with a count "n of 2,000". The Settings tab gets the same field. The Details tab gets a Briefing section under the details of 0031/FR-005 and the waiting list of 0058: a heading, one line with the way and the time, and the briefing text, read-only, with a Copy action.
- **States:**
  - No persona: the field is empty and the briefing has no persona part (FR-006; US5 scenario 1).
  - Persona refused: the field keeps the person's text, names the rule, and the agent keeps its old persona (FR-006; US5 scenario 2).
  - Never briefed: "The agent gets this briefing at its next start" and the text (FR-005; US4 scenario 1).
  - Briefed: the way, the time, and the text (FR-005; US4 independent test).
  - Changed: "The briefing changed after the agent got it" and when it gets the new one (FR-005; US4 scenario 2).
  - No briefing: "This agent gets no briefing" and the reason (FR-005; US4 scenario 3).
  - Loading and error: "Loading the briefing", and "The briefing could not be read" with Retry.
- **No design link:** the change adds one field and one read-only section to existing views. The plan adds a fixed design if it needs one.
- **Accessibility:** every value shows as text (0001/FR-028). The Persona field, its count, and the Briefing section work with the keyboard alone. A screen reader reads the way and the time before the text, and the count of the Persona field when it passes 1,900. A bidirectional format character shows as a visible sign in the field and in the section.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Agent (extends 0001) | An agent of the office. | adds: persona (optional text, at most 2,000 characters) | The persona belongs to one agent and goes with it through a move, an archive, and a restore. |
| Briefing | The text that the office builds for one agent from the tree and the definition. | text, built at | Built anew for each session start and each briefing update; never stored except as a given briefing. |
| Given briefing | The last briefing that reached an agent. | text, time, way (`start instructions`, `typed`, `none`), reason for `none` or for `typed` instead of `start instructions` | One per agent; replaced by each later briefing or briefing update that reaches it; kept across server restarts. |
| Briefing update (extends the 0058 Waiting entry) | A waiting entry kind for a running agent. | entry id, version, target; sender "the office"; text built when the typing begins | At most one per agent's queue. |
| Action record entry (extends 0002) | One recorded action. | adds: briefing given (way), briefing update given, persona changed (old and new) | Shows in the agent's details. |

## Success criteria

- **SC-001:** Of 5 agents, one each with the commands `claude`, `codex`, `gemini`, `opencode`, and `aider`, started 2 times each, 8 of 8 starts of the 4 known kinds give a briefing in the way that A1 names, and 2 of 2 starts of `aider` give none with the reason shown; a search of the 10 sessions' input, instructions, and briefing sections for the call credential, the hook secret, and 3 stored secret values finds 0 matches.
- **SC-002:** In 10 runs of the owner test (US2 independent test), 10 of 10 hellos show in the team lead's action record as directives from the CEO, and 0 messages go through the CLI's own messaging.
- **SC-003:** For a running team lead, each of 7 changes (member added, moved out, archived, restored, renamed, lead's persona edited, lead renamed) gives 1 briefing update in its queue within 2 seconds (7 of 7); 5 changes within 10 seconds while it works give 1 typed briefing update that holds all 5 changes (1 of 1); 10 member status changes give 0 briefing updates.
- **SC-004:** For 10 agents across the 4 known kinds, the briefing section shows a text equal, character for character, to the briefing that reached the CLI (10 of 10), with the right way and a time within 2 seconds of the start.
- **SC-005:** A persona of 2,000 characters is kept (1 of 1); personas of 2,001 characters, with a C0 character, with DEL, and with a C1 character are refused with the rule named (4 of 4) and change nothing.
- **SC-006:** Of 10 agent requests to set or change a persona, 5 inside the caller's own subtree with the switch on are kept and recorded with the agent as actor (5 of 5), and 5 outside it, with the switch off, or on the caller itself are refused and recorded (5 of 5).
- **SC-007:** The request "who am I" answers all fields of FR-008 for a CEO, a team lead, a member, and a temp (4 of 4), and names 0 agents outside the caller's lead, itself, and its own subtree.
- **SC-008:** With the keyboard alone, the person writes a persona in the new agent form, edits it in the Settings tab, and reads and copies the briefing of 3 agents with 0 pointer actions; a screen reader reads the way and the time of 3 of 3 sections.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| An agent with no persona. | Empty | The briefing has no persona part (FR-001). |
| An agent with no lead agent (a CEO, or a lead with no CEO). | Empty | The briefing names the person as the lead and says that reports go to the person (FR-001). |
| A team lead with 50 direct members. | Boundary | The briefing names 20 and says "and 30 more"; "who am I" answers all 50 (FR-001, FR-008). |
| A persona of exactly 2,000 characters, and the longest names. | Boundary | The persona is kept; the briefing stays at most 8,192 characters (FR-001, FR-006). |
| A persona with a control character other than a line break. | Invalid | Refused, the rule is named, the old persona stays (FR-006). |
| A persona that holds a stored secret value. | Invalid | The briefing shows `[secret NAME]`; the stored persona is unchanged (FR-001). |
| The command already passes the option for added instructions. | Boundary | The briefing goes `typed`, and the section says why (FR-002). |
| A general command that is a shell. | Invalid | Nothing is typed into it (FR-002). |
| The tree changes while a briefing update is being typed. | Concurrent | The typed update keeps its text; a new update goes into the queue after it (FR-004). |
| The person withdraws a waiting briefing update. | Boundary | Recorded in the agent's own action record; the next change puts a new one into the queue (PB-2, FR-004). |
| The queue holds 20 entries when a change comes. | Boundary | The update waits for room under 0012; the section says that the agent gets the new briefing with the next briefing update (FR-004, FR-005, PB-2). |
| The person and a lead agent change the same persona. | Concurrent | Each save changes only the persona as 0037/FR-009 does; the later save wins and both are recorded (FR-006, FR-007). |
| An agent asks to change its own persona or one outside its own subtree. | Unauthorized | Refused and recorded (FR-007). |
| An agent asks "who am I" about another agent. | Unauthorized | The request takes no target; it answers only about the caller (FR-008). |
| The briefing cannot be built (the tree cannot be read). | Failure | The session starts without it, the section says "The briefing could not be given" with the reason, and the next session start or change tries again. |
| The briefing section cannot be read. | Failure | "The briefing could not be read" with Retry. |

## Assumptions

- **A1:** The briefing way of each CLI kind, which the plan checks against each real program, signed in, as 0066 A1 did for `agy`:

  | Program | Briefing way | Its own messaging between sessions |
  |---|---|---|
  | `claude` | `start instructions` | Has it; a start option turns it off (FR-003). |
  | `codex` | `start instructions` if the plan finds an option that adds and does not replace instructions; else `typed` | The plan checks; if it has it and no option turns it off, the briefing says so. |
  | `gemini` | as `codex` | as `codex` |
  | `opencode` | as `codex` | as `codex` |
  | `agy`, `pi`, `aider`, and every other program | `none` (general command, OD-1) | Not touched. |

- **A2:** If the plan finds that the briefing or the switch of FR-003 must go into the office settings file of 0024, which today holds only status hooks (0024/FR-002), the plan raises a MODIFIED 0024/FR-002 before it builds that, instead of passing it silently.
- **A3:** The CLI decides how long added instructions stay in the session; this change gives them again only at each session start and with each briefing update (owner rule: no compaction handling).
- **A4:** The persona that the person types is not agent-supplied text, so it is stored as typed (0058 A5); only the briefing replaces secret values (FR-001).
- **A5:** A temp gets a briefing as every agent does; its objective follows the briefing in the queue (FR-002).

## Out of scope

- Usage, limits, compaction, and any other thing that the CLIs do themselves.
- A server adapter for `agy`, `pi`, or `aider`; when a later change adds one, that change names its briefing way.
- A persona in templates (0009) or in the Organization view (OD-6).
- A history of all briefings an agent got; the action record keeps one entry per briefing, and the section shows the last.
- Waking an asleep agent for a briefing update (0018 A10).
- A request for an agent to read the briefing or persona of another agent.

## Open decisions

- **OD-1:** Does a general command (`agy`, `pi`, `aider`, any other program) get the briefing typed into its terminal? Recommended default: no, the way `none` (FR-002), because the office cannot tell a CLI from a shell, and a typed briefing into a shell runs as commands. A later adapter change brings each program in.
- **OD-2:** For a `claude` session, does the office turn the CLI's own messaging between sessions off, or leave it on and only tell the agent to use the office channel? Recommended default: turn it off in every office session (FR-003), with no per-agent setting, because the owner test lost a message through it and a briefing alone cannot stop a model from using it.
- **OD-3:** When does a running agent learn of a change in its tree? Recommended default: through one briefing update in its queue, at most one waiting, with the text built when the typing begins (FR-004). Alternatives: only at the next session start (cheaper, but a lead works with a stale list for hours); or a note added to the agent's next turn by a CLI hook where one exists (fewer typed turns, `claude` only).
- **OD-4:** How long may a persona be? Recommended default: 2,000 characters (FR-006), which keeps the briefing under the 8,192-character limit of a directive with 20 member names. Alternative: 4,000 with fewer listed members.
- **OD-5:** Who may change a persona? Recommended default: the person always, and a definition agent for its own subtree while the agent switch is on, under the rules of 0037 (FR-007). Alternative: the person only.
- **OD-6:** Do templates (0009) carry a persona, and does the Organization view show it? Recommended default: not in this change; a later change adds the persona to templates.
- **OD-7:** Does the briefing list direct members only, or the whole subtree? Recommended default: direct members, at most 20 names (FR-001), and "who am I" and the subtree read for the rest.
- **OD-8:** Does a continued session (resume, wake, or a picked session) get the briefing again? Recommended default: yes for `start instructions`, which cost no turn; for `typed`, only when the given briefing differs from the current one (FR-002).
