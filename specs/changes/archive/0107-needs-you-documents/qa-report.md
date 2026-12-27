# QA report: 0107 One screen for every question, with a document that explains it

Date: 2026-12-27. System: Linux only. The three parts are merged: the contract (#446), the server (#448), and the desktop (#468). Three later changes made 0008/FR-004 more exact: #469, the menu choice and the emptied line of a terminal, and 0111.

## Verdict

The behavior is in the main branch and tested. Two things are open: SC-001 has no measured run, and most criteria are proven by tests that show the rule with fewer cases than the criterion names.

## In the real Linux window

- **A question with a document (US1):** on 2026-12-25 a signed-in Claude Code sent a question with three lines, two choices, and a document to the built app on a KDE desktop. The lines, the choices, and the document showed, "Full screen" worked, the item stayed after "Open terminal" and back, the answer reached the program, and the item left.
- **SC-003:** hostile HTML and Markdown documents: 25 of 25 checks, with no lookup, connection, navigation, or script seen.
- **SC-008:** the keyboard run 4 of 4; the widths 959, 960, and 1300 px 15 of 15.
- **SC-011:** the slowest answers of the documents of the criterion took 932 ms (a table of 20,000 rows) and 869 ms (10,000 nested elements); the limit is 1 second. On a busy machine the nested document took up to 1.4 seconds. The restart while a document draws: 4 of 4. The document of long runs of signs ends with "The document cannot be shown", which counts as shown.
- **SC-015:** full screen opens and closes with one Markdown and one HTML document, light and dark.

## Automatic checks

| Criterion | Evidence | Note |
|---|---|---|
| SC-002 | `report_documents.rs`, `agent_confirmations.rs`, `document_intake.tests.rs`, `kept_documents.tests.rs` | Each row of the table "Refusals" has a test, not all of them in one run |
| SC-004 | `document_intake.tests.rs`, `kept_documents.tests.rs` | The limit of one file at the exact byte; the office total with other sizes than the criterion |
| SC-005 | `report_documents.rs`, `kept_documents.tests.rs` | With 1 copy, not 5 |
| SC-006 | `report_documents.rs`, `kept_documents.tests.rs` | |
| SC-007 | `needs-you-documents.spec.ts` | With 3 items and 3 groups, not 12 items of 30 agents |
| SC-008 | `needs-you-documents.spec.ts`, `needs-you-focus.spec.ts` | No sideways scroll and no serious accessibility violation at each width |
| SC-009 | `needs-you-documents.spec.ts`, `agent_confirmations.rs`, `answer_from_needs_you.rs` | One case of each kind, not 20 |
| SC-010 | `needs-you-documents.spec.ts` | One case of each kind |
| SC-012 | `report_documents.rs`, `agent_confirmations.rs` | One report and one request, not 10 |
| SC-013 | `role_texts.tests.rs` | |
| SC-014 | `needs-you-documents.spec.ts` | Accept once, not 5 times |
| SC-015 | `needs-you-documents.spec.ts` | 8 of 8 |

## Open

- **SC-001:** 20 reports of 20 agents with documents were not timed against a real server and window. The test of all basic flows before 0.1.0 includes this.
- 200% zoom was not tried in a real window. macOS and Windows were not seen; the tests of the main branch run there.
- Known gaps of the preview: an HTML file of 1 MiB with only open link tags lets an action wait up to 1.6 seconds; a filter with `!important` in the style attribute of an element, or inside an embedded picture, is still drawn; in a file with a formula, a picture inside a drawing does not show.
