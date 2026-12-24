# QA report: 0103 Choose the model and the thinking level of an agent

Date: 2026-12-23. System: Linux only.

## Automatic checks

| Criterion | Evidence | Result |
|---|---|---|
| FR-002, FR-003, SC-001, SC-002 | the shared cases `model_options.cases.json`, read by the server's and the app's tests; `model-and-level.spec.ts` | pass |
| FR-001, 0047/FR-004, 0078/FR-004, SC-007, PB-7 | `model-and-level.spec.ts`, `team-without-lead.spec.ts`, `templates.spec.ts`, `setup-wizard.spec.ts`; the server test `setup_state.rs` reads the text that the app writes | pass. "Custom shows no field" is tested in New agent; the other forms use the same component |
| FR-004, FR-005, SC-008 | `model-lists.spec.ts`, `model-and-level.spec.ts`, unit tests of the lists and the levels | pass |
| FR-006, FR-007, FR-008, SC-004, SC-005, SC-006 | `model_list.rs`, `agent_call.rs`, cache and reader tests, `model-lists.spec.ts` | pass; the Windows part is for CI |
| FR-009, 0001/FR-020, SC-010 | `opencode_model.rs`, adapter tests | pass |
| 0019/FR-010, 0019/SC-009, SC-011, SC-012, PB-8 | `sign_in_check.rs`, `cli_setup_check.rs` | pass |
| SC-009 | accessibility scans of the open, the asking, each failed, and the locked state; a run with the keyboard alone | pass |
| PB-1 to PB-6 | the tests of the create, the definition, and the agent requests; `model-and-level.spec.ts` for PB-2 | pass |

## Hands-on

Each run was in a closed box: no network, an empty home folder, and a display of its own.

- **The built app and server with stand-in programs (SC-003).** For each of the 5 presets, an agent was made in New agent with a model and a level, started, stopped, and continued. Both runs got the same model and level (10 of 10).
- **The setup.** The command line step had no Model field. A model and a level in the CEO step were stored, and the CEO started with both.
- **OpenCode 2.5.1 with a stand-in model service, started by the office.** A new session asked for the chosen model and level. A continued session kept its first ones, also after a change of the command, and also when it began without `--standalone`. The office accepted each continue. The configuration file of OpenCode did not change.
- **The lists of the real programs in the built app.** Codex 0.177 gave 12 models with their levels, with the default marked. OpenCode 2.5.1 gave 15, also those of a provider in the home folder. Pi 1.10 and `agy` said that they are not signed in and what to do. Each answer took less than a second.

## Found on the way

- The server refused the stored setup, because it did not know the new value for the command of the CEO. The browser tests did not see it, because their office accepted every value. The server knows it now, one file ties the tests of both sides together, and the office of the browser tests refuses an unknown value.
- "Definition saved." stayed after a pick made a new change. It goes away now.
- The name and the label of a listed model ran together for a screen reader.

## Known limits

- A17: where the office cannot hide the private folder from a session, a process that left the group of the list command can survive its end. On Windows, a process whose parent already ended can survive too.
- After a return to a version without this change, an OpenCode agent whose command has `--model` does not start until the person removes the option in the Settings tab.

## Not done

- Claude Code, Codex, Antigravity CLI, and Pi were not started with a model as real programs.
- The lists of a signed-in Antigravity CLI and Pi were not seen. Their readers follow the form that the programs describe.
- Windows and macOS were not seen.
- A change of the model in the Settings tab was seen in browser tests only.
