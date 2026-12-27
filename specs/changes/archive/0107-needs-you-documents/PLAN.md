---
status: completed
approved_by: Ahmet Çetinkaya
approved_at: 2026-12-24
spec: specs/changes/archive/0107-needs-you-documents/SPEC.md
commits: per-task
---

# Plan 0107

## Summary

The office keeps a copy of one Markdown or HTML file with a report for the person or a confirmed request, and Needs you becomes a list with a detail that previews it and answers there. Two builders work at the same time from one fixed [protocol](contracts/needs-you-documents-protocol.md): one on the server, one on the desktop. Three PRs: contract and types, server, desktop. No new dependency; one migration.

## Goal

The entries of the [spec](SPEC.md), shipped. Design: [design.md](design.md), [data-model.md](data-model.md).

## Context

- Server: `src/apps/office-harnessd` (`server/agent_call.rs`, `server/agent_confirmations.rs`, `server/confirm_requests.rs`, `server/notification_requests.rs`, `bridges/agent_attachment_files.rs`, `bridges/office_data_folder.rs`), `src/modules/notification`, `src/modules/hierarchy` (send report), `src/modules/agent` (briefing, role texts).
- Desktop: `src/apps/desktop/src/modules/needs-you`, `modules/panel`, `modules/files` (preview functions), `shell` (regions, layout mode, focus).
- Constraints: the module boundary rules (`scripts/check-boundaries.sh`, `boundaries.spec.ts`); one wire frame is at most 1 MiB; heavy runs one at a time.

## Decisions

- Design decisions D1 to D10 of [design.md](design.md).
- Owner decisions, taken for him and his to change: layout list plus detail; a choice fills the field and Send sends; the document goes with its item (spec Clarifications).
- One PR per side, after one small PR with the contract and types, so that neither side waits.

## Scope

In: the spec. Out: its Out of scope list; the common header of all views (another change); the backup.

## Tasks

`C` is done first and merged; then `S*` (server builder) and `D*` (desktop builder) run at the same time.

### PR 1: contract and types (one person, small)

| Task | Content | Depends on | Acceptance |
|---|---|---|---|
| C1 | The document and choice types in the notification domain (`Document`, `choices` on `ItemReport`, `document` on `ConfirmationItem`), their JSON in `notification_json.rs` as the protocol says (`null`, `[]`), and the request names | none | JSON tests show the exact fields of the protocol; all old tests pass |
| C2 | The same types in the desktop (`models/needs-you.ts`, `models/confirmation.ts`), parsing with old servers' missing fields as none, a fake core that serves items with documents and `needs_you.document.read` | none | unit tests of parsing; the fake serves a 700 KiB document in two parts |

### PR 2: server

| Task | Content | Depends on | Acceptance |
|---|---|---|---|
| S1 | Document store under `private/documents` (write whole, read, remove, sweep at start), the private entry, migration 0009 | C1 | unit tests: 0600, no part left after a failed write, sweep removes only unnamed files; SC-005 restart part |
| S2 | Take the file: cheap checks first, then the attachment file step with the data folder guard (at most 1 MiB and one byte), the content rules, the office total, redaction after opening the store, the refusal limit, and the rewrite of kept copies in the 0096 step | S1 | one test per row of the refusal table with the exact text (SC-002, SC-004); a link into the data folder; a swapped file |
| S3 | `report.send` with `document` and `choices`: check order of D4, rate slot given back, record text, replace and remove on a newer report, temp and parent refusals | S2 | integration tests: US1/S1, S3, S5; SC-006, SC-012 (reports); PB-3, PB-4 |
| S4 | The confirmed requests with `document`; `needs_you.confirm` texts; cap and stale rules unchanged | S2 | US2/S1 to S3; SC-012 (requests); PB-5 |
| S5 | `needs_you.document.read` (parts, redaction on show), `dismiss` with `event_id`, `notification.read_agent` with `keep_item`, removal on every leave route | S3, S4 | SC-005, SC-006, SC-009 (server side); no agent request reaches a document |
| S6 | Briefing line and default role texts; `docs/agent-api.md` | S3 | SC-013; the length limit tests |

### PR 3: desktop

| Task | Content | Depends on | Acceptance |
|---|---|---|---|
| D1 | The preview: read in parts, one frame component for the files view and this one, Markdown in a worker with a time limit, the drawing note with "Show the document", label, border, loading, missing, and cannot-show states | C2 | US1/S4, SC-003, SC-011 with the fake core; unit tests of the part reader; the old file preview tests pass |
| D2 | The detail: question, choices, actions, document, in the order of FR-006; choice into the field; answer and confirm with "the item changed"; Accept, Decline, and Dismiss wait 500 ms | D1 | SC-014, SC-010, SC-009 (window side); US4; US2/S2 |
| D3 | The screen: groups, filters, view kinds, counts, the list in the middle region and the detail in the agent region, narrow window, keyboard, next item, focus | D2 | SC-007, SC-008; US3; accessibility check with 0 serious violations; 360, 959, 960, 1300 px and 200%; the agent region stays mounted under the detail (terminal and unsaved settings stay) |
| D4 | `keep_item` on "Open terminal" of the detail, the Terminal tab switch, and the restore; jump and short list unchanged | D3 | US3/S6, S7; PB-1 |
| D5 | Full screen: the document area as a modal dialog of the same element, the readable width, the shortcut, the close on a change | D4 | SC-015 with the fake core; one run in the real web view; US1/S6 |

### After both

| Task | Content | Depends on | Acceptance |
|---|---|---|---|
| F1 | One server, one window: a real agent sends a document and a choice, the person answers; a confirmed request with a document; living specs, changelog (Added), archive | PR 2, PR 3 | SC-001; hands-on notes; living specs merged |

## Traceability

| Entry | Tasks |
|---|---|
| FR-001, FR-002 | S2, S3, S4 |
| FR-003 | S1, S5 |
| FR-004 | S2, S5 |
| FR-005 | D1 |
| FR-006 | D2 |
| FR-007 | S3, D2 |
| FR-008, FR-009, FR-010 | D3 |
| FR-011 | S4, S5, D2 |
| FR-012 | S3, S4, S5 |
| FR-013 | S6 |
| FR-014 | D5 |
| 0007/FR-007, 0015/FR-001 | S3 |
| 0008/FR-002, 0008/FR-003 | D2, D3 |
| 0008/FR-004 | S5, D4 |
| 0026/FR-012 | S2, S5 |
| 0033/FR-004 | D3 |
| 0074/FR-005 | S4 |
| SC-001 | F1 |
| SC-002, SC-004 | S2 |
| SC-003, SC-011 | D1 |
| SC-005, SC-006 | S1, S5 |
| SC-007, SC-008 | D3 |
| SC-009 | S5, D2 |
| SC-010, SC-014 | D2 |
| SC-012 | S3, S4 |
| SC-013 | S6 |
| SC-015 | D5 |
| US1/S1 to S5 | S3, D1, D2 |
| US1/S6 | D5 |
| US2/S1 to S3 | S4, D2 |
| US3/S1 to S7 | D3, D4 |
| US4/S1, S2 | D2 |
| PB-1, PB-2 | D4, D2 |
| PB-3, PB-4, PB-5 | S3, S4 |
| PB-6, PB-7, PB-8 | review of the diff in F1 |

## QA and evidence

One queued heavy command per task where it can prove the whole task: server builders run only the test files they touch plus clippy and boundaries; desktop builders run the unit tests and their own browser files. The CI of each PR runs everything on three systems. A green run is not repeated on the same head.

## Final verification

The security gate reads PR 2 and PR 3 (the frame, the file step, the refusals). For PR 3 the hostile cases of SC-003 and SC-011, the forced end of the window included, run once in the real web view on Linux, not only in the test browser. The UX gate reads PR 3 in a running window, light and dark, with the keyboard and a screen reader. F1 runs once in the built app.
