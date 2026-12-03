---
status: completed
spec: specs/changes/archive/0034-scheduled-temp/SPEC.md
commits: per-task
---

# Plan: Scheduled temps (0034)

## Summary

A schedule gets a second target kind, "New temp". At each due time the office creates one member temp under a team lead that the person chose, types the schedule's text as the objective, and records the run. The schedule keeps running when the temp ends. It skips a run while its last temp has not ended, fails a run that the temp cap refuses, and switches itself off only when its parent is deleted or removed.

**What you get:**

- A target model in the `schedule` module: an agent, or a temp template (parent, CLI command, working folder, own worktree choice), plus the last temp of the schedule.
- A run path in the host that holds, skips, creates, starts, and settles a temp run, reusing the create of a temp that the person makes.
- The schedule as creator of the temp, with the schedule's name kept at the run.
- The Schedules view form and row for the new kind.

**Why this approach:** the 0025 run machinery (due times, missed runs, history, notifications, hold guard, actor) is kept for both kinds. Only the part that today finds an agent and queues a directive is replaced for the new kind by a part that creates a temp. Agent schedules keep their code path unchanged (PB-1).

**What it will not do:** a project, office additions, or secrets for a scheduled temp; a per-temp time limit (the temp cap, the idle limit, and the token cap bound a runaway temp, and the schedule stays blocked until the person ends it); a lead or any agent making schedules; stacked runs; a different objective per run; the CEO as parent.

**Shape of the work:** 7 tasks, one PR (`feat/0034-scheduled-temp`), one commit per task. **Effort:** L.

## Goal

Every FR, SC, and PB of `specs/changes/archive/0034-scheduled-temp/SPEC.md`, proven by unit, wire, and e2e tests, with CI green on Linux, macOS, and Windows.

## Context

Abbreviations: `M/` = `src/modules`, `H/` = `src/apps/office-harnessd/src`, `D/` = `src/apps/desktop/src`. Read at `main` fa86f54 on 2026-12-03. Line numbers drift; tasks name the symbol.

- **Schedule entity:** `M/schedule/domain/src/schedule.rs` (`Schedule.target: AgentId`, `OffReason { TargetDeleted, TimeMissed }`); validation in `validation.rs` (`Rule`, `validate_fields`).
- **Schedule application:** `M/schedule/application/src/services/schedule_service.rs` (`SaveInput`, `save`, target check through `TargetCheck`), `run_book.rs`, `common/models/run.rs` (`RunResult`, `NewRun`, `ScheduleRun`), `round_planner.rs`.
- **Schedule persistence:** `M/schedule/infrastructure/src/persistence/migrations/` (`SCRIPTS` holds 0001 and 0002; 0002 rebuilds both tables to add CHECKs, `target_agent_id TEXT NOT NULL`), `schedule_repository.rs`.
- **Schedule wire:** `M/schedule/presentation/src/contracts/schedule_requests.rs` (`SaveFields`, `known_fields`), `handlers/schedule_handlers.rs` (`save`, `run_now` refuses a deleted target), `mappings/schedule_json.rs` (`schedule_json`, `run_json`, `rule_code`). Responses are JSON objects; the desktop types are hand written.
- **Host run:** `H/server/schedule_run.rs` (`round`, `start_due`), `H/bridges/schedule_bridge.rs` (`launch`, `open_run`, `notify_once`, `notifies`, `forget_removed_targets`, `switch_off_for_removed_target`), `schedule_run_job.rs` (`drive`, `walk`, `hold_refusal`, `queue_blocking`, `conclude`, `record_result`), `schedule_links.rs` (`ScheduleLabels`), `bootstrap/schedule_services.rs`.
- **Temp create (0020):** `H/server/agent_requests.rs` (`handle`, `start_new_temp`), `M/agent/presentation/.../agent_handlers.rs` (`create_agent`, `new_temp`), `M/agent/application/.../create_agent_handler.rs` (`NewTemp { objective, creator }`, `require_room_for_temp`, `make_worktree`), role path `H/bridges/role_requests.rs` (`AgentCreatorBridge::create`) through the hierarchy port `agent_creator_ports.rs`.
- **Creator:** `M/agent/domain/src/value_objects/temp_mark.rs` (`creator: Actor`, `creator_text` writes `schedule:<id>`), `kernel/src/actor.rs` (`Actor::Schedule`), `H/server/temp_requests.rs` (`creator_name`) and `temp_run.rs` (`actor_phrase`) show "schedule <id>" today, not the name. `ActorScope::enter_labeled` keeps a label in the action record.
- **Hold guard:** `HoldService::guard_scheduled` in hierarchy (office hold and agent hold covering the target or an ancestor).
- **Desktop:** `D/modules/schedule/` (`models/schedule.ts`, `services/schedule-service.ts`, `state/schedules-controller.ts`, `components/schedule-form.svelte`, `schedule-history.svelte`, `views/schedules-view.svelte`), `e2e/schedules.spec.ts`, `e2e/support/mock-core.ts` (`schedule.*` cases).
- **Tests to extend:** `H/../tests/schedules.rs` (wire, 33 tests, fake clock and fake CLIs), `tests/temps.rs`, `tests/agent_secrets_redaction.rs` (`AGENT_TEXT_COLUMNS` lists `schedule_schedules.*` columns).
- **Rules:** a module crate depends on no other module crate (`scripts/check-boundaries.sh`); the host joins modules. No lint caps file length; clippy `-D warnings` applies.

## Decisions

- **D1 Target model.** `Target = Agent(AgentId) | NewTemp(TempTemplate)`, `TempTemplate { parent: AgentId, cli_command, working_folder, own_worktree: bool }`, `Schedule.last_temp: Option<LastTemp { id, name }>`. An old schedule is an agent schedule with no change (PB-1).
- **D2 Persistence.** Migration `0003_schedule_target_kind.sql`: copy-then-swap rebuild of `schedule_schedules` in one transaction (the 0002 pattern). New columns `target_kind` (`agent`|`new_temp`, default `agent`), `temp_parent_id`, `temp_cli_command`, `temp_working_folder`, `temp_own_worktree`, `last_temp_id`, `last_temp_name`; `target_agent_id` becomes nullable, with a CHECK that the fields of the chosen kind are set. `schedule_runs` gets nullable `temp_id` and `temp_name` (ALTER ADD COLUMN, no CHECK change). Off reason gets `parent_removed`.
- **D3 Wire.** `schedule.save` accepts `target_kind` (absent means `agent`), `parent_agent_id`, `cli_command`, `working_folder`, `own_worktree` (default true). Field errors name each failing field with its rule (FR-001). `schedule_json` and `run_json` carry the kind, the template, `last_temp`, and the run's temp. `schedule.run_now` refuses a deleted parent as it refuses a deleted target.
- **D4 Validation.** The schedule service gets a second port beside `TargetCheck`: `ParentCheck` (exists and role is team lead). The CLI command is checked by the rules the person's create applies (0001/FR-012); the host passes the same validator through a port so the schedule module copies no rule. The working folder is checked to be an existing folder.
- **D5 Run path.** A new job `TempRunJob` in `H/bridges/` runs for `NewTemp` schedules; `schedule_run_job.rs` keeps the agent path untouched. Order: (1) `open_run` as today (a run still open gives the 0025/FR-008 skip); (2) last temp check: when `last_temp` exists and the agent still exists (any status, A4), record `skipped` with "previous temp still exists", its name and status, and notify once; (3) `guard_scheduled(create, parent)` before the create, and again just before the insert, with the hold as the reason and no notification (as today); (4) create the member temp under the parent's team through the same code as a person's create (`create_agent` handler with `NewTemp { objective: text, creator: Actor::Schedule(id) }`, labeled scope), with the name `<schedule name cut> <n>`, n the lowest free number (D6); (5) start the CLI and queue the objective as `start_new_temp` does, then settle `submitted` with `temp_id` and `temp_name`, and save `last_temp`. Cap refusal gives `failed` with the cap text and its value (FR-004). A missing folder, missing parent, or a worktree failure gives `failed` with the reason and nothing left behind (FR-005). A CLI that does not start (sign-in check or other) gives `failed` and ends the temp as 0020 ends a temp whose CLI failed. No rate limit counts the run: the run enters the scope as the schedule, which the limits do not count (0025 A4).
- **D6 Name.** `TempNamer` in the agent module: schedule name cut to fit the 64-character agent name rule minus the suffix, a space, and the lowest whole number from 1 that no agent uses (case-insensitive, as the unique index). The insert retries on a name conflict with the next number, bounded to 10 tries, so two runs in one minute cannot collide.
- **D7 Creator label.** `TempMark` keeps `creator: Actor` and gains `creator_label: Option<String>` (the schedule's name at the run); the finished temp entry copies it. Migration `0013_temp_creator_label.sql` in the agent module (the next free number; T3 confirms it) adds the column to the agents' temp mark and to finished temps. `creator_name` and `actor_phrase` print "<label> (schedule, made by the person)" and fall back to "schedule <id>" when there is no label. The action record already carries a label through `ActorScope::enter_labeled`.
- **D8 Parent removal.** `forget_removed_targets` also scans `NewTemp` schedules for a parent that is gone and switches them off with the off reason `parent_removed` and one notification (FR-006). It runs on the same hooks as today: the person's delete, a subtree delete, and the end of a temp that is a parent (a temp cannot be a parent because a parent must be a team lead, so only delete paths apply; T5 proves each). A temp of a run that ends leaves the schedule on: no code touches the schedule when a temp ends except the skip check at the next run.
- **D9 Restart.** Nothing new: the 0025 missed-run rule yields no run for passed due times; an `interrupted` last temp still exists, so the next due time is skipped (PB-3, SC-007). `fail_open_runs` at start covers a run open at a stop.
- **D10 Desktop.** The form gets a target kind control (default "Existing agent"), and for "New temp" a parent select (team leads with their team's name), the CLI command, the working folder, and the own worktree check; the agent select is hidden. Where no team lead exists the form says that a new temp needs a team lead and Save stays off. The row shows "New temp under <parent>", the last result with the temp's name, and a button that opens the temp while it has not ended, or its finished temp entry after. Keyboard and text status as the rest of the view (PB-8).
- **D11 Out of scope, stated for the ship step.** The living spec gets one line each: no project, office additions, or secrets for a scheduled temp; no per-temp time limit (a runaway temp is bounded by the temp cap, the idle limit, and the token cap; the schedule stays blocked until the person acts).

## Scope

In: the work in D1 to D11, the specs and docs that the ship step updates, the tests listed per task.

Out: the Out of scope list of the spec, plus D11. No change to agent schedules, to the temp cap or idle limit, to the agent's connection, or to the 0002 tree rules.

## Tasks

### T1 Schedule domain, application, and persistence (D1, D2, D4, D9)

Files: `M/schedule/domain` (`Target`, `TempTemplate`, `LastTemp`, `OffReason::ParentRemoved`, validation rules for the new fields), `M/schedule/application` (`SaveInput` with the target, `ParentCheck` and a `CommandCheck` port, `RunBook` carrying the run's temp, `ScheduleStore`), `M/schedule/infrastructure` (`0003_schedule_target_kind.sql`, repository read and write of both kinds).
Tests (first): validation table per field and per rule with the field names (FR-001); an old row loads as an agent schedule; round trip of both kinds across reopen; migration test with rows of every existing kind and result kept (SC-013); the target CHECK refuses a half-set kind; history keeps the run's temp.
Done when: `cargo test -p schedule-domain -p schedule-application -p schedule-infrastructure` passes and `scripts/check-boundaries.sh` passes.

### T2 Schedule wire (D3) (depends on T1)

Files: `M/schedule/presentation` (`SaveFields`, `known_fields`, `read_target_and_repeat`, `schedule_json`, `run_json`, `rule_code`, `run_now`), `H/server/schedule_requests.rs` only if a route changes.
Tests: save of each kind, an unknown kind refused, field errors for each broken field, a save with no `target_kind` is an agent schedule, `run_now` refuses a deleted parent, the JSON carries the template and last temp.
Done when: the crate tests pass.

### T3 Agent module and creator label (D6, D7), independent of T1 and may run beside it

Files: `M/agent/domain` (`TempMark.creator_label`, `TempNamer`), `M/agent/infrastructure` (migration for the label on the temp mark and on finished temps; rows read and written), `M/agent/application` (`create_agent_handler`: name retry on conflict, label passed through `NewTemp`), `H/server/temp_requests.rs` and `temp_run.rs` (`creator_name`, `actor_phrase`).
Tests: lowest free number with gaps and with a returned number, a name cut to 64 characters, conflict retry, the label survives the end of the temp into the finished entry, a temp made by a person or an agent shows as before (0020/PB-7), the migration keeps old rows.
Done when: `cargo test -p agent-domain -p agent-application -p agent-infrastructure` passes and the `tests/temps.rs` creator cases pass.

### T4 Host run path (D5) (depends on T1, T3)

Files: `H/bridges/temp_run_job.rs` (new), `schedule_bridge.rs` (`launch` branches on the kind; the skip check; `notifies` for the new results), `schedule_run_job.rs` (no change to the agent path beyond the branch), `bootstrap/schedule_services.rs` (the ports), `H/bridges/role_requests.rs` or the agent gateway call used to create the member under the parent's team.
Wire tests in `tests/schedules.rs`: SC-001 (create, own worktree, terminal gets the text, creator named), SC-002 (5 days, temp ends, schedule stays on, 0 notifications), SC-003 (two skips, one notification, next due creates), SC-004 (cap, `failed`, 3 results, 1 notification, 0 holds), SC-005 (office hold and agent hold on the parent), SC-007 (restart, interrupted last temp), SC-008 (folder removed, not a git repo), SC-009 (not signed in), SC-010 (10 schedules, cap 8), the FR-003 case of a previous run with no result.
Done when: those tests pass in the build slot, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass.

### T5 Parent removal and agent-schedule regression (D8) (depends on T4)

Files: `schedule_bridge.rs` (`forget_removed_targets` for both kinds, `switch_off_for_removed_target` with the new reason and text), `agent_requests.rs` hook only if a path is missed.
Tests: SC-006 (the person deletes the parent: off with the reason within 2 seconds, one notification, no run later), a subtree delete containing the parent, SC-012 (an agent schedule whose target is a temp that ends switches off; an asleep target is woken, both as in 0025), the end of a scheduled temp leaves the schedule on, `switch on` refused until another parent is saved (FR-006).
Done when: the wire tests pass and the 0025 tests in `tests/schedules.rs` pass unchanged.

### T6 Desktop (D10) (depends on T2 for the contract only)

Files: `D/modules/schedule/*` (model with `Target`, draft, `saveFields`, `draftProblems`; form; row and history; view), `e2e/support/mock-core.ts` (`schedule.*` accepts the new fields and returns the template, last temp, and the run's temp), `e2e/schedules.spec.ts`, the temps view shows the creator label from T3.
Tests: unit tests for the draft rules of the new kind; e2e with the keyboard only (SC-011: make, Run now, open the last temp, open its finished entry), no team lead says so and Save is off, field errors per field, skipped and failed results show their reason as text, kind control and parent select are labelled, axe 0 serious violations, 360 px width without horizontal scroll.
Done when: `bun run check`, `lint`, `format:check`, `bun test src`, and the new e2e pass headless.

### T7 Docs and evidence (depends on T1 to T6)

Files: `docs/ARCHITECTURE.md` (schedule module, the run path, the creator label, the Schedules view), the living specs `scheduled-directives` (merge the 0034 deltas, A14 scoped, D11 lines) and `temporary-agents` (creator may be a schedule), the spec status to `shipped`, the change folder to the archive, `qa-report.md` with one row per FR, SC, and PB and the command that proved it, and a link check on `specs/`.
Done when: every SC has evidence in the QA report and the link check passes.

## Traceability

| Criterion                          | Tasks      | Evidence                                                                                        |
| ---------------------------------- | ---------- | ----------------------------------------------------------------------------------------------- |
| FR-001                             | T1, T2, T6 | validation table, wire field errors, e2e field errors                                           |
| FR-002                             | T3, T4     | SC-001 wire test, namer tests                                                                   |
| FR-003                             | T4         | SC-003 wire test, the open-run case                                                             |
| FR-004                             | T4         | SC-004, SC-005 wire tests                                                                       |
| FR-005                             | T4         | SC-008, SC-009 wire tests                                                                       |
| FR-006                             | T5         | SC-006, SC-002 wire tests                                                                       |
| FR-007                             | T4         | notification counts in SC-002, SC-003, SC-004                                                   |
| FR-008                             | T6         | e2e of the form and the row                                                                     |
| FR-009                             | T3, T6     | label tests, temps view e2e                                                                     |
| SC-001 to SC-005, SC-007 to SC-010 | T4         | named wire tests                                                                                |
| SC-006, SC-012                     | T5         | named wire tests                                                                                |
| SC-011                             | T6         | keyboard e2e                                                                                    |
| SC-013                             | T1         | persistence and migration tests                                                                 |
| PB-1, PB-2                         | T1, T5     | the unchanged 0025 tests                                                                        |
| PB-3                               | T4         | SC-007                                                                                          |
| PB-4, PB-7                         | T3, T4     | the existing `temps.rs` cases and the creator cases                                             |
| PB-5                               | T2         | no new agent-connection request: a test that the agent connection refuses `schedule.*` as today |
| PB-6                               | T4, T5     | SC-005, SC-009, SC-012                                                                          |
| PB-8                               | T6         | keyboard e2e, text results, axe                                                                 |

## Verification

- Before a heavy build: load below 14, `free -g` at least 6 GB, one build or test at a time on the floor, headless only (`DISPLAY` and `WAYLAND_DISPLAY` unset).
- Rust: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --exclude office-harnessd-desktop` (the desktop crate cannot build where `dbus-1` is missing; CI builds it), `scripts/check-boundaries.sh`.
- Desktop: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, headless `bunx playwright test`.
- Link check on `specs/` and `docs/`.
- CI green on Linux, macOS, and Windows.
- Repo text check before each push: no agent names, no workflow words, no em dash, no zero-width characters (grep the diff).
- Real-surface check, headless: the real server with a fake CLI and a new-temp schedule due 3 minutes ahead (SC-001), watched in the temps view data and the action record.

## Risks

- **R1 Table rebuild of a shipped table.** Mitigation: copy-then-swap in one transaction and a migration test with rows of every kind and result.
- **R2 Create path reuse.** The person's create is a request path with the gateway's holds and sweep wait. A schedule must not go through the person's request code in a way that counts a rate limit. Mitigation: D5 calls the handler under the schedule actor, and the SC-004 and SC-005 tests assert 0 holds and no counted action.
- **R3 Name races.** Two schedules with the same name prefix due in one minute. Mitigation: D6 retry with the next number, and SC-010 runs 10 schedules at once.
- **R4 Actor and label reach.** The label touches the temp mark and finished entries in three layers. Mitigation: T3 lands before T4 and keeps the old fallback text, so a row without a label still renders.
- **R5 Size.** About 7 layers are touched, but each task has its own tests and one commit, so a split stays possible.
- **R6 A temp that never ends blocks its schedule** (accepted by the owner for v1, D11). The skip notifies once so the person knows.

## Result

T1 to T7 are done, one commit per task on `feat/0034-scheduled-temp`.

**What shipped**

- The `schedule` module has the target kinds `Agent` and `NewTemp` (parent, CLI command, working folder, own worktree choice) and the last temp of a schedule. Migration 0003 rebuilds the schedule table for them, and the off reason `parent_removed` is new.
- The wire saves and returns both kinds, names each failing field, and refuses `run_now` for a deleted parent.
- The agent module has `TempNamer` (lowest free number, cut to 64 characters, retry on a name conflict) and the creator label on the temp mark and on finished temps (migration 0011).
- The host run path (`temp_run_job.rs`) skips, holds, creates, starts, and settles a run of a new-temp schedule. The parent that is deleted or removed switches the schedule off with one notification.
- The Schedules view has the kind control, the temp fields, the row with the last temp and its control, and the creator label in the temps view.
- `docs/ARCHITECTURE.md` and the living specs `scheduled-directives` and `temporary-agents` are updated. The change is archived with its QA report.

**Tests**

- Wire: 16 new tests in `src/apps/office-harnessd/tests/schedules.rs` (49 in the file, 33 before), named `sc_001_` to `sc_010_` for the success criteria, plus the creator label, the end of a scheduled temp, and the open-run case.
- Module crates: validation, service, repository, migration, handler, namer, create handler, and mapping tests in `schedule-*` and `agent-*`; host tests for the run job and the label.
- Desktop: 12 new unit tests and 7 new e2e tests in the block "new temp target" (24 in `e2e/schedules.spec.ts`, 17 before).

**Deviations** (also in the spec)

- The run's temp is recorded by its own store write (`record_run_temp`), not inside the settle.
- The second hold check sits right before the create request, not inside the handler just before the insert.
- The objective goes through the schedule's directive queue, so the run settles `waiting`, then `submitted`; a hold before the first typing gives `refused`, not `withdrawn`.
- A CLI that does not start fails the run with "the CLI did not start: <reason>"; the temp watcher ends the temp.
- SC-010 ran with own worktree off.
- `creator_label` is always in the temp JSON (`null` for a person or an agent).
- A missing required new-temp field in a save is a plain invalid answer without a field list.

**Not proven here:** a run with a real CLI, 5 real server restarts, the 5 days of SC-002 on a real clock, the desktop against the real server, clippy and the desktop Rust crate on this machine. See the QA report.
