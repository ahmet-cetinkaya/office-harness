---
status: approved
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-23
shape: full
capability: agent-briefing
supersedes: 0068/FR-001, 0068/FR-004, 0068/FR-009, 0079/FR-002, 0049/FR-001
---

# 0099: The language that agents use with the person

## Intent

An agent answers in the language that it guesses: often English, because the texts of the office are English. The owner wants every agent to keep talking to the person in the language of the app. The app has only English texts and no language choice today, so the person needs a choice of its own. After this change each briefing names the language, and the default is the language of the person's system.

## Terms

| Term | Meaning |
|---|---|
| System language | The first language that the desktop window reports for the system of the person, for example Turkish. |
| Language choice | What the person picked in the "Agent language" card: "System language", or one language of the list. |
| Agent language | The language that applies: the picked one, or the system language. There is none while the choice is "System language" and the system language is not known or not in the list. |

## User stories

### US1: Agents talk to me in my language (Priority: P1)

Why this priority: it is the owner's wish and gives the whole value without any setting to change.

Independent test: on a system in Turkish, start a new agent and read its briefing in the Details tab.

1. Given a system in Turkish and no choice made, When an agent starts, Then its briefing tells it to talk to the person in Turkish.
2. Given an agent with a custom system prompt, When it starts, Then its briefing holds the same line.

### US2: I pick another language (Priority: P2)

Why this priority: some people work on an English system and want another language, or the other way round.

Independent test: pick German in Settings while one agent runs and one is stopped.

1. Given a running agent, When the person saves German, Then the agent gets one briefing update that names German.
2. Given a stopped agent, When the person saves German, Then its next start names German.
3. Given a picked language, When the person saves "System language", Then the briefings name the system language again.

## Requirements

### ADDED

- **0099/FR-001** (US1): THE SYSTEM SHALL use "System language" as the language choice until the person saves another one, and SHALL keep the choice across restarts of the app and of the background server. WHEN the desktop window connects, THE SYSTEM SHALL learn the system language from it and keep it for the starts that happen with no window open. WHEN the window knows the system language and it is not in the list, THE SYSTEM SHALL forget the earlier one, so that there is no agent language while the choice is "System language"; WHEN the window cannot tell it, THE SYSTEM SHALL keep the earlier one. THE SYSTEM SHALL lose no saved setting when two settings are saved at the same time. THE SYSTEM SHALL match a system language with a region to the language of the list (for example "tr-TR" to Turkish); Chinese keeps its two scripts and Portuguese its two forms apart.
- **0099/FR-002** (US1): WHILE there is an agent language, THE SYSTEM SHALL put one language line into the office facts of every briefing, directly after the names of the environment variables: "Language: talk to the person in <language>: in your replies here, and in your questions and reports for the person. If the person asks for another language, use that one. For code, commit messages, and documents, follow the rules of the project." WHILE there is none, THE SYSTEM SHALL add no language line.
- **0099/FR-003** (US2): THE SYSTEM SHALL show an "Agent language" card in the Agents group of Settings, after the CEO guide, with a list that has "System language" first and then each language by its own name and its English name, the agent language in use as text, and the note "Each running agent gets a briefing update, which takes one turn of it." THE SYSTEM SHALL change the choice only at Save, and SHALL turn Save off while the choice is the saved one.
- **0099/FR-004** (US2): THE SYSTEM SHALL accept only a language of its own list, or none, for the choice and for the reported system language, SHALL refuse any other value, name the setting, and keep the earlier one, and SHALL let only the person's window read or change the two: IF an agent asks for one of them through the agent channel, THEN THE SYSTEM SHALL refuse the request and record the refusal (0002/FR-009).

### MODIFIED

- **0068/FR-001** (US1): WHEN the office gives an agent a briefing, THE SYSTEM SHALL build it from the current tree and definition and include, in this order: the agent's system prompt (0079/FR-001); then the office facts, which are the agent's name, role (CEO, team lead, member, "temp" for a temp, and "no role" for an agent without a role), team ("no team" when it has none) and project; its lead's name and role, or that its lead is the person; the names and roles of its direct members, at most 20, and "and <k> more" after them, or that it has no members and cannot send directives; that the office channel is the only path to other agents of the office; the call helper and the request names, with one example each, to ask who it is and who it can reach (FR-008), to read the state of its subtree, to send a directive to a descendant, and to send a report to its lead or to the person; the names of the environment variables that the call helper reads, never their values; and the language line of 0099/FR-002; and last its persona when it has one; SHALL show each name of an agent, team, and project, the system prompt, and the persona in visible form (0015/FR-003); THE SYSTEM SHALL NOT put a call credential, a hook secret, or the value of an environment variable of the office additions into a briefing, SHALL replace each stored secret value in it as 0026/FR-012 does, and SHALL keep a briefing at most 8,192 characters long under FR-009, with the system prompt counted in. (modified by 0073, 0079, 0099)
- **0068/FR-004** (US3, US1): WHEN, while an agent runs with a briefing way other than `none`, a change makes its current briefing differ from its given briefing (its name, role, team, project, persona, or system prompt (its custom text, or the default text of its role); its lead, or its lead's name or role; a direct member added, moved out, archived, restored, deleted, or renamed, or a direct member's role; or the agent language of 0099), THE SYSTEM SHALL put one briefing update into its queue within 2 seconds, or keep the one that waits there, so that at most one briefing update waits per agent; SHALL type as its text the briefing in visible form as it is when the typing begins; SHALL type no briefing update when that text equals the given briefing; SHALL put no briefing update into the queue of an agent that does not run, is asleep, or has the way `none`; and SHALL treat a change of a member's status as no change. (modified by 0073, 0079, 0099)
- **0068/FR-009** (US1): WHEN the briefing that FR-001 builds, after the replacement of secret values, passes 8,192 characters, THE SYSTEM SHALL cut parts in this order and stop as soon as the briefing, with the note of this requirement, fits: first the listed names of direct members, one at a time from the end of the list, each counted in "and <k> more"; then the example of each request, keeping the request names; then the end of the persona, down to no persona; then the end of the system prompt, down to no system prompt; THE SYSTEM SHALL never cut the agent's name, role, team, or project, its lead, the number of its direct members, whether it may send directives, the office channel rule, the rule about the CLI's own messaging, the call helper, the request names, the names of the environment variables, or the language line; and SHALL end a shortened briefing with the note "This briefing was shortened (<cut parts>). Ask the office who you are for the rest.", where the cut parts are "member names", "request examples", "persona", and "system prompt" as they apply. (modified by 0073, 0079, 0099)
- **0079/FR-002** (US1): THE SYSTEM SHALL generate the office facts of each briefing from the current tree and definition and the agent language, SHALL put them into every briefing whatever the system prompt says and whether Expert mode is on or off for the agent, and SHALL NOT let the person or an agent edit, hide, or remove any of them; the office facts are the parts of 0068/FR-001 that its text names between the system prompt and the persona (the agent's name, role, team, and project; its lead; its direct members; that the office channel is the only path to other agents; the call helper and the request names with one example each; the names of the environment variables), the language line of 0099/FR-002, and the rule about the CLI's own messaging of 0068/FR-003. (modified by 0099)
- **0049/FR-001** The Settings view shows five groups in this order, each with a level-2 heading and a one-line description under it: "Safety" with the content of 0049/FR-011; "Agents" with Setup guide, CEO guide, Agent language, Idle sleep, Status from CLI hooks, and Worktree dependencies; "Editor and terminal" with Code editor, Terminal appearance, and Shortcuts; "Appearance", described as "Light or dark, the light of the office, and the colors of the app icon and the window.", with Theme, Office light, and App icon color; "Security" with Secrets and Office token. Each card keeps its title, summary, "Read more" text, and field labels, unless a requirement of 0049 or of a later change changes them. (modified by 0071, 0083, 0073, 0092, 0078, 0099)

### PRESERVED

- **0099/PB-1:** The briefing ways, the rule of one waiting update for each agent, and the conditions under which an update is typed stay as they are (0068/FR-002, 0068/FR-004).
- **0099/PB-2:** The system prompt, the CEO guide, and the persona stay as the person wrote them; no text of the person is translated or changed.
- **0099/PB-3:** The texts of the app, the office requests, and the refusals stay English.
- **0099/PB-4:** An agent whose briefing way is `none` gets no language line (0079/FR-001).
- **0099/PB-5:** A briefing has at most 8,192 characters and is cut in the order of 0068/FR-009.

## User experience

The person opens Settings, Agents, "Agent language", picks a language, and presses Save.

| State | What shows |
|---|---|
| Loading | "Loading the agent language." |
| Normal | The list, "Agents talk to you in Turkish.", the note of FR-003, and Save. |
| System language not in the list, or not known | "Your system language is not in the list, so agents get no language. Pick one.", as text, with the list. |
| Saved | "The agent language was saved." |
| Failure | The shared failure message with the reason; the pick stays in the list. |

The card uses the shared select field with its label. Each state is text and not color alone, and the saved text and a failure reach a screen reader (0033/PB-5).

## Key entities

- **Language choice:** one for the office; "System language" or one language of the list.
- **System language:** one for the office; the last one that a window reported.
- **Language list:** fixed in the app, 30 languages, each with a tag, its own name, and its English name. The briefing uses the English name.

## Success criteria

- **0099/SC-001:** With a system in Turkish and no choice made, the briefings of 5 of 5 new agents (CEO, team lead, member, temp, and an agent with a custom system prompt) hold the language line with "Turkish" once.
- **0099/SC-002:** After a save of German, 1 of 1 running agent gets exactly 1 briefing update, within the 2 seconds of 0068/FR-004, and 1 of 1 stopped agent gets the line at its next start.
- **0099/SC-003:** A save of the choice that is in use, and a window that reports the same system language again, cause 0 briefing updates.
- **0099/SC-004:** With a system language that is not in the list and no choice made, 0 briefings hold a language line, and the card says so.
- **0099/SC-005:** Of 3 bad values (an unknown tag, a text with a line break, a text of 1,000 characters), 3 of 3 are refused for the choice and for the system language, and both stay (6 of 6); a request of an agent for each of the two is refused and recorded (2 of 2).
- **0099/SC-006:** A briefing that is cut at each stop of 0068/SC-009 holds the whole language line (5 of 5).
- **0099/SC-007:** In the built app, a pick and a save change the briefing in the Details tab of a running agent with no reload (1 of 1).
- **0099/SC-008:** With one real signed-in agent and Turkish set, the owner asks one question in English about the project, and the answer is in Turkish, while a commit message that the agent writes follows the project (1 of 1). The owner runs this check.
- **0099/SC-009:** Of 100 pairs of saves at the same time, one of the choice and one of another setting, 100 of 100 keep both values.

## Edge cases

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

## Assumptions

- **A1:** The first start after the update changes the briefing of every agent, also on an English system. A continued session gets it typed, which takes one turn; an agent that started before the first window reported can take a second one. The changelog says so.
- **A2:** The model follows the line. The office cannot check the language of an answer.
- **A3:** English is a normal language of the list: on an English system the line names English, so every agent has the same rule.
- **A4:** Directives and reports between agents may be in any language; the person reads them, but the owner asked for the talk with the person.
- **A5:** When the app gets translations, "System language" becomes "Language of the app". That is a change of its own.

## Out of scope

- Translations of the app, of the office texts, and of the default system prompts.
- A language for one agent, team, or project. The person can write it into the persona.
- How a briefing reaches a program (as a start setting or typed). It stays as today.
