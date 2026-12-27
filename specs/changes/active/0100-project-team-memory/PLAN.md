---
status: in_progress
spec: specs/changes/active/0100-project-team-memory/SPEC.md
commits: per-task
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-27
---

# Plan: The memory of a project and a team (0100)

## Summary

Each project and each team gets a memory of short entries. Agents search, read, add, and replace them through the office channel; what goes into a project memory waits for the person. The briefing tells each agent that the memory exists.

**How:** a new module `memory` beside `board`, with its own tables in the office database. The server works out what an agent may reach from the tree at the moment of each request. The search looks through the stored texts directly, with no search index, because a word may stand inside another word, in any language, and may have one character.

**What it will not do:** no Memory tab, no decision on proposals, and no pins; these are 0101. No search by meaning. No outside memory program.

**Effort:** Large. **Main risk:** an entry shows to an agent that may not read it, or a secret stays in an entry. T2 and T3 carry the tests for this and get a review with the security lens.

**Delivery:** five pull requests, each into `main`: P1 store and requests, P2 secrets and deletes, P3 briefing, P4 office file, P5 window. The contract is part of this plan, so P5 can be built beside P1 to P4. 0100 and 0101 go into the same release (A2).

**Decided on the owner's behalf:** D5 (order of a delete), D7 (what an update of a briefing compares), D8 (a new version of the office file only when it holds entries), and D10 (titles and texts after a secret was replaced).

## Goal

What one agent learns about a project is there for the next one, without a second place outside the office and without a way around the person for a whole project.

## Context

Paths: `H` = `src/apps/office-harnessd/src`, `M` = `src/modules`, `D` = `src/apps/desktop/src`.

| Fact | Where |
|---|---|
| A module has four crates, one table prefix, and its own migrations; modules never depend on one another, and the host wires them. | `docs/ARCHITECTURE.md`; `M/board/*`; `H/bootstrap/services.rs:127-140`; `H/bootstrap/board_services.rs:36` |
| Requests of agents are routed by prefix, checked for smuggled fields, refused with a record, and take a rate slot that a request without a change gives back. | `H/server/agent_call.rs:190-260`; `H/server/agent_board.rs:85-316` |
| Holds and rate limits: one reserve and one release for each limit. | `M/hierarchy/application/src/commands/hold/hold_service.rs:436-532`; `H/bridges/rate_limit_source.rs:26` |
| A new setting key goes into the domain list, the backup coverage and records, and the window with its mock. | `M/agent/domain/src/value_objects/settings.rs:269-522`; `H/bridges/backup_rules/coverage.rs:384`; `M/backup/domain/src/records.rs:139` |
| A change of a secret first replaces the values in the stored texts, under one gate. | `H/bridges/stored_texts_bridge.rs:76-156`; `M/secret/application/src/store_ports.rs:155` |
| The briefing is built from plain facts, cut in one order, and compared as text by the watch. | `M/agent/domain/src/services/briefing/text.rs:121`, `fit.rs:180-204`; `H/bridges/briefing_facts.rs:137`; `H/bridges/briefing_watch.rs:139-190` |
| The office file has version 1, and version 2 only for a team without a lead; each table and column must be classified. | `M/backup/domain/src/format.rs`, `records.rs:51`; `H/bridges/backup_rules/coverage.rs:41`; `tests/office_backup_coverage.rs` |
| A confirmation item keeps what it showed and checks it again at the acceptance. | `H/server/agent_confirmations.rs:255-490`; `H/server/confirm_requests.rs:343-437` |

Design artifacts: [data model](data-model.md), [requests of agents](contracts/agent-memory.md), [requests of the window](contracts/person-memory-basics.md). As in the earlier changes of this repository, the technical decisions stand here and not in a separate file.

## Decisions

- **D1 Module.** `memory` with `memory-domain`, `memory-application`, `memory-infrastructure`, and `memory-presentation`. The domain holds the rules of an entry, the table Access, and the match rule; it knows scopes as ids and no agent tree.
- **D2 Reach.** `H/bridges/memory_reach.rs` reads one tree snapshot for each request and gives the domain a `Place`: the role, the team (for a temp, the team of the first agent above it that has one), the project of that team, or the own project without a team, and whether it is a temp. Archived teams are left out. The domain turns a `Place` into the scopes that may be read and the rule for each write. No request field takes part. "Not in reach" and "does not exist" are one error value from the store on, so no later layer can tell them apart.
- **D3 Search.** One read of the active entries of the reach, then a check in Rust: lower case of Unicode on both sides, and each word of the query contained in the title or the text. The full-text index of SQLite is no choice: its word index finds no part of a word, and its three-letter index finds no word of one or two characters. 2,000 entries of 2,000 characters are at most some megabytes for one search. T2 measures SC-004; above 300 ms at the 95th search the scopes of a search are read one by one with a small cache of the lower-case texts.
- **D4 Secrets.** Every save runs under the `BriefingTextGate`, so that no secret is saved between the replacement and the write. The replacement comes before the length checks. Every answer, briefing, and file runs through the redactor again. `StoredTextsBridge` replaces the values in `memory_entries`, `memory_versions`, and `memory_proposals` in one transaction; when it fails, the secret does not change.
- **D5 Deletes.** A delete has three steps: under `MemoryLock` the office compares the number and closes the scope for every write; without the lock it deletes the scope; under the lock again it deletes the entries, or opens the scope when the delete failed. An open question closes a scope for agents in the same way. A server that ends in between leaves entries of a scope that is gone; a sweep at the start removes them. The sweep counts an archived team as a scope that exists, with a reader of its own and not the one of D2, and removes nothing when the scopes cannot be read. Ids of scopes are never used again, so nobody can read such an entry in the meantime. Open questions and closed scopes are kept in memory; a restart ends them.
- **D6 Limits and refusals.** `limit_memory_writes_per_agent` works like the limit of structure changes. A write takes a slot and gives it back when nothing was kept. The records of refusals have their own counter of 20 in 60 seconds for each agent; the 20th says that more follow.
- **D7 Briefing.** One new part, `memory`, after the language line: the requests, the sentence of FR-004, the two examples, and the pinned titles. The titles are the first thing that is cut. Even then the line "and <k> more" and the word in the note take room, and the cut of a long persona or system prompt moves with them. So the watch does not compare the text that the agent gets: for each briefing the office also builds the text with no pinned title, keeps it with the given briefing, and compares these two. A given briefing without it, from an older build, is compared as before. A change note that goes out for another reason, and the note at the start of a continued session, hold the memory part when it changed, titles included (0106, term Part).
- **D8 Office file.** Version 3, written only when the file holds an entry, or, with 0101, a weekly review; every other file stays readable by older builds. The size of the entries is measured before the write. Each entry and proposal also carries the kind of its author and whether the person wrote or approved the version; otherwise an agent could replace, right after an import, what the person wrote (A7). The new limit is not carried, like the limit of structure changes today.
- **D9 Records.** New action kinds: entry added, entry replaced, entry proposed, change proposed, each with the scope and the title as detail, and the request refusals as today. The window needs their words (U3).
- **D10 Titles and texts that a replacement changes.** When a change of a secret makes two active titles of a scope equal, the one that the replacement changed gets a number at its end, and the later one when it changed both; otherwise the person could not change the secret. A title that held no value stays as it is, also when it is the later one: a change of a secret changes only texts that hold the secret. An import (FR-008) sees no change of one title, so there the later one gets the number. A replacement can also make a text longer than its limit. One function, used at a change of a secret, at an export, and at an import, then cuts the end, never inside a placeholder, so that title with number, text, source, and reason keep their limits. So a file of the office always passes its own import. `title_key` is worked out again from the new title, never replaced by itself.
- **D11 Letters.** "Ignoring case" means the lower case of Unicode, the same for every language; accents and the Turkish letters with and without a dot stay different letters.
- **D12 Order of the locks.** `StatusOrder`, then `BriefingTextGate`, then the turn of the Needs you items, then `MemoryLock`, then the database. This is what the code does today: a start writes the instructions file of a session under `StatusOrder` and takes the gate for it (`instructions_files.rs:75`), and a change of a secret takes the turn while it holds the gate (`stored_texts_bridge.rs:77`); no holder of the gate takes `StatusOrder`. Nobody takes one of them while holding a later one. Under `MemoryLock` runs only the store of the memory: no queue, no wake, no stop, no event, and no call of another module. What must follow a change, such as an event, runs after the lock is free.
- **Constitution check:** `CONTRIBUTING.md`, `docs/ARCHITECTURE.md`, and the boundary script allow a new module of this form. No conflict, no new dependency.

## Security

| Question | Answer |
|---|---|
| Who | An agent process with its own call credential; text of an entry that another agent wrote; the person in the window. |
| What could go wrong | It reads the memory of another team; it learns from a refusal that an id exists; it writes for a project without the person; it puts orders into the briefing of others; it fills the store or the action record; a secret stays in an old version. |
| Controls | Reach only from the tree (D2); one answer for "no reach" and "unknown", also in the record text that the agent can read; Access in the domain; only titles that the person pinned go into a briefing, in visible form; caps, rate limit, and capped records; replacement at each save, each answer, and each secret change (D4). |
| Not covered | A1: where the private folder is not hidden, a process can change the database. `docs/operations.md` says so (T7). |

## Scope

In: the requirements of 0100. Out: everything under "Out of scope" there, and the pin itself: the column and its use in the briefing come here, tests set it in the store, and the person sets it with 0101.

## Tasks

Owner C builds the server, owner U the window.

### T1 (C, P1): the module and its store
Files: `M/memory/*`, root `Cargo.toml` only where a list of members needs it, `H/bootstrap/services.rs`, `H/bootstrap/memory_services.rs`, `H/bridges/backup_rules/coverage.rs` (each new table and column, first as not yet carried), `docs/ARCHITECTURE.md` (module list, the number of modules, the diagram), migration tests.
Done when: an entry, its versions, and proposals are kept over a restart; each rule of FR-001 and FR-006 that needs no agent has a test with its value and the value beside it; the caps of FR-007 remove the oldest of the right kind and never the latest version with the word of the person; two adds of one title at the same moment keep one; a stopped write leaves nothing.

### T2 (C, P1): the requests of agents
Files: `H/server/agent_memory.rs`, `H/server/agent_call.rs` (route, field list), `H/bridges/memory_reach.rs`, `H/bridges/memory_journal.rs`, hold service, settings key with its line in the backup coverage, `M/memory/presentation`, `docs/agent-api.md`, `tests/agent_memory.rs`.
Done when: SC-001 to SC-006, SC-009, and SC-012 pass as tests against a running server; a request with a false team, author, or unknown field is refused; an answer for another team's id is equal, byte by byte apart from the request id, to that for an unknown id; the measured time of SC-004 is in the pull request.

### T3 (C, P2): secrets
Files: `H/bridges/stored_texts_bridge.rs`, `H/bridges/memory_texts.rs`, memory repository, `tests/memory_secrets.rs`.
Done when: SC-007 passes for title, text, source, versions, proposals in every state, and the write log (for the text and the source: a line of the action record from before the secret keeps its title, 0026/A13); a failing store keeps the secret as it was; no part of a value stays in `title_key`; D10 has a test for equal titles, for a title of 120 characters that gets a number, and for a text of 2,000 characters that grows.

### T4 (C, P2): moves, archives, deletes, and confirmations
Files: `H/bridges/memory_scopes.rs`, `H/server/hierarchy_requests.rs`, `H/server/agent_requests.rs`, `H/server/agent_confirmations.rs`, `H/server/confirm_requests.rs`, notification item (new field `expected_memory_entries`), `tests/memory_scopes.rs`.
Done when: the rules of FR-007 and the changed 0040/FR-007, 0044/FR-007, and 0074/FR-005 have a test each: a team that moves, an archived team, a delete by the person, by a permanent delete, and by an accepted item, a number that changed, a write while the question is open and after 5 minutes, and the sweep at the start, with an archived team that keeps its entries and with scopes that cannot be read; a change of a secret and an accepted delete at the same moment, 20 times, block nothing.

### T5 (C, P3): the briefing
Files: `M/agent/domain/src/services/briefing/*`, `H/bridges/briefing_facts.rs`, `H/bridges/briefing_watch.rs`, the given-briefing store (one new part word, `compared_text`), tests beside them, `docs/agent-lifecycle.md`.
Done when: SC-010 and 0068/SC-009 pass; with a persona over the limit, a change from 0 to 1 pin and from 9 to 10 queues nothing; a changed pin alone queues nothing for a running agent of each way of 0106; a note for another reason holds the changed memory part; a change of a secret rewrites no given briefing, `compared_text` included, as before (0026/A13), and a value that stands only in a pinned title queues no update; 0099/SC-006 passes with 6 stops; the section says "at its next start"; a title with a line break or an invisible character shows in visible form.

### T6 (C, P4): the office file
Files: `M/backup/*`, `H/bridges/backup_mapping/memory.rs`, `H/bridges/backup_rules/{coverage,memory}.rs`, fixtures `office-v3.json`, tests.
Done when: a round trip keeps scopes, states, pins, proposals, kinds of authors, and the word of the person, and an agent still cannot replace at once what the person wrote; an office with each case of D10 is exported and imported; an import gives each entry version 1, and a proposal keeps whether it was out of date: the file says for each change "current" or "outdated", and an outdated one gets base version 0, which no entry has; files of version 1 and 2 still come in; each rule of the changed 0061/FR-004 refuses the whole file; a memory over 8 MiB and a file over 32 MiB leave the entries out and say so before the write; no secret name is in the file.

### U1 (U, P5): the number in delete questions
Files: `D/modules/organization/components/place-dialogs.svelte`, `place-detail.svelte`, the permanent delete dialog, the confirmation item in Needs you, `D/modules/memory/services` (the two question requests), `e2e/support/mock-core.ts`, unit and browser tests.
Done when: the line shows for a team, a project, a permanent delete, and an item; the delete action waits for the number; a failed count offers no delete; a `conflict` asks again with the new number; Cancel closes the question at the server.

### U2 (U, P5): the rate limit field
Files: `D/modules/hold/models/limits.ts`, its section and tests, mock core.
Done when: "Memory writes by one agent" can be set from 1 to 100, and 101 shows the rule.

### U3 (U, P5): texts of the office file and of the action record
Files: the export and import dialogs, `D/modules/audit/models/action-entry.ts`, tests.
Done when: preview and results show the number of entries, the pinned titles, "earlier versions are not in the file", and a memory that was left out; each new action kind has words.

### T7 (C, last): the real programs and the documents
Files: `docs/using-the-app.md`, `docs/operations.md` (A1, what the file carries), `qa-report.md`.
Done when: SC-011 ran in the closed box with the five known programs and one script, against a stub model; the hands-on run of each user story is in the report; the documents say what A1 says.

## Order

T1 → T2 → T3 → T4 → T5 → T6 → T7. T5 and T6 do not touch the same files and may change places. U1 to U3 start when this plan is approved, against the contracts and the mock core. U1 joins with T4, U2 with T2, and U3 with T6 before P5 is merged. Merge order: P1, P2, P3, P4, P5. After T2 the server part of 0101 may start.

## QA and evidence

- For each pull request: clippy for the changed crates, their tests, the touched server test files, `scripts/check-boundaries.sh`, and for the window svelte-check, lint, format, unit tests, and the touched browser files. One heavy command at a time.
- P1 and P2: a review with the security lens. P3 to P5: a normal review.
- Upgrade: a copy of a database of the last main opens, gets the new tables, and keeps its data. There is no way back but the copy, as `docs/operations.md` says for every upgrade.
- Before the ship: one full run on the joined state of 0100 and 0101.

## Final verification

Every row of the table below has its evidence; the review findings are closed; the hands-on run used the built app; nothing outside this plan changed. Then the ship step: status, archive, a new living spec `project-team-memory`, and the changed texts in the living specs that the MODIFIED entries name. The living texts of that day are the base; the memory is item (k) of 0026/FR-012.

## Commit strategy

One commit for each task, with the files that the task names. Messages: `feat(memory): keep entries of a project and a team (0100)`, `feat(memory): let agents search, read, and write entries (0100)`, `feat(memory): replace secret values in every version (0100)`, `feat(memory): let the memory follow moves and deletes (0100)`, `feat(briefing): name the memory and the pinned titles (0100)`, `feat(backup): carry the memory in the office file (0100)`, `feat(desktop): show the memory entries that a delete removes (0100)`, `feat(desktop): set the limit of memory writes (0100)`, `feat(desktop): name the memory in the office file and the record (0100)`, `docs: describe the memory (0100)`, `docs(specs): ship 0100 and fold it into the living specs`.

## Traceability

| Criterion | Tasks | Evidence |
|---|---|---|
| FR-001 | T1, T2 | rule tests of the domain; restart test |
| FR-002 | T2 | `agent_memory.rs`: reach, equal answers, 20 records |
| FR-003 | T1, T2 | match rule tests; search tests |
| FR-004 | T2, T3 | read tests; `memory_secrets.rs` |
| FR-005 | T2 | Access tests; record tests; no Needs you item |
| FR-006 | T1, T2 | one test for each refusal |
| FR-007 | T1, T4, U1 | cap tests; `memory_scopes.rs`; browser test |
| FR-008 | T6, U3 | round trip and refusal tests |
| FR-009 | T5 | briefing tests; watch test |
| FR-010 | T2, T7 | the closed box run |
| 0002/FR-008, 0007/FR-007, 0007/FR-009 | T2, U2 | request, limit, and settings tests |
| 0026/FR-012 | T2, T3 | `memory_secrets.rs` |
| 0040/FR-007, 0044/FR-007, 0074/FR-005 | T4, U1 | `memory_scopes.rs`; browser tests |
| 0061/FR-001, 0061/FR-003, 0061/FR-004 | T6, U3 | backup tests |
| 0068/FR-001, 0068/FR-009, 0068/SC-009, 0079/FR-002, 0099/SC-006, 0106 term Part | T5 | briefing and change note tests |
| US1/S1 to US1/S6 | T2 | `agent_memory.rs` |
| US1/S7 | T2, T7 | script test; closed box |
| US2/S1 to US2/S4 | T2 | `agent_memory.rs` |
| US3/S1 to US3/S3 | T5 | briefing and watch tests |
| US4/S1 | T4 | `memory_scopes.rs` |
| US4/S2 | T4, U1 | `memory_scopes.rs`; browser test |
| US4/S3 | T6 | round trip test |
| SC-001 to SC-006 | T2 | `agent_memory.rs`, with the time of SC-004 |
| SC-007 | T3 | `memory_secrets.rs` |
| SC-008 | T4, T6 | move and round trip tests |
| SC-009 | T2, T5 | run with 3 agents and 50 requests; folders compared |
| SC-010 | T5 | five briefings |
| SC-011 | T7 | closed box |
| SC-012 | T2 | word check over the descriptions and answers |
| PB-1 | T2, T7 | SC-009; no network in the box |
| PB-2 | T2 | the tests of the structure requests stay unchanged |
| PB-3 | T4 | delete tests |
| PB-4 | T5 | watch test |
| PB-5 | T4 | move test: no status change, no typed byte |
| PB-6 | T6 | file scan for secret names |
| PB-7 | T2 | the answers of the contract as fixed test files |
