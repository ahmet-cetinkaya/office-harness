---
status: completed
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
spec: specs/changes/archive/0040-organization-screen/SPEC.md
commits: per-task
---

# Plan: Organization view (0040)

## Summary

One middle view, Organization, replaces the Agents view and the Team view. It shows a tree of the CEO, projects, teams, leads, members, and temps, with a search, a status filter, and counts. A project or team selection shows its detail in the agent region. The server gets rename, move, and lead-change requests. A team delete keeps temps under their parent. A change of place never drops a hold: an agent that loses the cover of a held ancestor keeps a hold of its own. The open agent shortcuts 1 to 9 go.

**What you get:**

- Server: `project.rename`, `team.rename`, `agent.move`, `team.move`, `team.change_lead`; `team.delete` keeps temps; hold carry-over in the same transaction; a new `place_change` action record kind; the project delete refusal names teams as well as agents; `agent_1` to `agent_9` dropped from `app_shortcuts`.
- Desktop: a new `organization` module (tree model, view, rows, row action menu, detail region, inline rename, Move to and lead dialogs), the window state with one `organization` view and a selected item of kind agent, team, or project, and the old two views removed.
- Tests: Rust unit and integration tests for every place change and hold case; bun unit tests for the tree model; Playwright e2e for SC-001 to SC-013 and the modified 0031, 0002, and 0033 criteria; a list of every replaced e2e test (SC-011).

**Why this approach:** the hierarchy module already owns the tree rules, the team ledger, the holds, and the `hierarchy.changed` event, so every place change is one new use case there with one transaction. Directive and report withdrawal (0012/FR-005, 0015/FR-005) already re-checks the tree at delivery, and schedule switch-off (0035) already runs on every `hierarchy.changed`, so a place change only has to emit that event. The agent rename reuses 0037's `agent.update` and its `definition_change` record instead of a second path.

**What it will not do:** the spec's Out of scope: no drag and drop, no CEO change, no agent-made role change, no project folder change, no multi-select, no new shortcut, no Office view or agent tab changes. Archive (0044) is the next change; until it ships, the row menu offers today's delete with its questions (spec Context).

**Shape of the work:** 21 tasks in 3 phases (server, view, switch-over). **Effort:** XL.

**Main risks:**

- **Size.** About 60 e2e files change their way into the view, two dedicated specs are replaced, and the server gains five requests. One PR is hard to review; B1 asks whether to deliver in three phase PRs.
- **0037 not merged.** The agent rename (T4, part of T16) needs `agent.update`. Everything else can go first. Resolved: 0037 is on `main`, and T4 and the agent rename are done.
- **Hold carry-over.** A wrong "covered before / covered after" set drops or invents a hold. It is a pure function with a case table (T5) and integration tests (T9).
- **Menu component.** No menu exists. T11 adds the shadcn dropdown and context menus, which need bits-ui from PR #253.

**Decisions made for you:** D1 to D16 below.

**Blockers:** B2 (0037 merge before T4 and the agent part of T16) and B3 (PR #253 merge before T11), both resolved.

## Goal

Ship 0040 as approved: every function of the Agents view and the Team view has its home in the Organization view (inventory.md), rename, move, and lead change work with nothing restarting and no hold lost, and every success criterion has a passing test.

## Context

- Spec, inventory, and layout: `specs/changes/0040-organization-screen/`. Contract: [contracts/organization-protocol.md](contracts/organization-protocol.md). Design: `design.md` (T10).
- Server tree: `src/modules/hierarchy/` (domain `services/tree_rules.rs`, `services/hold.rs`; application `commands/delete_team`, `commands/hold/hold_service.rs`, `common/interfaces/hierarchy_store.rs`, `hold_store.rs`; infrastructure `repositories/hierarchy_repository.rs` with `delete_team_and_unplace_held`; presentation `handlers/hierarchy_handlers.rs`, event `hierarchy.changed` with a closed cause set).
- Projects and agents: `src/modules/agent/` (`project_repository.rs` refusal `ProjectInUse` via `agent_names_using`; `value_objects/settings.rs` `SHORTCUT_ACTION_IDS`, `parse_app_shortcuts`).
- Host: `src/apps/office-harnessd/src/server/{hierarchy_requests.rs, agent_requests.rs, agent_call.rs, hold_requests.rs}`, `bridges/{action_recorder.rs, hold_bridges.rs, schedule_bridge.rs}`. `forget_removed_targets` runs after every hierarchy request with events.
- Action kinds: `src/modules/audit/domain/src/action_kind.rs` (24 kinds; 0037 adds `definition_change`).
- Withdrawal: `send_directive_handler.rs` `recheck` and `tree_refusal` re-check the tree before typing; no sweep is needed on a place change.
- Desktop today: Agents view `modules/panel/views/panel-view.svelte` (+ `agent-table.svelte`, `agent/components/project-list.svelte`); Team view `modules/hierarchy/views/hierarchy-view.svelte` (+ `tree-row.svelte`, keyboard at lines 297-360, focus-on-removal at 189-227, dialogs `hierarchy-agent-dialog`, `team-form-dialog`, `subtree-action-dialog`); window state `shell/window-state.ts` (`MIDDLE_VIEWS`, `BrowseView`, `selectedAgentId`, `toLastView`), `shell/view-names.ts`, `shell/view-icons.ts`, `shell/navigation.svelte`, `shell/window.svelte` (`VIEWS_WITH_OWN_FOCUS`, Back), last view parse `modules/notification/models/last-view.ts`; agent region `shell/agent-region/{agent-region,selected-agent}.svelte` with the unsaved Settings question; shortcuts `core/shortcuts/{actions,shortcut-store,bindings}.ts`, `shell/agent-shortcuts.svelte`; live region `shell/live-announcer.svelte`.
- e2e: `e2e/support/navigation.ts` (`openView`), mock core `e2e/support/mock-core.ts`; `agents-view.spec.ts` (7 tests) and `hierarchy.spec.ts` (29) are replaced; about 40 other specs open "Agents" or "Team".
- Working rules: heavy builds and tests run one at a time through the heavy-run lock; ts-rs output under `src/apps/desktop/src/core/api/generated` is reverted before a commit when a test rewrites it; no ticket keys or agent names in commits.

## Decisions

- **D1 Requests.** As in the contract: separate `agent.move`, `team.move`, `team.change_lead`, `project.rename`, `team.rename`; the agent rename is 0037's `agent.update` with only `name`. Reason: 0037 keeps role and parent out of `agent.update`, and separate requests keep its parser and error mapping untouched.
- **D2 Stale checks.** Each change carries `expected_*` values; a mismatch answers `conflict` with the current value (FR-005, FR-006 IF clauses). `agent.update` gains an optional `expected_name` (the only 0040 edit to a 0037 file).
- **D3 Name rule.** Trim, 1 to 64 Unicode scalars, unique without regard to case, the same rule for projects, teams, and agents (0037's `display_name.rs` for agents; teams use `name_key`; projects use the NOCASE index). Team and project rename write `name_key` in the same statement.
- **D4 One use case for every place change.** A `PlaceChange` service in the hierarchy application layer takes the snapshot and a change (agent move, team move, lead change, team delete), builds the new placements with the domain rules, checks them with `tree_rules`, computes the holds (D5), and writes all of it in one transaction under `tree_exclusion`.
- **D5 Hold carry-over.** A pure domain function `kept_holds(before, after, holds)`: the agents covered before (own or ancestor hold, not the office hold), minus those covered after, minus those with an own hold, each get an own hold copying `set_by` and the reason of the nearest covering hold plus "kept on a change of place". `covered_by` lists agents that the change puts under a held ancestor. Recorded as `hold` (0007/FR-010), emitted as `hold.changed`.
- **D6 Team delete keeps temps.** The new delete re-places each temp under its parent unchanged (A-13): only the team's lead and members lose role, parent, and team; a temp's parent link stays.
- **D7 Action record.** New kind `place_change` with a text detail `team: a -> b; role: x -> y; parent: p -> q` and `hold kept: <reason>`; one entry per agent whose role or parent changed, and one for the lead of a moved team. Agent rename uses `definition_change` (0037). No entry for project or team renames.
- **D8 Project delete refusal.** The host composes the refusal from the agent store's names and the hierarchy store's team names (modules do not depend on one another, ARCHITECTURE.md).
- **D9 Shortcuts.** Server and desktop drop `agent_1` to `agent_9`: on read, a stored value keeps its other changes; a save that names them is refused as unknown. `shell/agent-shortcuts.svelte` loses the position dispatch; the switcher and the jump stay.
- **D10 Window state.** `MiddleView` gets `organization` in place of `agents` and `team`, in the order of MODIFIED 0031/FR-001. `BrowseView` is `office | organization`. The last view parser maps `panel`, `agents`, and `team` to `organization`. `selectedAgentId` becomes `selectedItem: { kind: "agent" | "team" | "project", id } | null`; only an agent goes into the last view (FR-003, A-9). The status filter and the expanded rows are per window and not stored (FR-002, A-5).
- **D11 Tree model.** A pure `organization` model builds rows from the hierarchy tree, the office snapshot, and the Needs you items: ordering of FR-001, filter and search of FR-002, counts without search and filter (A-7), flattened visible rows with level, position, set size, expanded state, typeahead, and the next focus after a row leaves (FR-008). No virtual list: SC-008 is measured at 200 agents first; a virtual list is added only if the measure fails.
- **D12 Detail region.** The agent region renders a project or team detail while the selected item is one; the existing "Discard changes?" question of the Settings tab runs before a project or team replaces an agent (US2 scenario 5) and before another item replaces an unsaved detail rename.
- **D13 Row action menu.** shadcn-svelte `dropdown-menu` for the menu sign, Shift+F10 or the Menu key, and the secondary click (anchored at the pointer; T16 dropped the separate `context-menu`), added by the CLI with exact pins at least 14 days old. The menu sign is `aria-hidden`, `tabindex="-1"`, pointer only (FR-007).
- **D14 Status filter.** A `role="group"` named "Status filter" with three buttons with `aria-pressed` and the count as text.
- **D15 Reuse.** The create dialogs, the subtree stop and delete question, the project form, the resume action, the sweep status, and the office notice move into the Organization view as they are. `tree-row.svelte`'s character drawing is reused on agent rows.
- **D16 Design.** `design.md` beside the spec fixes the row anatomy, spacing, glyphs, the menu sign, the filter, the detail region, and the narrow layout before any visual task (spec User experience). It uses the existing tokens and the current tree row and table as the base; no new colour token.

Constitution check (repository instructions): conventional commits without ticket keys; the spec and this plan ship in the same PR; heavy runs through the lock; module boundaries kept (D8); no new dependency except the shadcn menus (pinned, licences listed in the PR); no data leaves the machine (PB-9). Passes.

## Scope

**In:** FR-001 to FR-008, the MODIFIED 0031/FR-001, 0002/FR-004, 0036/FR-001, PB-1 to PB-9, SC-001 to SC-013 and the MODIFIED SCs, the living spec updates and the archive move.

**Out:** the spec's Out of scope; 0044 Archive (next change); the agent-made rename of 0037/FR-008 (0037's T4 delivers it, PB-3 only names it).

## Delivery shape (B1)

Recommended: three phase PRs into an umbrella branch `feat/0040-organization-view`, then one umbrella PR to `main`, each reviewed at its head sha.

| Phase         | Tasks      | Reviewable alone because                                                                                       |
| ------------- | ---------- | -------------------------------------------------------------------------------------------------------------- |
| A Server      | T1 to T9   | New requests and rules with Rust tests; no desktop behaviour changes except the dropped shortcuts.             |
| B View        | T10 to T17 | The Organization view is added beside the old views behind its own navigation row; the old views keep working. |
| C Switch-over | T18 to T21 | Old views and rows removed, e2e migrated, living specs and archive.                                            |

Decided 2026-12-12 by the maintainer: phased. Each phase PR targets the umbrella branch and gets its own gate; the umbrella PR to `main` follows Phase C.

## Tasks

### Phase A: server

#### T1: Plan artifacts

This plan, `contracts/organization-protocol.md`. **Accept:** no product file changes; the plan passes `/ac:plan-review` or the maintainer's review.

#### T2: Rename of projects and teams (done)

`ProjectStore::rename` (agent infrastructure, NOCASE index, `name_key`), `project.rename` handler, `project.changed` cause `renamed` (add the server emission if absent); `HierarchyStore::rename_team` under `tree_exclusion`, `team.rename` handler, cause `team.renamed`. Name rule D3, stale check D2. **Accept:** unit and repository tests: trim, 0/1/64/65 characters, taken with other case, own name with other case passes, stale `expected_name` answers `conflict` with the current name, the event is emitted once.
Depends on: T1.

#### T3: Shortcut ids (done)

Remove `agent_1` to `agent_9` from `SHORTCUT_ACTION_IDS`; `parse_app_shortcuts` drops them on read and refuses them on save. **Accept:** `settings.tests.rs`: a stored value with `agent_3` and `switcher` loads with `switcher` kept; a save with `agent_3` is refused; existing shortcut tests pass.
Depends on: T1.

#### T4: Agent rename stale check (done)

Optional `expected_name` on `agent.update`. **Accept:** handler test: a stale `expected_name` answers `conflict` with the current name and changes nothing; without the field the 0037 behaviour is unchanged. **Blocked by B2.**
Depends on: T1, 0037 on `main`.

#### T5: Place-change domain (done)

Pure functions in `hierarchy/domain`: placements for an agent move, a team move, a lead change (old lead stays or leaves), and a team delete keeping temps (D6); `kept_holds` and `covered_by` (D5). **Accept:** unit tests for each spec case: US4 scenarios 1 to 4, 8, 9; US6 scenarios 1 to 3, 5, 7, 8; the edge cases "old lead with temps", "temp's parent leaves its team", "team delete while its lead is on hold", "office hold does not change"; refusal of the CEO, a temp, a lead for `agent.move`, a lead of another team as a new lead.
Depends on: T1.

#### T6: Place-change requests (done)

`PlaceChange` service (D4), `agent.move`, `team.move`, `team.change_lead`, the new `team.delete`; repository writes in one transaction with the new holds; causes `agent.moved`, `team.moved`, `lead.changed`; `hold.changed`; answers per the contract. **Accept:** application tests with the in-memory stores for each request and each refusal (`not_found`, `conflict` with current values, `refused` with the rule); the transaction leaves nothing written when a check fails.
Depends on: T5.

#### T7: Records and host wiring (done)

`ActionKind::PlaceChange` (wire `place_change`), the bridge mapping, the detail text (D7), `hold` records for kept holds; host routes for the new requests; `forget_removed_targets` runs after them (it does through `hierarchy.changed`). **Accept:** host tests: one `place_change` entry per changed agent with the person as actor; a kept hold has a `hold` entry and shows in `hold.list`; an agent session's `agent.move`, `team.move`, `team.change_lead`, `team.rename`, `project.rename` are refused and recorded (PB-3).
Depends on: T6, T2.

#### T8: Project delete refusal names teams (done)

Host composes the refusal (D8). **Accept:** a project used by 2 agents and 1 team is refused with all 3 names; nothing changes.
Depends on: T1.

#### T9: Server integration tests (done)

`src/apps/office-harnessd/tests/`: a running member moved to another team keeps its process id, session, and terminal output and gets 0 bytes typed (SC-004 server part); a lead change with a running lead and 3 members (SC-012 server part); a team delete with 5 running agents (SC-010 server part); a waiting directive and a waiting report are withdrawn and recorded after a move and the next report goes to the new lead (US4 scenarios 5 and 7); an agent-made schedule is switched off when its maker loses the target (0035); hold carry-over 5 of 5 (SC-004, SC-012 hold parts). **Accept:** all pass; `cargo clippy -D warnings` clean.
Depends on: T7, T8.

### Phase B: view

#### T10: Design (done)

`design.md` beside the spec (D16): row anatomy per kind, level indent, second line, marks, counts, menu sign, filter group, header actions, detail regions, empty and failure states, the narrow layout, focus and selected marks (not colour alone). **Accept:** every row of the spec's Visible states table has a design entry; no new colour token.
Depends on: T1.

#### T11: Menu components (done)

shadcn-svelte `dropdown-menu` and `context-menu` (D13), restyled to the app tokens; dependencies pinned, at least 14 days old. **Accept:** svelte-check clean; a bun or e2e smoke test opens each menu by keyboard and pointer, Escape returns focus. **Blocked by B3.** The smoke test landed with T16. T16 uses one dropdown menu for the three ways in (anchored at the row for the keys and the menu sign, at the pointer for a secondary click), so the `context-menu` component had no user and was removed.
Depends on: T10, PR #253 on `main`.

#### T12: Organization model (done)

`modules/organization/models/` (D11). **Accept:** bun tests for FR-001 ordering (CEO first, projects by name ignoring case, teams newest first, lead then members by creation, temps nested, cross-project member with project text, No team and No project groups), FR-002 (search ignoring case, Running and Needs you, ancestors shown and expanded, counts per choice, empty-search All shows all project and team rows, no-match state), counts without search and filter (A-7), level/position/set size, typeahead, next focus after removal, and a 200-agent build under 50 ms. The `hierarchy.tree` answer does not carry a temp's parent, so the model takes the agent that made the temp (`temp.creator`) as its parent; a temp that the person made, or whose maker is gone, shows in the No team group.
Depends on: T1.

#### T13: Window state (done)

D10: `MiddleView`, `VIEW_NAMES`, `VIEW_ICON_PATHS`, navigation order and the Organization count, `VIEWS_WITH_OWN_FOCUS`, `selectedItem`, last view parse and write, notification open goes to Organization. Keep the old views reachable until T18 (phase B). **Accept:** `window-state` and `last-view-writer` unit tests: stored `agents`, `panel`, `team` open Organization; a selected team or project is not stored; the filter is per window.
Depends on: T1.

#### T14: Organization view, read side (done)

`modules/organization/views/organization-view.svelte` and rows: header (New project, New team, New agent, Create CEO, From template, Resume interrupted), project switcher, search, filter group (D14), tree with FR-008 keys (Up, Down, Home, End, Left, Right, Escape, typeahead, Enter, Space), rows of FR-001, selection and expansion of FR-003, states (loading, failed with Try again, empty office, no match with clear action), office notice, sweep status, "row left" announcements, status announcements once. **Accept:** svelte-check, eslint, prettier clean; bun tests for the keyboard reducer; e2e smoke: open an agent by click and Enter, select by Space. The window's live region already says each status change once (0031), so the view adds no second announcer. Toggle buttons use the `pressed` prop of `Button`.
Depends on: T10, T12, T13.

#### T15: Detail region (done)

Project and team detail in the agent region (FR-003), Back and heading focus in the one-region layout, the discard question (D12), the deleted-in-another-window state. **Accept:** e2e: US2 scenarios 1 to 6. The detail offers the actions that exist today (New team, New agent, New member, Delete project); Rename and From template come with T16, Move to and Change lead with T17, and Delete team with T16. The window keeps whether the Settings tab has unsaved changes, so the discard question also runs before a project or a team replaces the agent.
Depends on: T14.

#### T16: Row actions and rename (done)

Row action menu on all row kinds (FR-007) with the place filled in for add actions (FR-004); F2 and Delete keys; Start, Wake, Stop or End temp with 0002/FR-007, today's delete until 0044; team delete with the count question; project delete refusal text; inline rename for project, team, and agent (agent part after B2) with the reason at the field, announcement, conflict showing the newer name (FR-005). **Accept:** e2e: US3 scenarios 1 to 7; SC-005 (projects and teams; agents after B2).
Depends on: T11, T15, T2, T8; agent rename T4.

Done: the menu (`row-action-menu.svelte`, `models/row-actions.ts`), the keys F2, Delete, Shift+F10, and the Menu key, inline rename for projects and teams in the row and in the detail region (`rename-field.svelte`), one host for the add and delete dialogs (`place-dialogs.svelte`), and `project.rename`, `team.rename`, and `team.delete` in the client. e2e: US3 scenarios 1 to 7, the FR-005 conflict, and SC-005 for projects, teams, and agents. The agent rename uses `agent.update` with `expected_name` (T4); Rename is in the agent row's menu and F2 opens the field on every row but a group.

#### T17: Move to and lead dialogs (done)

Move to for agents and teams, Change lead and Make lead with the old-lead question and the empty state, results naming the holds, refusals with the current targets, focus kept on the changed row (FR-006). **Accept:** e2e: US4 scenarios 1 to 4, 6, 8, 9; US6 scenarios 1 to 6, 8, 9.
Depends on: T16, T7.

Done: `agent.move`, `team.move`, and `team.change_lead` in the client with the answer's holds (`models/place-change.ts`); the choices of FR-006 (`models/place-choices.ts`); `move-dialog.svelte` and `lead-dialog.svelte` behind `place-change-dialog.svelte`, opened from the row menu and from the team detail; the result text names a kept hold and a covering hold (`models/place-result.ts`), shows above the tree or in the detail, and is spoken. A picked target or agent that leaves the tree while the choice is open stays picked, so the office refuses it and the choice shows the current targets. The team delete reads the same answer and names its holds.

### Phase C: switch-over

#### T18: Remove the old views

Delete the Agents view and the Team view components and their `app.svelte` branches, their navigation rows, and their view names; move the reused dialogs (D15); drop the open agent dispatch and `agentAction` (D9 desktop side). **Accept:** svelte-check clean; no import of the removed files; `rg "agents\"|\"team\"" src/shell` shows only intended uses.
Depends on: T17, T3.

#### T19: e2e migration

`openView(page, "Agents")` and `"Team"` become `"Organization"`; selectors that read the Agents table or the Team tree move to the tree; `agents-view.spec.ts` and `hierarchy.spec.ts` are replaced by tests of FR-001 and FR-008 for the same facts; `replaced-tests.md` beside the spec lists each replaced test and its replacement (SC-011); mock core answers the new requests. **Accept:** the full Playwright suite passes; `replaced-tests.md` lists 100% of the removed tests.
Depends on: T18.

#### T20: Criteria e2e

New tests: SC-001 (one per inventory row), SC-002 (20 trials and 20 samples), SC-003 (scripted keyboard build of 0002/SC-001, timed), SC-006 (every row action on every row kind by keyboard), SC-007 (axe in the six states), SC-008 (200 agents: search and filter under 1 s, status under 2 s, arrow under 100 ms), SC-009, SC-010, SC-011 (20 status changes, 20 announcements with both view tabs), SC-013 (Alt+1..9 and Cmd+1..9 open nothing; Shortcuts section lists no open agent action; stored value keeps its other changes), MODIFIED 0031/SC-001 (11 views, keyboard and pointer), 0002/SC-002, 0033/SC-004 (widths and zoom). Two-window parts use two pages on the mock core. **Accept:** all pass in the full run.
Depends on: T19.

#### T21: Docs and ship step

`docs/ARCHITECTURE.md` (the new desktop `organization` module and the place-change service); living specs: `specs/living/agent-panel/SPEC.md` (ADDED FRs and SCs, MODIFIED 0031/FR-001, History), `specs/living/agent-hierarchy/SPEC.md` (MODIFIED 0002/FR-004 and SC-002, History), 0036's text where it lives, `specs/living/window-accessibility/SPEC.md` (MODIFIED 0033/SC-004, History); README if it names the Agents or Team view; change spec `status: shipped`; move the folder to `specs/changes/archive/`; `qa-report.md` with the evidence. **Accept:** links resolve; no em dashes; `/ac:verify` READY.
Depends on: T20 and the final verification.

## Dependencies

T1 → T2, T3, T5, T8, T10, T12, T13. T5 → T6 → T7 → T9. T10 + T12 + T13 → T14 → T15 → T16 → T17 → T18 → T19 → T20 → T21. External: B2 (0037) gates T4 and the agent rename in T16; B3 (#253) gates T11. When 0037 lands, rebase on `main` before T4.

## Commit strategy

`per-task`: one conventional commit per task (`feat(server)`, `feat(desktop)`, `test(desktop)`, `docs(specs)`), no ticket keys. Approval of this plan authorizes these local commits; pushes and PRs follow the floor rules.

## QA and evidence

- Rust: `cargo test` and `cargo clippy --all-targets -D warnings` for the touched crates through the heavy lock.
- Desktop: `bun run check`, `bunx eslint .`, `bunx prettier --check .`, `bun test src`, `bun run build`, the full Playwright suite through the heavy lock.
- Hands-on: screenshots of the tree, a project detail, a team detail, the menu, and the Move to dialog in both themes and at 360 px; checked against `design.md`.
- `qa-report.md` records each run with its result.

## Final verification

1. Every task's acceptance criteria met.
2. Full Rust, desktop, and Playwright runs green on the final head.
3. CI 4/4 on the PR head.
4. `/ac:verify` READY.
5. The review gate at the exact head sha.

## Traceability

| Criterion                                      | Tasks               | Evidence                                             |
| ---------------------------------------------- | ------------------- | ---------------------------------------------------- |
| FR-001                                         | T12, T14            | model tests; e2e tree order and rows                 |
| FR-002                                         | T12, T14            | model tests; e2e filter, search, no match            |
| FR-003                                         | T13, T14, T15       | window-state tests; e2e US2                          |
| FR-004                                         | T14, T16            | e2e header and row add actions                       |
| FR-005                                         | T2, T4, T16         | Rust rename tests; e2e SC-005                        |
| FR-006                                         | T5, T6, T7, T9, T17 | domain, application, integration tests; e2e US4, US6 |
| FR-007                                         | T8, T11, T16        | host refusal test; e2e US3                           |
| FR-008                                         | T12, T14, T20       | keyboard tests; e2e SC-006, SC-007, SC-009           |
| MODIFIED 0031/FR-001                           | T13, T18            | e2e navigation order and count                       |
| MODIFIED 0002/FR-004                           | T12, T14            | e2e parent in accessible name                        |
| MODIFIED 0036/FR-001                           | T3, T18             | settings tests; e2e SC-013                           |
| PB-1                                           | T19, T20            | SC-001 per inventory row                             |
| PB-2                                           | T5, T6              | tree rule tests                                      |
| PB-3                                           | T7                  | agent-made refusal tests                             |
| PB-4                                           | T9, T20             | process ids kept; e2e start and stop counts          |
| PB-5                                           | T14, T20            | axe; text statuses                                   |
| PB-6                                           | T19                 | existing agent region e2e pass                       |
| PB-7                                           | T19                 | Office view e2e pass                                 |
| PB-8                                           | T3, T18, T20        | shortcut tests                                       |
| PB-9                                           | T6                  | no new network path; local requests only             |
| SC-001                                         | T20                 | e2e per inventory row                                |
| SC-002                                         | T20                 | e2e 20 trials, 20 samples                            |
| SC-003                                         | T20                 | timed keyboard build                                 |
| SC-004                                         | T9, T20             | integration and two-page e2e                         |
| SC-005                                         | T2, T4, T16, T20    | rename tests                                         |
| SC-006                                         | T20                 | keyboard-only e2e                                    |
| SC-007                                         | T20                 | axe in six states                                    |
| SC-008                                         | T12, T20            | model timing; e2e 200 agents                         |
| SC-009                                         | T12, T20            | levels 4 to 6                                        |
| SC-010                                         | T9, T20             | team delete keeps 5 running                          |
| SC-011                                         | T19, T20            | `replaced-tests.md`; 20 announcements                |
| SC-012                                         | T9, T17, T20        | lead change tests                                    |
| SC-013                                         | T3, T20             | shortcut e2e                                         |
| MODIFIED 0031/SC-001, 0002/SC-002, 0033/SC-004 | T20                 | e2e                                                  |

T1, T10, T21 carry no criterion of their own: they are the plan, the design that the spec asks for, and the ship step.
