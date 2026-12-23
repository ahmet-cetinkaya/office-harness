---
status: completed
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-23
spec: specs/changes/archive/0102-session-rename/SPEC.md
commits: per-task
---

# Plan 0102

## Summary

One new request, `session.rename {"agent_id","name"}`, for the person and for CEO and team lead agents. The office stores the name at once. A running `opencode` gets it through the title command that exists; `claude` through the answer to its next prompt report, or at its next start; `codex` and `pi` through one pasted name command in the queue that types directives. The session list gets a small rename field. One migration, no new dependency. One PR.

## Facts from the check of the CLIs

Run on 2026-12-23 in a closed box: no network, empty home, a stub model that counts requests. Each CLI ran in its normal window on a pty.

| CLI | Rename while idle | Rename while it works | Model requests | Where the name can be read |
|---|---|---|---|---|
| `claude` 2.1.354 | `/rename <name>`, not used (see below) | works, turn goes on | 0 | last `custom-title` line of the transcript |
| `codex` 0.177.4 | `/rename <name>` | works, turn goes on | 0 | last line of the id in `session_index.jsonl` |
| `pi` 1.10.0 | `/name <name>` | works, turn goes on | 0 | last `session_info` line of the session file |
| `opencode` 2.5.1 | `api PATCH /api/session/<id>` | works, turn goes on | 0 | `session list --format json` |
| `gemini` 0.74.1 | none | none | | |
| `agy` | `/rename <name>` in the documentation | not run | not known | not known |

- **Paste, not keys.** In `codex` and `pi` an `@` at the end of a line typed as keys opens a file list, and Enter takes the file and sends no command. As one bracketed paste the same name arrived unchanged in all three; a later run showed that `codex` opens the list after a paste too (D5d).
- **A name is needed.** `/rename` with no name makes `claude` ask the model for one (1 request).
- **Unknown command:** `claude` and `codex` answer with an error and no request; `pi` sends the line to the model. `pi` has had `/name` since long before 1.6.1, the oldest version that the office takes as Pi.
- **`claude` and its model.** After `/rename` the next request holds "The user named this session ...". After a title in the answer of the `UserPromptSubmit` hook (`hookSpecificOutput.sessionTitle`, also over HTTP, the way the office uses), and after `--resume` with `--name`, the transcript had the new title and no request held a text about it.
- **Removing an unsent command.** As many backspaces as the command has characters left an empty input line in `claude`, `codex`, and `pi`; 30 more on the empty line changed nothing. The next prompt arrived clean.

Not checked: real models, macOS, Windows, older versions of `claude`, `codex`, and `opencode`.

## Decisions

- **D1 Storage.** Migration `0021`: `agent_sessions` gets `name` (null), `name_in_cli` (0), and `named_by_person` (0); `agent_task_sessions` gets `named_by_person` (0) and keeps its other fields. The backup lists the new column as not carried. A rename of a plain session writes every run of its chain (`continued_from`), and a continue copies the three fields to the new run. If another open change takes `0021` first, this one takes the next number.
- **D2 Handler.** `RenameSessionHandler` in the agent application: `(agent_id, name, actor)`, finds the latest run, refuses an agent when `named_by_person` is set, writes the task session or the chain in the same transaction as that check, records, and publishes. `name: null` clears and is taken from the person only. It drops an open check of `TaskNameChecks` for that session. The name type is the task name rule as one shared value object, not a copy.
- **D3 Route.** The person: `session.rename` next to `session.list`. An agent: `CONTINUE_REQUESTS` in `agent_continue.rs` gets the third name; its switch, role, actor, and subtree rules hold as they are. `checked_target` refuses every field but `agent_id`; it takes the allowed fields for each request, so `name` passes for `session.rename` only. The write guard is `reserve_structure_change`; a refused rename gives the slot back.
- **D4 Queue.** `Origin::SessionRename { run_id }` in `directive_queue.rs`. The compiler shows each match that needs an arm. Not editable, no wait limit, no wake, not kept over a restart (as the startup report). At most one for each target: a newer one takes the place of the older one unless its typing began. It is submitted without `receipt.received`, so the task text stays. Before typing, the entry is dropped when `run_id` is not the current run, and the switch, the role, the place in the tree, and the holds are checked again. The entry holds no name: the typed line is built from the stored name, so a secret saved in between is replaced already. Each drop goes into both records with its reason.
- **D5 Name command.** `SessionNaming` answers how to open a named session. The adapter gets one more method, `rename_way()`: `Typed("/rename ")` for `codex`, `Typed("/name ")` for `pi`, `PromptAnswer` for `claude`, `Title` for `opencode`, or `None` (default). The program stem decides, as for the other adapter choices; a wrapped command is general, so `None`.
- **D5a Writer.** A method of its own beside `deliver`: `paste_if_bracketed`, which exists for Pi and types nothing while the mode is off; then the look of `text_showed`, for 2 seconds. Shown: Enter. Not shown, and no input of the person since the paste: one backspace for each character of the command. The terminal keeps the order, so a command that the CLI reads late is removed too. After the backspaces the screen is read again. Only when the person typed or clicked, or when the line still shows the command, does it call `office_text_left`, which holds the directives as for an unsubmitted directive and lets them go when the line is clear. The target stays busy in the queue for the whole time, and the look compares the whole line and not only its end. The entry goes back to its place once; the second failure ends it. The line of the person is looked at again in the step of the paste, under the lock that each key of the person takes; when it is in use, the entry goes back as it was. What the person did is a count and not a time, because the time of a key can be older than a paste that it follows.
- **D5d Found in the box (2026-12-23).** A name whose last word starts with `@` opens a list in `codex` also after a paste, and the Enter then takes the entry of the list and sends nothing. So a space ends the typed line, which closes the list; both CLIs drop it from the name. After the Enter the office looks for 2 seconds whether the command without its last word is gone from the line. When it is not, the command counts as pending office text, as in D5a, and the state is `office_only`.
- **D5b Prompt answer.** `HookGateway::deliver` returns the name that waits for the session of the report, and the endpoint answers it as `sessionTitle`, only for a `UserPromptSubmit` of the main conversation of a `claude` session that passed every check of 0024. Every other answer stays as it is, a refusal too (0024/FR-008). What waits in memory is the run and never the name: the answer reads the stored name of the session, one row by its key, so a clear by the person and a changed secret count at once (FR-006, FR-008). The gate of 0096 is not taken there, so the 2 seconds of 0024/FR-006 hold. The name is JSON text. It is answered at most twice; then the state is `office_only`.
- **D5c Start option.** A continue of `claude` or `pi` passes the stored name with the option that a new task session uses, when `name_in_cli` is false. The version probe that exists decides.
- **D6 Read back.** The port `SessionTitler` gets `stored_title(query)`. `claude` and `pi` reuse the file lookup of the presence check, `codex` reads `session_index.jsonl` in its home. Each read is bounded, from the end of the file, and never writes. Only an equal text counts, and the found text goes into no record (0052 `OTHER_TITLE`).
- **D7 Answer.** The request answers `{"agent_id","session_name","cli":"shown|waiting|office_only","reason"?}`. It waits for the read back only when the command could be typed at once, at most 10 seconds, on a blocking thread and with no lock held.
- **D8 Guides (approved on 2026-12-23).** `ceo_guide.rs`, the "Run" line: `session.rename {"agent_id","name"}` after `agent.resume {"agent_id"}`. `team_lead.md`, the "Run" line: "`session.rename '{"agent_id":"<id>","name":"<name>"}'`". The words "(name its current session)" of the approved line are left out: with them the text had 4,008 characters, and a person who changes a default text in Expert mode can save only 4,000 (0079/FR-006). The guide version goes up by one. Each running CEO and lead with a default text gets one briefing update, which takes one turn, after the app update. 0099 changes each briefing too, so both ship in one app version and cost one turn together.
- **D9 Screen.** `session-list.svelte` gets one component for the field. `sessionLabel` shows a name with no task. The list rereads on the event that a named task session sends today.
- **Security.** The name of an agent goes into another agent's terminal. It is one line, has no control or format character (so it cannot end the paste or press a key), follows a fixed command word, and has at most 80 characters. A name that looks like a command stays the argument. An agent can already send any text to the same target with a directive, so it gains no new reach. It must not gain authority: the `/rename` of `claude` presents a name to the model as words of the user, so the office does not use it (A1). The answer to a prompt report goes only to a caller with the secret of that session, and it holds only the name of that session.
- **D10 Secrets.** The step of 0096 that replaces values in the stored texts takes two more columns, `agent_sessions.name` and `agent_task_sessions.session_name`. Therefore this change is built on 0096.

## Tasks

| Task | Content | Depends on | Proof |
|---|---|---|---|
| T1 | D1, D2: migration, handler, redaction, record; tests first | none | SC-005, SC-006, SC-007 |
| T2 | D3: both routes, `session.list` fields, refusals | T1 | SC-001, SC-004, server tests |
| T3 | D4: the queue entry with its ends | T1 | unit tests for each end of FR-003, FR-005; SC-011; the existing queue tests stay unchanged |
| T4 | D5 to D5c, D6, D7, D10: name command, writer, prompt answer, start option, read back, answer, the two columns | T2, T3 | adapter tests on fixture files, SC-010 and SC-012 with the fake CLIs, the hook endpoint tests with a waiting name, a wrong secret, and a helper report, a secret replaced after a rename |
| T5 | D9: the list, the field, the waiting kind, the action texts | T2 | unit and Playwright tests at normal and 360 px width |
| T6 | D8, `agent-api.md`, `supported-clis.md`, `using-the-app.md`, changelog (Added), living specs, archive | T1 to T5 | the guide test that sends each request name |
| T7 | The four CLIs in the closed box through the built server; the built app by hand | T4, T5 | SC-002, SC-003, SC-008, SC-009 |

## Traceability

| Entry | Task |
|---|---|
| FR-001 | T1, T2 |
| FR-002 | T2 |
| FR-003 | T3, T4 |
| FR-004, 0074/FR-009 | T2, T4 |
| FR-005 | T3, and T7 for the status of a CLI with no hooks |
| FR-006 | T5 |
| FR-007, 0024/FR-005 | T4, T7 |
| FR-008 | T4 |
| FR-009 | T1, T2 |
| 0002/FR-008, 0007/FR-007, 0074/FR-006, 0074/FR-007 | T2 |
| 0012/FR-005 | T3 |
| 0052/FR-003 | T1, with the existing task session tests |
| 0073/FR-001 | T6 |
| US1/S1, S3, S4, S6 | T2 |
| US1/S2, S5 | T4, T7 |
| US2/S1, S2, S3 | T5 |
| PB-1, PB-2, PB-5 | T1, T2, with the existing tests |
| PB-3, PB-4 | T3, T4: the CLI folder of the fixture is equal before and after |

## Risks

- **Status without hooks.** An agent whose status comes from its output can show `working` for a moment after the command. T3 pins that no "finished" notice follows; T7 looks at `codex`.
- **The file formats of the CLIs can change.** Then the read back fails and the state is `office_only`, while the CLI may show the name. Nothing else breaks.
- **0096 is open.** Both changes replace secret values at a save. This one builds on it (D10) and starts after its merge.
- **A name command that the person interrupts** holds directives until the line is clear, as an unsubmitted directive does today. The reason shows it.
- **`claude` shows the name later.** An idle `claude` agent gets it with its next message, not at once. In return nothing is typed and the model reads nothing about it.

## Final verification

Format, clippy, the tests of the agent and hierarchy modules, the server tests of sessions, task sessions, and the queue, the desktop unit tests, the new Playwright file, and T7. The full suite runs in CI.

Roll back: revert the commits before a release. After that, an older version does not open a database with a newer migration, as with each migration before.
