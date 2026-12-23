---
status: draft
spec: specs/changes/active/0098-simple-create-dialogs/SPEC.md
commits: per-task
---

# Plan: Create a project, a team, and an agent one at a time (0098)

## Summary

First the server learns that a team can have no lead: in the domain, in the store, in the tree rules, and in the files that carry an office. Until that works everywhere, no request can make such a team. Then the requests open: `team.create` without a lead, and `agent.create` into a team. Last, the desktop app drops the lead fields and the second agent form, and the wizard follows.

**Effort:** medium, one PR in five commits. **Main risk:** many places read the lead of a team as always there. The type change makes the compiler list them; the SQL that compares the lead column is checked by hand (D3).

## Context (paths found)

- **Team:** `Team.lead_agent_id: AgentId` in `src/modules/hierarchy/domain/src/entities/team.rs`; the column is `TEXT NOT NULL` in `0001_teams.sql`.
- **Tree rules:** `tree_rules.rs`: `check_member` needs a parent that is a lead, `check_lead` refuses a second lead by the live rows, `resolved_parent` gives a lead the CEO. `adopt_parentless_leads` gives leads without a parent to a new or restored CEO.
- **Store:** `hierarchy_repository.rs` finds archived teams by `lead_agent_id IN (archived agents)`, updates the lead column when a lead is placed, and deletes a team with its deleted archived lead.
- **Create:** `create_team_handler.rs`, `create_role_agent_handler.rs` (a member takes the team of its parent), `RolePlacement {kind, parent_agent_id, team_id}`.
- **Change of place:** `place_change.rs` and `place_change_service.rs`, with kept holds.
- **Agent requests:** `check_team_create` needs `lead`; `team_lead_in_subtree` in `agent_structure_changes.rs` and `target_in_subtree` in `confirm_requests.rs` find a team by its lead.
- **Office file:** `Team.lead: String` in `src/modules/backup/domain/src/records.rs`; `codec.rs` reads one format version only.
- **App:** 20 reads of `team.lead`; `readTeam` drops a team without one. Forms: `agent-form-dialog.svelte`, `hierarchy-agent-dialog.svelte`, `team-form-dialog.svelte`. Wizard: `setup-controller.ts`, `project-step.svelte`, `done-step.svelte`, and the allowed value `leadName` in `setup_state.rs`.

## Decisions

- **D1, domain:** `lead_agent_id: Option<AgentId>`. One pure function `parent_in_team(tree, team)` answers the lead, else the CEO, else none. Member checks, creates, moves, and restores use it, so the rule stands once.
- **D2, storage:** migration `0005_team_without_lead.sql` builds the team table again with a lead column that can be empty and copies every row.
- **D3, empty lead in SQL:** a comparison `NOT IN` with an empty lead is neither true nor false and would hide the team. Each query on the column gets an explicit `IS NULL` branch, and a test for each: active list, archived list, delete with a lead, rename, project delete refusal.
- **D4, a lead arrives:** placing a lead in a team without one sets the column, makes every member its child, and writes the kept holds of 0040/FR-006, in one transaction under the tree exclusion. Create, Make lead, and a template go through it.
- **D5, a CEO arrives:** `adopt_parentless_leads` becomes `adopt_parentless_places` and also takes members without a parent whose team has no lead.
- **D6, requests:** `team.create` takes `lead` as optional, and `lead_agent_id` stays refused for agents. `agent.create` takes `role {kind: "lead" | "member", team_id}`; for a member the team gives the parent. A `parent_agent_id` as today still works. A second lead is refused with its name, before the agent is made.
- **D7, reach:** an agent request on a team without a lead passes only for a CEO, with the CEO itself as the hold target. One helper replaces both finders by lead.
- **D8, wire:** `lead` is `null` in `hierarchy.tree`, `structure.read`, and the answer of `team.create` for such a team. `agent.whoami` gives the parent as the lead, as it does today for a lead.
- **D9, office file:** `lead` becomes optional. The writer uses the next format version only when a team has no lead, and the reader takes both, so files of this build stay readable by the current one in every other case.
- **D10, one form:** `agent-form-dialog.svelte` gets a prop `place` (`ceo`, or `lead` or `member` with the team), shows it as text, and hides the temp choice and, for a team, the project choice. `hierarchy-agent-dialog.svelte` is deleted. `place-dialogs.svelte` opens the form for all four entries.
- **D11, wizard:** the step sends project and team only. An old stored `leadName` stays readable and is not used, so an open setup of an older version goes on.
- **D12, Office view:** the floor of a team without a lead shows its name and the desks of its members. `takeLead` answers none, and the lead desk is left out.
- **D13, guide:** the text says that a team has at most one lead, shows `lead` as optional and the way to add one; its version goes up by one. The size limit of the guide holds.
- **Constitution check:** the domain stays free of I/O, module boundaries and SPDX headers hold, no new dependency, one migration.

## Scope

In: the requirements of the spec. Out: its Out of scope list, and a team template without a lead.

## Tasks

### T1: The office can hold a team without a lead (D1 to D5, D9; 0002/FR-001, 0002/FR-002, 0040/PB-2, 0044/FR-006)

Files: the hierarchy domain, application, and infrastructure; `backup_store.rs`, `backup_mapping/hierarchy.rs`, `backup_rules/teams.rs`, `records.rs`, `codec.rs`. **Acceptance:** unit tests for every rule of D1, D4, and D5; a migration test on a filled table; the D3 tests; archive and restore of a CEO over such a team; an export and import of it (SC-006); an office without such a team writes the old format version. All old tests of these modules pass without a change of what they expect.

### T2: The requests (D6 to D8, D13; FR-004, 0074/FR-002, 0002/FR-008)

Files: hierarchy and agent handlers and contracts, `hierarchy_requests.rs`, `role_requests.rs`, `agent_structure_changes.rs`, `agent_structure.rs`, `confirm_requests.rs`, `template_create.rs`, `ceo_guide.rs`, `docs/agent-api.md`. **Acceptance:** SC-003, SC-004, and SC-005 in server tests with stub CLIs; two racing leads give one lead and one refusal with no agent left; a delete of such a team by a CEO goes through its item; each refused caller of 0074 stays refused.

### T3: One form and the new actions (D10, D12; FR-001 to FR-003, 0040/FR-001, 0040/FR-003, 0040/FR-004, 0040/FR-006, 0040/FR-007)

Files: the agent, hierarchy, organization, template, schedule, and panel modules of the app, `building.ts`, `isometric-layout.ts`, `mock-core.ts`, the organization, agent form, and office browser specs. **Acceptance:** SC-001, SC-002, SC-007; the table of the User experience; the new team row is selected after the create; a template can fill the lead place.

### T4: The wizard (D11; 0078/FR-005, 0078/FR-007, 0078/SC-009)

Files: `setup-controller.ts`, `setup-state.ts`, `project-step.svelte`, `done-step.svelte`, their tests. **Acceptance:** the step has 3 fields (project name, folder, team name); a stored state of an older version opens the step; nothing is made twice after a restart.

### T5: Hands-on, docs, ship

The desktop app in a scratch home with stub CLIs: project, team, member, lead, then the wizard in an empty office. An office folder of the current main opens with its teams. `docs/organizing-agents.md`, `docs/using-the-app.md`, `CHANGELOG.md`, the living specs, the archive, and a QA report that names what was not seen. **Acceptance:** links resolve, the living spec limits hold.

**Order:** T1, T2, T3, T4, T5. No task runs beside another. The branch starts after 0097 is on main and takes its text of 0040/FR-003 and 0002/FR-008.

## Traceability

| Entry | Task | Proof |
|---|---|---|
| FR-001, FR-002, SC-001, SC-002 | T3 | organization and agent form browser specs |
| FR-003 | T3 | tree unit tests, organization and office browser specs |
| FR-004, SC-003 | T1, T2 | rule tests, server test |
| 0002/FR-001, 0002/FR-002, 0040/PB-2, SC-004 | T1, T2 | rule tests, server test |
| 0002/FR-008, 0074/FR-002, SC-005 | T2 | `agent_structure` server tests |
| 0040/FR-001, 0040/FR-003, 0040/FR-004, 0040/FR-006, 0040/FR-007 | T3 | organization browser specs |
| 0044/FR-006 | T1 | restore tests |
| 0078/FR-005, 0078/FR-007, 0078/SC-009 | T4 | setup unit tests and browser spec |
| SC-006 | T1 | restart test, office backup test |
| SC-007 | T3 | accessibility scans |
| PB-1, PB-2, PB-3, PB-5 | T1, T2 | the team, place change, template, and archive tests unchanged |
| PB-4 | T3 | the tests of the new agent form unchanged |

## Security

T2 widens what a CEO reaches: a team without a lead has no agent that proves the subtree. D7 lets only the CEO through, never a team lead, and the holds of the CEO and of the office apply. The review of T2 looks at this part on its own.

## Final verification

Format, clippy of the workspace, `scripts/check-boundaries.sh`, svelte-check, eslint, the tests of the hierarchy, agent, and backup modules, the server tests named above, and the browser specs of the touched views, once on the last commit. CI runs the full suites on the three systems.

## Rollback

Revert the commits before a release. The migration cannot run backwards: an older build refuses or misreads a team without a lead, so a revert after a release needs a new migration that gives each such team a lead or deletes it. The QA report says so.
