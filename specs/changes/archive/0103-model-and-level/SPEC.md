---
status: shipped
shape: full
capability: agent-form
approved_by: Ahmet Çetinkaya
approved_at: 2026-12-23
---

# 0103: Choose the model and the thinking level of an agent

## Intent

The person picks the program of an agent from a list, but must know and type the option and the exact name for its model and its thinking level. A wrong name shows only when the agent starts. The person wants to pick both from lists that show what the installed program offers, and to type a name when the list does not have it. The command stays the one place that says how an agent starts, so what the fields show is what the office passes to the program at each start.

## Context

Checked on 2026-12-23 with the versions in the table.

| Program | Model list | Needs a sign-in for the list | Model at start | Thinking level at start |
|---|---|---|---|---|
| Claude Code (`claude` 2.1.354) | none | - | `--model` with an alias or a full name | `--effort` with low, medium, high, xhigh, max. Not every model has all: an unsupported level drops to a lower one, and an unknown value gives a warning and the default |
| Codex (`codex` 0.177) | `codex debug models`, with the levels and the default level of each model and a mark on hidden models | no | `-m` | `-c model_reasoning_effort=<level>`, per model. A continued session takes the model and the level only when they are passed again. Checked with runs: `-m` wins over `-c model=<m>` in any order, of two `-c` with the same key the last wins, and two `-m` are an error |
| Antigravity CLI (`agy`) | `agy models`, one name with a label per model | yes, else it answers "Please sign in" | `--model` | `--effort` with none, low, medium, high, xhigh, max. It depends on the model |
| Pi (`pi` 1.10) | `pi --list-models` | yes, it lists nothing without a provider login | `--model` with provider and name | `--thinking` with off, minimal, low, medium, high, xhigh, max, or the same word after `:` in the model name; `--thinking` wins over it (read in the program) |
| OpenCode (`opencode` 2.5.1) | `opencode models --standalone`, one provider and name per line, with the providers that the person set up and without levels. Without `--standalone` it leaves a background service running. In a project folder it also runs the plugins of that folder | no | no option in the interactive program, which the office starts. The inline configuration `{"model":"provider/model#variant"}` sets it, checked in a separate run: it merges with the person's own configuration and changes no file. A background service that already runs ignores it; with `--standalone` it applies to each new session. A continued session keeps the model and the level that it began with, also when it began without `--standalone` (checked with runs) | the variant after `#` in the same value |

| Fact today | Source |
|---|---|
| The command field has presets and an arguments box in the new agent form and in the CLI step of the setup wizard. The Settings tab of an agent and the template forms have one plain text field for the command. | 0047/FR-001, 0078/FR-003, 0037/FR-002, 0009/FR-001 |
| New agent, Add lead, Add member, and Create CEO become one form with change 0098. | 0098/FR-002 |
| The arguments of the command are used at each start and at each continue of a session. | 0001/FR-025, 0037/FR-007 |
| The command is locked while the agent runs or sleeps. | 0037/FR-003 |
| The sign-in check before a start is left out for a command with any argument, so also for one with a model. | 0019/FR-010 |

## Terms

| Term | Meaning |
|---|---|
| Program default | The first choice of both fields: the command holds no option for it, so the program decides. |
| Model option, level option | An option in the arguments that sets the model or the thinking level, in one of the spellings of the option table. |
| List command | The fixed command of a preset that prints its models: `codex debug models`, `agy models`, `opencode models --standalone`, or `pi --list-models`. |
| Inline configuration | The environment variable `OPENCODE_CONFIG_CONTENT`: a configuration object that OpenCode merges with the person's own configuration for one run, without a change of any file. |
| Built-in list | The models of Claude Code that the app itself knows: `fable`, `opus`, `sonnet`, `haiku`, with the date 2026-12-23. |
| Names used before | The model names in the model options of the stored commands of the agents (archived ones included) and the templates of this office whose program is `claude`. |
| Last known list | The newest list that a list command gave since the server started, for the same program and environment. |

| Own model name | A name of the program's own service. It holds only letters, digits, `-`, and `.`; for `claude`, `[1m]` may follow at the end. For `claude` it is `default`, `best`, `fable`, `opus`, `sonnet`, `haiku`, or `opusplan`, or starts with `claude-`. For `codex` it starts with `gpt-` or `codex-`. |
| Neutral option | A model option of `claude` or `codex` whose value is an own model name, or a level option of them whose value is one word of letters. |

Option table. `<m>` is a model name and `<l>` a level:

| Preset | Model options that are read | Model option that is written | Level options that are read | Level option that is written |
|---|---|---|---|---|
| Claude Code | `--model <m>`, `--model=<m>` | `--model <m>` | `--effort <l>`, `--effort=<l>` | `--effort <l>` |
| Codex | `-m <m>`, `-m<m>`, `-m=<m>`, `--model <m>`, `--model=<m>`, and the key `model=<m>` as a configuration value | `-m <m>` | the key `model_reasoning_effort=<l>` as a configuration value | `-c model_reasoning_effort=<l>` |
| Antigravity CLI | `--model <m>`, `--model=<m>` | `--model <m>` | `--effort <l>`, `--effort=<l>` | `--effort <l>` |
| Pi | `--model <m>`, `--model=<m>`, each also as `<m>:<l>` | `--model <m>` | `--thinking <l>`, `--thinking=<l>`, and the part `:<l>` of the model option | `--thinking <l>` |
| OpenCode | `--model <m>`, `--model=<m>`, each also as `<m>#<l>` | `--model <m>` | the part `#<l>` of the model option | the part `#<l>` after the model name |

A configuration value of Codex is written after `-c`, `-c=`, `-c` without a space, `--config`, or `--config=`, with or without quotation marks around the value and with or without spaces around its `=`. In a model name of Pi, the part after the last `:` is a level only when it is one of the levels of Pi in Context; else it belongs to the name.

The **option that counts** is the one whose value the program uses: for Codex, an `-m` or `--model` before a key `model`; for Pi, a `--thinking` before a level in the model name; and among options of the same rank, the last one.

The model option of OpenCode is a form of the office: the interactive program has no such option, so the office takes it out at the start and passes it in another way (FR-009).

## User stories

### US1: Pick a model and a thinking level (Priority: P1)

**Why this priority:** it is the wish itself, and with the built-in list it has value without any list command.

**Independent test:** open New agent, pick opus and high for Claude Code, create the agent, and see the command `claude --model opus --effort high`.

- **S1:** Given New agent with Claude Code, When it opens, Then Model and Thinking level show "Program default" and the arguments are empty.
- **S2:** Given S1, When the person picks opus and high, Then the arguments show `--model opus --effort high`, and the create sends `claude --model opus --effort high`.
- **S3:** Given S2, When the person picks Program default in both fields, Then the arguments are empty again.
- **S4:** Given an agent with a chosen model and level, When it starts, and later continues a session, Then the office passes the same model and level both times.
- **S5:** Given OpenCode, When the person picks the model p/m and creates and starts the agent, Then the arguments hold `--model p/m`, the new session uses p/m, and no configuration file of OpenCode changes.
- **S6:** Given Claude Code with a model and a level, When the person picks Codex, Then both options leave the arguments, every other argument stays, and a line says that both fields are back to Program default.

### US2: See the models that the installed program offers (Priority: P1)

**Why this priority:** the names change often, and models of the person's own gateway or provider are known only to the program.

**Independent test:** with a stand-in program that lists three models with different levels, open the Model list, pick one, and see its levels only.

- **S1:** Given Codex, When the person opens the Model list, Then "Asking codex for its models" shows, and then the models that the program lists, without its hidden ones.
- **S2:** Given a Codex model with the levels low and high, When the person opens Thinking level, Then the list has Program default, low, and high, with the default level of the model marked.
- **S3:** Given a program that also lists models of a provider that the person set up for every folder, When the list shows, Then it holds them too, and a line says that models that only a project folder sets up are not in the list and can be typed.
- **S4:** Given a list from 2 minutes ago, When the person opens the Model list in another form with another folder, Then the list shows with its age and no command runs; When the person presses Refresh, Then the program is asked again.
- **S5:** Given an agent with the command `claude --model my-model`, When the person opens the Model list for Claude Code in New agent, Then the list holds the built-in names with their date and, under "Used in this office", my-model.

### US3: Type arguments, and the fields follow (Priority: P1)

**Why this priority:** two places that disagree would start an agent with a model that the person did not see.

**Independent test:** type each spelling of the option table and see the fields change; pick another value and see only that value change.

- **S1:** Given Codex, When the person types `-m m1 -c model_reasoning_effort="high" --search`, Then Model shows m1 and Thinking level shows high; When the person picks low, Then the arguments are `-m m1 -c model_reasoning_effort="low" --search`.
- **S2:** Given the arguments `--model a --model b`, When the person looks at Model, Then it shows b and says that the arguments name the model 2 times; When the person picks c, Then the arguments hold one model option, `--model c`.
- **S3:** Given an open Model list, When the person types a name that is not in it and chooses "Use", Then the arguments hold that name.

### US4: Go on without a list (Priority: P2)

**Why this priority:** a missing sign-in or connection must not stop the person from making an agent.

**Independent test:** with a stand-in program that asks for a sign-in, open the Model list, read the reason, type a name, and create the agent.

- **S1:** Given Antigravity CLI without a sign-in, When the person opens the Model list, Then it says that the program is not signed in and what to do, and offers Program default, a typed name, and Refresh.
- **S2:** Given a last known list and a program that no longer answers, When the person presses Refresh and 10 seconds pass, Then the list says that the program took too long and shows the last known list with its time.

### US5: Change the model of an agent or a template later (Priority: P2)

**Why this priority:** an existing agent needs the same easy choice, but the create comes first.

**Independent test:** change the model of a stopped agent in its Settings tab, start it, and see the new model option at the start.

- **S1:** Given a stopped agent, When the person opens its Settings tab, Then the command shows with its preset, Model, and Thinking level, and the hint says that a change is used from the next start, also for a continued session.
- **S2:** Given a running or an asleep agent, When the person opens its Settings tab, Then the command, the model, and the level show as text that cannot change, with the reason that 0037/FR-003 gives.
- **S3:** Given the form of an agent template or an entry of a team template, When the person picks a model and saves, Then the template keeps it in its command, and each agent made from it later has it.

## Requirements

### ADDED

- **FR-001** (US1, US5): WHILE the preset is Claude Code, Codex, Antigravity CLI, OpenCode, or Pi, THE SYSTEM SHALL show below the Command preset field a Model field and a Thinking level field, each with "Program default" as its first choice; WHILE the preset is Custom, SHALL show neither; and SHALL show the command with its presets (0047/FR-001 to 0047/FR-006) and these fields in the same way in New agent, Add lead, Add member, and Create CEO (0098/FR-002), in the Settings tab of an agent, in the agent template form, and in each entry of the team template form, and the two fields in the CEO step of the setup wizard (0078/FR-004).
- **FR-002** (US1, US3): WHEN the person picks or types a value in the Model or the Thinking level field, THE SYSTEM SHALL write it into the arguments at once: into the option of that kind that counts (Terms), with its place and its spelling kept, and with every other option of that kind removed; or, WHILE the arguments hold none, as a new option of the option table directly after the program, the model before the level; WHEN the person picks Program default, SHALL remove every option of that kind; WHERE the level is a part of the model name (OpenCode, and Pi with `:<l>`), SHALL keep that part when the person picks another model, and SHALL remove it together with the model; SHALL keep every other word of the arguments as it is typed and leave one space between the words that stay on both sides of a removed option; and SHALL keep the model and the level nowhere else than in the command, so that every start, every new task, every wake, and every continue of a session passes them to the program again, for each of the five programs.
- **FR-003** (US3): WHEN the arguments change by any way, or a form opens with a command, THE SYSTEM SHALL show in the two fields the values that the arguments hold in any spelling of the option table, before a `--` that ends the options, or Program default when they hold none, and SHALL change no argument by this; IF an option is there more than once, THEN SHALL show the one that counts (Terms) and say how many times it is there; IF an option has no value, THEN SHALL say so in the field in place of a value; IF the arguments cannot be read as a command, THEN SHALL say so and turn both fields off until they can; and WHERE the flags of the office additions hold a model or a level option too, SHALL say so at the field and leave the flags as they are.
- **FR-004** (US2, US3): THE SYSTEM SHALL show the Model field as a combobox like the Project field (0047/FR-007, 0047/FR-010) whose list holds a search box, Program default, each offered model with its name and its label where the program gives one, the source and the age or date of the list, and, WHERE the preset has a list command, Refresh and the text "Models that only a project folder sets up are not in this list. Type their names."; WHILE the search box holds text other than spaces, SHALL show only the models whose name or label contains it, ignoring letter case, hide Program default, and offer 'Use "<text>"' unless the text is exactly an offered name; for Claude Code, SHALL offer the built-in list and, under "Used in this office", the names used before that the built-in list does not have, each one once, SHALL store no new record for them, and SHALL read no sign-in data of the program and ask no service for them; SHALL offer no model that the program marks as hidden; SHALL say "not in the list" at the field for a value that a list of the program does not hold, but not for Claude Code, whose list is never complete; and SHALL refuse a typed name, and leave out a listed name, that starts with `-` or holds a space, a quotation mark, a backslash, or a control character, or, WHERE the server runs on Windows, one of the characters `% ! & | < > ^ ( )`, which a start there refuses, with the reason for the typed one.
- **FR-005** (US1, US2): THE SYSTEM SHALL offer in the Thinking level field Program default and, in the order of Context, the levels of the program for Claude Code, Antigravity CLI, and Pi, with the text "Not every model has each level."; for Codex, SHALL offer the levels that the list gives for the chosen model, with the default level of the model marked, or, WHILE the model is Program default or not in the list, each level that at least one listed model has, with the same text; for OpenCode, SHALL offer only Program default, show a level that the model option holds without calling it not in the list, and say "OpenCode does not list its levels. Type one after the model name, as in provider/model#high."; IF the chosen Codex model has no level, or no list of Codex is known, THEN SHALL say so and offer only Program default; and IF the arguments of another program than OpenCode hold a level that is not offered, also after a change of the model, THEN SHALL keep it, show it, and say that it is not in the list.
- **FR-006** (US2): WHEN the person opens the Model list for a preset with a list command, or the Thinking level list for Codex, and the server holds no list for the same program and environment that is at most 5 minutes old, or WHEN the person presses Refresh, THE SYSTEM SHALL run the list command once on the computer of the server, show that it asks, and keep every other part of the form in use meanwhile: a typed name, every other field, the create or the save, and the close of the form; SHALL give one run to every window that asks for the same list at the same time; SHALL run no list command at any other time, also not when a form opens; and SHALL keep a list only in memory and only until the server ends.
- **FR-007** (US2): THE SYSTEM SHALL choose the list command only from the fixed list commands of Terms by the preset, never from text that a person, an agent, or a file gives; SHALL find its program as the start of an agent finds it, but never in the working folder; SHALL run it without input and without a terminal, always in the person's home folder and never in the folder of a project or an agent, so that it reads and runs no file of such a folder because the person opened a list, with the login environment (0001/FR-020) and, only in the Settings tab of an agent, the saved environment variables of its office additions; SHALL give it no argument or flag of the agent, no startup prompt, no value of the secret store (0026), no office token, and no agent-call credential (0002), and hide the private folder from it as from a session (0080/FR-002), and, where that fails for the run or cannot be checked now, SHALL NOT run it; SHALL end, after the list command ended, what is left of its process group or, on Windows, of its process tree, with the known limit of A17; SHALL read at most 4 MiB of its output; SHALL show, store, record, or log nothing of the output but the names, labels, levels, and marks of its models; and SHALL accept the request for a list only from a window of the person.
- **FR-008** (US4): IF the list command gives no list, THEN THE SYSTEM SHALL say in the list which one of these it is: the program was not found, it is not signed in, it could not reach its service, it took longer than 10 seconds, it ended with an error, it lists no model, its answer could not be read, or the office could not hide its private folder from it and so did not run it; SHALL say for a missing sign-in, and for Pi also when it lists no model, in one line why the list is empty and to sign in to the program in the person's own terminal and then press Refresh; SHALL end a command that takes longer than 10 seconds together with its process group or, on Windows, its process tree, with the known limit of A17; SHALL show the last known list with its time WHERE there is one; SHALL keep Program default, a typed name, and Refresh; SHALL NOT keep the failure, so that the next opening asks again; and SHALL NOT let the failure, or a model or a level that is in no list, stop a create, a save, or a start.
- **FR-009** (US1): WHEN an agent whose command has the program `opencode` as its first word and a model option in its arguments starts the interactive program, for a new or a continued session, THE SYSTEM SHALL take every model option out of the arguments of that run, pass the value of the last one, with its level, as the model of the inline configuration, and add `--standalone`; SHALL treat that run as one with its own server for the name of a task session (0052/FR-007), so that the office does not wait for a title; SHALL change nothing in the stored command; SHALL say at the Model field that it sets the model of a new session, that a continued session keeps the model and the level that it began with, and that an agent of OpenCode's own configuration with a model of its own keeps that model; WHERE the environment of the agent (its office additions or the login environment) already holds an inline configuration, SHALL set only its model for that run, keep every other part of it and the saved value as they are, and, WHERE the office additions hold it with a model, say at the Model field that the model of the command is used in place of that one; and IF that inline configuration cannot be read as OpenCode reads it (a JSON object, in which comments and trailing commas are allowed), THEN SHALL start nothing and give a reason that names the variable and never its value.

### MODIFIED

- **0047/US1/S3** (US1): Given the arguments `--x --model m1` with Claude Code, when the person picks Codex, then `--x` stays, the model option leaves, and a create sends `codex --x`. (modified by 0103)
- **0047/FR-004** (US1): WHEN the person picks a preset other than Custom, THE SYSTEM SHALL put the program of that preset before the current arguments, where, coming from Custom, the arguments are the command without its first word, and, coming from another preset, the arguments are the current ones without the model options and the level options that the option table of 0103 reads for the preset that the person leaves, and SHALL say that both fields are back to Program default WHEN it removed one; WHEN the person picks Custom, THE SYSTEM SHALL show the current full command as one editable text. (modified by 0103)
- **0078/FR-004** (US1): THE SYSTEM SHALL show in the CEO step a name field (default "CEO"), the working folder with the folder picker of 0041, the command of the CLI step as fixed text with the two fields of 0103/FR-001 under it, which change only the command of the CEO and neither the command nor the check result of the CLI step, and the choice "Start the CEO when setup ends" on by default; WHEN the person goes on, THE SYSTEM SHALL create the CEO with the same checks, refusal messages, and results as the new agent form (0037/FR-004, 0040/FR-004) and no briefing text of its own (its briefing is built as 0068 and 0073 say, with the CEO guide that applies); SHALL show under the start choice, as text, that the CEO may create and change projects, teams, and agents on its own while the setting "Agents may change the office structure" (0074/FR-006) is on, whether that setting is on or off now, and that the person turns it off in the Safety group of Settings; WHERE the office already has a CEO, THE SYSTEM SHALL show that CEO and offer no second CEO; and WHEN the person ends the setup with "Open the Office view" (FR-007) and the choice is on, THE SYSTEM SHALL start the CEO as any start (0001/FR-004, 0019/FR-001), and, IF that start fails, THE SYSTEM SHALL still end the setup, show the Office view, and show the agent as failed with its reason. (modified by 0103)
- **0001/FR-020** (US1, US2): THE SYSTEM SHALL start each agent CLI with the user's own home folder, login environment, and CLI configuration, changed only by that agent's office additions and, for `claude`, by the office settings file of 0024/FR-001, which only adds the status hooks, for `pi`, by the one environment value that turns on its status reports (0053/FR-005), and, for `codex`, by the status options of 0057/FR-001, which only add the status hooks and their trust for that run, and, for `opencode` with a model option in its command, by the environment value and the option of 0103/FR-009, which only set the model of that run and give it a server of its own. (modified by 0024, 0053, 0057, and 0103)
- **0019/FR-010** (US1): IF the agent's command has an argument that is not part of a neutral option (0103 Terms), OR the office additions hold flags, OR a sign-in key variable of the CLI (0019/A11) is set in the office additions or the login environment, THEN THE SYSTEM SHALL run no status command for that start and SHALL start the CLI as if no status command were known; WHERE the command has only neutral options, SHALL run the same status command as for a command without arguments and SHALL pass none of these options to it; and WHEN that status command answers "not signed in", SHALL add to the not-signed-in reason (0019/FR-007) that the answer can be wrong when the program takes its provider or its key from its own settings, and that the office does not ask when the command has another argument, with an example for the program. (modified by 0103)
- **0019/SC-009** (US1): With a test status command that always says not signed in, 0 of 9 starts are refused when the agent's command has an argument that is not part of a neutral option (3), the office additions hold a flag (3), or a sign-in key variable is set (3), and each of them starts its CLI. (modified by 0103)

### PRESERVED

- **PB-1:** The server takes the command as one text, and the create, the save, and the templates get no new field (0047/PB-1). A command that names an unknown model or level is kept and started as today, and the program's own message shows in the terminal.
- **PB-2:** Opening a form or a Settings tab changes no command, also not one with a repeated option or another spelling (0066/PB-2).
- **PB-3:** The command stays locked while an agent is `starting`, `working`, `waiting for input`, or `asleep`, with the same reason, the same refusal, and the person's unsaved values beside it (0037/FR-003). A change of the model or the level is a change of the command, also for 0037/FR-005, 0037/FR-008, and 0037/FR-009.
- **PB-4:** An earlier session can still be continued after a change of the arguments alone (0037, Edge cases), and the office then passes the model and the level of the command. An `opencode` agent without a model option in its command starts as today, with no inline configuration and no `--standalone` from the office.
- **PB-5:** The office writes nothing into the configuration of a program (0001/FR-021), asks no provider itself, and sends no key and no office data (0001/FR-005).
- **PB-6:** A CEO or a lead that creates or changes an agent sends a command, as today (0002/FR-008, 0037/FR-008).
- **PB-7:** The CLI step of the setup wizard keeps its presets, its arguments box, and its check, and shows no Model and no Thinking level field (0078/FR-003).
- **PB-8:** A command without arguments is checked, refused, and started as today, with the same reason text (0019/FR-001, 0019/FR-002, 0019/FR-007).

## User experience

**Flow:** the person picks the preset, opens Model, searches or scrolls, picks a model, then picks a level, and sees both in the arguments box above. Or the person types arguments, and the fields follow with each change.

```text
Command
[claude | --model opus --effort high                 ]
The program stays claude. Add arguments and flags after it.
Command preset
[Claude Code                                        v]
Model
[opus                                               v]
Thinking level
[high                                               v]
Not every model has each level.

The open Model list of Codex:        The list of agy without a sign-in:
+----------------------------------+ +----------------------------------+
| [Search or type a name         ] | | [Search or type a name         ] |
| Program default                  | | Program default                  |
| model-a    Model A      chosen   | |----------------------------------|
| model-b    Model B               | | agy is not signed in. Sign in to |
|----------------------------------| | it in your own terminal, then    |
| From codex, 2 minutes ago        | | press Refresh.                   |
| Models that only a project       | | [Refresh]                        |
| folder sets up are not in this   | |                                  |
| list. Type their names.          | |                                  |
| [Refresh]                        | |                                  |
+----------------------------------+ +----------------------------------+

The Settings tab while the agent runs:
Command          claude --model opus --effort high
Model            opus
Thinking level   high
(the reason of 0037/FR-003)
```

| State | What the person sees | Covered by |
|---|---|---|
| Default | "Program default" in both fields. | US1/S1 |
| Chosen | The value in the field and the option in the arguments. | US1/S2, FR-002 |
| Asking | "Asking codex for its models" in the list; the search box takes a typed name. | FR-006 |
| List | The models, where the list comes from, and its age. Claude Code: "Built-in list of 2026-12-23", then "Used in this office" WHEN there are such names. | FR-004 |
| No match | "No model matches." and the Use action. | FR-004 |
| No list | The reason, and the last known list with its time if there is one. | FR-008 |
| Not in the list | The value with the text "not in the list". | FR-004, FR-005 |
| Repeated, without a value, or unreadable | The text of FR-003 at the field. | FR-003 |
| Preset changed | "Model and thinking level are back to Program default.", only when an option was removed. | US1/S6, 0047/FR-004 |
| OpenCode | Both fields. Thinking level offers Program default and the text on how to type a level. The hint of the Model field: "Sets the model of a new session. A continued session keeps the model it began with. An agent with its own model in OpenCode's settings keeps that one." | FR-005, FR-009 |
| No fields | Custom: the whole command as one text. | FR-001 |
| Stopped agent | The hint "Used from the next start, also for a continued session."; for OpenCode, "Used from the next new session." and the hint above. | US5/S1 |
| Running or asleep agent | The values as text, with the reason. | US5/S2, PB-3 |

**Accessibility:** the fields have the names "Model" and "Thinking level", the search box of the Model list has the name "Search models", and each text at a field is read as its description. The list opens, searches, chooses, refreshes, and closes with the keyboard alone; Escape closes only the list, and the focus returns to the field. After Refresh the focus stays on Refresh while the program is asked and when the answer shows. The end of an ask, a failure, and the reset by a preset change are announced without moving the focus. No state is shown by color alone.

## Success criteria

- **SC-001:** For Claude Code, Codex, Antigravity CLI, and Pi, picking a model and a level gives exactly the two written options of the option table (4 of 4); for OpenCode, typing `p/m#high` as the model gives `--model p/m#high` and shows p/m and high (1 of 1); and picking Program default in both fields gives back the arguments from before (5 of 5).
- **SC-002:** For each preset and each read spelling of the option table, the field shows the value, and picking another value changes only that value in the arguments, with a second, unknown option left as typed (100% of the spellings). For `-c model=a -m b`, `-m b -c model=a`, and `--thinking low --model p/m:high`, the fields show b, b, and low, and a pick leaves one option of that kind (3 of 3).
- **SC-003:** With stand-in programs, the start and the continue of a session get the same model and level for each of the 5 presets (10 of 10): as options, and for OpenCode in the inline configuration.
- **SC-004:** Opening each form of FR-001 without opening a list runs 0 list commands; 2 openings within 5 minutes run 1; 2 windows that open the list at the same moment run 1; Refresh runs 1 more.
- **SC-005:** For each of the 8 failures of FR-008, the list shows the right reason within 11 seconds, and an agent with a typed model name is created (8 of 8); while a stand-in program gives no answer, the person types a name and creates the agent before the 10 seconds end (1 of 1); 1 second after a time limit, and 1 second after a list command that gave a list and left a background process in its group, 0 processes of the list command run (2 of 2; on Windows, the time limit alone, 1 of 1).
- **SC-006:** A stand-in program that writes down what it gets sees 0 values of the secret store, 0 office tokens, 0 agent-call credentials, and 0 arguments of the agent; a program with the same name in the chosen folder, and a plugin file of that folder that the stand-in would run from its current folder, are run 0 times, for a new agent and for an existing one; and a request that names another program, one that names a path, one that names arguments, and one of an agent are refused (4 of 4).
- **SC-007:** The two fields show and work in New agent, Add lead, Add member, Create CEO, the CEO step, the Settings tab, the agent template form, and an entry of the team template form (8 of 8), and for Custom they show in 0 of 8.
- **SC-008:** A model with two levels in a stand-in Codex list offers exactly Program default and these two, and a model of a person's own provider in a stand-in list is offered (2 of 2). For Claude Code, a name from a stored command of an agent, one of an archived agent, and one of a template are each offered once, and are gone after the agents and the template are deleted (3 of 3).
- **SC-009:** An automated accessibility scan finds 0 serious or critical violations with the list open, asking, failed, and locked (4 of 4), and a person picks a model and a level with the keyboard alone (1 of 1).
- **SC-010:** With a stand-in `opencode` and the command `opencode --model p/m#high --x`, a start and a continue each get `--x` and `--standalone` once, no `--model`, and an inline configuration with the model `p/m#high` (2 of 2); with an inline configuration of the person that holds another model and one more key, the run gets the model of the command and the other key as it was, and the saved value stays (1 of 1); with one that is not a configuration object, nothing starts and the reason names the variable and not its value (1 of 1); with one that holds a comment and a trailing comma, the start works (1 of 1); a task session of such a run is recorded as "name not in the CLI" without a title process (1 of 1); and 0 files of the OpenCode configuration change.
- **SC-011:** With a stand-in status command that says not signed in, a start with only neutral options is refused for Claude Code and Codex, in each spelling of the option table (100%), with the reason of 0019/FR-007 and the addition of 0019/FR-010; and the status command gets exactly the arguments that it has for a command without arguments.
- **SC-012:** With a stand-in status command that would say not signed in, 0 status commands run and the program starts for each of these: `codex` with `-c model_provider=gw`, `-m gpt-5.5 -c model_provider=gw`, `-m gpt-5.5 -p work`, `-m gpt-5.5 --oss`, and `-m gw/model`; `claude` with `--model opus --settings file`, `--model us.anthropic.claude-opus-4-8`, and `--model my-gateway-model` (8 of 8). In the CLI step of the setup wizard, `claude --model opus` is checked, and `claude --model my-gateway-model` shows "Found, sign-in cannot be checked" (2 of 2).

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The arguments are empty or only spaces. | Empty | Both fields show Program default. |
| The search text is only spaces. | Empty | The whole list shows, and no Use action. |
| `--model` stands last, stands before another option, or is `--model=`. | Invalid | The field says that the option has no name. A pick gives the option its value; Program default removes it. |
| A quotation mark in the arguments is not closed. | Invalid | Both fields are off with the reason (FR-003). The save is refused as today (0037/FR-004). |
| A model option stands after `--`. | Boundary | It is text for the program and is not read. A new option is written directly after the program. |
| The arguments box starts with the program again, as in a pasted `claude --x`. | Boundary | That word counts as the program (0047/FR-003), so a new option is written after it. |
| The person types a Claude Code option under Codex, such as `--effort high`. | Boundary | It is not in the row of Codex, so it stays an argument, and the field stays at Program default. |
| Codex gets `-c` with another key. | Boundary | It is not read and not changed. |
| The person comes from Custom with `my-cli --model m1` to Codex. | Boundary | The arguments stay (0047/FR-004), and Model shows m1. |
| The person picks Custom while a model is chosen. | Boundary | The full command stays with its options, and the fields go away. |
| The arguments change while the list is asked. | Concurrent | The newest arguments count, and the list that arrives changes none of them. |
| The person changes the preset while the list is asked. | Concurrent | Only the answer for the current preset shows. |
| The person changes the folder. | Boundary | The list stays, because it does not depend on the folder. |
| Only a file of the project folder sets up a provider. | Boundary | Its models are not in the list. The list says so, and a typed name works at the start. The field may say "not in the list". |
| The arguments of Pi hold `--provider` too. | Boundary | It stays as typed. The program says in the terminal when it does not fit the picked model. |
| The model name of Pi ends in `:` and a word that is no level, such as `free`. | Boundary | The word is a part of the name. |
| The agent starts while the person has an unsaved model. | Concurrent | The fields lock with the unsaved value beside them (0037/FR-003). |
| An agent has a pending own change of its command. | Concurrent | The fields show the current command, and the pending change shows as today (0074/FR-004). |
| An agent of Claude Code, Codex, or OpenCode starts with a model that does not exist. | Invalid | The start works, and what the program shows in the terminal is its own; OpenCode may show no error and give no answer. The office adds no message at the start; "not in the list" at the field is the warning. |
| An agent of Antigravity CLI or Pi starts with a model that does not exist. | Invalid | The program may end at once with an error. The terminal keeps its message, and the agent shows the status that any program that ends with an error gives today. |
| The person continues an OpenCode session after a change of the model. | Boundary | The office passes the new model, and the session keeps the model and the level that it began with. The hint of the Model field says so. A new session gets the new model. |
| The configuration of OpenCode gives its own agent, such as `build`, a model. | Boundary | OpenCode uses that model in place of the one of the command (checked with a run). The hint of the Model field says so, and the office changes no such setting. |
| The arguments of OpenCode hold `--standalone` already. | Boundary | It is passed once. |
| The arguments of OpenCode name a server with `--server`. | Boundary | A run cannot have a server of its own and use that one. The office adds no `--standalone`, passes the inline configuration, and says at the field that the named server may ignore the model. |
| The arguments of OpenCode start a subcommand, such as `run`. | Boundary | The office passes the arguments as typed, the model option too, and adds nothing. |
| OpenCode has a level without a model, `--model #high`, or an empty level, `p/m#`. | Invalid | The field says that the option has no name or the level no value, as FR-003 does. A start passes no inline configuration for the first and only the model for the second. |
| An OpenCode agent with a model gets a task session with a name. | Boundary | No other process reaches the session of a run with `--standalone`, so the name stays in the office only, at once, with the record of 0052/FR-007. |
| `codex` has a provider of its own in its configuration, or `claude` a gateway in the settings of a trusted project, and the command has only neutral options. | Failure | The status command can say "not signed in" although the program works. The start is refused, as the same command without options is today, and the reason names the way out: another argument, or a sign-in key variable. |
| The model option has a name of a gateway or another provider. | Boundary | No status command runs, and the start works as today. |
| An agent asks the office for a list. | Unauthorized | Refused as every request outside its allowlist (0002). |
| The window has no connection to the server. | Failure | The list says so. Program default, the built-in list, and a typed name stay. |
| The output is over 4 MiB, or a part of it cannot be read. | Failure | Over 4 MiB: "could not be read". A single model that cannot be read is left out, and the others show. |
| The person goes back to the CLI step and changes the command. | Boundary | The CEO step starts again from the new command, without the earlier model and level. |

## Assumptions

- **A1:** This change ships after 0098, because Add lead, Add member, and Create CEO have the command field only then.
- **A2:** 10 seconds, 5 minutes, and 4 MiB are fixed values without a setting.
- **A3:** A list command runs only when the person opens a list or presses Refresh, so opening a form never runs a program.
- **A4:** The list command gets the environment variables of the office additions only for an existing agent, because the person gave them to that agent and its start uses them (as the status command of 0019/FR-006 does). A list got with them is not shown for another environment.
- **A5:** A list command is a question to a program on the person's computer. It gets no action record entry. The program itself may ask its service, as it does in the person's own terminal, and what it writes into its own folders is its own work.
- **A6:** A change of preset removes the model and the level, because their names belong to one program and an unknown option can stop the start of another. This changes one scenario of 0047.
- **A7:** An option that is there more than once shows the value that counts (Terms). A program that refuses a repeated option says so in the terminal.
- **A8:** The office does not know every option of every program. A word that looks like a model option but is the value of another option is read as a model option.
- **A9:** A model of the program's own service and a level do not change the sign-in, so the sign-in check runs for such a command (0019/FR-010). Another model name can belong to a gateway, and then the status command can say "not signed in" although the program works, so the check stays off for it, as today. The list of own model names changes only with a new version of the app; a new name that it does not cover only turns the check off. The flags of the office additions still leave the check out, also when they hold only a model. The check of the CLI step of the wizard follows the same rule (0078/FR-003).
- **A10:** The built-in list and the levels of Claude Code, Antigravity CLI, and Pi change only with a new version of the app. A newer model name can be typed at once, and a newer level can be typed in the arguments.
- **A11:** The fields use the names of the program as they are, without translation or another spelling.
- **A12:** OpenCode does not list the levels (variants) of a model, and they differ by model. A fixed common set would offer levels that a model may not have, so the Thinking level field offers only Program default, and the person types a level after the model name. The office cannot check it.
- **A13:** A run with `--standalone` is needed because a background service that already runs ignores the inline configuration. The price is that OpenCode cannot show the office's name of a task session (0052/FR-007). Only an agent with a model in its command pays it.
- **A14:** Checked on 2026-12-23 with OpenCode 2.5.1, its interactive program, a stand-in model service, and no network: a session begun with one model and level and continued with another inline configuration asked for the first model and level; a session begun through the background service was continued by a run with `--standalone` and kept its model; a new session took the model and the level of the inline configuration, also over a model in a project file, but not over a model that a project file gave to the agent `build`.
- **A15:** A start with an unreadable inline configuration is refused, because a start without the chosen model would differ from what the field shows, and an overwrite would lose what the person set.
- **A16:** The names used before in this office are read again each time the list opens. A name leaves the list when no agent and no template has it any more. Archived agents count.
- **A17:** Known limit: where the office cannot hide the private folder from a session (0080/FR-002), a process that left the group of the list command can survive its end. On Windows, a process whose parent already ended can survive too. On Linux, where the hiding works, nothing survives. The status command of 0019 has the same limit.

## Out of scope

- A request with which a CEO or a lead reads the list. An agent can run the list command of the program in its own session.
- Any write to a configuration file of OpenCode (0001/FR-021), and a change of the model that OpenCode stored in an earlier session.
- A list of the levels of an OpenCode model, until the program lists them.
- Fields for Custom, also for a known program such as `gemini` or a program with a path. The person types the command as today.
- The command of a new-temp schedule, which keeps its plain text field (0034/FR-008).
- A change of the model inside a running session.
- A check at save that the model or the level exists.
- Prices, limits, or advice on which model to choose.
- Split: proposed "fields that write the command" (FR-001 to FR-005, FR-009) and "lists that the program gives" (FR-006 to FR-008); kept as one, because the request was for one change and all 9 new requirements serve the same two fields. It is delivered in two pull requests in that order, both in one release. Between them, a preset with a list command offers Program default and a typed name.

## Deviations

- 2026-12-23 — FR-007: "SHALL leave no process of it running after it ended;" → amended: Windows and a system without the hiding do not give this for every process, and a requirement says what is true. Decided on the owner's behalf.
- 2026-12-23 — FR-008: "SHALL end a command that takes longer than 10 seconds together with every process that it started;" → amended: the same reason. Decided on the owner's behalf.
- 2026-12-23 — FR-007 and FR-008: a list command that cannot run hidden does not run, and the list says so → added: the first text did not say what happens when the hiding fails, and a run that is not hidden would leave no record (0080/FR-010). Decided on the owner's behalf.
- 2026-12-23 — SC-005: "1 second after a time limit, and 1 second after a list command that gave a list and left a background process, 0 processes of the list command run (2 of 2)." → amended: it follows FR-007 and FR-008. Decided on the owner's behalf.
- 2026-12-23 — 0019/FR-010: "IF the agent's command has an argument that is not a model option or a level option of its program in the option table of 0103, OR the office additions hold flags, OR a sign-in key variable of the CLI (0019/A11) is set in the office additions or the login environment, THEN THE SYSTEM SHALL run no status command for that start and SHALL start the CLI as if no status command were known; and WHERE the arguments of the command are only such options, each with a value, SHALL run the status command as for a command without arguments and SHALL NOT pass these options to it. (modified by 0103)" → amended: a gateway or a provider in the program's own settings works while the status command says "not logged in", and such agents have a model in their command today. Decided on the owner's behalf.
- 2026-12-23 — 0019/SC-009: "With a test status command that always says not signed in, 0 of 9 starts are refused when the agent's command has an argument other than a model option or a level option (3), the office additions hold a flag (3), or a sign-in key variable is set (3), and each of them starts its CLI. (modified by 0103)" → amended: it follows 0019/FR-010. Decided on the owner's behalf.
- 2026-12-23 — SC-011: "With a stand-in status command that says not signed in, a start with only a model and a level is refused with the reason of 0019/FR-007 for Claude Code and Codex, in each spelling of the option table (100%), and the status command gets 0 of these options; with one more argument, a flag of the office additions, or a key variable, 0 of 6 starts are refused." → amended, with SC-012 and PB-8 added: they follow 0019/FR-010. Decided on the owner's behalf.
