---
status: in_progress
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-23
spec: specs/changes/active/0097-project-folder/SPEC.md
commits: per-task
---

# Plan: Change the folder of a project (0097)

## Summary

The server gets one new request, `project.set_folder`. It changes the stored folder, first writes the old folder into the sessions that never stored one, and adds one record entry for each agent that starts there. Because the Files tab reads the folder of the project today, it must first learn to stay in the folder of a running session. A CEO sends the same request and gets a Needs you item. The desktop app gets one dialog in the detail region.

**Effort:** short, one PR. **Main risks:** a running agent whose Files tab suddenly reads another folder, which T1 closes before the folder can change, and an asleep agent that nobody but the person can wake, which T2 closes in the same commit as the request.

## Context (paths found)

- **Folder of an agent:** `start_folder` in `src/modules/agent/application/src/common/lookup.rs` reads the project now. Its callers are the launcher (`session_launcher.rs`), the origin check (`continuation.rs`), and the file view (`file_view_handler.rs`). Attachments read only an own working folder (`working_folder_of` in `archive_guard.rs`), so this change does not touch them.
- **Folder of a session:** a session stores its program and folder at the start (`with_origin`). Older rows have none; `fill_session_origin` in `agent_repository.rs` fills them before an own definition change, and `agrees` in `continuation.rs` takes an empty one as equal.
- **Rename as the model:** `rename_project_handler.rs`, `RenameProjectBody`, `rename_project` in `agent_handlers.rs` with `project.changed`, `renameProject` in `office-controller.ts`, the case in `mock-core.ts`.
- **Agent requests:** `agent_confirmations.rs` makes the items, `confirm_requests.rs` checks and runs them. `ConfirmationItem` already has `current_folder`, `new_folder`, `raw_new_folder`, and `expected_agent_ids`, and the action is stored as text with no CHECK.
- **Wake on directive:** `receiving` in `directive_bridges.rs` asks `can_continue_last`, and `wake_continue_only` in `resume_agent_handler.rs` starts it or refuses. The person, a schedule, and a CEO use `wake_with_detail`, which already falls back to a new session.
- **Editor folder:** `editorFolderOf` in the code-editor module, `projectFolderOf` in `window.svelte`, and the check `office_folders` in `src-tauri/src/code_editor.rs`, which reads the answers of `project.list` and `agent.list`.
- **App:** `place-detail.svelte`, `place-dialogs.svelte`, `folder-field.svelte`, `confirmation.ts`.

## Decisions

- **D1, running folder:** a function `current_folder(sessions, projects, agent)` beside `start_folder` answers the stored folder of the session that runs now, else `start_folder`. The file view uses it. The launcher and the origin check keep `start_folder`.
- **D2, request:** `project.set_folder {project_id, folder, expected_folder}`. It answers the project. A refusal names the field `folder` and one rule: `relative`, `not_a_folder`, or `stale` with the folder as it is now. The current folder as the new one answers the project and records nothing.
- **D3, one write:** the store fills the origin of old sessions of every folder agent with the old folder, then changes the project, in one transaction. A start reads the folder once, so it uses the old or the new one.
- **D4, record:** one entry `project_folder_changed` for each folder agent, archived ones and temps included, with the old and the new folder, both through the text redactor, and the actor.
- **D5, does it exist:** the check runs in the server on the blocking pool. A network path (`\\host\share`) that the person saves is checked. A network path from an agent is refused at the request, and the text of FR-003 is not shown for a network path, so nothing reaches a foreign host without the person.
- **D6, reading it:** `project.folder_state {project_id}` answers whether the folder exists, or that it was not looked at. The detail region asks when it opens and after `project.changed`. The project list does no disk read.
- **D7, folder agents in the app:** a pure function over the agents and the archived agents that the window already has: same project, no own working folder, no own worktree. The server uses the same rule for the record and for the item.
- **D8, item of a CEO:** action `change_project_folder`, target the project, with the current and the new folder and the folder agents as `expected_agent_ids`. At the accept, a changed current folder or another set makes it stale; the change then runs as the person's request. Only a CEO may ask. A pending item counts toward the 10 and a newer one replaces it, as for the others.
- **D9, guide:** the default CEO guide names `project.set_folder {"project_id","folder","expected_folder"}` among the requests that the person confirms; its version goes to 3. The test that sends each named request covers it.
- **D10, wake after a move:** the domain gets one question, "is this a moved session": the agent has no own working folder and no own worktree, and the stored folder of its last session differs from the folder now. `can_continue_last` then answers that the wake starts a new session, so `receiving` answers `Wakes`, and `wake_continue_only` starts the new session with the reason instead of a refusal. It asks again at the start, so a change between the sending and the wake has the same end. The check comes before the one for the id of the CLI, and no other refusal changes.
- **D11, editor:** `agent.list` gives a running agent the folder of its session, `session_folder`. For a folder agent the button takes the root of the file view, and `office_folders` accepts `session_folder`. The desktop still opens only folders that the server names.
- **D12, folder for a CEO:** `structure.read` gives a CEO `folder` for each project, through the text redactor as the other fields. A team lead gets no folder. `expected_folder` is compared with the folder and with its redacted text, so what a CEO reads is what it can send.
- **Constitution check:** the domain stays free of I/O, module boundaries and SPDX headers hold, no new dependency, no migration.

## Scope

In: the requirements of the spec. Out: its Out of scope list, and a folder change in the row action menu.

## Tasks

### T1: A running agent keeps the folder of its session (D1, D11; FR-002)

Files: `lookup.rs`, `file_view_handler.rs`, the agent answer in the contracts, `code_editor.rs`, `code-editor.ts`, `window.svelte`, `file-browser.svelte`, their tests. **Acceptance:** with a stored project folder changed under a running session, the file view uses the old folder; after the stop it uses the new one; an agent with an own folder and one with a worktree do not change; the editor button opens the folder of the file view for a folder agent, and the desktop accepts it while the session runs and refuses it after.

### T2: The request and the wake after it (D2 to D6, D10; FR-001, FR-003, FR-004)

Files: `commands/set_project_folder/` (new), `project_store.rs`, the project repository, the agent contracts and handlers, `agent_services.rs`, `continuation.rs`, `resume_agent_handler.rs`, `directive_bridges.rs`, `docs/ARCHITECTURE.md` when it lists the requests. **Acceptance:** SC-001, SC-002, and SC-003 in a server test with stub CLIs; an old session without a stored folder is not continued after the change; a wake and a resume start a new session with the reason; the record has one entry for each folder agent, one made from a template without a folder included; SC-005 with the five wakers, an agent that is going to sleep, and one that ran during the change and slept later.

### T3: The request of a CEO (D8, D9, D12; US2, 0074/FR-001, 0074/FR-005, 0002/FR-008)

Files: `confirmation_item.rs`, `agent_confirmations.rs`, `confirm_requests.rs`, `agent_structure.rs`, `ceo_guide.rs`, `docs/agent-api.md`. **Acceptance:** SC-004; a CEO sends the folder that it read and the request is accepted, a team lead reads no folder; the switch off, a hold, a changed set, a changed folder, a deleted project, and a network path each end as the spec says; the request counts in the lists of refused and allowed requests of `agent_structure_switch`, `agent_hold`, and `agent_protocol`.

### T4: The dialog (D7; FR-001, FR-003)

Files: `project-folder-dialog.svelte` and `folder-agents.ts` (new, organization module), `place-detail.svelte`, `place-dialogs.svelte`, `office-controller.ts`, `agent-service.ts`, `confirmation.ts`, `mock-core.ts`, `e2e/project-folder.spec.ts` (new). **Acceptance:** US1/S1, S3, S5, SC-007, the list with statuses as text, the keyboard in a long list, the description of "Change folder" when the folder is missing, focus back on "Change folder", the texts of the sketches, the item of the CEO in Needs you.

### T5: Hands-on, docs, ship

The desktop app in a scratch home with stub CLIs: change the folder of a project with a running and a stopped agent. `docs/organizing-agents.md`, `CHANGELOG.md`, the living specs, the archive, and a QA report that names what was not seen. **Acceptance:** links resolve, the living spec limits hold.

**Order:** T1, T2, T3, T4, T5. No task runs beside another.

## Traceability

| Entry | Task | Proof |
|---|---|---|
| FR-001, SC-001, SC-003 | T2, T4 | server test, `project-folder.spec.ts` |
| FR-002, SC-002 | T1, T2 | file view tests, server test |
| FR-004, 0059/FR-001, 0059/FR-004, 0018/FR-005, SC-005 | T2 | server test with five wakers, `directive_bridges` and `resume_agent_handler` tests |
| 0043/FR-005, 0043/FR-007, 0074/FR-001, SC-006 | T1, T3 | `code_editor` tests, structure read test |
| 0009/FR-002 | T2 | server test with a template agent |
| FR-003 | T2, T4 | handler test, `project-folder.spec.ts` |
| 0040/FR-003 | T4 | `project-folder.spec.ts`, `organization-inventory.spec.ts` |
| 0074/FR-005, 0002/FR-008, SC-004 | T3 | server tests of the item |
| SC-007 | T4 | accessibility scan, keyboard test |
| PB-1, PB-2, PB-3 | T1, T2 | `agent_definition` and `agent_continue` tests unchanged, new cases |
| PB-4 | T4 | the tests of the new project form unchanged |

## Security

The folder decides where a CLI runs. Only the person changes it: a CEO's wish waits for the accept, also because it can move an agent that holds a secret grant. No text of a folder reaches a notification. A CEO now reads project folders; it already reads the working folders of its subtree, and secret values stay replaced. The desktop opens an editor only in a folder that the server names. The review of T3 looks at this part on its own.

## Final verification

Format, clippy of the workspace, `scripts/check-boundaries.sh`, svelte-check, eslint, the tests of the agent, hierarchy, and notification modules, the server tests named above, and the organization, needs-you, and new browser specs, once on the last commit. CI runs the full suites on the three systems.

## Rollback

Revert the commits. The stored project folder keeps its last value, and the filled session folders stay correct.
