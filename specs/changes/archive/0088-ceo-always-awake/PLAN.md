---
status: in_progress
spec: specs/changes/active/0088-ceo-always-awake/SPEC.md
commits: per-task
approved_by: ahmet-cetinkaya (owner-proxy plan gate)
approved_at: 2026-12-20
---

# Plan: the CEO stays awake and wakes its team (0088)

## Summary

A new office loop keeps each CEO awake whose switch "Keep this CEO awake" is on. When the server starts, the loop continues or wakes that CEO once the sweep of leftover processes has ended. When the CEO's CLI ends by itself, the loop starts it again after 10 seconds, then 60 seconds, then 5 minutes. After three short runs in a row the loop stops trying and puts the CEO on hold. The person's Stop, every hold, and an archive always win. The CEO's Details tab and its Organization row show the keep-awake state as text. After each server start, the CEO gets one startup report in its queue, listing the agents of its team that are interrupted or asleep. A CEO, and a team lead for its own team, can now put an idle descendant to sleep and wake an asleep one, under the holds and the lifecycle limit of its other requests.

**Why this approach:** the loop reuses the person's resume and wake paths (`ResumeContext::run_resume`, `ResumeContext::wake`), so the check period, the new-session fallback, the resume hold, and the result texts stay in one place. One pure rule function decides what the loop does for each CEO on each tick, and the plan tests it without a server. The only new stored state is one column (the switch) and one small table (short runs). Every timing value lives in `ServerOptions`, so host tests run in seconds.

**What it will not do:** keep a team lead, a member, or a temp awake; start any interrupted agent other than a kept-awake CEO; let an agent continue a stopped descendant (DV-1).

**Shape:** 12 tasks (T0 to T11), one PR, one signed commit per task. **Effort:** XL. **Main risk:** to tell an end "by itself" from an end the office caused, the loop reads only the status: `exited` or `failed` is by itself; `stopped`, `asleep`, `interrupted`, and archived are caused. T3 proves this for each end path (person stop, sleep, archive, delete, server stop, sign-in stop, options retry). **Deviations to confirm at the gate:** DV-1 (0074/FR-009 stays "interrupted" by the owner's 0074 decision DV-3; the MODIFIED entries of 0088 for it are dropped) and DV-2 (ship into a new living spec, because `agent-hierarchy` already holds 31 requirements).

## Goal

Every FR, SC, US scenario, PB, and kept MODIFIED entry of `specs/changes/0088-ceo-always-awake/SPEC.md` holds on the delivered state. Unit, host, and e2e tests prove each one. The change is merged into its living specs and archived.

## Context

Abbreviations: `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `M/<name>/` = `src/modules/<name>`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read at the 0074 head `ceefa38` (0074 merged with main `1598e96`) on 2026-12-20. 0074 is not on main yet, and this branch sits on top of it. Line numbers drift, so tasks name the symbol.

Design artifacts beside the spec: `data-model.md` (switch column, state table) and `contracts/keep-awake-protocol.md` (requests, JSON, event, report text).

- **Server start:** `H/bootstrap/services.rs` `start_with` marks running agents `interrupted` (`mark_running_as_interrupted`), then `OrphanSweep::prepare`. The sweep runs once on its own task (`H/sweep/orphan_sweep.rs` `spawn`). `FinishOnDrop` calls `SweepGate::finish` (`H/sweep/sweep_gate.rs`). `wait_until_done` returns `Err(ServerStopping)` on stop. Loops that stop with the server: `H/server/idle_sleep_run.rs` `spawn` and `H/server/schedule_run.rs` `spawn(stopping)`; the stop channel is created in `H/server/running_server.rs`.
- **Resume and wake:** `H/server/resume_requests.rs`:
  - `resume_for(agent, actor)` accepts only `Interrupted` and spawns `run_resume`.
  - `wake` claims `WakeBook::claim_for_person`; `WakeBook::claim_as` is in `wake_book.rs`.
  - `plan_entry` gives `can_continue`, `held`, and `unclean_stop` (the leftover "may still run" mark of 0013/FR-008, read from the sweep summary).

  `H/server/resume_run.rs`:
  - `ResumeContext` holds `check_period` (`RESUME_CHECK_PERIOD` = 20 s in `server_options.rs`).
  - `run_resume`, `fall_back` (a new session with the office as actor), `hold` (`hold_by_office`), `ResumeResult` and its events, `end_of(status)` (exited or failed means `ByItself`), `wake`, `wake_with_result`, `wake_and_wait`.
- **Ends:** `H/bridges/agent_status_bridge.rs` turns a terminal exit into a status. A sign-in stop gives `failed` (`ExitedWithFailure`). An options retry keeps the status with no frame (0057 D11). `H/server/terminal_host.rs` `stop` marks every stop for the options retry only, so no stop cause is stored anywhere.
- **Holds:**
  - `M/hierarchy/application/src/commands/hold/hold_service.rs`: `list`, `hold_by_office` (returns `None` when the agent is already held; notifies through `HoldNotifierBridge::resume_held`), `guard`, `release_hold`.
  - `M/hierarchy/domain/src/services/hold.rs` `hold_refusal(holds, rows, caller, target)` is the cover check.
  - `H/bridges/hold_bridges.rs` `HoldJournalBridge::released` is the only release hook.
- **Idle sleep:**
  - `H/server/idle_sleep_run.rs` `round` keeps only `WaitingForInput` agents, then calls `IdleSleepGate::blocking_reason`.
  - `H/bridges/idle_sleep_gate.rs` `check()`: the idle time first, then Needs you, the permission ask, queued entries, text at the input line, holds, and running children. `keeps_from_idle_end` is for temps.
  - `M/agent/application/src/commands/sleep_agent/sleep_agent_handler.rs`: the status check, the first `blocking_reason`, `GateScope`, the second `blocking_reason`, `ender.sleep`, then the journal entry `Sleep` with "idle for N minutes".
  - `agent.sleep` is refused on every client connection (`connection.rs` `OFFICE_ONLY_SLEEP`).
- **Agent gate:**
  - `H/server/agent_call.rs`: `ALLOWED_REQUESTS`, `answer_request`, `smuggled_field` (`FORBIDDEN_FIELDS` = actor, caller), `answer_office_request` (self refusal, archived target, `check_descendant`, `refuse_outside_subtree`), `guard_office_request` (`AgentAction::Lifecycle`, holds, then rate limit, then the automatic hold).
  - `H/server/agent_continue.rs`: `agent.resume`, `session.list`.
  - `H/server/agent_board.rs`: `role_refusal`, `refuse`.
  - `M/hierarchy/domain/src/services/rate_limits.rs`: `LimitKind::Lifecycle`, name "starts, stops, and new tasks by one agent", `DEFAULT_LIFECYCLE_LIMIT` = 10.
- **Queue:** `M/hierarchy/application/src/commands/send_directive/`:
  - `directive_queue.rs` `Origin`, with `EndNotice`, `OfficeNotice`, and `BriefingUpdate`.
  - `send_directive_handler.rs` `push_office_notice` (person sender, no hold, no rate window).
  - `directive_queue_wake.rs` `wants_wake`: office text never wakes.
  - `waiting_list.rs` `EntryKind`.
  - `M/hierarchy/infrastructure/.../kept_entry_repository.rs` keeps entries across restarts.
- **Report data:**
  - Session lines: `session.list` (`task_name`, `started_at`, `can_continue`).
  - `waiting_count(target)` and `hold_refusal`.
  - `tree_rules.rs` `descendants_of`, `tree_query.rs` `store_snapshot` (rows carry `role`, `Role::Ceo`).
  - `M/secret/application/src/redactor.rs`.
- **Agent store:**
  - Migrations: `M/agent/infrastructure/src/persistence/migrations/mod.rs` `SCRIPTS`, last `0017_agent_approved_settings.sql`.
  - `agent_repository.rs`: column list, `AgentRow::read`, insert, `write_persona` (the model for a non-definition field).
  - `M/agent/domain/src/entities/agent.rs`.
  - `M/agent/presentation`:
    - `contracts/agent_requests.rs`: `DefinitionRequest` refuses unknown keys; `PersonaRequest`.
    - `handlers/agent_handlers.rs`: route table, `set_persona`.
    - `mappings/entities.rs`: `agent_json_with_task`.
    - `mappings/events.rs`: `definition_changed_event`, `agent_status_event`.
  - `H/bridges/backup_rules/coverage.rs` lists every `agent_agents` column.
- **Host enrichers:** `H/server/agent_requests.rs` `add_hook_states`/`fill_hook_states`, `add_places`/`fill_places`, `agent_objects`. `H/server/hook_events.rs` is the model for a state event.
- **Record and notices:**
  - Record: `M/kernel/src/actor.rs` (`Actor::Office`), `M/agent/application/src/common/actor_scope.rs`, `action_journal.rs` `record_detailed`.
  - Record kinds: `M/agent/application/src/common/models/agent_action.rs`, `H/bridges/action_recorder.rs`, `M/audit/domain/src/action_kind.rs` (`ALL` = 47).
  - Notifications: `M/notification/domain/src/enums/notification_event.rs` (`ALL` = 15), `H/bridges/notification_bridge.rs` (`record_leftover_kept` is the model).
- **Desktop:**
  - Agent model: `D/modules/agent/models/agent.ts` (`Agent`, `readHook`, `listStatusText`).
  - Agent state: `state/office-events.ts` (`withDefinition` copies listed fields only; `withHook`), `state/office-controller.ts` `handleEvent`, `services/agent-service.ts`.
  - Agent views: `D/shell/agent-region/settings-tab.svelte`, `D/modules/agent/components/agent-details.svelte`, `D/modules/organization/components/organization-row.svelte`.
  - Switch pattern: `D/modules/hold/components/agent-definitions-section.svelte` (`role="switch"`).
  - Kind texts: `D/modules/audit/models/action-entry.ts`, `D/modules/notification/models/notification.ts`, `D/modules/waiting/models/waiting-entry.ts`.
  - Limit labels: `D/modules/hold/models/limits.ts`.
  - Mock: `E/support/mock-core.ts` (`createAgentRow`, `updateDefinition`, `agent.list`).
- **Docs:** `docs/agent-lifecycle.md` (lines "none starts by itself", "Nothing starts it except your action", "No agent starts without your action", and the list of what keeps an idle agent awake), `docs/getting-started-linux.md` ("No agent starts without you"), `docs/agent-api.md`.
- **Living specs:** `specs/agent-hierarchy/SPEC.md` (367 lines, 31 requirements), `specs/idle-sleep/SPEC.md` (0018), `specs/hold-and-limits/SPEC.md` (the 0007 A3 table row).

## Decisions

- **D1 Switch storage (FR-001).** Column `keep_awake` with default 1 for every row (data model). The switch counts only while the tree gives the agent `Role::Ceo`, because the agent store has no role and a migration cannot read the hierarchy module. Person request `agent.keep_awake.set`: the agent use case `SetKeepAwake`, modeled on `SetPersona` (no status lock, no definition version), routed by the host. The host refuses a target that is not a CEO of the tree with "only a CEO has the keep-awake switch". It writes the record kind `keep_awake_change` with the detail `on`/`off`. The JSON fields are `keep_awake` and `keep_awake_state` (contract).
- **D2 Person-only (FR-001, SC-010).** On the agent connection, `agent.keep_awake.set` gets an explicit branch in `answer_request` before the allowlist. A `keep_awake` key in `agent.update` or `agent.persona.set` is caught before the request is read. Each is refused with "only the person changes the keep-awake switch" and journaled with the caller as actor, for every role.
- **D3 The keep-awake loop (FR-002 to FR-005).** New `H/server/keep_awake_run.rs`, spawned in `running_server.rs` beside the idle-sleep loop with the same stop channel. It waits on the sweep gate, then runs the start pass of FR-002 once, then ticks every `ServerOptions::keep_awake_tick` (default 1 s).
  - **The rule.** For each CEO with the switch on, the pure function `keep_awake_rules::decide(input) -> Decision` (new `H/server/keep_awake_rules.rs` with `keep_awake_rules.tests.rs`) gets the status, archived, the holds, the stored row, the last session end time, the leftover mark, and now. It returns:
    - `Nothing(state)`, or
    - `Start { kind: Continue | Wake, reason }`, or
    - `GiveUp`, or
    - `Wait(state, next_start_at)`.
  - **Short runs.** "End by itself" means status `exited` or `failed` (sign-in stop included). A short run is an end within `keep_awake_healthy_run` (default 10 min) of `last_start_at`, also an end caused by a server stop: status `interrupted` at the start pass with a session end within 10 min of `last_start_at`. A start that has not reached a running status counts as well. Waits: `keep_awake_waits` = `[10 s, 60 s, 5 min]`, indexed by `short_runs`.
  - **Start pass (FR-002, DV-3).** The start pass takes a kept-awake CEO that is `interrupted` or `asleep`, and also one that is `exited` or `failed`, not stopped by the person, and not given up: such a CEO had a keep-awake start that still waited when the server stopped. It gets `Start` with the reason "kept awake: server start", and its `short_runs` is kept. Only after the start pass does the tick rule treat an `exited` or `failed` CEO as an end by itself.
  - **Healthy run.** A run longer than the healthy time sets `short_runs` to 0 on the tick that sees it. The loop writes the row only on a change.
- **D4 Starting the CEO.** Each keep-awake start enters `ActorScope::enter_labeled(Actor::Office, ...)`. The record detail is "kept awake: server start" or "kept awake: the CLI ended by itself", through `record_detailed`.
  - A continue of an interrupted, exited, or failed CEO goes through a new `ResumeGateway::keep_awake_continue(agent)`. Like `resume_for`, it accepts `Interrupted`, `Exited`, or `Failed` and refuses a running agent. It calls `run_resume` with `Actor::Office`, so the check period, the fallback of 0013/FR-004, the resume hold of 0013/FR-005, the sign-in check, and the result events stay the same.
  - A wake of an asleep CEO claims `WakeBook::claim_as(agent, WakeCause::Office)` (a new cause, if none fits) and calls `ResumeContext::wake(agent, Actor::Office, ticket)`.
- **D5 Holds (FR-004, FR-003).** The loop checks `hold_refusal` on every tick, so a start that is due waits while any hold covers the CEO, and runs on the first tick after the release (well within 10 s). The release hook needs no change.
  - **Giving up.** After the third short run, or when the resume hold of `run_resume` held the CEO, the loop sets `gave_up = 1`. It then calls `hold_by_office(ceo, "kept awake: stopped trying after 3 short runs")`. That call already notifies the person once. When the resume hold already holds the CEO, `hold_by_office` returns `None` and sends no second notice.
  - **Starting again.** A release of that hold, or the person's start, continue, or wake of the CEO, clears `gave_up` and `short_runs`. The loop sees the hold gone, or a running status that it did not start.
- **D6 Leftover mark (FR-002, SC-009).** At the start pass the loop reads `unclean_stop` through the same function that `plan_entry` uses (made `pub(super)`). A CEO whose last session may still run gets no start and the state `may_still_run`. The person gets one notification of the new kind `keep_awake_waiting` that names the CEO, sent through `NotificationBridge::record_keep_awake_waiting`, modeled on `record_leftover_kept`.
- **D7 Startup report (FR-006).** New queue origin `StartupReport { text }`:
  - `wants_wake` is false for it. `kept_entry_repository` does not keep it, so a restart drops an undelivered report and the next start pass makes a new one. `EntryKind::StartupReport` has the wire word `startup_report`.
  - New `SendDirectiveHandler::push_startup_report(ceo, text)`, modeled on `push_office_notice`.
  - New `H/server/startup_report.rs` builds the text in the contract's form. Each name and task name passes the redactor, at most 50 lines, then "and <k> more". The loop sends it when the CEO's first session after this server start shows a running status and one `check_period` has passed since that session started. A set in memory, keyed by server start, keeps it to one report per CEO. The trigger works whatever started the session (person, office, schedule).
- **D8 Idle sleep never ends a kept-awake CEO (FR-004, 0018/FR-002 (h)).** `IdleSleepGate::check()` gets condition (h): the agent is a CEO of the tree with `keep_awake` on. It is checked in both `blocking_reason` calls of the sleep handler, so a switch turned on during a sleep check also stops the sleep. An agent's `agent.sleep` of a kept-awake CEO is refused in the route (D9).
- **D9 Sleep and wake by agents (FR-007 to FR-009).** New `H/server/agent_sleep_wake.rs`, routed from `answer_request` by an exact kind list (`agent.sleep`, `agent.wake`).
  - **Check order:** smuggled field; role (`role_refusal`: CEO, or a team lead for its own subtree); self refusal; archived target; subtree (`check_descendant`, `refuse_outside_subtree`); a kept-awake CEO target is refused by the subtree rule (DV-5); `guard_office_request` with `AgentAction::Lifecycle` (holds, limit, automatic hold); then the action under `ActorScope::enter(Actor::Agent(caller))`.
  - **Sleep.** It runs the agent use case with a new `SleepReason::AskedBy { name }` next to `Idle { minutes }`. For `AskedBy`, the gate's new `blocking_reason_except_idle` skips only the idle time. The journal detail becomes "put to sleep by <name>" (0018/FR-003). A refusal names the condition, through the gate's reason text.
  - **Wake.** It refuses a target that is not `Asleep` with "the agent is not asleep". Otherwise `claim_as(target, WakeCause::Agent(caller))` and `wake_with_result(target, Actor::Agent(caller), ticket)`, and the answer carries the result and its 0018/FR-008 text.
  - **Limit and notifications.** The lifecycle limit gets the name "starts, stops, new tasks, sleeps, and wakes by one agent", with the same key and default. No notification is sent for the person. The status events that exist already update the Organization and Office views.
- **D10 Timing in options.** `ServerOptions` gets `keep_awake_tick`, `keep_awake_waits`, and `keep_awake_healthy_run`, with the spec's values as defaults, which a unit test asserts. Host tests set them short (for example 200 ms, 400 ms, 800 ms, and 2 s), so SC-002 and SC-012 run in seconds.
- **D11 State to the window (FR-005).** `fill_keep_awake` in `agent_requests.rs` beside `fill_hook_states` adds `keep_awake_state` to every agent object. The loop keeps the last state per CEO and publishes `keep_awake.changed` on each change, within one tick. The desktop builds the 7 texts of FR-005 from `state`, `short_runs`, `next_start_at` (counting down each second), and `hold_reason`.
- **D12 Constitution check.** No `CLAUDE.md` in the repository. `docs/ARCHITECTURE.md` and `scripts/check-boundaries.sh` apply:
  - Module boundaries: the agent module gets the column, the table, and the use cases. The hierarchy module gets the origin and the push function. The cross-module joins (role, holds, queue) sit only in `H/server` and `H/bridges`.
  - Public text: no other product names, no office member names, no em dash.
  - The spec is committed in the same PR.
  - Heavy runs go one at a time through the shared build lock.
  - No conflict found.
- **D13 Commits.** `per-task`: approval authorizes one local signed commit per task on `feat/0088-ceo-always-awake`, each with a conventional message and no co-author trailer. No push and no PR; the integrator does both.
- **D14 Delivery.** Single PR, as 0074. The phases would share the switch, the state, and the loop, so a phase PR could not stand alone. The concern is recorded for the reviewer. This branch carries 0074 until 0074 merges; the PR is opened after that, rebased on main.
- **D15 No ADR.** No choice here is a design tradeoff that later changes need to know about. The loop is the pattern of the idle-sleep and schedule loops. Recorded here instead.
- **DV-1 (spec deviation, from the owner's 0074 decision).** The spec's Context says 0074/FR-009 covers a stopped descendant only. The 0074 head says "interrupted" (0074 plan DV-3, owner decision 2026-12-18: a stopped agent is started with `agent.start`), and `resume_for` accepts only `Interrupted`. The startup report lists interrupted agents, so 0074 already covers what US4 needs.
  - This plan drops the MODIFIED entries 0074/FR-009, 0074 US4 scenario 1, and 0074/SC-007. It also drops the "stopped or, by 0088, interrupted" part of 0002/FR-008, which keeps only its sleep and wake addition.
  - It adds no continue of a stopped descendant.
  - T0 writes this under the spec's Deviations. The gate confirms it, or sends it to the owner.
- **DV-2 (spec deviation, capability).** The spec names the capability `agent-hierarchy`, which already holds 31 requirements. Adding 9 passes the limit of 30, so the ship step creates `specs/ceo-keep-awake/SPEC.md` and sets `capability: ceo-keep-awake`. The MODIFIED entries go to their own living specs. T0 records it under Deviations.

## Scope

In:
- FR-001 to FR-009.
- The kept MODIFIED entries:
  - 0002/FR-008, the sleep and wake addition only.
  - 0018/FR-002, FR-003, and FR-004.
  - The 0007 A3 row.
- The four doc lines and `docs/agent-api.md`.
- The living spec merge and archive.

Out:
- The spec's Out of scope list.
- A continue of a stopped descendant by an agent (DV-1).
- A general stop-cause marker (the status decides, D3).

## Tasks

### T0 Spec deviations and plan artifacts

Files:
- `specs/changes/0088-ceo-always-awake/SPEC.md`: frontmatter approved; Deviations DV-1, DV-2, and DV-3. The body follows DV-1: the MODIFIED entries of 0074/FR-009, 0074 US4 scenario 1, and 0074/SC-007 are removed; 0002/FR-008 has the 0074 living wording ("an interrupted descendant") plus the sleep and wake addition; US4 scenario 2 and FR-006 cite "(0074/FR-009)"; the Context no longer says that this change modifies 0074. FR-002 and the edge case follow DV-3.
- `data-model.md` (backup: `keep_awake` not carried) and `contracts/keep-awake-protocol.md`.

Depends on: plan approval.

Done when:
- The files are committed.
- `git grep` finds no em dash and no office member name in them.

### T1 Switch storage and person request (D1; FR-001)

Files:
- `M/agent/infrastructure/src/persistence/migrations/0019_agent_keep_awake.sql` and `SCRIPTS`.
- The entity field, the repository read and write, `write_keep_awake`, and the state-table port and repository methods `keep_awake_row`, `save_keep_awake_row`.
- The use case `SetKeepAwake`, the contract `KeepAwakeRequest` (refuses other fields), the handler route `agent.keep_awake.set`, the JSON `keep_awake`.
- `H/bridges/backup_rules/coverage.rs`: `keep_awake` not carried, with the reason "backup format v1 stays unchanged; a restored CEO gets the default on"; the table is runtime state. `carried-v1.txt` is not changed.
- Host role check and record kind `keep_awake_change`: `AgentAction`, `ActionKind` with `ALL` 48, recorder, audit tests.

Tests first (each is written and fails before the code, then the code makes it pass):
- The migration test from version 18, with every existing row on.
- Repository round trip.
- The use case changes nothing for an unknown agent.
- Person request: on and off, refused for a team lead and a member with the reason, one record entry each.
- Backup coverage test: `keep_awake` is listed as not carried, the golden list `carried-v1.txt` is unchanged, and a restore gives a CEO with the switch on.

Depends on: T0.

Done when: `cargo test -p agent-domain -p agent-application -p agent-infrastructure -p audit-domain` and `cargo test -p office-harnessd --test migrations --test agent_keep_awake` pass.

### T2 Person-only refusals on the agent connection (D2; FR-001, SC-010)

Files: `H/server/agent_call.rs` (one branch for `agent.keep_awake.set`), `H/server/agent_definitions.rs` (the `keep_awake` key check in `check_caller` before the request is read), `HT/agent_keep_awake.rs`.

Tests first (each is written and fails before the code, then the code makes it pass):
- SC-010: the CEO itself, a team lead, and a member each send `agent.keep_awake.set` and an `agent.update` with `keep_awake`. Each request is refused with the person-only reason and recorded with the caller as actor, and the switch is unchanged (3 of 3 roles, 2 request shapes).

Depends on: T1.

Done when: `cargo test -p office-harnessd --test agent_keep_awake` passes.

### T3 The keep-awake loop and its rule (D3, D4, D5, D6, D10; FR-002, FR-003, FR-004, US1, US2, US3)

Files:
- New `H/server/keep_awake_rules.rs` and `.tests.rs`.
- New `H/server/keep_awake_run.rs`.
- `H/server/resume_requests.rs`: `keep_awake_continue`; `unclean_stop` made `pub(super)`.
- `H/server/wake_book.rs`: the office cause, if needed.
- `H/server/server_options.rs`.
- `H/server/running_server.rs`: spawn.
- Notification kind `keep_awake_waiting`: domain `ALL` 16, `record_keep_awake_waiting`.
- New `HT/keep_awake.rs`.

Tests first (each is written and fails before the code, then the code makes it pass):

Unit tests of `decide`:
- Each status times switch, archived, and hold.
- Short-run count and waits 10 s, 60 s, 5 min.
- Healthy run resets the count.
- The third short run gives up.
- A server-stop short run.
- The leftover mark.
- `stopped` gives `stopped_by_person`.
- Switch off gives nothing.
- A member or team lead with the switch on gives nothing.

Host tests (short options):
- **US1:**
  - S1: a running kept-awake CEO is interrupted by a server stop and continued at the next start, after the sweep, with one record entry "kept awake: server start" and the office as actor.
  - S2: an asleep CEO is woken at start.
  - S4: a stopped CEO stays stopped.
- **SC-001:** 5 server restarts in a row, 5 of 5 continued.
- **US2 and SC-002:** a fake CLI that ends after a short time gives exactly 3 starts after the 3 waits, then none, a hold with the reason, and 1 notification. The test pins the hold reason "kept awake: stopped trying after 3 short runs" and the notification text "was put on hold: kept awake: stopped trying after 3 short runs" (kind `resume_hold`).
- **US2/S3:** a run longer than the healthy time resets the count.
- **US2/S1:** a CLI without continue support gets a new session with the reason.
- **US3 and SC-003:**
  - The person's stop gives no start during the test window and across 1 restart.
  - After the person's start, an end gives a start.
- **SC-004:** an office hold gives 0 starts; after the release, a start within 10 s.
- An agent hold behaves the same.
- **Archive:** an archived CEO gets no start; a restored one starts only after the person starts it.
- **Switch on:** a switch turned on for an interrupted CEO gives a start within 10 s.
- **Switch off:** a switch turned off drops a waiting start.
- **DV-3:** a CEO that waits for its 60 s start (one short run) when the server stops is started at the next server start, after the sweep, with one record entry "kept awake: server start", and its `short_runs` is still 1.
- **SC-012:** 3 server starts, each stopped within the healthy time, give 3 starts; the 4th gives 0, a hold, and 1 notification.
- **SC-009:** a leftover mark gives 0 starts, the state `may_still_run`, and 1 notification that names the CEO.
- **Ends:**
  - A sign-in failure counts as a short run.
  - An options retry is not an end.
  - "Resume interrupted" skips a CEO that the loop already continued (PB-2).
  - A CEO whose command ends at once is held by the resume hold after the first keep-awake start, with 1 notification only.
- **PB-1:** every other interrupted agent stays interrupted.
- **PB-4:** the sweep runs before the start.
- **PB-6:** a server stop still marks the CEO interrupted.

Depends on: T1.

Done when:
- `cargo test -p office-harnessd --lib keep_awake_rules` passes.
- `cargo test -p office-harnessd --test keep_awake` passes.
- `cargo test -p notification-domain` passes.
- An `advisor` review of the T3 diff (restart loops, a start under a hold, races with the person's actions) has no open blocking finding.

### T4 Idle sleep never ends a kept-awake CEO (D8; FR-004, SC-005, 0018/FR-002 (h), PB-5)

Files: `H/bridges/idle_sleep_gate.rs` (condition (h) with its reason text), `HT/keep_awake.rs` or the idle-sleep host test file.

Tests first (each is written and fails before the code, then the code makes it pass):
- **SC-005:** with idle sleep on and a short idle time, a kept-awake CEO is still awake after 3 idle times, and a CEO with the switch off sleeps.
- A member with `keep_awake = 1` sleeps (PB-5).
- A switch turned on between the two checks stops the sleep.

Depends on: T3.

Done when: the idle-sleep and keep-awake host tests pass.

### T5 Keep-awake state on the agent JSON and its event (D11; FR-005, SC-011 server side)

Files: `H/server/agent_requests.rs` (`fill_keep_awake`), `H/server/keep_awake_run.rs` (publish on change), `M/agent/presentation` or `H/server` (event builder `keep_awake.changed`).

Tests first (each is written and fails before the code, then the code makes it pass):
- Each of the 8 states appears on `agent.list` and in one `keep_awake.changed` event within one tick of its cause: awake, starting, retry wait with `next_start_at`, stopped by the person, agent hold with reason, office hold with reason, gave up, may still run.
- `keep_awake_state` is `null` for a member and for a CEO with the switch off.
- No notification for a keep-awake start that succeeds.
- Each keep-awake start gets its `resume.result` event (0013/FR-006).

Depends on: T3.

Done when: `cargo test -p office-harnessd --test keep_awake` passes.

### T6 Sleep and wake by agents (D9; FR-007, FR-008, FR-009, US5, SC-007, SC-008)

Files:
- New `H/server/agent_sleep_wake.rs`.
- `H/server/agent_call.rs` (route).
- `M/agent/application/src/commands/sleep_agent/` (`SleepReason`).
- `H/bridges/idle_sleep_gate.rs` (`blocking_reason_except_idle`).
- `M/hierarchy/domain/src/services/rate_limits.rs` (name).
- New `HT/agent_sleep_wake.rs`.

Tests first (each is written and fails before the code, then the code makes it pass):
- **US5/S1 and SC-007:**
  - An idle member is put to sleep by its CEO, with the CEO as actor and the detail "put to sleep by <name>".
  - A team lead puts a member of its own team to sleep.
- **US5/S2:** refused with the named condition for a member that works, has a queued directive, or has a running child (3 of 3).
- **Other refusals:** an open question; text at the input line; a hold; a member's sleep of its sibling (role); self; outside the subtree; another CEO and a kept-awake CEO (both the subtree refusal, DV-5); an archived target. Each is recorded.
- **US5/S3:** a wake by the CEO continues the asleep member's last session, records the CEO as actor, and answers the result text.
- A wake of an agent that is not asleep is refused and starts nothing.
- The wake fallback, the resume hold, and the sign-in check apply.
- **US5/S4 and SC-008:**
  - The office hold, a hold on the asker, a hold on the target, and the 11th lifecycle request in 60 seconds each refuse a sleep and a wake (6 of 6 cases, 2 kinds).
  - The automatic hold after 3 limit refusals.
- A smuggled `actor` is refused.
- **Name reuse (regression):** the desktop client still gets the refusals of `connection.rs` for `agent.sleep` and `agent.wake`, and the agent `agent.wake` always runs the watched path (`wake_with_result`: the fallback, the resume hold, and the result).
- 0 notifications for the person.
- The status events reach the client within 2 s.
- **US4/S2:** a CEO continues an interrupted lead (0074 path) and wakes an asleep member after a startup report, each under the rules, with the CEO as actor.

Depends on: T4.

Done when:
- `cargo test -p office-harnessd --test agent_sleep_wake` passes.
- `cargo test -p agent-application -p hierarchy-domain` passes.
- An `advisor` review of the route (subtree, role, hold bypass) has no open blocking finding.

### T7 Startup report (D7; FR-006, US4, SC-006)

Files:
- `M/hierarchy/application/src/commands/send_directive/`: `Origin::StartupReport`, `wants_wake`, `EntryKind`, `push_startup_report`; `kept_entry_repository` skips it.
- New `H/server/startup_report.rs`.
- `H/server/keep_awake_run.rs` (trigger).
- `HT/startup_report.rs`.

Tests first (each is written and fails before the code, then the code makes it pass):
- **SC-006:** 3 interrupted agents and 1 asleep agent in the subtree give exactly 1 report. It lists the 4 agents with every field of FR-006, holds 0 terminal lines, and is followed by 0 starts of the 4 (US4/S3).
- The report is sent only after the check period of the CEO's first session. It is also sent when the person started that session.
- No second report for the same server start, also after the CEO restarts.
- After a server restart, an undelivered report is dropped and a new one comes.
- 51 agents give 50 lines and "and 1 more".
- A secret value in a task name is replaced.
- No report when the subtree has no interrupted or asleep agent.
- Two CEOs each get their own report.

Depends on: T3.

Done when: `cargo test -p office-harnessd --test startup_report` and `cargo test -p hierarchy-application -p hierarchy-infrastructure` pass.

### T8 Desktop (D1 desktop, D11; FR-001, FR-005 window side, FR-009 window side)

Files:
- Agent model and service: `D/modules/agent/models/agent.ts` (`keepAwake`, `readKeepAwakeState`, `keepAwakeText`), `services/agent-service.ts` (`setKeepAwake`).
- Agent state: `state/office-events.ts` (`withDefinition` copies `keep_awake`; `withKeepAwake`), `state/office-controller.ts` (event `keep_awake.changed`, `setKeepAwake`).
- Settings tab: new `D/modules/agent/components/keep-awake-switch.svelte` in `settings-tab.svelte`, for a CEO only. It is a `role="switch"` checkbox inside a label, shows its state as text, and has the help line of the spec's User experience. It saves at once through `agent.keep_awake.set`.
- Details and Organization views: `agent-details.svelte` (row "Keep awake"), `organization-row.svelte` (the state text after the status).
- Kind texts: `action-entry.ts` (`keep_awake_change`), `notification.ts` (`keep_awake_waiting`), `waiting-entry.ts` (`startup_report`).
- Limit label: `limits.ts` (the lifecycle label).
- Unit specs for each model function.

Tests first (each is written and fails before the code, then the code makes it pass):
- `keepAwakeText` for each of the 8 states, the countdown, and the hold reason.
- The event patch.
- The switch is offered only for a CEO.
- The kind texts.

Depends on: T5, T6, T7.

Done when: `bun test src`, `svelte-check`, eslint, and prettier pass on the touched files.

### T9 e2e and mock (SC-011, FR-001 window side, accessibility)

Files: `E/support/mock-core.ts` (`keep_awake` on the agent row, `agent.keep_awake.set`, a helper that pushes `keep_awake.changed`), new `E/keep-awake.spec.ts`.

Tests first (each is written and fails before the code, then the code makes it pass):
- The CEO's Settings tab shows the switch on.
- Turning it off sends the request and shows the off text.
- A member's Settings tab has no switch.
- The keyboard alone toggles it.
- **SC-011:** each of the 7 texts shows in the Details tab and the Organization row within 2 s of a pushed event, without a reload (7 of 7).
- An axe scan of the Settings tab and the Organization view finds no new violation.

Depends on: T8.

Done when: the new e2e file passes through the shared build lock, and the e2e files that use `mock-core.ts` for agent rows still pass.

### T10 Docs

Files:
- `docs/agent-lifecycle.md`: the three lines, and the list of what keeps an idle agent awake.
- `docs/getting-started-linux.md`: the line.
- `docs/agent-api.md`:
  - `agent.sleep` and `agent.wake` with their rules.
  - The keep-awake refusal.
  - The startup report.
  - The lifecycle limit name.
- `docs/using-the-app.md`: the switch and the state, if the file describes the Settings tab.

Depends on: T6, T7.

Done when:
- Each sentence matches the behavior of T3 to T7.
- `git grep` finds none of the four old sentences.

### T11 Ship step and final verification

Files:
- New `specs/ceo-keep-awake/SPEC.md` (DV-2): Intent, Sources, ADDED `0088/FR-001` to `0088/FR-009`, Terms, User experience, Key entities, Success criteria, Edge cases, Assumptions, History.
- `specs/idle-sleep/SPEC.md`: 0018/FR-002, 0018/FR-003, and 0018/FR-004, with `(modified by ... 0088)`.
- `specs/agent-hierarchy/SPEC.md`: 0002/FR-008 with the sleep and wake addition only (DV-1).
- `specs/hold-and-limits/SPEC.md`: the A3 row.
- History lines in each file.
- The change spec: `status: shipped`, `capability: ceo-keep-awake`.
- `PLAN.md` beside the spec, a copy of this plan.
- Move the directory to `specs/changes/archive/0088-ceo-always-awake/`.

Depends on: T1 to T10 and the final verification.

Done when:
- Each living spec holds its entries.
- No PRESERVED line is carried as a requirement.
- A search for the old path finds no broken link.
- `specs/ceo-keep-awake/SPEC.md` is under 400 lines.
- The public-text scan is clean.

## Dependencies

- T0 comes first.
- T1 comes after T0.
- T2 and T3 come after T1.
- T4, T5, and T7 come after T3.
- T6 comes after T4.
- T8 comes after T5, T6, and T7.
- T9 comes after T8.
- T10 comes after T6 and T7.
- T11 comes last.

## Commit strategy

| Commit | Tasks | Message |
|---|---|---|
| 1 | T0 | `docs(spec): record the deviations, data model, and protocol of 0088` |
| 2 | T1 | `feat(core): store the keep-awake switch of a CEO` |
| 3 | T2 | `feat(core): refuse an agent's change of the keep-awake switch` |
| 4 | T3 | `feat(core): keep a CEO awake across server starts and ends by itself` |
| 5 | T4 | `feat(core): keep idle sleep away from a kept-awake CEO` |
| 6 | T5 | `feat(core): send the keep-awake state of each CEO` |
| 7 | T6 | `feat(core): let a CEO or team lead put a descendant to sleep and wake it` |
| 8 | T7 | `feat(core): give a CEO one startup report after each server start` |
| 9 | T8 | `feat(desktop): show the keep-awake switch and state of a CEO` |
| 10 | T9 | `test(desktop): cover the keep-awake switch and state end to end` |
| 11 | T10 | `docs: describe the kept-awake CEO and sleeps and wakes by agents` |
| 12 | T11 | `docs(spec): ship 0088 into the living specs` |

Each commit:
- is signed, staged by path, and lands only after its task's checks pass;
- leaves `.agents/` out.

## QA and evidence

- **Evidence:** under `.agents/work/0088-ceo-always-awake/evidence/`: command, exit code, and test counts for each task.
- **Heavy runs:** host `cargo test`, `cargo clippy`, Playwright, and builds run only through the shared build lock script, one at a time. The target dir is shared under the build cache, with incremental builds off.
- **Real-surface check:** the host tests drive a real server over real client and agent connections, with fake CLIs (`HT/support/fake_cli.rs`). A hands-on run that restarts the machine (US1's independent test) is not possible in this setup. It is recorded as a gap for the integrator, and the PR body keeps it as an open checklist line ("hands-on: restart the machine, the kept-awake CEO is running after login") so it is not lost.
- **Rollback:** the change is additive. Turning the switch off for a CEO returns it to today's behavior (US3/S3). The migration adds a column and a table only.

## Final verification

1. `cargo fmt --check`.
2. `scripts/lint-rust.sh --workspace --exclude office-harness-desktop`.
3. `scripts/check-boundaries.sh`.
4. `cargo test --workspace --exclude office-harness-desktop` (the known flaky `answer_from_needs_you` case is rerun alone and reported).
5. Desktop: `bun test src scripts`, `svelte-check`, eslint, prettier, and the e2e file of T9 with the agent-row e2e files.
6. Every Traceability row has its evidence.
7. Scope fidelity: `git diff --stat` against the 0074 head lists only the files named in the tasks.
8. Public-text scan of the diff: no em dash, no other product names, no office member names.
9. The ship step (T11).

## Traceability

| ID | Tasks | Evidence |
|---|---|---|
| FR-001 | T1, T2, T8, T9 | person request tests; SC-010 refusals; switch e2e |
| FR-002 | T3 | US1 S1, S2, switch-on start, SC-009, DV-3 waiting-start test |
| FR-003 | T3 | SC-002, US2 S1 to S3, SC-012, resume-hold case |
| FR-004 | T3, T4 | SC-003, SC-004, archive, SC-005 |
| FR-005 | T5, T8, T9 | state and event tests; text unit; SC-011 e2e |
| FR-006 | T7 | SC-006 and report tests |
| FR-007 | T6 | US5 S1, S2, refusals |
| FR-008 | T6 | US5 S3, not-asleep refusal, fallback |
| FR-009 | T6 | SC-008, automatic hold, actor refusal, 2-second status |
| SC-001 | T3 | 5 restarts host test |
| SC-002 | T3 | short-run host test with the pinned hold and notice text |
| SC-003 | T3 | person stop host test |
| SC-004 | T3 | office hold host test |
| SC-005 | T4 | idle sleep host test |
| SC-006 | T7 | startup report host test |
| SC-007 | T6 | sleep and wake host tests |
| SC-008 | T6 | 6-case refusal test |
| SC-009 | T3, T5 | leftover mark host test |
| SC-010 | T2 | 3-role refusal test |
| SC-011 | T5, T9 | state event test; e2e 7 texts |
| SC-012 | T3 | 4 server starts host test |
| US1/S1 to S4 | T3, T4 | host tests named in T3 and T4 |
| US2/S1 to S3 | T3 | host tests named in T3 |
| US3/S1 to S3 | T3 | stop, hold, switch-off tests |
| US4/S1 to S3 | T6, T7 | report tests; continue and wake after report |
| US5/S1 to S4 | T6 | sleep and wake tests |
| PB-1 | T3 | other interrupted agents stay |
| PB-2 | T3 | Resume interrupted skips the CEO |
| PB-3 | T6 | person's wake under a hold unchanged; agent's wake refused |
| PB-4 | T3 | sweep before start |
| PB-5 | T4 | member with switch on still sleeps |
| PB-6 | T3 | server stop marks interrupted |
| 0002/FR-008 (MODIFIED, sleep and wake part) | T6, T11 | route tests; living spec |
| 0074/FR-009, 0074 US4 S1, 0074/SC-007 (MODIFIED) | none | dropped by DV-1; 0074 already covers interrupted |
| 0018/FR-002 (h) | T4, T11 | idle sleep tests; living spec |
| 0018/FR-003 | T6, T11 | record detail test; living spec |
| 0018/FR-004 | T3, T6, T11 | wake by CEO and by office; living spec |
| 0007 A3 row | T6, T8, T11 | limit name test; Limits label; living spec |
