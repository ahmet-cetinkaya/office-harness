---
status: completed
spec: specs/changes/archive/0037-edit-agent-definition/SPEC.md
commits: per-task
approved_by: ahmet-cetinkaya (owner: "continue on approval", spec and plan passed an independent review on 2026-12-11)
approved_at: 2026-12-11
---

# Plan: Edit the definition of an agent (0037)

## Summary

The person edits an agent's name, command, working folder, and project in its Settings tab. A new `agent.update` request changes only the fields that the window edited, keeps every rule of a create, and refuses the command, folder, and project while the agent runs or sleeps. Sessions remember the program and folder they started under, so a continue, a wake, or a resume never picks up a session that no longer fits. CEO and team lead agents make the same edits for their own subtree through their own connection, while the office setting "Agents may edit agent definitions" is on, with a record entry and a notification for each.

**What you get:**

- `agent.update` with per-field errors in the existing `fields` slot of an `invalid` answer, a new `agent.definition.changed` event, and a `definition_change` entry in the action record.
- An agent route for `agent.update`, built like the schedule route of 0035: role, subtree, switch, hold, and rate limit checks, a notification per kept change, and the switch in the Safety view.
- A version on each agent, so a start and a save never mix old and new values.
- Sessions stamped with program and folder; one check in `continuation_of` covers the session list, a continue, a wake, and the resume of interrupted agents.
- A definition form above the office additions in the Settings tab, with locked fields, per-field errors, a saved line, and a "changed in another window" note.
- The new living spec `specs/living/agent-definition/SPEC.md` and the change to `0001/FR-011` in `specs/living/server-and-terminal/SPEC.md`.

**Why this approach:** every piece copies a shape that exists: the additions request and event for the path, the schedule module's `invalid_fields` for field errors, the action journal for the record, and the board and schedule routes of 0030 and 0035 for agent access. The version check avoids a lock across the asynchronous start.

**What it will not do:** the spec's Out of scope list: no own-worktree toggle, no edits by members or of an agent's own definition, no tree moves, no template write-back.

**Shape of the work:** 7 tasks, one PR (`feat/0037-edit-agent-definition`), one commit per task. **Effort:** M. T1, T3, and T4 get an independent `advisor` review of their diff (schema migration, the person request, the agent route).

## Goal

Every FR, SC, and PB of `specs/changes/0037-edit-agent-definition/SPEC.md`, proven by unit, wire, and e2e tests, with CI green on Linux, macOS, and Windows, and the change merged into its living spec.

## Context

Abbreviations: `M/` = `src/modules/agent`, `H/` = `src/apps/office-harnessd/src`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read at `main` a8422e3 on 2026-12-11. Line numbers drift; tasks name the symbol.

- **Entity and rules:** `M/domain/src/entities/agent.rs` (`Agent`, `Agent::new` with `NoWorkingFolderOrProject` and `RelativePath`), `value_objects/display_name.rs` (`DisplayName::parse`, 64 characters, `uniqueness_key`), `value_objects/agent_command.rs` (`AgentCommand::parse`), `create_agent_handler.rs` (`split_command` check, `require_project`), `enums/agent_status.rs` (`is_running` is `Starting | Working | WaitingForInput`; `asleep` is not in it).
- **Store:** `M/application/src/common/interfaces/agent_store.rs` (`AgentStore`: `insert`, `find`, `list`, `update_status`, `update_task`, `delete`), `M/infrastructure/src/persistence/repositories/agent_repository.rs` (`update_task` with `require_one_row`), `persistence_error.rs` (`from_insert` maps a unique failure to `Duplicate`), migrations up to `0012_temp_creator_maker.sql`, `name_key` unique plus the `NOCASE` index of `0004`.
- **Additions path to copy:** `M/presentation/src/handlers/agent_handlers.rs` (dispatch table, `set_additions`, `Success::result(..).with_event(..)`), `contracts/agent_requests.rs` (`AdditionsRequest::read`, `Fields`), `mappings/events.rs` (`additions_changed_event`), `set_office_additions_handler.rs`.
- **Field errors:** `src/shared/wire/src/envelope.rs` (`Response::Failure.fields`, `failure_with_fields`), `src/modules/schedule/presentation/src/handlers/handler_error.rs` (`invalid_fields`, `FieldError`), desktop `D/core/api/core-request-error.ts` (`fieldFailures`).
- **Start:** `M/application/src/common/session_launcher.rs` (`prepare` reads the agent; `start` applies `StatusEvent::Start`; `begin_session` creates the session and has the agent in scope). No lock joins a start and a save today.
- **Sessions and continue:** `migrations/0003_additions_and_sessions.sql` (sessions table), `M/domain/src/entities/session.rs` (`Session::begin`), `session_repository.rs`, `M/application/src/common/continuation.rs` (`continuation_of(session, adapter)`), callers `list_sessions_handler.rs`, `continue_session_handler.rs`, `resume_agent_handler.rs` (`continue_or_start_new`, shared by resume and wake; `fall_back` and `start_new_session` put the reason in the record with `NEW_SESSION_PREFIX`). The resume list of 0013 reads `can_continue` from the session list (`H/server/resume_requests.rs`), and the bulk resume runs `agent.resume` per agent (`H/server/resume_run.rs`). The program comes from the command's first word, file stem lower-cased (`M/infrastructure/src/services/cli_adapters/registry.rs`).
- **Record:** `M/application/src/common/models/agent_action.rs` (`AgentAction`), `action_journal.rs` (`record_detailed`, actor from `ActorScope::current()`), `H/bridges/action_recorder.rs` (wire kind), `D/modules/audit/models/action-entry.ts` (`ACTION_TEXT`, `DETAIL_ACTIONS`).
- **Agent gate and routes:** `H/server/agent_call.rs` `ALLOWED_REQUESTS` (10 kinds; `agent.update` is not in it and falls to `Refusal::NotAllowed`, recorded by `journal_refusal`), the `board.` and `schedule.` prefixes routed to `H/server/agent_board.rs` and `H/server/agent_schedules.rs` (role check, smuggled actor refused, fresh tree snapshot, switch, `read_refusal`, reserved rate slot given back when nothing is kept). Switch precedent: `agents_manage_schedules` in `M/domain/src/value_objects/settings.rs` (`DEFAULT_AGENTS_MANAGE_SCHEDULES`, `parse_switch`), `H/bridges/schedule_agent_settings_source.rs`, desktop `D/modules/hold/components/agent-schedules-section.svelte` and `D/modules/hold/models/limits.ts`. Tree: `src/modules/hierarchy/domain/src/services/tree_rules.rs` (`is_descendant_of`). Rate limits: `LimitKind::Create`. Notifications: `src/modules/notification/domain/src/enums/notification_event.rs` (`NotificationEvent`, `ALL` holds 11).
- **Desktop:** `D/shell/agent-region/settings-tab.svelte` (definition as a read-only list, loading and failed states, `AdditionsEditor` with `bind:isDirty`), `D/modules/agent/components/additions-editor.svelte` (save, saved line, failure), `D/shell/agent-region/selected-agent.svelte` (discard guard), `D/modules/agent/state/office-controller.ts` (`saveAdditions`, `submit`, `agent.changed` and `agent.additions.changed` handlers), `state/office-events.ts` (`upsertAgent` replaces the whole agent with a null last line; `withLine`, `withTask` patch helpers), `services/agent-service.ts`, `models/agent.ts` (`ACTIVE_STATUSES`, `isActive`), `components/session-list.svelte` (`Cannot continue: {reason}`), shared `D/shared/ui/text-field.svelte` (`errorId`), `select-field.svelte`, `failure-message.svelte`.
- **e2e:** `E/support/mock-core.ts` (`agent.additions.set` case, settings refusal pattern), `E/office.spec.ts` (additions, refusal text, continue offer, action record, accessibility), `E/agent-region.spec.ts` (inline `AxeBuilder`).
- **Rules:** `scripts/check-boundaries.sh` (no new dependency in domain or application; no module-to-module dependency); clippy `-D warnings`; `cargo fmt`; desktop `svelte-check`, eslint, prettier; no vendor, agent, or workflow names in public text; archived specs are not edited.

## Decisions

- **D1 Domain.** `Agent::redefine(&self, change: &DefinitionChange) -> Result<Agent, Vec<FieldFailure>>` builds the new agent through the same checks as `Agent::new` plus `DisplayName::parse`, `AgentCommand::parse`, and `split_command`, and collects every failing field instead of stopping at the first (FR-004). `DefinitionChange` holds `Option` for each field, and `project_id: Option<Option<ProjectId>>` so that `null` clears. A field equal to its stored value is dropped before the check, so it is neither a change nor a record entry (FR-009, SC-007).
- **D2 Status.** `AgentStatus::locks_definition()` is `Starting | Working | WaitingForInput | Asleep` (FR-003, A1). `is_running` keeps its meaning. The desktop gets the same predicate as `locksDefinition(status)` in `models/agent.ts`.
- **D3 Start and save never mix (FR-005).** `agents.definition_version` (data model) rises with each kept change. The store's `update_definition` writes only `WHERE id = ? AND definition_version = ?` and, when the change has a command, folder, or project, `AND status NOT IN (locked)`. The launcher's write of `starting` checks the version that `prepare` read, before the session row is inserted (today `begin_terminal` inserts the session and then writes the status; the order is swapped, and the `fail_never_started` path keeps writing its status after the check); on a mismatch it reads the agent again and prepares once more, then gives up with `conflict`. A save that finds a locked status is `refused`. A save whose version moved under it (another save won) reads the agent again, drops the fields now equal, checks once more, and writes; a second mismatch answers `conflict`. No lock spans an `await`. Reason: a process lock (like `BoardLock`) would have to cover the asynchronous `prepare`, which the store cannot hold.
- **D4 Wire.** `agent.update` as in `contracts/definition-protocol.md`: field errors through `invalid_fields`-style `fields` entries, locked fields as `refused` with `rule: "locked"`, a deleted agent as `not_found`. Its success answers the agent and sends `agent.definition.changed`. `agent.changed` is not used, because the desktop treats it as a full replace with a null last line (PB-5).
- **D5 Name.** A rename is allowed in any status and is the only field that a locked agent may change; a rename hitting `name_key` or the `NOCASE` index is a `taken` failure on `name`. A case-only rename of the same agent (Ada to ADA) passes, because the unique key belongs to the same row (edge case). The worktree branch is not touched (FR-006, A5).
- **D6 Own worktree.** An agent with its own worktree refuses `working_folder` and `project_id` with `locked` (FR-006), because its worktree belongs to the repository of its project at the create.
- **D7 Session origin.** `Session` gets `program` and `folder` (data model). `begin_session` stamps the program (same stem rule as the adapter registry, one shared function) and the effective folder that the launcher starts in. `update_definition` fills the agent's `NULL` session rows with the old values in the same transaction (A8). `continuation_of(session, adapter, origin)` takes the agent's current origin and answers "Started with another command or folder; it cannot be continued." on a mismatch. Every caller already holds the agent, so the session list, `session.continue` (refused with the reason, FR-007's person pick), and `continue_or_start_new` (resume and wake, which fall back to a new session with the reason in the record) all follow from this one check. A `NULL` row matches (A8).
- **D8 Record.** `AgentAction::DefinitionChange` with a detail `fields: name, command[; name: Ada -> Grace]`, never a command value; wire kind `definition_change`; desktop text "Changed the definition" in `DETAIL_ACTIONS`. The actor is the person, from `ActorScope`. This carries MODIFIED 0001/FR-011.
- **D9 Agent route (FR-008).** `agent_call.rs` routes `agent.update` from an agent connection to a new `H/server/agent_definitions.rs`, written like `agent_schedules.rs`. Checks in this order: the switch (D15); a smuggled actor field; a fresh tree snapshot, member or no role refused; the target must be a descendant (`is_descendant_of`), so an agent's own definition is refused; the secret-holder rule (FR-008): a request that changes `command`, `working_folder`, or `project_id` of a target that holds a secret grant or has an additions environment variable is refused with one `invalid` entry per named field (`rule: "secret_holder"`, a reason that says why) and nothing is changed; a name-only request passes. The agent module cannot see grants (module boundary), so the host answers "is a secret holder" from the secrets gateway for grants and the additions store for environment variables, once per request, at the time of the request; holds of the asker, the target, and the office through `hold_service` `refusal(caller, target, rows)` (not `read_refusal`, which passes no target); a `LimitKind::Create` slot reserved and given back when nothing is kept. Refusals go through `journal_refusal`. The name and command that the agent sends pass the secret replacement of 0026/FR-012 before anything else uses them. A passing request goes through the same host path as the person's: the agent gateway in `H/server/agent_requests.rs` gets a `handle_as(request, actor)` like `ScheduleRequests::handle_as`, and both the person's request and the agent route call it, so the presentation handler builds `agent.definition.changed` and `recorded_and_published` sends it to every window for either asker; FR-002 to FR-007 and FR-009 apply unchanged. `agent.update` is not added to `ALLOWED_REQUESTS`; the route sits beside the `board.` and `schedule.` routes.
- **D15 Switch (FR-010).** Setting `agents_edit_definitions` (`on`/`off`, default on, `parse_switch`), read per request through a settings source like `schedule_agent_settings_source.rs`. Desktop: a section like `agent-schedules-section.svelte` in the Safety view, text "Agents may edit agent definitions" with its state as text.
- **D16 Notification (FR-008).** `NotificationEvent::DefinitionChanged` (`ALL` grows to 12), one per kept agent change, naming the agent, the target, and the changed fields, never a command value; no Needs you item. The desktop notification list gets its text.
- **D10 Desktop form.** A new `definition-editor.svelte` in `D/modules/agent/components/`, placed in `settings-tab.svelte` above `AdditionsEditor`: Name, Command (text fields), Working folder (the shared `FolderField` of PR #246, `shared/ui/folder-field.svelte`, with `pickFolder` from `core/api`, when it has landed; else a text field that the picker change swaps), Project (select with "No project"), Own worktree as text. Locked fields show their value and one reason line (FR-003, FR-006); when a lock comes while values are unsaved, those values show beside the field until "Discard" (FR-003). "Save definition" is active only with a change and sends only the changed fields (FR-009). Field failures go under each field through `errorId` and focus moves to the first; other failures show "The definition was not saved." with the reason; a kept save shows "Definition saved." as a status line. An `agent.definition.changed` from another window while the form has changes shows "The definition changed in another window." and keeps the draft (FR-009). The tab's `isDirty` is the OR of both editors, so the existing discard guard covers both (PB-4).
- **D11 Desktop events.** `withDefinition(agents, agent)` in `office-events.ts` patches name, command, working folder, project, and worktree and keeps status, task, and last line; the controller handles `agent.definition.changed` with it, so every view that reads the agent list shows the new name (FR-001, SC-002).
- **D12 Mock.** `mock-core.ts` gets an `agent.update` case with the same rules (empty, 64 characters, taken ignoring case, empty command, relative folder, unknown project, neither folder nor project, locked statuses, worktree folder), the event, and a `definition_change` record entry; `session.list` in the mock answers `can_continue: false` with the reason for sessions marked with another origin.
- **D13 Constitution check.** Module boundaries: all server changes stay inside the agent module layers and the host; the wire type is reused, no new dependency. Public text: no vendor or agent names; the contract and data model sit beside the spec, not in the archive. Floor rules: the spec is committed in the same PR; builds and tests run one at a time.
- **D14 Commits.** `per-task`, as for earlier multi-task changes: approval of this plan authorizes one local signed commit per task on `feat/0037-edit-agent-definition`, nothing more. Push and PR need their own go-ahead.

## Scope

In: D1 to D14, the tests named per task, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; any change to create, to office additions, to the tree, or to templates.

## Tasks

### T1 Domain, store, and migration (D1, D2, D3 store side, D5, D6, D7 columns) (done)

Files: `M/domain` (`DefinitionChange`, `FieldFailure` rules, `Agent::redefine`, `AgentStatus::locks_definition`, `Session` fields), `M/application` (`AgentStore::update_definition`, `SessionStore` reads and writes of the origin), `M/infrastructure` (`0013_agent_definition_edit.sql`, `agent_repository.rs` `update_definition` with the version and status guards and the `NULL` session fill in one transaction, `session_repository.rs`).
Tests first: each failing rule alone and all together (SC-003 inputs: empty name, 65 characters, taken name in other case, empty command, unreadable command, relative folder, unknown project, neither folder nor project); a case-only rename of the same agent passes; equal values are dropped; `locks_definition` per status; `update_definition` refuses on a stale version and on a locked status for command, folder, project, and accepts a rename in a locked status; the `NULL` fill; migration test on a database with rows of every existing kind.
Depends on: none.
Done when: `cargo test -p agent-domain -p agent-application -p agent-infrastructure` and `scripts/check-boundaries.sh` pass, and an `advisor` review of the diff has no open blocking finding.

### T2 Session origin and continue check (D3 start side, D7) (done)

Files: `session_launcher.rs` (`begin_session` stamps program and effective folder; the version-checked `starting` write moves before the session insert in `begin_terminal`, and `fail_never_started` keeps its status write after that check; one retry), `continuation.rs` (origin argument and reason), its callers (`list_sessions_handler.rs`, `continue_session_handler.rs`, `resume_agent_handler.rs`), one shared program-stem function used by the adapter registry and the launcher.
Tests: a session started after a command change does not continue the old one; a flags-only change still continues (edge case); a project change for an agent with no folder blocks the old session; `session.continue` on such a session is refused with the reason and starts nothing; resume and wake fall back to a new session with the reason in the record; a save between `prepare` and the `starting` write makes the start use the new values and leaves no orphan session row; a `NULL` session matches.
Depends on: T1.
Done when: `cargo test -p agent-application -p agent-infrastructure` and the host tests for resume and wake (`cargo test -p office-harnessd resume`) pass.

### T3 `agent.update` for the person, event, and record (D4, D8) (done)

Files: `M/application/src/commands/update_definition/` (handler: find, drop equal fields, check, store, record), `M/presentation` (`agent_requests.rs` `DefinitionRequest::read`, dispatch entry, handler with `fields` failures, `definition_changed_event`), `agent_action.rs`, `H/bridges/action_recorder.rs`, host wiring.
Tests: wire tests for success (answer and event payload without `last_line`), each `invalid` rule with its `fields` entry, `refused` with `locked` per locked status and for a worktree folder, `not_found`, a request that names no field; one `definition_change` record entry per kept save naming the fields and no command value, 0 for a refused save (SC-007); two saves of different fields both kept (SC-009).
Depends on: T1, T2.
Done when: `cargo test --workspace --exclude office-harness-desktop`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check` pass, and an `advisor` review of the diff has no open blocking finding.

### T4 Agent route, switch, and notification (D9, D15, D16) (done)

Files: `H/server/agent_call.rs` (route), new `H/server/agent_definitions.rs`, `H/server/agent_requests.rs` (`handle_as`), `M/domain/src/value_objects/settings.rs` (`agents_edit_definitions`), a settings source bridge, `src/modules/notification/domain` (`DefinitionChanged`), the host notification bridge, host wiring.
Tests (host, like `H/tests/schedule_agent.rs`): with the switch on, a lead changes a stopped member's command: kept, 1 record entry with the lead as actor, 1 notification with no command value (SC-006); refused, recorded, unchanged for a member asker, a target outside the subtree, the lead itself, the switch off, the office on hold, the target on hold, and the rate limit reached (slot given back on refusal); a lead's change of a working member's command is refused as `locked`; a smuggled actor field is refused; the switch value read per request; a lead's kept rename sends `agent.definition.changed` to user clients (broadcast test); for a member with a grant, and for one with an additions environment variable, a lead's command, folder, and project changes are each refused with the field named, its rename is kept, and the person's change of the same fields is kept; a grant added after the check does not undo a kept change; the refusal for a secret holder is recorded through `journal_refusal` and asserted in the grant and the environment cases; the reason text is the same for both and names no grant or variable; a secret value in a lead's name or command is replaced before it is stored, shown, recorded, or notified; the OD-5 rule once decided.
Depends on: T3.
Done when: `cargo test -p office-harnessd` and `cargo test -p agent-domain -p notification-domain` pass, and an `advisor` review of the diff has no open blocking finding.

### T5 Desktop form and events (D2 desktop, D10, D11) (done)

Files: `D/modules/agent/models/agent.ts` (`locksDefinition`, definition fields), `services/agent-service.ts` (`updateDefinition`), `state/office-controller.ts` (`saveDefinition`, `agent.definition.changed`), `state/office-events.ts` (`withDefinition`), `components/definition-editor.svelte`, `D/shell/agent-region/settings-tab.svelte`, `D/modules/audit/models/action-entry.ts`, the Safety view switch section (D15), the notification text (D16), `components/session-list.svelte` only if the reason text needs no change (it shows the server reason today).
Tests: unit tests for `withDefinition` (status, task, last line kept), `locksDefinition`, the changed-fields diff, the controller save path and field failure mapping.
Depends on: T3 and T4 (wire shape, setting).
Done when: `bun test src`, `svelte-check` (0 errors), eslint, and prettier pass.

### T6 e2e and mock (D12; SC-001, SC-002, SC-004, SC-005, SC-008) (done)

Files: `E/support/mock-core.ts`, a new `E/agent-definition.spec.ts`.
Tests: change the command of a stopped agent and start it (SC-001); rename a working agent with a second page open and see the new name in the agent list, header, terminal label, team view, and office view of both within 2 seconds (SC-002); each refused input shows its field error (SC-003, desktop side); each locked status shows locked fields with the reason, and the unsaved values beside them when a lock arrives (SC-004, FR-003); a session from before a command change shows the reason and no Continue (SC-005); another window's save shows the note and keeps the draft (FR-009); axe on the form in default, locked, refused, and saved states, and a keyboard-only rename (SC-008); the discard guard covers the definition form (PB-4).
Depends on: T5.
Done when: the new spec, `E/office.spec.ts`, `E/agent-region.spec.ts`, and `E/terminal.spec.ts` pass locally, and the full Playwright suite passes in CI.

### T7 Docs and ship step (done)

Files: `specs/living/agent-definition/SPEC.md` (new living spec from the ADDED entries, User experience, Key entities, Success criteria, Edge cases, Assumptions, Out of scope, `## History` with `- 0037-edit-agent-definition - <date>` (the repository uses a hyphen, not a dash)), `specs/living/server-and-terminal/SPEC.md` (replace 0001/FR-011 with the MODIFIED text, `(modified by 0030, 0035, 0037)`, History line), `specs/living/agent-hierarchy/SPEC.md` (replace 0002/FR-008 with the MODIFIED text, History line), the change spec `status: shipped`, move `specs/changes/0037-edit-agent-definition/` to `specs/changes/archive/`, `README.md` only if it lists what the Settings tab can change (check first), a `qa-report.md` with the evidence.
Depends on: T1 to T6 and the final verification below.
Done when: the living specs hold the entries, no PRESERVED line is carried over, the archive path exists, `git grep -n "0037"` shows no broken path, and the public-text scan (no em dash, no vendor or agent names) is clean.

## QA and evidence

- Each task records its commands and their output under `.agents/work/0037-edit-agent-definition/evidence/`.
- Hands-on check on Linux with a built app: create an agent with command `cc`, fix it to the real CLI in the Settings tab, start it, see the CLI in the terminal; rename it while working; try to change its command while working and see the lock. Screenshots in the evidence folder.
- Heavy runs go through the floor build slot one at a time.

## Final verification

1. `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `scripts/check-boundaries.sh`, `cargo test --workspace --exclude office-harness-desktop`.
2. Desktop: `bun test src`, `svelte-check`, eslint, prettier, the Playwright files of T6 locally; the full suite in CI on Linux, macOS, and Windows.
3. Every row of the Traceability table has its evidence.
4. The hands-on check above.
5. The ship step (T7), then `/ac:verify`.

## Traceability

| ID                     | Tasks          | Evidence                                                                                      |
| ---------------------- | -------------- | --------------------------------------------------------------------------------------------- |
| FR-001                 | T1, T3, T5, T6 | wire rename test; `withDefinition` unit test; e2e two-window rename                           |
| FR-002                 | T1, T2, T3, T6 | store and wire tests; e2e command change and start                                            |
| FR-003                 | T1, T3, T5, T6 | `locks_definition` test; wire `locked` tests; e2e locked fields and unsaved values            |
| FR-004                 | T1, T3, T5, T6 | domain rule tests; wire `fields` tests; e2e field errors                                      |
| FR-005                 | T1, T2, T3     | version guard test; start retry test; wire `not_found`                                        |
| FR-006                 | T1, T3, T6     | worktree folder `locked` test; branch unchanged after rename                                  |
| FR-007                 | T2, T6         | continuation tests for list, continue, resume, wake; e2e reason in session list               |
| FR-008                 | T4             | host tests for the kept lead change and each refusal                                          |
| FR-009                 | T1, T3, T5, T6 | equal-field drop test; two-window wire test; e2e note keeps draft                             |
| 0001/FR-011 (MODIFIED) | T3, T5, T7     | record entry test (fields, no command value); audit text; living spec text                    |
| SC-001                 | T6             | e2e command fix and start; hands-on check                                                     |
| SC-002                 | T5, T6         | e2e two windows within 2 seconds, same session                                                |
| SC-003                 | T1, T3, T6     | rule tests with the 6 inputs                                                                  |
| SC-004                 | T3, T6         | wire refusals per locked status; e2e no editable field                                        |
| SC-005                 | T2, T6         | continuation and resume fallback tests; e2e                                                   |
| SC-006                 | T4             | host tests: kept lead change with record and notification; five refusals recorded             |
| SC-007                 | T3             | record count tests                                                                            |
| SC-008                 | T6             | axe states; keyboard-only rename                                                              |
| SC-009                 | T3             | two saves of different fields                                                                 |
| FR-010                 | T4, T5, T6     | switch parse and per-request read tests; Safety view switch e2e                               |
| 0002/FR-008 (MODIFIED) | T4, T7         | agent route tests; living spec text                                                           |
| PB-1                   | T6             | existing additions e2e in `office.spec.ts`                                                    |
| PB-2                   | T3             | existing create tests unchanged and passing                                                   |
| PB-3                   | T3             | existing schedule, board, and temp name tests pass; rename leaves record entries as they were |
| PB-4                   | T5, T6         | e2e discard guard with definition changes                                                     |
| PB-5                   | T1, T5, T6     | rename keeps tree place, sessions, task, last line (unit and e2e)                             |

## Owner decisions

- **OD-1 Spec approval.** The owner approved the spec on 2026-12-11. The review then changed FR-006 and FR-008 (OD-5); the owner is told and may overturn the change.
- **OD-2 Spec A1.** Closed 2026-12-11: no objection in the owner's reply; name in any status, other fields only while not running.
- **OD-3 Spec A2.** Closed 2026-12-11: no objection; no own-worktree toggle.
- **OD-5 Secret holders (independent review, high finding).** Decided 2026-12-11 as the safest answer, the owner may overturn it: an agent may not change command, working folder, or project of a secret holder; a rename stays allowed; the person is not limited (spec FR-008; D9; T4).
- **OD-4 Spec A3.** Closed 2026-12-11: the owner decided that CEO and team lead agents edit definitions too, under a setting (spec FR-008, FR-010, US4; plan D9, D15, D16, T4).
