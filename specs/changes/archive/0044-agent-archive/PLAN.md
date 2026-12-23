---
status: completed
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
spec: specs/changes/archive/0044-agent-archive/SPEC.md
commits: per-task
---

# Plan: Archive an agent instead of deleting it (0044)

## Summary

The remove of an active agent becomes an archive. The office stops the agent and its descendants that are not temps, ends the temps below them, and keeps every row, session, grant, hold, worktree, and record. Archived agents leave the active tree and every count, and show in an Archived group at the end of the Organization tree of 0040. The person can open an archived agent read only, restore it to its last place, or delete it permanently with the questions of today.

**What you get:**

- Server: three columns on the agent row (agent migration 0015, T2), an archive and a restore use case in the hierarchy module, `agent.archive` and `agent.restore` requests, a stricter `agent.delete` (archived agents only, archived team removed with its lead), two action record kinds `archive` and `restore`, a person snapshot that splits `agents` and `archived_agents`, and refusals of every start, wake, continue, input, and agent-made request that would reach an archived agent.
- Desktop, on the Organization view of 0040: an Archived group in the tree model and the view, Archive, Restore, and Delete permanently in the row action menu and the Details tab, three questions, and a read-only agent region for an archived agent.
- Tests: Rust unit, repository, and host integration tests for every FR and edge case; bun tests for the tree model and row actions; Playwright e2e for the user stories and SC-003, SC-005, SC-006; integration tests for SC-001, SC-002, SC-004.

**Why this approach:** the hierarchy module already owns the tree, the subtree count and stop, the tree exclusion, the holds, and the place change of 0040 with its kept holds, so the archive and the restore are two more use cases there with one transaction each. The last place is the place columns that the row already has, so nothing is copied. Archived agents are filtered at the two reads that every active consumer uses (the tree read and the person snapshot), so a count, a view, or a shortcut cannot see an archived agent by accident (SC-003).

**What it will not do:** the spec's Out of scope: no archive of teams, projects, or schedules; no automatic cleanup; no export; no edit of an archived agent; no archive by an agent.

**Shape of the work:** 16 tasks in 2 phases (server, desktop). **Effort:** L.

**Main risks:**

- **0040 not on `main`.** The archive reuses 0040's kept-hold function and place-change record, and every UI task targets its Organization view. Blocker B2.
- **A consumer that still counts archived agents.** Mitigated by filtering at the source (D3) and by the SC-003 test with 30 active and 20 archived agents.
- **A stop that fails half way.** The archive writes nothing until every stop succeeded (D5); an agent stopped before the failure stays stopped and active, as the spec allows (US1 scenario 5).
- **Two agent scripts with the number 14.** 0052 added `0014_task_sessions.sql` on `main` first, so this change numbers its script 0015 (T2). Branch builds stay off the owner's real office database.
- **Old teams with a deleted lead.** Today a lead's delete leaves its team row behind (checked: no code removes it). O1 asks what to do with the rows that exist.

**Decisions made for you:** D1 to D15 below.

**Owner decisions:** B1 (delivery shape) and O1 (existing teams whose lead was deleted). Blocker B2 (0040 on `main`).

## Goal

Ship 0044 as approved: an archive keeps everything and can be undone, archived agents never run or count, a permanent delete is the delete of today from the archive only, and every success criterion has a passing test.

## Context

- Spec: [SPEC.md](SPEC.md). Data model: [data-model.md](data-model.md). Contract: [contracts/archive-protocol.md](contracts/archive-protocol.md). Design: `design.md` (T10).
- Builds on 0040 ([SPEC](../0040-organization-screen/SPEC.md)), which lands on `main` from the umbrella branch `feat/0040-organization-view` (phase C on `feat/0040-c-switch`). This plan names the 0040 code as it is on that branch.
- Delete today, server:
  - Request: `src/modules/agent/presentation/src/handlers/agent_handlers.rs` `delete_agent` (subtree branch `subtree_delete`); use case `src/modules/agent/application/src/commands/delete_agent/delete_agent_handler.rs` (`stop_if_running` with `stop_grace_ms`, `DeleteWorktrees`, `require_confirmed`, journal `AgentAction::Delete`).
  - Subtree count and order: `src/modules/hierarchy/application/src/commands/subtree/subtree_handler.rs` (`delete_subtree`, `affected_for_delete`, `agent_last`); ports `src/apps/office-harnessd/src/bridges/subtree_requests.rs`, wiring `bootstrap/hierarchy_services.rs`.
  - Host after-steps: `src/apps/office-harnessd/src/server/agent_requests.rs` (on `DELETE_REQUEST`: `holds.forget_deleted_agents`, `needs_you.forget_deleted_agents`, `schedules.forget_removed_targets`, `secrets.forget_deleted_agents`, `board.forget_gone_links`, `after_temp_request`).
  - Team of a deleted lead: nothing removes it (`subtree_handler.rs` and the host do not touch `hierarchy_teams`); the row keeps a `lead_agent_id` of a gone agent.
- Tree read: `src/modules/hierarchy/infrastructure/src/services/agent_places.rs` (`read_tree`, the one writer of the place columns of `agent_agents`); snapshot `hierarchy_repository.rs` `snapshot`; port `application/src/common/interfaces/hierarchy_store.rs` (`TreeExclusion`).
- Directive and report queue: `src/modules/hierarchy/application/src/commands/send_directive/{send_directive_handler.rs, directive_queue.rs}` (`deliver_waiting`, `recheck`, `tree_refusal`, `withdraw_all`, `withdrawn`). Delivery waits for an idle target, so an item for an archived agent would wait forever without an explicit withdraw.
- Schedules: `bridges/schedule_bridge.rs` (`forget_removed_targets`, `has_lost_its_agent`, `switch_off_for_removed_target`, maker scan); `schedule/application/src/services/schedule_service.rs`.
- Agent connection: `src/apps/office-harnessd/src/server/agent_call.rs` (`ALLOWED_REQUESTS`, `answer_request`, `refuse_outside_subtree`, `journal_refusal`, `guard_office_request`, `secret.get`).
- Records: `src/modules/audit/domain/src/action_kind.rs` (`ALL`, `as_str`), `bridges/action_recorder.rs`, agent-side `AgentAction`.
- Migrations: per module, `src/modules/<module>/infrastructure/src/persistence/migrations/NNNN_*.sql` listed in `SCRIPTS` of `mod.rs`; the agent module is at 0014 (`0014_task_sessions.sql` of 0052), and this change adds 0015 (T2). Host test `tests/migrations.rs`.
- Desktop on `feat/0040-c-switch`, `src/apps/desktop/src/`:
  - `modules/organization/models/organization-tree.ts` (`RowKind`, `buildOrganization`, `NO_PROJECT_NAME`, `NO_TEAM_NAME`, counts), `tree-focus.ts` (`nextFocusKey`), `tree-keys.ts`, `row-text.ts`, `row-actions.ts` (`RowActionId` with `delete_agent` labelled "Delete", `removeAction`), `views/organization-view.svelte` (`agentQuestion`, `runAction`; the comment that Delete stays until 0044), `components/{organization-row, row-action-menu, place-dialogs}.svelte`.
  - Question dialog `modules/hierarchy/components/subtree-action-dialog.svelte` and `hierarchy/models/confirmations.ts`; worktree dialog of the agent module.
  - Agent region `shell/agent-region/{details-tab, selected-agent, agent-header}.svelte`; terminal `modules/terminal/views/terminal-view.svelte` (`disableStdin: !isRunning`).
  - Client `modules/agent/services/agent-service.ts` (`deleteAgent`), `modules/hierarchy/services/hierarchy-service.ts` (`deleteSubtree`), `modules/agent/state/office-controller.ts`.
  - Audit labels `modules/audit/models/action-entry.ts`.
  - e2e mock core `e2e/support/mock-core.ts` (`agent.delete`, `agent.stop`), `e2e/organization.spec.ts`, `@axe-core/playwright` per spec.
  - 0040 design: `specs/changes/archive/0040-organization-screen/design.md` (remove group row "Delete, which becomes Archive when 0044 ships").
- Working rules: heavy builds and test runs one at a time; ts-rs output under `src/apps/desktop/src/core/api/generated` is reverted before a commit when a test run rewrites it; no ticket keys or agent names in commits.

## Decisions

- **D1 Storage.** Three nullable columns on `agent_agents` (data-model.md): `archived_at`, `archived_by`, `archive_set_id`. Not a new `AgentStatus` variant: status is the process state that hooks and the sleep loop write, and an archived flag must not be overwritten by them. An archived agent's status is written `stopped` at the archive.
- **D2 Last place.** The place columns that the row has stay as they are while it is archived; they are the last place. An archived team is derived: a team whose lead is archived. Reason: no copy to keep in step, and the name keys stay taken by the rows that exist (FR-003, A-5).
- **D3 Filter at the source.** `AgentPlaces::read_tree` adds `AND archived_at IS NULL` and the snapshot leaves out archived teams; a new `read_archived` returns the archived rows with their last place. The person snapshot splits `agents` (active) and `archived_agents`. The agent repository `list` keeps every row with its mark, because the prunes of holds, grants, and board links key on rows that exist. Each server consumer that acts on agents (`hold.list`, `resume.plan`, Needs you, schedules, agent connection answers) filters actives explicitly, with a test each.
- **D4 Who writes.** The archive and the restore are hierarchy use cases (`ArchiveService`, `RestoreService`) under `tree_exclusion`, like 0040's `PlaceChangeService`. `AgentPlaces` gets `write_archive_marks` and `clear_archive_marks` beside `write_place`, so it stays the one writer of tree columns of `agent_agents` from the hierarchy side. The agent module reads the columns into its `Agent` entity (`archive: Option<ArchiveMark>`) for its guards. Modules stay independent (docs/ARCHITECTURE.md).
- **D5 Archive order.** Take the tree exclusion; compute the set with a pure domain function (`archive_set`: the agent, its active descendants that are not temps, the temps below them, the team of each lead); compare with the expected ids and answer `conflict` with the current ids on a mismatch; put the set in an in-memory "archiving" list that the agent connection and the start, wake, continue, and directive paths check; stop each running agent of the set with the stop grace and wake no asleep one (the subtree stop port); end each temp as an ancestor stop ends it (0020/FR-005); if any stop failed, answer `refused` `stop_failed` with the names and write nothing; else write in one transaction the archive marks, status `stopped`, and the kept holds. The archiving list clears on every path out. The archive holds `tree_exclusion` across up to N stops with the stop grace each, as `SubtreeHandler::stop_subtree` does, so every other tree write (a place change, a create, a team change) waits until the archive ends: a large set delays them by up to N times the grace. This is accepted, because the set must not change while it stops, and the lock order stays the same.
- **D6 Kept holds.** Reuse 0040's pure `kept_holds` with the "after" tree being the tree without the set, and the reason suffix "kept on an archive". Recorded as `hold` and named in the archive entry (FR-001).
- **D7 After the archive.** The host runs, in this order: Needs you items of the set removed; `SendDirectiveHandler::withdraw_for(agent_ids, reason)` (new) withdraws and records each directive and report that waits for, or was sent by, an agent of the set (0012/FR-005, 0015/FR-005); schedules switched off with the off reason `agent_archived` for a target, a new-temp parent (0034/FR-006), or a maker (0035) in the set; `hold.changed`, `agent.archived`, and `hierarchy.changed` with cause `agent.archived`.
- **D8 Restore.** A pure `restore_places` decides each agent's place (FR-006): a lead goes back while its team is archived with it, with the active CEO as parent or none; a member while its lead is active and leads its team; a CEO is refused while an active CEO exists; anything else becomes an agent without a role in No team with a reason. One transaction clears the marks and writes the places. The status stays `stopped`; schedules stay off.
- **D9 Permanent delete.** `agent.delete` from the person refuses an active agent that is not a temp (`refused` `not_archived`). For an archived agent the subtree count and order take the archived agents of its set below it by last place (`read_archived`); the existing delete use case runs for each, deepest first; then the archived team of each deleted lead is removed. The host after-steps of today run unchanged. Temps keep ending through `temp.end`.
- **D10 Agent-made requests.** In `agent_call.rs`, before `answer_request`: a caller that is archived is refused and recorded (`secret.get` as 0026/FR-007). On a target that is archived: the reason `archived` when 0002/FR-008 would allow the action on the last place, else the reason of 0002/FR-009; recorded. Answers that list agents or teams use the active reads. `agent.archive` and `agent.restore` stay out of `ALLOWED_REQUESTS`. A status hook post for an archived agent changes nothing and is recorded as a refusal.
- **D11 Guards for every actor.** The agent application refuses start, wake, continue, new task, and terminal input of an archived agent with `refused` `archived`, in one helper used by each use case, so a schedule run or a bulk resume cannot reach one (FR-002).
- **D12 Records.** `ActionKind::Archive` and `ActionKind::Restore` (wire `archive`, `restore`) after `PlaceChange`; the bridge mapping; desktop labels "Archived" and "Restored". Detail texts in the contract.
- **D13 Names and project refusal.** The name rules keep counting archived rows (no change); the refusal text says that an archived agent or team has the name. The project delete refusal of 0040 D8 marks each archived agent and archived team as "(archived)".
- **D14 Desktop.** The office controller keeps `archivedAgents` beside `agents`, fed by the snapshot and the `agent.archived`, `agent.restored`, and `agent.deleted` events. Only the Organization view, the agent region, the board's assignee name, and the audit view read `archivedAgents`; every other view keeps reading `agents` and so never sees an archived agent (SC-003). The tree model gets a row kind `archived` for the group; the archive and restore questions are new components in `modules/organization/components/`; the permanent delete reuses `SubtreeActionDialog` (kind `delete`) and the worktree dialog with the text "cannot be undone".
- **D15 Integration with 0052.** 0052 adds task directives, task sessions, and task deliveries. The change that lands on `main` second covers these items, with a test each:
  - `withdraw_for` withdraws each item through `SendDirectiveHandler::withdrawn`, which calls `task_withdrawn`, so a task delivery to or from an agent of the set ends with the withdraw reason (T7).
  - A task directive to or from an archived agent is refused as any directive is (D10, T8).
  - A reopen of an archived agent's task session is refused with `archived` by the continue guard of D11 (T8).
  - The session list of an archived agent shows its task sessions read only, without Continue (T14).

  When 0044 lands second, these tests are part of T7, T8, and T14. When 0052 lands second, its plan carries this list.

Constitution check (repository instructions, docs/ARCHITECTURE.md): modules never depend on one another (D4: hierarchy writes the agent row columns through `AgentPlaces` as it does for places; the host composes the project refusal); forward-only migrations per module (D1); no outside connection (PB-6); conventional commits without ticket keys; the spec and this plan ship in the same PR. Passes.

## Scope

**In:** FR-001 to FR-007, MODIFIED 0001/FR-012, 0040/FR-001, 0040/FR-007, 0002/SC-005, PB-1 to PB-6, SC-001 to SC-006, the living spec updates and the archive move of the change folder.

**Out:** the spec's Out of scope. The cleanup of teams left by a delete before this change unless O1 says otherwise.

## Delivery shape (B1, owner decision)

Recommended: two phase PRs into an umbrella branch `feat/0044-agent-archive`, then one umbrella PR to `main`, each reviewed at its head sha, as 0040 did.

| Phase     | Tasks      | Reviewable alone because                                                                                                                                                          |
| --------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A Server  | T1 to T9   | New requests, guards, and records with Rust tests. The desktop keeps today's Delete, which the server now refuses for an active agent, so Phase A does not merge to `main` alone. |
| B Desktop | T10 to T16 | The Archived group, the questions, the read-only region, e2e, docs, and the ship step.                                                                                            |

Alternative: one PR with all 16 tasks.

Decided 2026-12-12: phased, as recommended. Phase A goes to `feat/0044-a-server` and Phase B to `feat/0044-b-desktop`, both into the umbrella `feat/0044-agent-archive`. The umbrella starts from the 0040 work and moves onto `main` once 0040 lands; no 0044 pull request opens before then.

## Owner decisions and blockers

- **B1 Delivery shape.** Above. Recommended: phased.
- **B2 0040 on `main`.** Every task starts from `main` with 0040 merged (spec Context: 0044 ships after 0040). Rebase this branch when it lands. Decided 2026-12-12: work starts stacked on the 0040 branch before 0040 is on `main`, and moves onto `main` when 0040 lands.
- **O1 Teams left by an earlier delete.** A database used before this change can hold teams whose lead was deleted. Options: (a) leave them and file a separate fix (recommended: it is data of today's delete, not of the archive); (b) remove them in agent migration 0015 or a hierarchy migration; (c) show them as archived teams. The plan does (a) until the owner says otherwise; T5 adds a test that a permanent delete leaves no such team.

## Tasks

### Phase A: server

#### T1: Plan artifacts (done)

This plan, [data-model.md](data-model.md), [contracts/archive-protocol.md](contracts/archive-protocol.md). **Accept:** no product file changes; the plan passes `/ac:plan-review` or the maintainer's review.

#### T2: Archive columns and filtered reads (done)

Agent migration `0015_agent_archive.sql` and its `SCRIPTS` entry; `ArchiveMark` in the agent domain and the repository read; `AgentPlaces::read_tree` without archived rows, `read_archived` with the last place, `write_archive_marks`, `clear_archive_marks`; the hierarchy snapshot without archived teams and a read of archived teams. Confirm the audit `kind` column takes new text.

Migration number rule, shared with 0052, whose script `0014_task_sessions.sql` merged to `main` first. The ledger `agent_schema_version` counts how many scripts ran, not which ones, so two different scripts 14 break a database that ran both branch builds.

- (a) The number 0014 was provisional until merge. 0052 merged to `main` first, so this change renamed its script to 0015, added it at the end of `SCRIPTS` after `0014_task_sessions.sql`, and starts its migration test from a version 14 database with 0052's rows. A script on `main` never changes.
- (b) No hands-on or QA run of this branch uses the owner's real office database. Every such run uses a scratch office data folder until the change is on `main`. A database that ran a branch build's script 14 is thrown away, not carried over.

**Accept:** `tests/migrations.rs` migrates a version 13 database with agents, teams, and holds and keeps every row; when 0044 lands second, it migrates a version 14 database with 0052's task, task session, and task delivery rows to version 15 and keeps every row; repository tests: an archived lead and its members leave `read_tree` and the snapshot, its team leaves the teams, `team_name_taken` and the agent name check still find both names; `read_archived` returns the last place.
Depends on: T1, B2.

#### T3: Archive use case (done)

Domain `archive_set` and the kept-hold call (D5, D6); `ArchiveService` with the stale check, the archiving list, the stops through the subtree stop port, the temp ends, and the one transaction; `agent.archive` handler and answer. **Accept:** domain tests: an agent without a role; a lead with 4 members (5 agents and the team); a CEO with leads, members, agents without a role (those stay), and temps; an agent below that is already archived (not counted); a temp below (ended, not in the set); a covered member gets an own hold with the nearest hold's actor and reason plus "kept on an archive"; an own hold is kept unchanged. Application tests: stale ids answer `conflict` with the current ids and change nothing; one failing stop answers `stop_failed` with that agent and writes nothing; an asleep agent is not woken; an archive of a temp answers `is_temp`; an archive of an archived agent answers `conflict`; a place change sent while an archive waits on a stop waits too, then succeeds after the archive ends, on the tree without the set (D5).
Depends on: T2.

#### T4: Restore use case (done)

Domain `restore_places` (D8); `RestoreService` with the stale check and one transaction; `agent.restore` handler. **Accept:** domain tests for US2 scenarios 4 to 7 and the edge cases: member with an active lead; lead with its archived team and 4 members (5 agents and the team, CEO as parent, none without a CEO); member whose lead was restored alone, deleted, or archived in another set (No team with the reason); team deleted; role taken; CEO with an active CEO refused. Application tests: the hold stays on after the restore; a restore under a held ancestor is allowed; schedules stay off; status `stopped`; stale ids change nothing.
Depends on: T3.

#### T5: Permanent delete (done)

`agent.delete` refuses an active agent that is not a temp; the subtree count over the archived set below (D9); the archived team removed with its lead; today's after-steps unchanged. **Accept:** tests: an active agent is refused with `not_archived`; an archived lead with 4 archived members and `descendant_count` 4 removes 5 agents and the team, a wrong count removes none (MODIFIED 0002/SC-005); the worktree question of 0010/FR-005 still applies; sessions and grants go; action record entries and finished temp entries stay; no team row with a gone lead remains (O1 note).
Depends on: T3.

#### T6: Records, events, and snapshot (done)

`ActionKind::Archive` and `Restore` with the bridge mapping and detail texts (D12); events `agent.archived`, `agent.restored`, `hierarchy.changed` causes; the person snapshot `agents` and `archived_agents` with the archive mark and the last place names; host routes for `agent.archive` and `agent.restore`. **Accept:** host tests: one `archive` entry per agent of a set with the person as actor and the kept hold named; one `restore` entry per restored agent; the snapshot lists an archived agent only in `archived_agents`, with status `stopped`, across a server restart; every window gets the events.
Depends on: T4, T5.

#### T7: Side effects of an archive (done)

D7 and D3 consumers: Needs you items removed; `withdraw_for` in the directive queue with records; schedule switch-off with `agent_archived` for target, new-temp parent, and maker, and the refusal of a save or switch-on with an archived target or parent; `hold.list` and `resume.plan` without archived agents; project delete refusal marks archived agents and teams (D13); name refusal text (D13). **Accept:** tests for each: US1 scenario 6 (item gone, directive withdrawn and recorded); a waiting report to and from the set withdrawn; 3 schedule kinds off with the reason and not back on after a restore; a held archived agent missing from `hold.list` and back after the restore; `resume.plan` omits an interrupted archived agent; a project used only by archived agents refused with "(archived)" names; a new agent with an archived agent's name refused with that reason; with 0052 on `main` (D15), a waiting task directive to an agent of the set ends its task delivery with the withdraw reason.
Depends on: T6.

#### T8: Guards for an archived agent (done)

D10 and D11. **Accept:** tests: start, wake, continue, new task, and terminal input of an archived agent refused with `archived` from the person, a schedule run, and a bulk resume; an agent's `agent.start`, directive, report, `agent.state` on an archived agent it may act on refused with the reason `archived` and recorded, and with the 0002/FR-009 reason when it may not; an agent's list and tree answers omit archived agents and teams; a request in the name of an archived agent refused and recorded, `secret.get` answering as 0026/FR-007; a board assign to an archived agent by an agent refused; a status hook post for an archived agent changes nothing; with 0052 on `main` (D15), a task directive to or from an archived agent is refused and a reopen of an archived agent's task session is refused with `archived`.
Depends on: T6.

#### T9: Server integration tests (done)

`src/apps/office-harnessd/tests/agent_archive.rs` with the test CLI: SC-001 (10 runs: a running agent with 2 sessions, a grant, an own worktree with changes, a board link, and 12 entries is archived, the server restarts, it is restored and its last session continues); SC-002 (lead with N members, confirm and cancel, archive and restore); SC-004 (10 tries); US1 scenarios 5, 7, 8; the server stopping during an archive, after some stops and before the write: after the restart, the agents that were stopped stay active and stopped, no archive mark is set, no hold changes, and no directive or report is recorded as withdrawn. **Accept:** all pass; `cargo clippy --all-targets -D warnings` clean; `just boundaries` clean.
Depends on: T7, T8.

### Phase B: desktop

#### T10: Design (done)

`design.md` beside the spec, extending 0040's design: the Archived group row (glyph, number as text, collapsed), the archived agent row (status "archived" as text, last place and project text, date), the archived agent region (Details with Restore and Delete permanently in the danger tone, Terminal without input), the archive, restore, and permanent delete questions, and the refusals. **Accept:** every row of the spec's Visible states table has a design entry; no new colour token.
Depends on: T1.

#### T11: Client, office state, and mock core (done)

`archiveAgent`, `restoreAgent`, and the permanent delete in the services; `archivedAgents` in the office controller from the snapshot and the events (D14); audit labels; the board assignee shows "archived"; mock core `agent.archive`, `agent.restore`, `agent.delete` limited to archived agents, `archived_agents` in the snapshot, the events, a stop failure hook, and a stale-set hook. **Accept:** bun tests for the controller (an archive moves an agent between the lists in one event; a restore and a delete too); svelte-check clean; no view other than those of D14 imports `archivedAgents` (`rg archivedAgents src`).
Depends on: T6 contract, T10.

#### T12: Tree model and row actions (done)

`organization-tree.ts`: the Archived group last (MODIFIED 0040/FR-001), collapsed in a new window, rows sorted by name without case, counts and the status filter without archived agents, the group hidden under Running and Needs you, the search matching archived names and expanding the group, the number as text; `row-text.ts` accessible names with "archived"; `row-actions.ts`: `archive_agent` ("Archive", remove group) for an active agent that is not a temp, `restore_agent` and `delete_permanently` for an archived row, `removeAction` mapping the Delete key (archive, permanent delete, End temp); `nextFocusKey` after an archive. **Accept:** bun tests for FR-005 and MODIFIED 0040/FR-001 and FR-007 menus per row kind, US3 scenarios 1 and 4.
Depends on: T11.

#### T13: Questions (done)

Archive question (agent, count, total, temps that end, team, restorable, no worktree question), its refusals (failed stop names, changed set asks again), restore question (agents and team) with the result reasons, permanent delete through `SubtreeActionDialog` and the worktree dialog; the announcements and the focus of the spec's Accessibility section. **Accept:** e2e: US1 scenarios 1 to 5 and 7, US2 scenarios 4 to 7, US3 scenarios 2 and 3; the stale question with two pages.
Depends on: T12.

#### T14: Archived agent region (done)

Details tab (action record, sessions without Continue, last place, archive time and actor, Restore, Delete permanently), Terminal tab with the last stored output and no input, header without Start, Wake, and Stop; an open agent archived in another window turns into the archived region. **Accept:** e2e: US2 scenarios 1 to 3, US3 scenario 1; with 0052 on `main` (D15), the archived agent's task sessions show in the session list without Continue.
Depends on: T12.

#### T15: Criteria e2e (done)

SC-003 (30 active, 20 archived: status filter, project and team rows, Office view, status bar, 20 samples; agent shortcuts never open an archived agent); SC-005 (the 9 visible states, Archive, Restore, and Delete permanently by keyboard only); SC-006 (axe: group expanded, archived agent open, three questions open); the empty state without the group. **Accept:** all pass in the full Playwright run.
Depends on: T13, T14.

#### T16: Docs and ship step (done)

`docs/ARCHITECTURE.md` (archive and restore in the hierarchy module, the agent migration with its final number from T2, the snapshot split); living specs: the new living spec `specs/living/agent-archive/SPEC.md` (the ADDED FRs, PBs, and SCs, History; decided at ship, see Deviations of the spec) and `specs/living/server-and-terminal/SPEC.md` (MODIFIED 0001/FR-012, History), `specs/living/agent-hierarchy/SPEC.md` (MODIFIED 0002/SC-005, History), the living spec that holds 0040/FR-001 and FR-007 after 0040 ships (MODIFIED text, History); README where it names the delete; change spec `status: shipped`; folder moved to `specs/changes/archive/`; `qa-report.md` with the evidence. **Accept:** links resolve; no em dashes; `/ac:verify` READY.
Depends on: T15 and the final verification.

## Dependencies

B2 → T2. T1 → T2 → T3 → T4 → T6, T3 → T5 → T6. T6 → T7, T8 → T9. T1 → T10. T6 + T10 → T11 → T12 → T13, T14 → T15 → T16. T7 and T8 can run in parallel; T13 and T14 can run in parallel.

## Commit strategy

`per-task`: one conventional commit per task (`feat(server)`, `feat(desktop)`, `test(desktop)`, `docs(specs)`), no ticket keys. Approval of this plan authorizes these local commits; pushes and PRs follow the repository's rules.

## Rollback

The way back is a copy of the office database taken before the upgrade. Migrations 0015 of the agent module and 0007 of the schedule module only go forward, and an older build refuses the newer database (`DatabaseTooNew`) instead of reading it. To go back, stop the server, install the older build, and put the copy in the place of the database; the archives, restores, and schedule off reasons made since the upgrade are not in the copy.

Take the copy with the server stopped, before the first start of the new build.

## QA and evidence

- Rust: `cargo test` and `cargo clippy --all-targets -D warnings` for the touched crates, `just boundaries`.
- Desktop: `bun run check`, `bunx eslint .`, `bunx prettier --check .`, `bun test src`, `bun run build`, the full Playwright suite.
- Hands-on in the built app, with a scratch office data folder and never the owner's real office database (T2 rule (b)): archive a lead with members, restart the server, restore, continue the last session; screenshots of the Archived group, an archived agent, and the three questions in both themes and at 360 px, checked against `design.md`.
- `qa-report.md` records each run with its result.

## Final verification

1. Every task's acceptance criteria met.
2. Full Rust, desktop, and Playwright runs green on the final head.
3. CI green on the PR head.
4. `/ac:verify` READY.
5. The review gate at the exact head sha.

## Traceability

| Criterion            | Tasks                | Evidence                                                       |
| -------------------- | -------------------- | -------------------------------------------------------------- |
| FR-001               | T3, T6, T7, T13      | domain and application tests; archive entries; e2e US1         |
| FR-002               | T2, T7, T8, T11, T15 | filtered reads; guard tests; SC-003 e2e                        |
| FR-003               | T2, T3, T4, T7       | snapshot and name tests; lead archive and restore              |
| FR-004               | T8, T9               | agent connection refusal tests; SC-004                         |
| FR-005               | T12, T14, T15        | tree model tests; e2e US2 scenarios 1 to 3                     |
| FR-006               | T4, T6, T13          | restore domain and application tests; e2e US2 scenarios 4 to 7 |
| FR-007               | T5, T7, T13          | permanent delete tests; project refusal; e2e US3               |
| MODIFIED 0001/FR-012 | T3, T4, T5, T13      | requests and e2e for archive, restore, delete permanently      |
| MODIFIED 0040/FR-001 | T12, T15             | tree model ordering and counts tests                           |
| MODIFIED 0040/FR-007 | T5, T7, T12, T13     | row menu tests; stale questions; project refusal               |
| PB-1                 | T5                   | permanent delete removes grants, keeps records                 |
| PB-2                 | T3, T12              | `is_temp` refusal; End temp on a temp row                      |
| PB-3                 | T9, T15              | existing stop, sleep, and wake tests pass                      |
| PB-4                 | T3, T4               | hold tests for archive and restore                             |
| PB-5                 | T2                   | team delete test unchanged; no archive on a team delete        |
| PB-6                 | T2, T9               | data in the office database; `archive_stays_local` and `no_outbound_client` tests pass  |
| SC-001               | T9                   | integration test, 10 runs                                      |
| SC-002               | T9                   | integration test                                               |
| SC-003               | T15                  | e2e 30 and 20, 20 samples                                      |
| SC-004               | T9                   | integration test, 10 tries                                     |
| SC-005               | T15                  | e2e 9 states, keyboard only                                    |
| SC-006               | T15                  | axe scans                                                      |
| MODIFIED 0002/SC-005 | T5, T9               | count tests                                                    |

T1, T10, and T16 carry no criterion of their own: they are the plan, the design that the spec asks for, and the ship step.
