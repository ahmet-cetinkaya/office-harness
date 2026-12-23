---
status: draft
spec: specs/changes/active/0102-session-rename/SPEC.md
commits: per-task
---

# Plan 0102

## Summary

One new request, `session.rename {"agent_id","name"}`, for the person and for CEO and team lead agents. The office stores the name at once. A running `opencode` gets it through the title command that exists; `claude`, `codex`, and `pi` get one pasted name command through the queue that types directives. The session list gets a small rename field. One migration, no new dependency. One PR.

## Facts from the check of the CLIs

Run on 2026-12-23 in a closed box: no network, empty home, a stub model that counts requests. Each CLI ran in its normal window on a pty.

| CLI | Rename while idle | Rename while it works | Model requests | Where the name can be read |
|---|---|---|---|---|
| `claude` 2.1.354 | `/rename <name>` | works, turn goes on | 0 | last `custom-title` line of the transcript |
| `codex` 0.177.4 | `/rename <name>` | works, turn goes on | 0 | last line of the id in `session_index.jsonl` |
| `pi` 1.10.0 | `/name <name>` | works, turn goes on | 0 | last `session_info` line of the session file |
| `opencode` 2.5.1 | `api PATCH /api/session/<id>` | works, turn goes on | 0 | `session list --format json` |
| `gemini` 0.74.1 | none | none | | |
| `agy` | `/rename <name>` in the documentation | not run | not known | not known |

- **Paste, not keys.** In `codex` and `pi` an `@` at the end of a line typed as keys opens a file list, and Enter takes the file and sends no command. As one bracketed paste the same name arrived unchanged in all three.
- **A name is needed.** `/rename` with no name makes `claude` ask the model for one (1 request).
- **Unknown command:** `claude` and `codex` answer with an error and no request; `pi` sends the line to the model. `pi` has had `/name` since long before 1.6.1, the oldest version that the office takes as Pi.
- `claude` sends no hook for the rename, so its hook status does not change.

Not checked: real models, macOS, Windows, older versions of `claude`, `codex`, and `opencode`.

## Decisions

- **D1 Storage.** Migration `0021`: `agent_sessions` gets `name` (null) and `name_in_cli` (0). A task session keeps its fields in `agent_task_sessions`. A rename of a plain session writes every run of its chain (`continued_from`), and a continue copies both fields to the new run. If another open change takes `0021` first, this one takes the next number.
- **D2 Handler.** `RenameSessionHandler` in the agent application: `(agent_id, name)`, finds the latest run, writes the task session or the chain, records, and publishes. It drops an open check of `TaskNameChecks` for that session. The name type is the task name rule as one shared value object, not a copy.
- **D3 Route.** The person: `session.rename` next to `session.list`. An agent: `CONTINUE_REQUESTS` in `agent_continue.rs` gets the third name; its switch, role, actor, and subtree rules hold as they are. `checked_target` refuses every field but `agent_id`; it takes the allowed fields for each request, so `name` passes for `session.rename` only. The write guard is `reserve_structure_change`; a refused rename gives the slot back.
- **D4 Queue.** `Origin::SessionRename { run_id }` in `directive_queue.rs`. The compiler shows each match that needs an arm. Not editable, no wait limit, no wake, not kept over a restart (as the startup report). At most one for each target: a newer one takes the place of the older one unless its typing began. It is submitted without `receipt.received`, so the task text stays. Before typing, the entry is dropped when `run_id` is not the current run, and the switch, the role, the place in the tree, and the holds are checked again. The entry holds no name: the typed line is built from the stored name, so a secret saved in between is replaced already. Each drop goes into both records with its reason.
- **D5 Name command.** `SessionNaming` answers how to open a named session. The adapter gets one more method, `rename_way()`: `Typed("/rename ")`, `Typed("/name ")`, `Title`, or `None` (default). The program stem decides, as for the other adapter choices; a wrapped command is general, so `None`.
- **D5a Writer.** A method of its own beside `deliver`: `paste_if_bracketed`, which exists for Pi and types nothing while the mode is off; then it looks for the exact line for up to 10 seconds and presses Enter once, unless input of the person came. It does not hold the queue lock while it looks. No key that clears a line is sent, because the CLIs do not share one that is proven. When the line never shows, `office_text_left` marks it as for a directive, so nothing is ever typed behind it.
- **D5b Mark.** The adapter of `claude` gets the actor and adds ` (set by an agent)`. The name keeps its 80 characters, since `claude` takes 200.
- **D6 Read back.** The port `SessionTitler` gets `stored_title(query)`. `claude` and `pi` reuse the file lookup of the presence check, `codex` reads `session_index.jsonl` in its home. Each read is bounded, from the end of the file, and never writes. Only an equal text counts, and the found text goes into no record (0052 `OTHER_TITLE`).
- **D7 Answer.** The request answers `{"agent_id","session_name","cli":"shown|waiting|office_only","reason"?}`. It waits for the read back only when the command could be typed at once, at most 10 seconds, on a blocking thread and with no lock held.
- **D8 Guides (approved on 2026-12-23).** `ceo_guide.rs`, the "Run" line: `session.rename {"agent_id","name"}` after `agent.resume {"agent_id"}`. `team_lead.md`, the "Run" line: "`session.rename '{"agent_id":"<id>","name":"<name>"}'` (name its current session)". The guide version goes up by one. Each running CEO and lead with a default text gets one briefing update, which takes one turn, after the app update. 0099 changes each briefing too, so both ship in one app version and cost one turn together.
- **D9 Screen.** `session-list.svelte` gets one component for the field. `sessionLabel` shows a name with no task. The list rereads on the event that a named task session sends today.
- **Security.** The name of an agent goes into another agent's terminal. It is one line, has no control or format character (so it cannot end the paste or press a key), follows a fixed command word, and has at most 80 characters. A name that looks like a command stays the argument. An agent can already send any text to the same target with a directive, so it gains no new reach. It could gain authority: `claude` presents the name to its model as words of the user. FR-007 marks a name that an agent chose, also when the name itself claims to come from the user. The rest is the trust that a model gives such a line, which the office cannot control.
- **D10 Secrets.** The step of 0096 that replaces values in the stored texts takes two more columns, `agent_sessions.name` and `agent_task_sessions.session_name`. Therefore this change is built on 0096.

## Tasks

| Task | Content | Depends on | Proof |
|---|---|---|---|
| T1 | D1, D2: migration, handler, redaction, record; tests first | none | SC-005, SC-006, SC-007 |
| T2 | D3: both routes, `session.list` fields, refusals | T1 | SC-001, SC-004, server tests |
| T3 | D4: the queue entry with its ends | T1 | unit tests for each end of FR-003, FR-005; SC-011; the existing queue tests stay unchanged |
| T4 | D5, D5a, D5b, D6, D7, D10: name command, writer, mark, read back, answer, the two columns | T2, T3 | adapter tests on fixture files, SC-010 with the fake CLIs, a secret replaced after a rename |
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
| FR-007 | T4, T7 |
| FR-008 | T4 |
| 0002/FR-008, 0007/FR-007, 0074/FR-006, 0074/FR-007 | T2 |
| 0012/FR-005 | T3 |
| 0052/FR-003 | T1, with the existing task session tests |
| 0073/FR-001 | T6 |
| US1/S1, S3, S4 | T2 |
| US1/S2 | T4, T7 |
| US2/S1, S2 | T5 |
| PB-1, PB-2, PB-5 | T1, T2, with the existing tests |
| PB-3, PB-4 | T3, T4: the CLI folder of the fixture is equal before and after |

## Risks

- **Status without hooks.** An agent whose status comes from its output can show `working` for a moment after the command. T3 pins that no "finished" notice follows; T7 looks at `codex`.
- **The file formats of the CLIs can change.** Then the read back fails and the state is `office_only`, while the CLI may show the name. Nothing else breaks.
- **0096 is open.** Both changes replace secret values at a save. This one builds on it (D10) and starts after its merge.
- **A command that never shows** blocks directives to that agent until the person clears the line, as a failed directive does today. The 10 seconds make it rare, and the reason tells the person.

## Final verification

Format, clippy, the tests of the agent and hierarchy modules, the server tests of sessions, task sessions, and the queue, the desktop unit tests, the new Playwright file, and T7. The full suite runs in CI.

Roll back: revert the commits before a release. After that, an older version does not open a database with a newer migration, as with each migration before.
