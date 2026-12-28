---
status: completed
spec: specs/changes/archive/0101-memory-tab-checks/SPEC.md
commits: per-task
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-27
---

# Plan: The Memory tab and the checks of a memory (0101)

## Summary

Each project and each team gets a Memory tab. The person sees every entry and proposal there, decides, repairs, pins, undoes one agent, and exports. The tree shows where something is new. The office points at entries worth a look once a day, and an agent that the person picks can review a memory.

**How:** the server keeps the rules and gives the window the whole list of one scope, at most 800 items, in pages; the window searches and filters it without a further request. The weekly review is a schedule of the office with a mark, not a second kind of timer.

**What it will not do:** the office changes no entry by itself, runs no model, and sends no notification because of an entry.

**Effort:** Large. **Main risk:** the undo and the decisions change what every agent reads as true. Each of them checks the version that the person saw and changes all or nothing.

**Delivery:** six pull requests into `main`: Q1 list and person changes, Q2 undo, export, and removal proposals, Q3 checks and reviews on the server, and V1 to V3 for the window. The contract is part of this plan, so V1 to V3 are built against the mock at the same time.

**Decided on the owner's behalf:** D2 (search in the window), D5 (the desktop writes the exported files), D7 (what a change of the target of a weekly schedule means).

## Goal

The person knows and controls what the agents read as true, without searching for it.

## Context

Paths: `H` = `src/apps/office-harnessd/src`, `M` = `src/modules`, `D` = `src/apps/desktop/src`.

| Fact | Where |
|---|---|
| The store, the scopes, and the secrets come from 0100. | [Plan of 0100](../0100-project-team-memory/PLAN.md), [data model](../0100-project-team-memory/data-model.md) |
| The page of a project or a team has no tabs today; the agent tabs have the keys that the spec wants, with ids that belong to the agent region. | `D/modules/organization/components/place-detail.svelte:210-365`; `D/shell/agent-region/agent-tabs.svelte:25-57` |
| Tree rows build their name and counts in one place. | `D/modules/organization/models/row-text.ts:185`; `organization-row.svelte:115`; `organization-tree.ts:38` |
| The board is the pattern for a list, a detail, events, and a controller. | `D/modules/board/{models,services,state}` |
| The office file is written by the desktop core, not by the server. | `M/backup/domain/src/format.rs`; `src/apps/desktop/src-tauri` |
| Schedules know a target, a maker, and reasons of the office for "off"; an imported one comes in off. | `M/schedule/domain/src/schedule.rs:16-104`; `H/server/agent_schedules.rs:26` |
| The office can queue a text with the person as sender and wake an asleep agent. | `M/hierarchy/application/src/commands/send_directive/send_directive_handler.rs:937`; `H/bridges/directive_wake.rs:214` |

Contract: [the Memory tab](contracts/memory-tab.md).

## Decisions

- **D1 New and changed.** Each write of an agent gets the next number of one counter. An entry keeps the number of the write that added it and that of the latest one. `memory.seen` stores the number of the list that the window loaded, never the time and never a lower number. An entry is "new" when its first number is higher than that, and "changed" when only the latest one is. A change by the person takes no number.
- **D2 Search in the window.** The list holds all items of the scope and comes in pages of at most 512 KiB, because a message has at most 1 MiB. The pages follow the ids of the items, so a write in between moves nothing. The match rule of 0100/FR-003 is written once more in TypeScript, and one shared table of cases is run by the Rust and the TypeScript test, so both stay equal.
- **D3 One transaction for a decision.** Each decision and each change, a pin included, names the version that the window shows; the check and the change run under `MemoryLock` in one transaction. For the undo, `plan_id` is a digest of the whole list: for each line the entry, its version, its state, what happens to it, and the reason, and the ids of the proposals that are rejected. It is worked out again at the confirm, so an archive, a pin, or another entry that gives a title free also leads to a new list.
- **D4 The word of the person.** `has_person_word` is set by a save, an approval, and an approval after an edit. An undo copies author and mark from the version that it brings back. That version is marked as one of an undo, so it counts as no write of its author in a later undo. A confirm sets only `confirmed_at`.
- **D5 Export.** The server gives the file names and texts, with every secret as "[secret]", and the desktop core writes them into a new folder. So the server never writes to a path that a client names, and the rule "remove what this export wrote" stays with the one that writes.
- **D6 The daily check.** One task looks once a minute which scopes are due and checks one after the other: no scope is checked while a request waits for the lock longer than one scope needs. A source can be gone only when a save or an earlier check found it as a file, so a commit, a web address, and a file that never was in the project folder get no flag. A save with another source clears `source_was_file`. The look at a file runs outside `MemoryLock`, for a save in the next round of the task, so a slow folder holds nothing. It must be a relative path or an absolute path inside the project folder. The office asks only whether it is there and follows no link that leads out; it opens nothing. Titles are compared with a bounded edit distance that stops at the limit of A3.
- **D7 The weekly review** is a schedule of the person with `memory_scope`; this mark is the only link, and the Memory tab reads the schedule through it. The run asks the review service in place of a plain directive. Agents get the refusal of the changed 0035/FR-003. The window can change target, day, and time in either place; a save with another text, a new temp as target, a repeat that is not weekly on one day, or a target that cannot read the scope is refused. A target that loses the scope later gives a run without a review and its reason. An archive of the team switches the schedule off with a reason of its own, and the person switches it on again after a restore. A delete of the scope deletes the schedule. The office file carries the mark as a link to the scope, in version 3 (0100 D8).
- **D8 Start and end of a review.** An open review lives with the lock of the memory and in no table, because a stop of the server ends the session of the agent and so the review. The start holds the status order of the agents, so no stop and no archive comes between the check of the agent and the queue. It opens the review, queues the request, and then keeps the id of the queue entry, or takes the review back when the queue refused it. One lock covers the push and this id, so the end of the typing always finds its review. A `done` report counts only after that entry was typed. An end of a session comes as an event, a report and a request that leaves the queue come from their own path, and a look once a second finds the rest: an archive, a delete, a lost reach, and 24 hours. So an archive or a stop waits for nothing here (0100 D12). An end also takes back a request that still waits in the queue, and a start of the server drops such an entry. A sleep does not end it, nor does the short stop inside a wake that starts a new session.
- **D9 Writes in a review.** The rule stands in the same place as the table Access of 0100 and reads the open review of the scope under the lock, so no write passes between the start and the first proposal.
- **D10 Tabs.** The agent tab strip becomes a shared `tab-strip.svelte` with ids from its caller; the agent region keeps its look, keys, and tests.
- **Constitution check:** no conflict and no new dependency. The names of files and events follow the board.

## Security

The window shows texts that agents wrote: plain text only, in visible form, never as Markdown or HTML, also in the exported file names (id and kind only). The daily check looks at a path that an agent wrote: D6 keeps it inside the project folder and away from network paths. An agent never reaches a request of this contract but `memory.propose_removal`. The text of a review request is fixed and holds no text of an entry.

## Scope

In: the requirements of 0101. Out: everything under "Out of scope" there. The look of the parts follows the present components; no new design language.

## Tasks

Owner C builds the server, owner U the window.

### S1 (C, Q1): list, entry, seen, and events
Files: `M/memory/*` (`0003_memory_scopes.sql`, queries, presentation), `H/bridges/backup_rules/coverage.rs` (each new table and column), `H/server/memory_requests.rs`, event builders.
First: measure that the largest list, entry, and export keep the limit of a message. Done when: the list holds each item with its marks; a scope with 800 items of 2,000 characters of 4 bytes each comes in pages under the limit, and so do an entry with 50 versions and 200 proposals and an export; a new number shows after an agent's write and none after the person's; `seen` in one window reaches a second one within 2 seconds; an agent that sends any of these requests is refused.

### S2 (C, Q1): the changes and decisions of the person
Files: `M/memory/application`, `H/server/memory_requests.rs`, `H/bridges/memory_journal.rs`, `tests/memory_person.rs`.
Done when: SC-003 and SC-004 pass; a pin shows in the next briefing and queues no update; an archive ends the pin and rejects the waiting proposals; two decisions at one moment keep the first; each action is in the record with the person as actor; no hold and no rate limit applies.

### S3 (C, Q2): undo and export
Files: `M/memory/domain` (undo plan), `M/memory/application`, `tests/memory_undo.rs`.
Done when: SC-005 passes with its two extra cases; a new version, an archive, a pin, and a title that got free between the list and the confirm each change nothing and show a new list; the texts of an export hold no secret name and no stored value.

### S4 (C, Q2): the removal proposal of an agent
Files: `H/server/agent_memory.rs`, `M/memory/*`, `H/bridges/memory_texts.rs` (the reason), `docs/agent-api.md`, briefing request line.
Done when: FR-007 has a test for each refusal, the second proposal for one entry is refused, and a secret value in a reason is replaced at the save, in each answer, and at a change of the secret.

### S5 (C, Q3): the daily check
Files: `M/memory/domain` (flags, near titles), `H/bridges/memory_check.rs`, `tests/memory_checks.rs`.
Done when: SC-007 passes with a set clock; a server that was off for 5 days runs one check; a link that leads out of the folder, a network path, a commit, a web address, and a missing project folder set no flag; a full scope of 200 entries is checked in under 1 second.

### S6 (C, Q3): the review and the weekly schedule
Files: `H/bridges/memory_reviews.rs`, `M/schedule/*` (migration, the locked text), `H/server/agent_schedules.rs`, report hook, `M/backup/domain/src/records.rs`, `H/bridges/backup_mapping/schedules.rs`, `H/bridges/backup_rules/schedules.rs`, `tests/memory_reviews.rs`.
Done when: SC-008 and SC-009 pass; each end of FR-009 has a test; each refusal of the changed 0025/FR-014, 0035/FR-001, and 0035/FR-003 has a test; an imported weekly review is off, still has its mark, and no agent can edit it; a start of a review and an archive of its agent at the same moment, 20 times, block nothing and leave no open review; an end takes a waiting request out of the queue, after a restart too; an archived team switches its schedule off with the reason, and a deleted one takes it along.

### W1 (U, V1): tabs, memory line, and tree mark
Files: `D/shared/ui/tab-strip.svelte`, `D/shell/agent-region/agent-tabs.svelte`, `place-detail.svelte`, `organization-row.svelte`, `row-text.ts`, `D/modules/memory/{models,services,state}`, mock core.
Done when: Overview shows first and holds all of today; the mark shows in words in the row and in its name; SC-001 passes with two windows in the mock.

### W2 (U, V1): list, entry, changes, and decisions
Files: `D/modules/memory/components/*`, `D/modules/memory/views/memory-tab.svelte`, unit and browser tests.
First: check that an entry with joiners and emoji comes back unchanged from an edit. Done when: every state of the spec's table shows; the typed text stays after each refusal; SC-002 passes with the keyboard; focus and announcements follow the spec.

### W3 (U, V2): undo, export, and removal proposals
Files: `D/modules/memory/components/undo-dialog.svelte`, the export, a command of the desktop core that writes the files, Rust and browser tests.
Done when: the list shows before the change; the confirm is not there for an empty list; SC-006 passes, a full disk and a folder that cannot be written included.

### W4 (U, V3): checks, review, and the locked schedule
Files: `D/modules/memory/components/{checks,review-dialog}.svelte`, `D/modules/schedule/*`.
Done when: the daily check, the weekly review, and an open review show as in the spec; the schedules view shows the text of a review schedule as fixed; the reason of a schedule that is off shows at the setting.

### S7 (C and U, last): the whole
Files: `docs/using-the-app.md`, `docs/agent-lifecycle.md`, `docs/ARCHITECTURE.md` when a structure changed, `qa-report.md`.
Done when: SC-010 passes in both widths; a hands-on run of each user story with the built app and a real program in the closed box is in the report.

## Order

S1 needs T2 of 0100. S1 → S2 → S3 → S4; S5 and S6 after S2. W1 and W2 start with the contract and join with S1 and S2; W3 with S3; W4 with S5 and S6. Merge order: P1 to P5 of 0100, Q1, V1, Q2, V2, Q3, V3. If the contract must change while both sides build, the change goes into the contract file first, and both owners say yes.

## QA and evidence

The checks for each pull request are those of the plan of 0100. Q1 and Q2 get a review with the security lens. The browser tests run each new part in a wide window and at 360 CSS px, with the accessibility scan. One full run on the joined state of both changes before the ship.

## Final verification

Every row below has its evidence; the review findings are closed; the hands-on run used the built app; nothing outside this plan changed. Then the ship step for 0101 after that of 0100: status, archive, the new entries in the living spec `project-team-memory`, and the changed texts of 0002, 0025, 0035, and 0040, with the living texts of that day as the base.

## Commit strategy

One commit for each task with its files. Messages: `feat(memory): list the entries of a project or a team (0101)`, `feat(memory): let the person change and decide (0101)`, `feat(memory): undo one agent and export a memory (0101)`, `feat(memory): let an agent propose a removal (0101)`, `feat(memory): check each memory once a day (0101)`, `feat(memory): let an agent review a memory (0101)`, `feat(desktop): show the memory in the tree and on the page (0101)`, `feat(desktop): read, change, and decide in the Memory tab (0101)`, `feat(desktop): undo an agent and export a memory (0101)`, `feat(desktop): set the checks and reviews of a memory (0101)`, `docs: describe the Memory tab (0101)`, `docs(specs): ship 0101 and fold it into the living specs`.

## Traceability

| Criterion | Tasks | Evidence |
|---|---|---|
| FR-001 | S1, W2 | list tests; browser tests |
| FR-002 | S2, W2 | `memory_person.rs`; browser tests |
| FR-003 | S2, W2 | `memory_person.rs`; browser tests |
| FR-004 | S3, W3 | `memory_undo.rs`; browser test |
| FR-005 | S3, W3 | export tests of server and desktop core |
| FR-006 | S1, W1 | two clients; browser test |
| FR-007 | S4 | `agent_memory.rs` |
| FR-008 | S5, W4 | `memory_checks.rs` |
| FR-009 | S6, W4 | `memory_reviews.rs`; browser test |
| FR-010 | S6, W4 | `memory_reviews.rs`; schedule tests |
| 0040/FR-001, 0040/FR-003, 0040/FR-008 | W1 | row and page tests |
| 0002/FR-008 | S4 | `agent_memory.rs` |
| 0035/FR-001, 0035/FR-003, 0025/FR-014 | S6, W4 | schedule tests |
| US1/S1, US1/S2 | S1, W1 | browser test |
| US1/S3 to US1/S5 | S1, W2 | browser tests |
| US2/S1 to US2/S3, US2/S5 | S2, W2 | `memory_person.rs`; browser tests |
| US2/S4 | S4, S2 | `agent_memory.rs`, `memory_person.rs` |
| US3/S1 to US3/S3 | S2, W2 | `memory_person.rs`; keyboard test |
| US4/S1, US4/S2 | S3, W3 | `memory_undo.rs`; browser test |
| US4/S3 | S3, W3 | export tests |
| US5/S1, US5/S2 | S5, W4 | `memory_checks.rs` |
| US6/S1, US6/S2 | S6, W4 | `memory_reviews.rs` |
| SC-001 | S1, W1 | browser test with two windows |
| SC-002 | W2, S7 | keyboard test; timed by hand |
| SC-003, SC-004 | S2, W2 | `memory_person.rs`; browser tests |
| SC-005 | S3 | `memory_undo.rs` |
| SC-006 | S3, W3 | export tests |
| SC-007 | S5 | `memory_checks.rs` |
| SC-008, SC-009 | S6 | `memory_reviews.rs` |
| SC-010 | W1 to W4, S7 | accessibility scans |
| PB-1 | S1, S2 | no notification and no Needs you item in the tests of S1 and S2 |
| PB-2 | W1 | the browser tests of the page stay unchanged under Overview |
| PB-3 | S2 | status and queue unchanged in `memory_person.rs` |
| PB-4 | S6 | Access tests outside a review |
| PB-5 | S4 | the fixed answers of 0100 stay unchanged |
| PB-6 | W1 | the tests of the tree, the regions, and the agent tabs stay unchanged |
