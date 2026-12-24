---
status: completed
approved_by: Ahmet Çetinkaya
approved_at: 2026-12-23
spec: specs/changes/archive/0103-model-and-level/SPEC.md
commits: per-task
---

# Plan: Choose the model and the thinking level of an agent (0103)

## Summary

The command stays one text. First the office learns to read and write the two options in it, on the server and in the app, from one shared table of cases. Then OpenCode gets the model at its start, the sign-in check runs again for a command with only these options, and the two fields show in every form. That is pull request A, and it has value alone. Pull request B adds the server request that asks a program for its models, and the lists in the fields.

**Effort:** medium, two PRs in one release, A in four commits and B in three. **Main risks:** the reader of the options exists twice (Rust for the start, TypeScript for the form), so one file of cases tests both (D1); and a list command is a new way to start a program, so it has its own security task (T5).

## Context (paths found)

- **Command text:** `split_command`, `program_stem`, and `passes_option` in `src/modules/agent/domain/src/services/command_line.rs`; the app has `composeCommand`, `argumentsOf`, and `presetOfCommand` in `src/apps/desktop/src/modules/agent/models/command-preset.ts`.
- **Start:** `build_launch` in `session_launcher.rs` prepares the environment with `terminals.prepare`, then asks the adapter for the arguments. `opencode.rs` builds `--session <id>` with `command_builder.rs`. A reason in `PrepareError::NotStartable` stores a session that never ran.
- **Task name:** `session_titler.rs` gives up at once only when the stored command holds `--standalone`. `session_presence.rs` passes only `--standalone` and `--server` on, so a model option never reaches those processes.
- **Sign-in check:** `sign_in_checker.rs` and `cli_check.rs` each test `fixed_arguments.is_empty()`.
- **Helper processes:** `status_command_bridge.rs` finds a program as a start does, drops the variables of the office, and names the home folder; `bounded_child.rs` has the time limit, the output limit, and the end of the process group. `session_confinement.rs` starts a session through the shim, whose own process space ends every process in it.
- **Windows:** `npm_shim.rs` and `batch_script_rules.rs` in the terminal module; `pty_host.rs` uses both.
- **Requests:** `agent.cli_check` in `agent_handlers.rs`; the agent allowlist in `agent_call.rs` refuses each kind that it does not name.
- **Forms:** `command-field.svelte` (new agent form, CLI step), plain fields in `definition-editor.svelte` and `agent-fields.svelte` (agent template and team template), `ceo-step.svelte` of the wizard, and the combobox pattern in `project-combobox.svelte`. After 0098, Add lead, Add member, and Create CEO use the new agent form.
- **List outputs seen in runs without a sign-in:** `codex debug models` prints one JSON object of about 1 MB with `slug`, `display_name`, `visibility` (`list` or `hide`), `default_reasoning_level`, and `supported_reasoning_levels[].effort`. `opencode models --standalone` prints `provider/name` lines. `pi --list-models` prints a table with the columns `provider` and `model`, or "No models available." with exit 0.

## Decisions

- **D1, one table, two readers:** a pure domain service `model_options.rs` reads the words of a command: which option counts, how many there are, the value, and what is left without them. The app has the same rules in `models/model-options.ts`, which also keeps the text between the words, because a pick changes one word and nothing else. One JSON file of cases (arguments, model, level, count, arguments after a pick) is read by the tests of both. The server never rewrites a stored command.
- **D2, app reader:** `model-options.ts` splits the text by the rule of `split_command` and keeps the start and the end of each word. A pick replaces that range, so quotation marks and spaces of other words stay. The two fields hold no state of their own: they derive from the command, and a pick writes the command.
- **D3, OpenCode start:** `CliAdapter` gets `run_environment(fixed_arguments, environment)`, which answers no change by default. The OpenCode adapter answers `OPENCODE_CONFIG_CONTENT` with the model set. `new_session` and `continue_session` leave out the model options and add `--standalone`, unless the arguments of the command or the flags of the office additions already hold `--standalone` or `--server`: OpenCode refuses a second `--standalone`, and the flags are appended after the arguments of the adapter. A command whose first word after the options is a subcommand of the checked version stays as it is. The launcher puts the value in the environment of the run only; it is never stored, shown, or logged. A `--standalone` run without a model behaves as today.
- **D4, comments in the inline configuration:** a small function takes comments and trailing commas out, outside strings, and `serde_json` reads the rest. No new dependency. A value that is no object gives `NotStartable` with the name of the variable.
- **D5, task name:** the titler asks `model_options` too: an OpenCode command with a model counts as standalone and gives the existing reason at once, unless its arguments or the flags hold `--server`. `TitleQuery` gets the flags for this. A `--standalone` in the flags alone counts too. Changed 2026-12-24 (0080/FR-002): every OpenCode run has `--standalone`, and the title command runs with it too and reaches the session, so the titler no longer gives up.
- **D6, sign-in check:** one domain function `has_only_neutral_options(stem, arguments)` replaces the emptiness test in `sign_in_checker.rs` and `cli_check.rs`. It matters only for Claude Code and Codex, because the other programs have no status command. It takes only the own model names of the spec, so a gateway name keeps the skip. The reason of a refused start with such options also names the way out, with an example that stands beside the status command of each program. An option without a value, a `--`, a `-c` with another key, or any other word keeps the skip. The flags of the office additions are not touched. The status command gets its own fixed arguments only, as today.
- **D7, fields:** `command-field.svelte` gets the preset row, `model-field.svelte`, and `level-field.svelte` below it. The CLI step hides the two fields with a prop. `definition-editor.svelte` and `agent-fields.svelte` use the command field in place of their text field and keep their label, error link, and lock. The CEO step shows the two fields with the fixed command and starts again when the CLI step changes it. The stored setup (0078/D1) gets the text value `ceoCommand` for it, empty for "the command of the CLI step"; the server accepts it (`setup_state.rs`), and one file, `setup_state.written.json`, holds the text that the app writes and that the tests of both sides read.
- **D8, model source:** the shell gives one object by context, with `askModels(query)` and `usedCommands()`, so no form passes it on. `usedCommands` reads the agents, the archived agents, and the templates when a Claude Code list opens. The agent module does not import the template module.
- **D9, list request:** `agent.model_list {preset, agent_id?, refresh?}`. The preset is one of four fixed words that pick a fixed program and fixed arguments; any other field is refused. `agent_id` is for the Settings tab and adds the saved variables of that agent's office additions, read on the server. The request is not in the agent allowlist. It runs on a blocking thread of its own and never takes the turn of a start.
- **D10, answer:** `{models: [{name, label?, levels?, default_level?}], read_at, failure?}`, where `failure` is one of `not_found`, `not_signed_in`, `no_connection`, `timed_out`, `ended_with_error`, `no_models`, `unreadable`, `not_hidden`. With a failure, `models` and `read_at` are the last known list or are left out. The output itself never leaves the reader. A failure is told by a fixed table of words for each program; an unknown error reads as `ended_with_error`.
- **D11, cache:** the application service keeps, in memory, one entry for each program and set of additional variables, with the last list and the run that is going on. A second asker waits for that run. The entry keeps a hash of the variables with a random key of that server run, never their values. 5 minutes, 10 seconds, and 4 MiB are constants.
- **D12, run of a list command:** the current folder is the home folder of the OS user. The program is found on `PATH` only. On Linux and macOS it starts through the shim of 0080 when that works, without an entry for a session, and as it is when sessions also start not hidden. After the end, also a good one, the process group is ended; in the shim nothing outlives the first process. Two cases stay open (A17 of the spec), as for the status command of 0019: without the shim (macOS today, and a Linux system that refuses it), a process that left the group, and on Windows, a helper whose parent already ended, which `taskkill /T` does not find. A Windows job object would close the second one but needs unsafe code, which the workspace forbids outside two small crates. None of the four list commands is known to leave such a process. The QA report names both cases. On Windows the npm shim is resolved as the terminal does it, by a function that the host gives, so no program of the current folder can be picked up; a file that cannot be resolved runs with the home folder as the current folder and `NoDefaultCurrentDirectoryInExePath` set.
- **D13, order of the PRs:** in A, Codex, Antigravity CLI, OpenCode, and Pi offer Program default and a typed name, and no Refresh. The levels of Codex wait for B; until then the field says that no list is known (FR-005).
- **Rules of the repository:** the domain has no I/O, module boundaries and SPDX headers hold, no new dependency, no migration.

## Scope

In: the requirements of the spec. Out: its Out of scope list.

## Tasks

### PR A: the fields and the starts

#### T1: Read and write the options (D1, D2; FR-002, FR-003)

Files: `model_options.rs` with tests, `model-options.ts` with tests, the shared file of cases. **Acceptance:** SC-001 and SC-002 as cases for each spelling of the option table, with the three cases of two kinds; `-c=model=x`, `-cmodel=x`, `--config model_reasoning_effort="high"`, and `-c` with another key, one case each; the edge cases of a missing value, `--`, an unclosed quotation mark, a pasted program name, `:free` of Pi, `p/m#`, and `#high`; Program default gives back the arguments from before; both readers pass the same file.

#### T2: The starts (D3 to D6; FR-009, 0001/FR-020, 0019/FR-010, 0052/FR-007)

Files: `cli_adapter.rs`, `opencode.rs`, `session_launcher.rs`, `session_titler.rs`, `sign_in_checker.rs`, `cli_check.rs`, `docs/supported-clis.md`. **Acceptance:** SC-003 and SC-010 with stand-in programs that write down their arguments and the variable; SC-011 and SC-012; `--standalone` and `--server`, each once in the command and once in the flags of the office additions: the start gets no second `--standalone`, and the titler decides the same way; the inline configuration of the login environment and of the office additions; the value in 0 log lines, answers, and records; an OpenCode agent without a model starts with the same words and variables as before; the tests of the sign-in check pass without a change of what they expect.

#### T3: The fields in every form (D7, D8, D13; FR-001, FR-004, FR-005, 0047/FR-004, 0078/FR-004)

Files: `command-field.svelte`, `model-field.svelte`, `level-field.svelte`, `command-preset.ts`, `definition-editor.svelte`, `agent-fields.svelte`, the CEO step, `setup-controller.ts`, `setup_state.rs` on the server, the shell, `mock-core.ts`. **Acceptance:** SC-007; US1, US3, US5, and US2/S5 as browser tests; SC-008 for the names used before; the message of a preset change only when an option left; the locked fields as text; the hints of OpenCode; the names that a Windows server refuses; SC-009 for the locked state and the keyboard; opening a form changes no command.

#### T4: Hands-on, docs, and gate of A

The desktop app in a scratch home with stand-in programs: a model and a level for each of the five presets, a start, a stop, and a continue. OpenCode 2.5.1 once in a closed box with a stand-in model service: a new session, a continued one, and one begun without `--standalone`. `docs/using-the-app.md`, `CHANGELOG.md`. The spec stays active. **Acceptance:** what was not seen is named in the PR text.

### PR B: the live lists

#### T5: Ask a program for its models (D9 to D12; FR-006, FR-007, FR-008)

Files: `model_list.rs` in the application layer (cache and one run), `model_list_command.rs` and one reader for each program in the infrastructure layer, `model_list_bridge.rs` in the host, `session_confinement.rs`, contracts, handler, mapping, `agent_services.rs`, `docs/operations.md`. **Acceptance:** SC-004 on the server side, SC-005, and SC-006 with stand-in programs; stored example outputs of the four programs, cut to a few models, with hidden, broken, and refused names; an output over 4 MiB; a stand-in that leaves a process in its group, and on Linux, with the shim, one that leaves it outside its group; on Windows a test of the function that resolves the npm shim; the private folder cannot be read from the stand-in where sessions are hidden; a request with an unknown preset, a path, or arguments, and one of an agent, are refused; a start and a create pass while a list command hangs.

#### T6: The lists in the fields (FR-004, FR-005, FR-006, FR-008)

Files: `model-field.svelte`, `level-field.svelte`, `models/model-list.ts`, the shell, `mock-core.ts`. **Acceptance:** US2 and US4 as browser tests; SC-004 on the side of the app: opening a form sends 0 requests; SC-008 for the levels; an answer for an earlier preset changes nothing; each of the seven reasons as text; the focus on Refresh; SC-009 for the open, asking, and failed list.

#### T7: Hands-on, docs, ship

`codex` and `opencode` give their real lists in a closed box with an empty home and no network. `agy` and `pi` need a sign-in, so the owner's look at them is named in the QA report as not done. `docs/using-the-app.md`, `docs/supported-clis.md`, `CHANGELOG.md`, the living specs (`agent-form`, `settings-and-about`, `server-and-terminal`, `cli-sign-in-check`), the archive, and the QA report. The 0103 text goes into `agent-form` in a short form when the file would pass 400 lines. **Acceptance:** links resolve, the living spec limits hold.

**Order:** T1, T2, T3, T4, then T5, T6, T7. T5 can begin when T1 is done, in its own branch. A starts from the head of 0098. B starts from A.

## Traceability

| Entry | Task | Proof |
|---|---|---|
| FR-001, 0047/FR-004, 0078/FR-004, SC-007, PB-7 | T3 | browser specs of the agent form, definition, templates, organization, and wizard |
| FR-002, FR-003, SC-001, SC-002 | T1, T3 | shared cases, browser spec |
| FR-004 | T3, T6 | browser spec of the agent form |
| FR-005 | T3, T6 | unit tests of the level choices, browser spec |
| FR-006, SC-004 | T5, T6 | cache tests with a counter, server test, browser spec |
| FR-007, SC-006 | T5 | server test with a stand-in that writes down what it gets |
| FR-008, SC-005 | T5, T6 | reader tests, server test, browser spec |
| FR-009, 0001/FR-020, SC-010 | T2 | adapter and launcher tests, server test |
| 0019/FR-010, 0019/SC-009, SC-011, SC-012, PB-8 | T2 | `sign_in_check` and `cli_setup_check` server tests |
| SC-003, PB-4 | T2 | server test with five stand-in programs |
| SC-008 | T3, T6 | unit tests, browser spec |
| SC-009 | T3, T6 | accessibility scans, keyboard test |
| PB-1, PB-3, PB-6 | T2, T3 | the create, definition, and agent request tests unchanged |
| PB-2 | T1, T3 | shared cases, definition browser spec |
| PB-5 | T2, T5 | a check of the files in the scratch home before and after |

## Security

- **T5** starts a program because a person opened a list. The preset picks the program and its arguments, the home folder is its current folder, and no text of a request reaches a command line. The variables of the office additions can hold keys of that agent: they reach only the program that the agent itself starts, and never an answer, a record, or a log line.
- **T2** puts a value of the person's environment into a new variable value. It is not shown, also not in the refusal. The check that runs again (0019/FR-010) makes a start stricter, never looser. It can refuse a program that works through a provider of its own settings; the reason says so and names the way out.
- A model name comes from the output of a program and goes into a command. T1 and T5 leave out a name with a space, a quotation mark, a backslash, a control character, or a leading `-`, and on Windows the characters of `batch_script_rules.rs`.
- The review of T5 looks at the run of the list command on its own.

## Final verification

For each PR once on its last commit: format, clippy of the workspace, `scripts/check-boundaries.sh`, svelte-check, eslint, prettier, the tests of the agent module, the server tests named above, and the browser specs of the touched forms. CI runs the full suites on the three systems.

## Rollback

Revert B alone, or B and then A. No stored data changes form. After a revert of A, a stored OpenCode command with `--model` no longer starts, because the program has no such option: the person removes it in the Settings tab. The CHANGELOG entry and the QA report say so.
