---
status: draft
spec: specs/changes/active/0097-project-folder/SPEC.md
commits: per-task
---

# Plan: Change the folder of a project (0097)

## Summary

The server gets one new request, `project.set_folder`. It changes the stored folder, first writes the old folder into the sessions that never stored one, and adds one record entry for each agent that starts there. Because the Files tab and the attachments read the folder of the project today, they must first learn to stay in the folder of a running session. A CEO sends the same request and gets a Needs you item. The desktop app gets one dialog in the detail region.

**Effort:** short, one PR. **Main risk:** a running agent whose Files tab or attachment suddenly reads another folder. T1 closes that before the folder can change.

## Context (paths found)

- **Folder of an agent:** `start_folder` in `src/modules/agent/application/src/common/lookup.rs` reads the project now. Its callers are the launcher (`session_launcher.rs`), the origin check (`continuation.rs`), and the file view (`file_view_handler.rs`). Attachments take theirs from `working_folder_of` in `src/apps/office-harnessd/src/server/archive_guard.rs`. That one reads only an own working folder, so today a folder agent gets the refusal "the agent row records no working folder".
- **Folder of a session:** a session stores its program and folder at the start (`with_origin`). Older rows have none; `fill_session_origin` in `agent_repository.rs` fills them before an own definition change, and `agrees` in `continuation.rs` takes an empty one as equal.
- **Rename as the model:** `rename_project_handler.rs`, `RenameProjectBody`, `rename_project` in `agent_handlers.rs` with `project.changed`, `renameProject` in `office-controller.ts`, the case in `mock-core.ts`.
- **Agent requests:** `agent_confirmations.rs` makes the items, `confirm_requests.rs` checks and runs them. `ConfirmationItem` already has `current_folder`, `new_folder`, `raw_new_folder`, and `expected_agent_ids`, and the action is stored as text with no CHECK.
- **App:** `place-detail.svelte`, `place-dialogs.svelte`, `folder-field.svelte`, `confirmation.ts`.

## Decisions

- **D1, running folder:** a function `current_folder(sessions, projects, agent)` beside `start_folder` answers the stored folder of the session that runs now, else `start_folder`. The file view and the attachments use it. With it, a folder agent can also add and copy attachments, as 0090/FR-012 lets every board agent do. The launcher and the origin check keep `start_folder`.
- **D2, request:** `project.set_folder {project_id, folder, expected_folder}`. It answers the project. A refusal names the field `folder` and one rule: `relative`, `not_a_folder`, or `stale` with the folder as it is now. The current folder as the new one answers the project and records nothing.
- **D3, one write:** the store fills the origin of old sessions of every folder agent with the old folder, then changes the project, in one transaction. A start reads the folder once, so it uses the old or the new one.
- **D4, record:** one entry `project_folder_changed` for each folder agent, archived ones and temps included, with the old and the new folder, both through the text redactor, and the actor.
- **D5, does it exist:** the check runs in the server on the blocking pool. A network path (`\\host\share`) that the person saves is checked. A network path from an agent is refused at the request, and the text of FR-003 is not shown for a network path, so nothing reaches a foreign host without the person.
- **D6, reading it:** `project.folder_state {project_id}` answers whether the folder exists, or that it was not looked at. The detail region asks when it opens and after `project.changed`. The project list does no disk read.
- **D7, folder agents in the app:** a pure function over the agents and the archived agents that the window already has: same project, no own working folder, no own worktree. The server uses the same rule for the record and for the item.
- **D8, item of a CEO:** action `change_project_folder`, target the project, with the current and the new folder and the folder agents as `expected_agent_ids`. At the accept, a changed current folder or another set makes it stale; the change then runs as the person's request. Only a CEO may ask. A pending item counts toward the 10 and a newer one replaces it, as for the others.
- **D9, guide:** the default CEO guide names `project.set_folder {"project_id","folder","expected_folder"}` among the requests that the person confirms; its version goes to 3. The test that sends each named request covers it.
- **Constitution check:** the domain stays free of I/O, module boundaries and SPDX headers hold, no new dependency, no migration.

## Scope

In: the requirements of the spec. Out: its Out of scope list, and a folder change in the row action menu.

## Tasks

### T1: A running agent keeps the folder of its session (D1; FR-002)

Files: `lookup.rs`, `file_view_handler.rs`, `archive_guard.rs`, `agent_attachments.rs`, their tests. **Acceptance:** with a stored project folder changed under a running session, the file view, an added file, and a copied attachment use the old folder; a folder agent adds and copies an attachment, which is refused before this task; after the stop they use the new one; an agent with an own folder and one with a worktree do not change.

### T2: The request (D2 to D6; FR-001, FR-003)

Files: `commands/set_project_folder/` (new), `project_store.rs`, the project repository, the agent contracts and handlers, `agent_services.rs`, `docs/ARCHITECTURE.md` when it lists the requests. **Acceptance:** SC-001, SC-002, and SC-003 in a server test with stub CLIs; an old session without a stored folder is not continued after the change; a wake and a resume start a new session with the reason; the record has one entry for each folder agent.

### T3: The request of a CEO (D8, D9; US2, 0074/FR-005, 0002/FR-008)

Files: `confirmation_item.rs`, `agent_confirmations.rs`, `confirm_requests.rs`, `agent_structure.rs`, `ceo_guide.rs`, `docs/agent-api.md`. **Acceptance:** SC-004; the switch off, a hold, a changed set, a changed folder, a deleted project, and a network path each end as the spec says; the request counts in the lists of refused and allowed requests of `agent_structure_switch`, `agent_hold`, and `agent_protocol`.

### T4: The dialog (D7; FR-001, FR-003)

Files: `project-folder-dialog.svelte` and `folder-agents.ts` (new, organization module), `place-detail.svelte`, `place-dialogs.svelte`, `office-controller.ts`, `agent-service.ts`, `confirmation.ts`, `mock-core.ts`, `e2e/project-folder.spec.ts` (new). **Acceptance:** US1/S1, S3, S4, SC-005, focus back on "Change folder", the texts of the sketches, the item of the CEO in Needs you.

### T5: Hands-on, docs, ship

The desktop app in a scratch home with stub CLIs: change the folder of a project with a running and a stopped agent. `docs/organizing-agents.md`, `CHANGELOG.md`, the living specs, the archive, and a QA report that names what was not seen. **Acceptance:** links resolve, the living spec limits hold.

**Order:** T1, T2, T3, T4, T5. No task runs beside another.

## Traceability

| Entry | Task | Proof |
|---|---|---|
| FR-001, SC-001, SC-003 | T2, T4 | server test, `project-folder.spec.ts` |
| FR-002, SC-002 | T1, T2 | file view and attachment tests, server test |
| FR-003 | T2, T4 | handler test, `project-folder.spec.ts` |
| 0040/FR-003 | T4 | `project-folder.spec.ts`, `organization-inventory.spec.ts` |
| 0074/FR-005, 0002/FR-008, SC-004 | T3 | server tests of the item |
| SC-005 | T4 | accessibility scan, keyboard test |
| PB-1, PB-2, PB-3 | T1, T2 | `agent_definition` and `agent_continue` tests unchanged, new cases |
| PB-4 | T4 | the tests of the new project form unchanged |

## Security

The folder decides where a CLI runs. Only the person changes it: a CEO's wish waits for the accept, also because it can move an agent that holds a secret grant. No text of a folder reaches a notification. The review of T3 looks at this part on its own.

## Final verification

Format, clippy of the workspace, `scripts/check-boundaries.sh`, svelte-check, eslint, the tests of the agent, hierarchy, and notification modules, the server tests named above, and the organization, needs-you, and new browser specs, once on the last commit. CI runs the full suites on the three systems.

## Rollback

Revert the commits. The stored project folder keeps its last value, and the filled session folders stay correct.
