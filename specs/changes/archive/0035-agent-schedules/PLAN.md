---
status: completed
spec: specs/changes/archive/0035-agent-schedules/SPEC.md
commits: per-task
---

# Plan: Agent access to schedules (0035)

## Summary

A CEO or team lead agent gets a schedule request path on its own connection: read, make, edit, switch, and delete schedules in its own subtree, with the same rules as the person plus a cap, a rate limit, a version check, a switch for the person, and a recheck at each run. Every agent change is recorded, notified, and shown with the maker and the last changer.

**What you get:**

- Schedule fields: maker, last changer, version, and a list of changes, with a migration that keeps old schedules as made by the person.
- An agent route for `schedule.list`, `schedule.save`, `schedule.switch`, and `schedule.delete`, built like the board route of 0030, with the subtree rule, the person-only switch-on cases, and FR-010.
- Three office settings: "Agents may manage schedules", the cap per agent, and the rate limit for schedule changes.
- A recheck of the maker, the hold, the switch, and the subtree at each run, and a switch off when the maker or the target is gone.
- The Schedules view shows maker and last changer, the history lists changes, and the safety view holds the settings.

**Why this approach:** 0030 already solved role check, hold, rate limit with give-back, refusal record, version conflict, and changer for the board. Schedules reuse that shape, and the 0025 and 0034 run machinery is kept. Only the entry point, the new fields, and the run recheck are new.

**What it will not do:** Run now, the schedule cap, or the limits for agents; access for members; a per-schedule change history beyond the list of changes; any change to schedules that no agent touched (PB-1, PB-5).

**Shape of the work:** 8 tasks, one PR (`feat/0035-agent-schedules`), one commit per task. **Effort:** L. Security work: each task that touches the agent route gets an independent `advisor` review before it is done (T3, T4, T5).

## Goal

Every FR, SC, and PB of `specs/changes/archive/0035-agent-schedules/SPEC.md`, proven by unit, wire, and e2e tests, with CI green on Linux, macOS, and Windows.

## Context

Abbreviations: `M/` = `src/modules`, `H/` = `src/apps/office-harnessd/src`, `D/` = `src/apps/desktop/src`. Read at `main` d175e3a on 2026-12-03. Line numbers drift; tasks name the symbol.

- **Agent routing:** `H/server/agent_call.rs` (`SCHEDULE_PREFIX`, `Refusal::ScheduleRequest`, `ONLY_THE_PERSON_SCHEDULES`, `journal_refusal`, `board.` routed before `schedule.`); the current refusal is tested in `H/tests/schedules.rs` (agent `schedule.*` refused).
- **Template (0030):** `H/server/agent_board.rs` (`answer_board_request`, `caller_of`, `role_refusal`, `run_read`, `run_change`, `refuse`, smuggled `actor` field refused), `hold_service.rs` (`read_refusal`, `reserve_board_change`, `release_board_change`), `rate_windows.rs` (`LimitKind::BoardChange`), `H/bridges/rate_limit_source.rs`, `board_journal.rs`, board `expected_version` and `Conflict`, `Changer` and `changed_by_name`.
- **Settings:** `M/agent/domain/src/value_objects/settings.rs` (limit keys and `parse_limit`, `HookStatus` as the boolean precedent with `parse_switch`), `M/agent/infrastructure` settings table (key and value rows), desktop `D/modules/hold/models/limits.ts`, `components/limits-section.svelte`, `views/safety-view.svelte`, and `D/modules/hook-status/` for a boolean section.
- **Schedule module:** `M/schedule/domain/src/schedule.rs` (`Schedule`, `OffReason`), `application/src/services/schedule_service.rs` (`save`, `switch`, `delete`, `target_errors`, `SwitchRefused`), `run_book.rs`, `common/models/run.rs`, infrastructure migrations (0003 is the last), `schedule_repository.rs` (cap under the write lock), presentation `schedule_json`.
- **Person gateway and record:** `H/server/schedule_requests.rs` (`ScheduleGateway`, `person_action`, schedules lock), `H/bridges/schedule_bridge.rs` (`notify_once`, `forget_removed_targets`, `switch_off_for_removed_target`, `record_entry`), `schedule_run_job.rs` and `temp_run_job.rs` (`hold_refusal`, `guard_scheduled`).
- **Tree:** `M/hierarchy/domain/src/services/tree_rules.rs` (`descendants_of`, `is_descendant_of`), role from the `hierarchy_tree` snapshot.
- **Desktop:** `D/modules/schedule/*`, `e2e/schedules.spec.ts`, `e2e/board-agents.spec.ts` as the template, `e2e/support/mock-core.ts` (`schedule.*` cases, limit defaults).
- **Rules:** a module crate depends on no other module crate (`scripts/check-boundaries.sh`); the host joins modules; clippy `-D warnings`; no agent names or workflow words in public text.

## Decisions

- **D1 Fields.** `Schedule` gains `maker: Actor { Person | Agent{id,name} }`, `last_changer: Changer { Person | Agent{id,name} | Office }`, `version: u32`. Migration `0004_schedule_maker.sql` is ALTER ADD COLUMN: `maker_kind` default `person`, `maker_agent_id`, `maker_name`, `changer_kind` default `person`, `changer_agent_id`, `changer_name`, `version` default 1. Old rows are the person's (Terms). The version rises with each kept change by a window, an agent, or the office; a run never raises it. A new table `schedule_changes` (schedule id, time, changer, kind, field names) is the list of changes shown in the history; it dies with the schedule.
- **D2 Ownership by id.** Every check uses the agent id; the name is text only (FR-003, SC-005). The name stored is the one at the change.
- **D3 Reach.** A pure function `subtree_schedule(tree, agent, schedule)` in the host (`H/server/schedule_reach.rs`) because the schedule module cannot see the tree: true when the target is a descendant of the agent, or the new-temp parent is the agent itself or a descendant, and the maker is the person, the agent, or a descendant (Terms). The module takes the host's verdict through a port; it copies no tree rule.
- **D4 Agent route.** `agent_call.rs` routes `schedule.` to a new `H/server/agent_schedules.rs`, written like `agent_board.rs`: kind allow list `schedule.list|save|switch|delete` (`run_now` and anything else is refused as today), smuggled actor refused, fresh tree snapshot, role check (member or no role refused), the agent switch (D5) before anything, `read_refusal` for a read, a reserved slot for a change that is given back when nothing was kept, refusal journaled through `journal_refusal`. The old fixed refusal stays only for `run_now` and unknown verbs.
- **D5 Settings.** `agents_manage_schedules` (`on`/`off`, default on, parsed with `parse_switch`), `limit_schedule_changes_per_agent` (default 10, range 1 to 1000 like the other limits), `limit_schedules_per_agent` (default 10, range 1 to 50). A new `LimitKind::ScheduleChange` window in `rate_windows`, read through `rate_limit_source`. The cap per agent counts schedules whose maker id is the agent, checked in the repository write lock with the schedule cap so two requests cannot pass together.
- **D6 Changes and switches.** The service gets a `Requester { Person | Agent{id,name} }` on `save`, `switch`, `delete`. Rules at the service, host verdict through the port: (a) a version older than the stored one, or a deleted schedule, gives `Conflict` (FR-005; the person's window sends the version it displayed, and an absent version from the person is accepted so old clients keep working, but an agent change of an existing schedule without a version is refused with that reason, as the board route does, and a new make names none); (b) an agent may not switch on a schedule of the person or a schedule with an office off reason; it may switch off, and may switch on its own agent-made schedule or one made below it that is not office-off; (c) FR-010: an agent edit of the target, the new-temp parent (a deliberate widening of the spec's wording, so an agent cannot move a person's new-temp schedule under another lead without the person), or the directive text of a schedule of the person that is on switches it off with the off reason `ChangedByAgent`; another field keeps the switch; (d) a make by an agent is validated like the person's, with target in the subtree (FR-003), and may be made on (owner answer 2); (e) every kept change sets `last_changer`, raises the version, and appends to `schedule_changes`.
- **D6b Person switch-off sticks (decided 2026-12-04).** When the person switches off an agent-made schedule it gets the office-off reason `SwitchedOffByPerson`; an agent cannot switch it on, the person's switch-on clears it. A switch-off by a lead is not office-off. The person's save keeps this too: an edit that leaves a schedule off keeps its office-off reason, and an edit that switches a running agent-made schedule off sets `SwitchedOffByPerson`; a broken-field reason clears as before. An agent does not delete a schedule with any office-off reason: the service refuses with `DeleteRefused` (reason and "ask the person" in the text), and the person deletes it or switches it on (decided 2026-12-05).
- **D6a Off reasons.** `OffReason` gains `AgentSwitchOff`, `MakerGone`, `MakerRole`, `OutOfSubtree`, `ChangedByAgent`. The first four on an agent-made schedule are office-off; `ChangedByAgent` is office-off for the person's schedule; the person alone switches these on.
- **D7 Record and notice.** Each kept agent change writes one action record entry with the agent as actor (new `ActionKind::ScheduleChange`, detail `schedule "<name>" <kind> (<fields>)`), shown in the agent's details, and one schedule notification (via `notify_once`'s sibling that is not de-duplicated, because FR-007 wants one per change) naming the agent, the schedule, and the change, and no Needs you item. A refusal is recorded by `journal_refusal`.
- **D8 Kill switch.** On the setting going off, the host switches off every agent-made schedule that is on with `AgentSwitchOff`, one notification each, bumps their versions, leaves the person's schedules as they are, and refuses every agent schedule request. Going on switches nothing on (FR-008). The setting is read per request, so it takes effect at once.
- **D9 Run recheck (FR-009).** `schedule_run_job.rs` and `temp_run_job.rs` call one function `maker_standing(schedule)` first for agent-made schedules: maker exists, is Ceo or Lead, switch on, target (or parent) still in the subtree; a hold on the maker gives `refused` with the hold as reason (through `scheduled_refusal`/`guard_scheduled` with the maker covered); any other failure makes no run, switches off with the matching off reason, and notifies once. New-temp also checks the template by the rules of the make. A schedule of the person has no maker check (PB-1).
- **D10 Prompt switch off.** `forget_removed_targets` also scans agent-made schedules for a gone maker, and the scan runs on the same hooks plus the role and tree-move request paths (T5 finds each and proves each with a test), so SC-006's 2 seconds hold; the run recheck is the backstop for anything missed.
- **D11 Desktop.** The Schedules view shows maker and last changer as text, a note for the off reason of the new reasons, and the history lists agent changes with the agent, kind, fields, and time. The person's save sends the displayed version. The safety view gets the switch section (like `hook-status`) and two rows in the limits list. Keyboard and text status as the rest (UX section of the spec).
- **D12 Security gates.** Subtree-only privilege (D3), person-only switch-on cases (D6b, D6a), and the audit trail (D7) each have a named test (see Traceability) and an independent advisor review of the diff of T3, T4, and T5 before they are marked done.

## Scope

In: D1 to D12, the living spec and docs updates at ship, and the tests listed per task.

Out: the spec's Out of scope list. No change to Run now, to member access, to the board, or to schedules that no agent touched.

## Tasks

### T1 Schedule domain, application, and persistence (D1, D2, D6a)

Files: `M/schedule/domain` (`Maker`, `Changer`, `version`, new `OffReason`s, `ChangeKind`), `application` (`Requester`, `ScheduleStore` changes list, version check, per-agent count), `infrastructure` (`0004_schedule_maker.sql`, `schedule_changes` table, repository read and write, per-agent count under the write lock).
Tests first: an old row loads as the person's with version 1; version rises on each kept change and not on a run; a stale version gives `Conflict`; a deleted schedule gives `Conflict`; changes list round trip; the per-agent cap and the schedule cap in one lock; migration test with rows of every existing kind (agent, new temp, every result).
Done when: `cargo test -p schedule-domain -p schedule-application -p schedule-infrastructure` and `scripts/check-boundaries.sh` pass.

### T2 Settings and limits (D5) (independent of T1)

Files: `M/agent/domain/.../settings.rs` (`agents_manage_schedules`, two limit keys, ranges, parse, value_of), `M/hierarchy/domain` (`LimitKind::ScheduleChange`, window, give-back), `hold_service` (`reserve_schedule_change`, `release_schedule_change`, `read_refusal` for schedules), `H/bridges/rate_limit_source.rs`.
Tests: key parse and range per key (SC-003 values), window counts 10 and refuses the 11th within 60 seconds, give-back when nothing kept, a changed value applies to the next request, hold and office hold refuse, reads are not counted.
Done when: `cargo test -p agent-domain -p hierarchy-domain -p hierarchy-application` and the rate-limit source tests pass.

### T3 Reach and the agent route (D3, D4) (depends on T1, T2)

Files: `H/server/schedule_reach.rs` (new), `H/server/agent_schedules.rs` (new), `agent_call.rs` (route), `schedule_requests.rs` if a shared helper moves.
Wire tests in `H/tests/schedule_agent.rs` (new, fixture like `board_agent.rs`): SC-001 (list, make on, edit, switch off, delete by a lead; 0 terminal input), SC-002 (member and no role refused, recorded), SC-003 (the 6 invalid makes), SC-004 (not-a-subtree schedule refused 5 of 5, 20 stale versions refused, an edit, switch, or delete with no version refused 3 of 3), FR-006 and SC-001 (a second open connection of the person receives each agent change as an event within 2 seconds, asserted with the fake clock and the event stream, for make, edit, switch off, and delete; the same event path as a change by the person), the smuggled actor refused, `run_now` still refused, the old refusal test of `schedules.rs` split to the verbs that stay refused.
Done when: those pass in the build slot and clippy and fmt pass. Advisor review before done.

### T4 Switch rules, FR-010, kill switch (D6, D6a, D8) (depends on T3)

Files: `schedule_service.rs` (switch rules by requester, FR-010), host kill-switch path (on settings change), `agent_schedules.rs` (switch verb).
Tests: SC-005 (switch off: 5 refusals, every agent-made schedule off in 2 seconds with one notice each, 0 runs, switch on switches 0, an agent cannot switch on an office-off or a person's schedule 5 of 5, rename and name reuse give 0 schedules), SC-009 (5 edits of the person's schedules: 3 go off with the reason, 2 keep the switch, history, notices, 0 Needs you), the person's own switch, edit, delete, Run now on every schedule (PB-5).
Done when: pass; advisor review before done.

### T5 Run recheck and prompt switch off (D9, D10) (depends on T3)

Files: `schedule_run_job.rs`, `temp_run_job.rs`, `schedule_bridge.rs` (`forget_removed_targets` for makers, the role and move hooks).
Tests: SC-006 (hold on the maker gives 5 of 5 refused runs; delete of the maker, change of role, move of the target out of the subtree each switch off in 2 seconds with one notice and 0 runs), new-temp template recheck, a person's schedule is never rechecked by maker, the 0025 and 0034 tests pass unchanged (PB-1, PB-2, SC-008).
Done when: pass; advisor review before done.

### T6 Record and notice (D7) (depends on T3)

Files: `ActionKind::ScheduleChange` in the agent module, `H/bridges/schedule_bridge.rs` or a new `schedule_journal.rs`, the agent details view data, the notification text.
Tests: SC-007 (5 changes recorded with agent, schedule, kind, fields, time; shown in the agent's details), one notice per change, none for a refusal, the record survives a deleted schedule.
Done when: pass.

### T7 Desktop (D11) (depends on T1, T2 for the contract)

Files: `D/modules/schedule/*` (model with maker, last changer, version, changes; row; history), `D/modules/hold` (limits rows), a switch section, `mock-core.ts`, `e2e/schedules.spec.ts`, `e2e/schedule-agents.spec.ts` (new).
Tests: unit tests for the model; e2e keyboard-only: maker and last changer text, the off reasons as text, agent switch section and limit rows labelled, a version conflict message when the person's window is stale, axe 0 serious violations, 360 px with no sideways scroll.
Done when: `bun run check`, `lint`, `format:check`, `bun test src`, and the new e2e pass headless.

### T8 Docs and evidence (depends on T1 to T7)

Files: `docs/ARCHITECTURE.md` (agent schedule route, reach rule, new fields, settings), living specs `scheduled-directives` (merge the 0035 deltas; modified 0025/FR-014) and `agent-hierarchy` or `hold-and-limits` (the new limit row and setting), spec status `shipped`, change folder to the archive, `qa-report.md` (one row per FR, SC, and PB with the command), link check.
Done when: every SC has evidence and the link check passes.

## Traceability

| Criterion                       | Tasks      | Evidence                                  |
| ------------------------------- | ---------- | ----------------------------------------- |
| FR-001                          | T3, T4     | SC-001 wire test                          |
| FR-002                          | T2, T3     | SC-002, SC-003 wire tests                 |
| FR-003 (subtree-only privilege) | T3, T4     | SC-003, SC-004, SC-005 rename-reuse test  |
| FR-004                          | T1, T2, T3 | SC-003 limit cases, T2 window tests       |
| FR-005                          | T1, T3, T7 | SC-004 stale-version trials, e2e conflict |
| FR-006                          | T1, T7     | persistence tests, e2e text               |
| FR-007 (audit trail)            | T6         | SC-007, notice counts in SC-001, SC-009   |
| FR-008                          | T4         | SC-005                                    |
| FR-009                          | T5         | SC-006                                    |
| FR-010 (person-only switch-on)  | T4         | SC-009                                    |
| SC-001 to SC-009                | as named   | named wire tests                          |
| PB-1, PB-2, PB-3, SC-008        | T5         | 0025 and 0034 tests unchanged             |
| PB-4                            | T3         | 0 terminal input assertions               |
| PB-5                            | T4         | the person's own actions test             |

## Verification

- Before a heavy build: load below 14, `free -g` at least 6 GB, one build or test at a time on the floor, headless only (`DISPLAY` and `WAYLAND_DISPLAY` unset).
- Rust: `cargo fmt --check`, `cargo clippy --workspace --exclude office-harness-desktop --all-targets -- -D warnings` (with the rustup toolchain path and `-Clinker-features=-lld`), `cargo test --workspace --exclude office-harness-desktop`, `scripts/check-boundaries.sh`.
- Desktop: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, headless `bunx playwright test`.
- Link check on `specs/` and `docs/`; CI green on Linux, macOS, and Windows.
- Repo text check before each push: no agent names, no workflow words, no em dash, no zero-width characters in the diff.
- Real-surface check, headless: the real server with a fake CLI, a lead connection that makes, edits, and deletes schedules, the person's data read back (SC-001, SC-009).

## Risks

- **R1 Privilege growth.** An agent schedule runs later and without the agent. Mitigation: D3, D9, D12, the kill switch, advisor reviews.
- **R2 Name or id confusion.** Mitigation: D2 and the rename-reuse test in SC-005.
- **R3 Concurrent writes.** Schedules have no version today. Mitigation: D1 and D6a, and the person's window sending its version; an absent version stays accepted so nothing else breaks.
- **R4 Missed switch off hooks.** Role changes and tree moves may reach the host by several paths. Mitigation: D10 lists them in T5, and the run recheck is the backstop.
- **R5 Notice volume.** One notice per agent change; bounded by the rate limit of 10 per 60 seconds (spec A6).
- **R6 Size.** Eight tasks over five layers, each with its own tests and commit; a split into host and desktop PRs stays possible.
