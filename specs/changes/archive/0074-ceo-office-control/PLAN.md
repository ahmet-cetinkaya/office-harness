---
status: in_progress
spec: specs/changes/archive/0074-ceo-office-control/SPEC.md
commits: per-task
approved_by: owner (implementation order for 0074, plan gap analysis folded)
approved_at: 2026-12-18
---

# Plan: CEO runs the whole organization (0074)

## Summary

A CEO agent reads the office structure and builds and reorganizes it through its own connection: projects, teams with their leads, renames, team moves, lead changes, and agent moves inside its subtree. A team lead reads its own team and keeps its 0037 rights. Deletes, archives, restores, permanent deletes, secret grants, and a change of the asking agent's own command or working folder never run on an agent's word: each becomes one confirmation item in Needs you with Accept and Decline, and an accept runs the person's own request for exactly the shown action. A CEO also continues an interrupted descendant's last session and reads its session list. One new Safety switch, "Agents may change the office structure" (on by default), and one new limit, "structure changes by one agent" (20 per 60 seconds), govern it.

**Why this approach:** every agent request reuses the person's request path under the agent as actor (`AgentGateway::handle_as` exists; `HierarchyGateway` gets the same), so the rules of 0040, 0044, and 0026 stay in one place. Confirmation items get their own table and replay the person's request on accept (ADR 0002), so Needs you keeps its one-item-per-agent rules. New host code lives in new files; `agent_call.rs` and `agent_definitions.rs`, which the in-flight agent briefing branch also changes, get only routing lines and one own-change branch.

**What it will not do:** templates, settings, holds, or CEO creation by agents; any archive of a project or a team (no such action exists for the person, DV-1); no change to the person's own flows.

**Shape:** 12 tasks (T0 to T11), one PR, one signed commit per task. **Effort:** XL. **Main risk:** the pending own change must apply between a stop and the next start on every start path (person start, resume, wake, schedule, directive wake); T6 guards all of them through one host function and tests each path. **Decided on the owner's behalf:** DV-1 (project and team archive refused, pointing to the lead's archive), DV-2 (the structure read hides a secret holder's command and folder), D4 (outcome as an office notice plus a status read), D9 (agent migration number follows the briefing branch), and single-PR delivery. A read-only gap analysis found 2 blocking, 6 high, 5 medium, and 8 low findings; all are folded in (fingerprint on grant and own-change items, stored expected sets, claim before run, explicit approve flag, one start check point, the resume path of the person).

## Goal

Every FR, SC, US scenario, PB, and MODIFIED entry of `specs/changes/archive/0074-ceo-office-control/SPEC.md` holds on the delivered state, proven by unit, host, and e2e tests, and the change is merged into its living specs and archived.

## Context

Abbreviations: `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `M/<name>/` = `src/modules/<name>`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read at `main` 06fbf9e on 2026-12-18. Line numbers drift; tasks name the symbol.

Design artifacts beside the spec: `data-model.md` (confirmation item, approved settings, pending own change), `contracts/structure-protocol.md` (every new request and its rules). ADR: `docs/adr/0002-agent-requests-wait-as-confirmation-items.md`.

- **Agent gate:** `H/server/agent_call.rs` `ALLOWED_REQUESTS` (10 kinds), `answer_request` routes `agent.update` to `H/server/agent_definitions.rs` and the `board.`/`schedule.` prefixes to their files; everything else is `Refusal::NotAllowed` + `journal_refusal`. Helpers to reuse: `smuggled_field`, `refuse_archived_target`, `refuse_outside_subtree`, `recorded_and_published`, `truncated`, `redacted` (all text fields already pass the secret redactor at the gate). Office requests (`answer_office_request`, `guard_office_request`) show the create and lifecycle checks; `UNPLACED_REFUSAL`, `CEO_REFUSAL`, `MEMBER_REFUSAL` constants. Role check helper `role_refusal` and `refuse`/`record_refused_change` in `H/server/agent_board.rs`.
- **0037 route:** `agent_definitions.rs` `answer_definition_request`: switch (`state.definition_agent_settings.agents_edit_definitions()`), smuggled field, tree snapshot, role, target, archived target, `check_descendant` (own definition refused here), `secret_holder_refusal` (`secrets.holds_grant` or `agents.has_environment_additions`), `run_change` (hold + `reserve_definition_change`, `state.agents.handle_as(request, Actor::Agent(caller))`, give-back, `notify`).
- **Person paths:** projects through `AgentGateway` (`M/agent/presentation/src/handlers/agent_handlers.rs`: `project.create`, `project.rename` with `expected_name`, `project.delete` refused while used). Teams and places through `H/server/hierarchy_requests.rs` `HierarchyGateway::handle` (no `handle_as`) to `M/hierarchy/presentation/src/handlers/hierarchy_handlers.rs`: `team.create` (`lead` object or `lead_agent_id`), `team.rename`, `team.move`, `team.change_lead` (`old_lead_stays` required), `agent.move`, `team.delete` (`confirm: true`, unplaces lead and members), `agent.archive`/`agent.restore` (expected sets, `Stale` answered as `conflict` with the current set), `hierarchy.descendants`. `agent.delete` deletes only archived agents. Events: `hierarchy.changed` (cause), `project.changed`, `agent.changed`, `agent.archived`, `agent.restored`, `agent.definition.changed`. No project or team archive exists.
- **Actor:** `ActorScope::enter(Actor::Agent(id))` (thread scoped; `handle_as` enters it inside `spawn_blocking`). The record writes the actor from the scope.
- **Settings and limits:** `M/agent/domain/src/value_objects/settings.rs` (`agents_edit_definitions`, `DEFAULT_AGENTS_EDIT_DEFINITIONS`, `SettingKey`, `parse_switch`, limit keys, `parse_limit`, `LIMIT_MIN`/`LIMIT_MAX` = 1/1000); `H/bridges/definition_agent_settings_source.rs` (fails closed); `H/bridges/rate_limit_source.rs`; `M/hierarchy/domain/src/services/rate_limits.rs` (`LimitKind`, 8 variants, defaults); `M/hierarchy/application/src/commands/hold/hold_service.rs` (`guard`, `reserve_definition_change`, `release_definition_change`, `refusal`, `read_refusal`, `decide`), `rate_windows.rs`.
- **Notifications and record:** `M/notification/domain/src/enums/notification_event.rs` (`ALL` = 13), `H/bridges/notification_bridge.rs` (`record_definition_changed`), `M/agent/application/src/common/models/agent_action.rs`, `H/bridges/action_recorder.rs`, `M/audit/domain/src/action_kind.rs`, `D/modules/audit/models/action-entry.ts`, `D/modules/notification/models/notification.ts` (`eventText`).
- **Needs you:** server side. `M/notification/domain/src/entities/needs_you_item.rs`, `M/notification/application/src/commands/needs_you/needs_you_service.rs`, `clear_reason.rs`, presentation `needs_you_handlers.rs` (`needs_you.list`, `needs_you.dismiss`), `notification_json.rs` (`needs_you_changed_event`), `H/server/answer_requests.rs` (`needs_you.answer`); migrations up to `0007_needs_you_answer.sql`. Desktop `D/modules/needs-you/` (`models/needs-you.ts`, `services/needs-you-service.ts`, `state/needs-you-controller.ts`, `components/needs-you-section.svelte`).
- **Secrets:** `M/secret/presentation/src/user_requests.rs` (`secret.grant`, `secret.revoke`), `H/server/secret_requests.rs` (`holds_grant`), redactor `M/secret/application/src/redactor.rs`.
- **Sessions:** `session.list` (`agent_handlers.rs` `list_sessions`, JSON in `mappings/entities.rs`), `agent.resume` in `H/server/resume_run.rs`, start paths `STARTING_REQUESTS`/`CONTINUING_REQUESTS` in `H/server/agent_requests.rs`, wake in `resume_run.rs`.
- **Agent store:** migrations `M/agent/infrastructure/src/persistence/migrations/` up to `0015_agent_archive.sql`, positional `SCRIPTS` list; `agent_repository.rs` `update_definition`; status predicate `AgentStatus::locks_definition`.
- **Desktop Safety:** `D/modules/panel/views/settings-view.svelte`, `D/modules/hold/components/safety-section.svelte`, `agent-definitions-section.svelte` (switch pattern), `limits-section.svelte`, `D/modules/hold/models/limits.ts`, `D/modules/hold/state/hold-controller.ts`. Settings tab: `D/shell/agent-region/settings-tab.svelte`, `D/modules/agent/components/definition-editor.svelte`. Live updates: `D/modules/agent/state/office-controller.ts` `handleEvent`, `office-events.ts`, `D/modules/hierarchy/state/hierarchy-controller.ts`.
- **e2e:** `E/support/mock-core.ts` (request cases, `refuse`, `pushEvent`, `record`), `E/agent-definition.spec.ts` (switch test pattern), `E/needs-you*.spec.ts`.
- **Parallel work:** branch `feat/0068-agent-briefing-server` (not merged) changes `agent_call.rs` (+46), `agent_definitions.rs` (+223), `agent_requests.rs` (+23), `server_state.rs`, `action_recorder.rs`, `M/audit/domain/src/action_kind.rs`, `M/agent/presentation/src/handlers/agent_handlers.rs`, and adds agent migration `0016_agent_persona_briefing.sql`. This plan keeps edits to those files to additive lines.
- **Rules:** `scripts/check-boundaries.sh` (no module-to-module dependency; host bridges join modules); clippy `-D warnings`; `cargo fmt`; desktop `svelte-check`, eslint, prettier, `bun test`; no em dash, no names of other products or of office members in repository text; specs are not prettier-formatted; heavy runs one at a time through the shared build lock script (outside the repository).

## Decisions

- **D1 One host route file.** New `H/server/agent_structure.rs` serves every new agent kind of the contract (reads, structure changes, confirmed-action requests, `secret.revoke`, `session.list`, `agent.resume`, `confirmation.list`). `agent_call.rs` gets one `is_structure_request(kind)` branch beside the board and schedule branches, and `agent.archive`, `agent.restore`, `agent.delete`, `team.*`, `project.*`, `secret.grant`, `secret.revoke`, `session.list`, `agent.resume` route there. Check order per request: switch (D2), smuggled field, fresh tree snapshot, caller role (CEO, or team lead where the contract allows), archived target, subtree, hold + limit reservation (D3), the action, slot given back when nothing is kept, record, notification. Every refusal goes through `journal_refusal` and names the reason.
- **D2 Structure switch (FR-006, 0049/FR-011).** Setting `agents_change_structure`, `on`/`off`, default on (spec A1), `parse_switch`, read per request through a new `H/bridges/structure_agent_settings_source.rs` that fails closed like the definitions source. Reason text: "the person switched off agent changes of the office structure". `agent.create` and `agent.update` of a descendant are not under it (spec A11, PB-2). Desktop: `agent-structure-section.svelte` placed in `safety-section.svelte` directly after `AgentDefinitionsSection`, label "Agents may change the office structure", state as text, one help line.
- **D3 Limit (FR-007, 0007/FR-009).** `LimitKind::StructureChange`, default 20; setting `limit_structure_changes_per_agent` with its own range 1 to 100 (a `parse_limit_in(text, 1, 100)` beside `parse_limit`); `HoldService::reserve_structure_change` and `release_structure_change` mirror the definition pair. Counted: each kept structure change, each kept CLI change by an agent under this route, each confirmed-action request (also an own change), and `secret.revoke`. Reads count none. Desktop `LIMIT_SETTINGS` gets the row "Structure changes by one agent" with max 100. Docs table in `docs/agent-api.md` gets the limit name.
- **D4 Telling the asker (FR-005, US3/S6, FR-004 drop).** `SendDirectiveHandler` needs an agent sender and a running target, and the stored-row checks refuse a person sender, so a directive cannot carry it. The hierarchy module gets an office-notice origin and `SendDirectiveHandler::push_office_notice(target, line)` modeled on `push_end_notice`, with the stored-row checks taught the new origin. The line is `[office] request <item_id> <action>: <accepted | declined | stale | refused>`: ids and fixed words only, never a name or free text, because names come from agents and the line is typed into the asker's terminal. A running asker gets the notice; every asker, a stopped one included, reads outcome and reason with `confirmation.list`. Additive functions only in `send_directive_handler.rs`, which the briefing branch also changes.
- **D5 Gateways under an agent actor.** `HierarchyGateway::handle_as(request, actor)` copies `AgentGateway::handle_as` (scope entered inside `spawn_blocking`). Structure changes run the person's request kinds unchanged under `Actor::Agent(caller)`; the route adds only the role and subtree rules of the contract before forwarding. `team.create` with `lead_agent_id` or `lead.project_id`, and `agent.move` to `team_id: null`, are refused in the route (contract). Routing uses an exact list of types, never a prefix, and never forwards an agent frame in bulk (`HierarchyGateway::accepts` also takes `agent.archive`). Hold targets: `team.change_lead` the old and the new lead; `agent.move` the agent and the destination lead; `team.rename`, `team.move`, `team.delete` the team's lead; a project change the caller only.
- **D6 Structure read (FR-001).** Built in `agent_structure.rs` from `hierarchy_tree.store_snapshot()`, the team list, the project list, and the agent list (status, command, folder, project). Command and folder pass `state.redactor` and `visible_text`; for a secret holder (grant or environment variable) both are left out (DV-2), because 0037 keeps a secret holder's definition from agents and no agent read returns a command today. A team lead's answer keeps only its own team, that team's project, and its subtree. Member, no role, and a temp that is neither CEO nor lead are refused with the role reason. No hold applies; the read is not recorded when answered (as `agent.subtree`, 0014).
- **D7 Confirmation items (FR-005, FR-010, ADR 0002).** Notification module: entity `ConfirmationItem`, store port, repository and migration `0008_confirmations.sql` (data model), service with `open` (replace same key, cap 10), `claim` (conditional `open` to `deciding`), `finish`, `decline`, `make_stale_for(agent)`, `make_grant_items_stale(target)`, `list_open`, `list_for_asker`, `prune(7 days)`. `needs_you.list` and `needs_you.changed` add the open items as entries `kind: "confirmation"`, ordered with the others by wait time. The new user request `needs_you.confirm {item_id, accept}` is served by new `H/server/confirm_requests.rs`: accept first claims the item (a second window or a replacing request then finds no open row), checks again that the asker exists, is not archived, keeps its role, and still has the target in its subtree, both switches where they apply, the holds, the secret-holder rule, and the `target_fingerprint` (a grant or own change whose target command, folder, or project moved is stale). It never recomputes the expected sets: it builds the person's request with the stored ones (`agent.archive` with `expected_agent_ids`, `expected_temp_ids`, `expected_team_ids`; `agent.restore` with `expected_agent_ids` and `expected_team_id`; `agent.delete` with the archived check again; `team.delete` with `confirm: true` and the new optional `expected_agent_ids` (D19); `project.delete`; `secret.grant`; or the own change of D8) and sends it through the person's gateway as `Actor::User`, so the person's service judges a moved set as stale under its own lock. The person's use case writes its own record entry; the host adds one `confirmation_decided` entry that names the asker. The person's answer decides `accepted`, `stale` (conflict), or `refused`. An accepted grant saves the shown command and folder as approved (FR-010). Any kept 0037 change of a target makes its open grant items stale (B1). The agent connection cannot reach `needs_you.*` (it is not in any agent route; FR-008).
- **D8 Own change (FR-004).** In `agent_definitions.rs`, before `check_descendant`, a request whose `agent_id` is the caller and whose fields are only `command` and/or `working_folder` goes to `agent_structure::request_own_change` (one call line). There: both switches on, role CEO or lead, secret-holder check on the caller (refused, no item), field rules of 0037 checked now (so an item never shows an invalid value), then one item per request holding every named field, shown values redacted, raw values kept apart (data model). On accept, after the D7 re-checks (switches, holds, secret-holder rule, fingerprint of the raw current values, so a person's change meanwhile makes it stale): if the caller does not lock its definition, run the person's `agent.update` with all fields together and the approve flag; else write the pending values. Other own fields keep today's refusal.
- **D9 Agent migration.** `0016_agent_approved_settings.sql` (data model). When `feat/0068-agent-briefing-server` merges first, the rebase renames it to `0017_...` and appends it after `0016_agent_persona_briefing.sql` in `SCRIPTS` (positional ledger). The migration test covers both orders on a copy.
- **D10 Approved settings (FR-010).** The agent module's `update_definition` use case writes `approved_*` only when its explicit approve flag is set (the user-client `agent.update` and the confirm handler set it; the default `Actor::User` of the thread never counts as approval) and writes `agent_*_by/at` when the actor is an agent; every create under an agent actor, the lead that `team.create` makes included, leaves `approved_*` null; a create by the person sets them. The grant item reads them at request time through a host query and stores the mark (data model).
- **D11 Pending apply (FR-004).** One host function `apply_pending_own_change(agent_id)` in `H/server/pending_own_change.rs`: re-checks both switches, holds (`refusal`), the secret-holder rule, and 0037/FR-002 to FR-007 through the person's `agent.update`; on success applies the value and the approved value; on failure clears it, records the reason, and tells the asker (D4). Called at one check point under the status order: in `AgentGateway::run_detailed` for the starting requests (`agent.start`, `agent.new_task`, `agent.retry_start`, `session.continue`, `resume.start`, `wake.start`, `agent.resume`, which also covers schedule runs, directive wakes, answer wakes, and bulk resume that go through them) and in `TaskSessionOpenerBridge::open`, which calls the agent module directly. T6 lists every caller of the agent module's start use case with a grep and adds the call where one bypasses both points. The status bridge does not apply on its own (it would race a start). A person save of the field drops it (data model); an archive or a delete of the agent drops it too. `agent.cancel_pending_change` (person only) clears it with a record entry.
- **D12 Continue (FR-009).** `agent.resume` from an agent: CEO or lead, interrupted descendant (DV-3), lifecycle hold and limit via `guard_office_request` semantics (`AgentAction::Lifecycle`), then the person's resume path itself: `run_resume` with a `ResumeContext` for the one agent, under the agent actor, so the fallback, the resume hold, and the sweep gate (`wait_for_sweep`) apply as for the person (plain `run` of `agent.resume` skips them); a running agent is refused "the agent is already running". `session.list` from an agent: descendant only, answer mapped to the contract fields (no terminal text).
- **D13 Notifications and record (FR-007, SC-009).** `NotificationEvent::StructureChanged` (detail "<asker> <change>" with names only) and `NotificationEvent::ConfirmationRequested` (detail "<asker> asks to <action> <target>"). `ALL` grows to 15. Record kinds `structure_change`, `confirmation_requested`, `confirmation_decided`, `pending_change_dropped` (audit `ActionKind`, recorder mapping, desktop texts with `DETAIL_ACTIONS`). No detail holds a command value; own-change details name the field only.
- **D14 Stale on agent removal (0008/FR-005 modified).** The archive and delete paths of the host (`archived_agents.rs`, the delete answer) call `confirmations.make_stale_for(agent)` for items whose asker or target is that agent, with the reason "the agent was archived" or "deleted", tell the asker when it still exists, and drop the agent's pending own change.
- **D15 Desktop.** Needs you renders a confirmation entry, keyed by `item_id` and with no Dismiss (`needs_you.dismiss` is keyed by agent and would clear the asker's other item), with asker, action text, target names, the agents, temps, and teams it also ends or restores, secret name, own-change field with current and new value, grant marks ("changed by an agent: <name>, <time>", "set by an agent, never approved"), and Accept and Decline buttons (keyboard reachable, state as text); an open item is not removed by opening the agent (0008/FR-004 modified). Settings tab: a pending own change shows as "Pending change of <field>: <value>. Applies after the agent stops." with "Cancel change". Office and Organization views already apply `hierarchy.changed`, `project.changed`, and `agent.definition.changed` from any actor; T8 adds tests, not handlers, unless a gap shows.
- **D16 Constitution check.** Module boundaries: notification module gets the confirmation store; the agent module gets the approved columns; joins across modules happen only in host bridges and `H/server` (rule of `check-boundaries.sh`). Public text: no other product names, no office member names, no em dash. Spec committed in the same PR. Builds and tests run one at a time through the shared build lock. No conflict found.
- **D17 Commits.** `per-task`: approval authorizes one local signed commit per task on the current branch, conventional message, no co-author trailer. No push, no PR (the integrator does both).
- **D18 Delivery.** Single PR. The diff is large; each task is a reviewable commit with its own tests. Phasing was weighed: the phases would share the switch, the limit, and the record kinds, so a phase PR could not stand alone without dead switches. Concern recorded for the reviewer.
- **D19 Team delete expected set (H2).** The person's `team.delete` gets an optional `expected_agent_ids`, checked in `place_change_service.rs` after `tree_exclusion()`; a moved set answers `conflict` with the current set. Without the field the person's flow is unchanged (PB-4).
- **DV-1 (spec deviation, decided on the owner's behalf).** FR-005 names "delete or archive a project or a team". The office has no archive of a project or a team for the person (only `project.delete` and `team.delete`; archiving a lead already archives its teams), and PB-4 forbids a new person route. A request to archive a project or a team is refused with "a project or a team has no archive; ask to archive the team's lead", recorded, no item. T0 writes it under the spec's Deviations, so the approval covers it.
- **DV-2 (spec deviation, safer than FR-001).** FR-001 answers the command and folder of every agent of the subtree with stored secret values replaced. The redactor replaces only stored secrets, so a credential typed straight into a command would reach the CEO, and 0037 keeps a secret holder's definition from agents. The read leaves out command and folder of a secret holder and passes all text through `visible_text`. T0 records it under Deviations; the report to the owner raises it.
- **DV-3 (owner decision, 2026-12-18).** An agent continue works only on an interrupted descendant, as the person's Resume does; a stopped agent is started with `agent.start`. FR-009, US4, and SC-007 were reworded to say interrupted.
- **D9 resolved.** The agent briefing migration `0016` lands first, so this change's agent migration is `0017_agent_approved_settings.sql`, listed after it.
- **Residual risk (existing, not this change).** The user-client token lives in a file that an agent running as the same OS user can read, so a confirmation is only as strong as that boundary. Reported, not fixed here.
- **Deferred lines of the spec:** none.

## Scope

In: D1 to D18, DV-1, the tests per task, `docs/agent-api.md` and `docs/organizing-agents.md` sections, the ADR, the living spec merges, the archive move, and `PLAN.md` beside the archived spec (repository convention).

Out: the spec's Out of scope list; the CEO guide text (spec Context, later change); any refactor of 0068 files beyond the lines named here; templates; any project or team archive.

## Tasks

### T0 Spec approval and plan artifacts

Files: `specs/changes/archive/0074-ceo-office-control/SPEC.md` (frontmatter `status: approved`, `approved_by: owner (independent spec review PASS, #326 3742ada)`, `approved_at: 2026-12-18`; Deviations DV-1 and DV-2), `data-model.md`, `contracts/structure-protocol.md`, `docs/adr/0002-agent-requests-wait-as-confirmation-items.md` (`status: accepted` when the run starts).
Depends on: plan approval.
Done when: the files are committed; `git grep` finds no em dash and no office member name in them.

### T1 Switch, limit, record kinds, notification kinds (D2, D3, D13)

Files: `settings.rs` (`agents_change_structure`, `limit_structure_changes_per_agent`, range 1 to 100), `rate_limits.rs` (`StructureChange`), `hold_service.rs` (`reserve_structure_change`, `release_structure_change`), `rate_windows.rs`, `H/bridges/rate_limit_source.rs`, new `H/bridges/structure_agent_settings_source.rs`, `server_state.rs` (one field), `notification_event.rs`, `notification_bridge.rs` (two record functions), `agent_action.rs`, `action_kind.rs`, `action_recorder.rs`.
Tests first: parse on/off and default on; limit 0, 1, 100, 101; reserve 20 then the 21st refused with the limit name; release gives a slot back; notification `ALL` order and wire names; recorder mapping per new kind.
Depends on: T0.
Done when: `cargo test -p agent-domain -p hierarchy-domain -p hierarchy-application -p notification-domain -p audit-domain` and `cargo clippy` on those crates pass.

### T2 Agent route, structure read, switch-off refusals (D1, D2, D6; FR-001, FR-006, FR-008)

Files: new `H/server/agent_structure.rs`, `agent_call.rs` (routing branch only), `H/server/mod.rs`, new `HT/agent_structure_read.rs`.
Tests: the 5 callers of SC-002 (CEO full answer with 0 commands or folders outside its subtree and redacted commands; lead with 0 other teams; member, no role, temp refused and recorded); archived agents not listed; with the switch off every kind of the contract is refused with the same reason and recorded (the kinds that exist at T2; SC-003 in full is in T7); a smuggled `actor` is refused; `settings.set`, `hold.*`, `needs_you.confirm`, `secret.get` of an ungranted secret, and `agent.create` with role `ceo` from an agent stay refused and recorded (SC-008).
Depends on: T1.
Done when: `cargo test -p office-harnessd --test agent_structure_read` and the existing `agent_call` tests pass.

### T3 Structure changes (D5; FR-002, FR-003, FR-007; US1, US2)

Files: `hierarchy_requests.rs` (`handle_as`), `agent_structure.rs` (project, team, lead, move handlers), `notification_bridge.rs` use, new `HT/agent_structure_changes.rs`.
Tests: US1 independent test (project, team with lead, 2 members, 5 record entries with the CEO as actor, events on a user client within 2 seconds, SC-001); rename and move of a team, change lead with `old_lead_stays` true and false, move of a member between two teams of the subtree (US2/S1, S2); refusals: team lead moving or renaming a project or a team (role reason), target outside the subtree, `agent.move` to `null`, `lead_agent_id`, a cycle (lead of itself, CEO as new lead), a taken project name (person's rule), a deleted project as move target (`not_found`); two renames of one team, later wins, both recorded; holds of office, caller, target; the 21st change in 60 seconds refused (SC-006); one notification per kept change with names only (SC-009); a team lead's `agent.create` of a member and `agent.update` rename of a member still pass (FR-002 lead part).
Depends on: T2.
Done when: `cargo test -p office-harnessd --test agent_structure_changes` and `cargo test -p hierarchy-presentation` pass.

### T4 Approved settings and pending columns (D9, D10)

Files: `M/agent/infrastructure/.../migrations/0016_agent_approved_settings.sql`, `migrations/mod.rs`, `agent_repository.rs`, `AgentStore` port (`set_pending`, `take_pending`, `approved_settings`), domain value types, the update-definition use case (actor-dependent writes), `create_agent` by an agent (null approved), `HT/migrations.rs` case.
Tests: migration copies current values for existing rows (spec A10); a person save sets approved and clears the agent mark; an agent change sets the mark with agent and time; an agent-created agent has null approved; pending write, replace, take, clear.
Depends on: T0.
Done when: `cargo test -p agent-domain -p agent-application -p agent-infrastructure` and `cargo test -p office-harnessd --test migrations` pass.

### T5 Confirmation items and confirmed-action requests (D7, D8 request side, D14; FR-005, FR-010, US3)

Files: `M/notification/` (entity, port, repository, `0008_confirmations.sql`, service, `needs_you.list`/event join, JSON mapping), `M/hierarchy/application/.../send_directive/` (office-notice origin, `push_office_notice`, stored-row checks; additive), `M/hierarchy/.../place_change/` (D19), `agent_structure.rs` (request handlers for archive, restore, permanent delete, team and project delete, grant, revoke, own change entry), `agent_definitions.rs` (one own-change branch call), new `H/server/confirm_requests.rs` (`needs_you.confirm`), host wiring, `archived_agents.rs` and the delete path (stale calls), new `HT/agent_confirmations.rs`.
Tests: SC-004 in full (0 of 4 kinds change anything before accept; 4 of 4 run exactly the shown action after; replaced item cannot be accepted; an agent added below the archive target makes the item stale; a later request needs its own accept; an agent's `needs_you.confirm` refused and recorded; 11th open item refused; 4 outcomes reach the asker); SC-011 (active agent permanent delete refused at request time with the reason, 0 items; restore and permanent delete of an archived agent each make one item and run after accept); SC-010 (grant item values redacted; no mark after a person save; "changed by an agent" after revoke plus agent change; "set by an agent, never approved" for an agent-created target); SC-009 item and notification texts hold no secret and no command value; revoke runs at once; grant of a deleted secret at accept is refused and the item stale; asker archived makes its items stale; archive of a project or a team refused with the DV-1 reason; a restore or delete of an archived agent whose last place was outside the subtree refused; B1: a 0037 command change of the target while a grant item is open makes it stale and the accept grants nothing; H1: an archive item shows and passes the temp and team sets, and a temp added below the target makes it stale; H2: a member added to a team between request and accept makes a team delete stale; H6: two accepts of one item run the action once, and an accept racing a replacing request runs nothing twice; asker archived or moved out of its role before accept refuses; an active temp's permanent delete refused at request time; routing: `project.list`, `secret.set`, `secret.delete`, `secret.reset`, `secret.list`, unknown `team.*` and `hierarchy.*` types stay refused; the office notice holds no name; a stopped asker reads the outcome with `confirmation.list`.
Depends on: T3, T4.
Done when: `cargo test -p office-harnessd --test agent_confirmations`, `cargo test -p notification-domain -p notification-application -p notification-infrastructure -p notification-presentation` pass, and an `advisor` review of the T5 diff (security: confirmation bypass, redaction, subtree) has no open blocking finding.

### T6 Own change apply, pending, cancel (D8 accept side, D11; FR-004, SC-005)

Files: new `H/server/pending_own_change.rs`, the agent status bridge (one call), the start paths named in D11 (one call each), `agent_requests.rs` (`agent.cancel_pending_change` person request, additive), `confirm_requests.rs` (own-change accept), `HT/agent_own_change.rs`.
Tests: H3: an agent path that forgets its actor writes no approved value; an accepted own change and an accepted grant write the shown values as approved; a lead made by an agent's `team.create` has none; H4: a person change of the field between request and accept makes the own-change item stale; an own change with command and folder applies both or neither; SC-005 in full (3 CLI fields of a stopped descendant kept with no item; own command item shows current and new value with 0 secret values; nothing before accept; applies at once while stopped; pending while running and used at the next start; dropped with the reason when the structure switch goes off before apply; own change of a secret holder refused with no item; command change of a secret holder refused); pending dropped when the caller becomes a secret holder; a person save drops the pending change with a record note; a newer accepted change replaces the pending one; cancel clears it; each start point applies the pending value before the session starts (`agent.start`, `agent.new_task`, `agent.retry_start`, `session.continue`, `resume.start`, `wake.start`, `agent.resume`, the task session opener) and the grep of start callers is in the evidence; an archive drops a pending change.
Depends on: T5.
Done when: `cargo test -p office-harnessd --test agent_own_change` and `cargo test -p office-harnessd resume` pass, and an `advisor` review of the T6 diff has no open blocking finding.

### T7 Continue and session list for agents (D12; FR-009, US4, SC-007)

Files: `agent_structure.rs` (resume, session list), `HT/agent_continue.rs`, `HT/agent_structure_switch.rs` (SC-003 in full, once every kind exists).
Tests: SC-003: all 16 requests refused with the same reason and recorded while the switch is off, and a descendant command change kept; SC-007 (continued, new session with the reason, refused by hold) compared with the person's Resume on the same fixture; running target refused as already running; outside the subtree refused and recorded; session list has times, task names, `can_reopen`, and no terminal text.
Depends on: T6.
Done when: `cargo test -p office-harnessd --test agent_continue --test agent_structure_switch` passes.

### T8 Desktop (D2 desktop, D3 desktop, D13 texts, D15)

Files: `D/modules/hold/components/agent-structure-section.svelte`, `safety-section.svelte`, `limits.ts`, `hold-controller.ts`, `hold-service.ts`; `D/modules/needs-you/` model (confirmation entry type), service (`confirm`), controller, `needs-you-section.svelte` (confirmation row with Accept and Decline); `D/modules/agent/models` (pending fields), `definition-editor.svelte` or `settings-tab.svelte` (pending text and "Cancel change"), `agent-service.ts` (`cancelPendingChange`); `notification.ts` and `action-entry.ts` texts.
Tests: unit tests for the confirmation entry model (ordering by wait time, mark texts, action texts), the switch value mapping, the limit row bounds, the pending text.
Depends on: T5, T6 (wire shapes).
Done when: `bun test src`, `svelte-check` (0 errors), eslint, and prettier pass.

### T9 e2e and mock (SC-001, SC-003 desktop side, SC-004 desktop side, SC-010 desktop side, accessibility)

Files: `E/support/mock-core.ts` (confirmation items, `needs_you.confirm`, pending change, switch), new `E/ceo-office-control.spec.ts`.
Tests: the switch in the Safety group directly after the definitions switch, state as text, stored value; agent-made project, team, and member show in the Organization and Office views within 2 seconds without reload; a confirmation item shows asker, action, targets, affected agents, and Accept and Decline; accept and decline by keyboard alone; opening the asking agent leaves the item; a grant item shows marks as text; the Settings tab shows a pending change with "Cancel change"; axe on the item, the switch, and the pending line.
Depends on: T8.
Done when: the new spec, `E/needs-you.spec.ts`, and `E/agent-definition.spec.ts` pass locally through the shared build lock.

### T10 Docs

Files: `docs/agent-api.md` (new section "Running the office structure" with the contract's kinds, the switch, the limit, the confirmation flow, and the refusal table row), `docs/organizing-agents.md` (the switch and the limit), `README.md` only if it lists what agents may do (check first).
Depends on: T3, T5, T6, T7.
Done when: the docs name every kind of the contract, no em dash, no other product or member names.

### T11 Ship step and final verification

Files: `specs/living/agent-hierarchy/SPEC.md` (ADDED FR-001 to FR-010 as `0074/FR-...`, Terms, User experience, Key entities, Success criteria, Edge cases, Assumptions; MODIFIED 0002/FR-008, 0002/FR-009, 0040/PB-3 placed per file; History line `- 0074-ceo-office-control - <date>`), `specs/living/hold-and-limits/SPEC.md` (0007/FR-007, 0007/FR-009, A3 row), `specs/living/needs-you-queue/SPEC.md` (Terms row, 0008/FR-004, 0008/FR-005), `specs/living/agent-secrets/SPEC.md` (0026/FR-005, 0026/FR-007), `specs/living/agent-definition/SPEC.md` (0037/FR-003, 0037/FR-008), `specs/living/organization-view/SPEC.md` (0040/PB-3), `specs/living/agent-archive/SPEC.md` (0044/FR-004, its edge case, its out-of-scope line), `specs/living/settings-and-about/SPEC.md` (0049/FR-011), each with its `(modified by ...)` and History line; the change spec `status: shipped` and Deviations (DV-1, D9 if renumbered); `PLAN.md` copy of this plan beside the spec; move the directory to `specs/changes/archive/0074-ceo-office-control/`.
Depends on: T1 to T10 and the final verification below.
Done when: each living spec holds its entries, no PRESERVED line is carried as a requirement, a search for the old path of the change spec shows no broken path, the living spec that grows stays under 400 lines (else split as the 0075 ship did and record it), and the public-text scan is clean.

## Dependencies

T0 then T1. T2 after T1. T3 after T2. T4 after T0, parallel with T1 to T3 (agent module only). T5 after T3 and T4. T6 after T5. T7 after T6. T8 after T5 and T6. T9 after T8. T10 after T7 and T6. T11 last.

## Commit strategy

| Commit | Tasks | Stages | Message |
|---|---|---|---|
| 1 | T0 | the spec frontmatter, `data-model.md`, `contracts/`, the ADR | `docs(spec): approve 0074 and add its data model, contract, and decision record` |
| 2 | T1 | the T1 files | `feat(core): add the structure switch, the structure change limit, and their record kinds` |
| 3 | T2 | the T2 files | `feat(core): let a CEO or team lead read the office structure` |
| 4 | T3 | the T3 files | `feat(core): let a CEO create and reorganize projects, teams, and places` |
| 5 | T4 | the T4 files | `feat(core): keep person-approved command and folder and a pending own change` |
| 6 | T5 | the T5 files | `feat(core): turn agent deletes, archives, restores, and grants into confirmation items` |
| 7 | T6 | the T6 files | `feat(core): apply an accepted own change between stop and start` |
| 8 | T7 | the T7 files | `feat(core): let a CEO continue a descendant and read its sessions` |
| 9 | T8 | the T8 files | `feat(desktop): show confirmation items, the structure switch, and pending changes` |
| 10 | T9 | the T9 files | `test(desktop): cover agent structure control end to end` |
| 11 | T10 | the docs | `docs: describe how agents run the office structure` |
| 12 | T11 | living specs, the archive move, `PLAN.md` | `docs(spec): ship 0074 into the living specs` |

Each commit is signed, staged by path, and lands only after its task's checks pass. `.agents/` never enters a commit.

## QA and evidence

- Evidence per task under `.agents/work/0074-ceo-office-control/evidence/` (command, exit code, test counts).
- Heavy runs (`cargo test` of the host, `cargo clippy --workspace`, Playwright, builds) only through the shared build lock script, one at a time.
- Real-surface check: none possible on this machine without a running app and a live agent CLI; the host tests drive a real server over a real agent connection (`HT/support`), which is the closest surface. Recorded as a gap if the integrator wants a hands-on run.
- Rollback: the change is additive; turning the structure switch off removes every agent power it adds (FR-006). The two migrations add columns and a table only.

## Final verification

1. `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `scripts/check-boundaries.sh`, `cargo test --workspace --exclude office-harness-desktop`.
2. Desktop: `bun test src`, `svelte-check`, eslint, prettier, the e2e files of T9.
3. Every Traceability row has its evidence.
4. Scope fidelity: `git diff --stat main` lists only files named in the tasks; the 0068 files show only the named additive lines.
5. Public-text scan of the diff: no em dash, no other product names, no office member names.
6. The ship step (T11).

## Traceability

| ID | Tasks | Evidence |
|---|---|---|
| FR-001 | T2 | `agent_structure_read` caller tests |
| FR-002 | T3 | US1 test; lead create and rename tests |
| FR-003 | T3 | move, lead change, refusal tests |
| FR-004 | T4, T5, T6, T8 | own-change item, apply, pending, drop tests; pending text unit |
| FR-005 | T5, T8, T9 | confirmation tests; desktop row; e2e accept and decline |
| FR-006 | T1, T2, T8, T9 | switch parse; switch-off refusals; Safety e2e |
| FR-007 | T1, T3, T5, T9 | limit, record, notification tests; 2-second view e2e; smuggled actor test |
| FR-008 | T2, T5 | person-only refusals; agent decide refusal |
| FR-009 | T7 | `agent_continue` tests |
| FR-010 | T4, T5, T8, T9 | approved column tests; grant item mark tests; e2e marks |
| 0002/FR-008, 0002/FR-009 (MODIFIED) | T2, T3, T5, T7, T11 | route tests; living spec text |
| 0007/FR-007, 0007/FR-009, 0007/A3 row (MODIFIED) | T1, T3, T8, T11 | limit tests; Limits row; living spec text |
| 0008 Terms, 0008/FR-004, 0008/FR-005 (MODIFIED) | T5, T9, T11 | item stays on open; stale on archive; living spec |
| 0026/FR-005, 0026/FR-007 (MODIFIED) | T5, T11 | grant item, revoke, refusal tests; living spec |
| 0037/FR-003, 0037/FR-008 (MODIFIED) | T6, T11 | pending while locked; own change tests; living spec |
| 0040/PB-3 (MODIFIED) | T3, T11 | lead refusals; living spec |
| 0044/FR-004, edge case, out-of-scope line (MODIFIED) | T5, T11 | archive, restore, permanent delete item tests; living spec |
| 0049/FR-011 (MODIFIED) | T8, T9, T11 | switch placement e2e; living spec |
| SC-001 | T3, T9 | host US1 test; e2e views within 2 seconds |
| SC-002 | T2 | 5 caller tests |
| SC-003 | T2, T7 | `agent_structure_switch`: 16 switch-off refusals plus kept descendant command change |
| SC-004 | T5, T9 | confirmation tests; e2e |
| SC-005 | T6 | own change tests |
| SC-006 | T1, T3 | 21st change refused |
| SC-007 | T7 | continue compared with person Resume |
| SC-008 | T2 | 4 person-only refusals |
| SC-009 | T3, T5, T6 | text scans of 6 notifications and 3 items |
| SC-010 | T5, T9 | grant mark tests; e2e |
| SC-011 | T5 | permanent delete and restore tests |
| US1/S1 to US1/S4 | T2, T3 | read and create tests; member refusal |
| US2/S1 to US2/S5 | T3, T6 | team and member moves; CLI change; own change; refusals |
| US3/S1 to US3/S7 | T5, T6, T9 | confirmation tests; e2e |
| US4/S1 to US4/S3 | T7 | continue tests |
| PB-1 | T2 | `terminal.*`, `settings.*`, `template.*` refusals; outside-subtree read fields |
| PB-2 | T3, T6 | existing `agent_definitions` tests pass; descendant change needs no structure switch |
| PB-3 | T2 | existing board, schedule, directive, report tests pass |
| PB-4 | T5 | person's archive, restore, delete tests pass unchanged; accept runs the same request |
| PB-5 | T2, T5 | redaction tests; secret read refusals |
| PB-6 | T5, T9 | existing Needs you tests pass |
| DV-1 | T0, T5 | Deviations entry; refusal test |
| DV-2 | T0, T2 | Deviations entry; secret-holder read test |

T0 and T10 have no criterion of their own: T0 records approval and design artifacts, T10 is the documentation the repository keeps for every agent-facing request.
