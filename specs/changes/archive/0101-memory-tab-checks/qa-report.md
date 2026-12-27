# QA report: 0101 The Memory tab and the checks of a memory

Date: 2026-12-27. System: Linux only. The change is merged in three parts: the changes, the undo, and the export of the person (#489), the window (#491), and the daily check and the reviews (#492).

## Verdict

The behavior is in the main branch and tested. Two things are open: nobody timed SC-002 by hand, and no real model did a review.

## In the built app

The packaged app ran against its own server in a closed box without a network. The agents were the real Claude Code with a stand-in for the model.

- **US1:** the tree marks a new entry, the Overview names the number, and the mark goes when the tab opens.
- **US2:** of three proposals one is approved, one edited and approved, and one rejected; agents find exactly the approved ones. A proposed removal archives the entry after the approval.
- **US3:** the person adds, edits, pins, archives, restores, and deletes an entry.
- **US4:** the undo names its changes first and then makes them; the export writes one Markdown file for each active entry.
- **US5:** the daily check is switched off and on; an entry whose source file is gone shows the reason.
- **US6:** the request of a review waits with the words "memory review", the writes of the reviewer wait, and the review ends. A weekly review is set, changed, and turned off; after the archive of its team it is off with that reason.

This run found one fault that the browser tests had not shown: the Memory tab did not open with the server of the first part, because the stand-in server of the tests sent more fields. It is repaired, and the stand-in answers as the server does (#491).

## Automatic checks

| Criterion | Evidence | Note |
|---|---|---|
| SC-001 | `memory-marks.spec.ts`, `memory_list.rs` | One team with news and one project without, in two windows; not ten |
| SC-002 | `memory-tab.spec.ts` | An entry among 200 opens with the keyboard alone; not timed by hand |
| SC-003 | `memory_person.rs`, `memory-tab.spec.ts` | |
| SC-004 | `memory_person.rs`, `memory-tab.spec.ts` | |
| SC-005 | `memory_undo.rs`, `undo.tests.rs`, `memory-undo.spec.ts` | Also an undo after an undo |
| SC-006 | `memory_undo.rs`, `memory_export.tests.rs` | |
| SC-007 | `memory_checks.rs`, `check.tests.rs` | Seven entries without a flag after one day, not ten; no imported entry among them |
| SC-008 | `memory_reviews.rs` | |
| SC-009 | `memory_weekly_review.rs`, `memory-checks.spec.ts` | |
| SC-010 | `memory-tab.spec.ts`, `memory-undo.spec.ts`, `memory-checks.spec.ts`, `memory-marks.spec.ts` | Wide and narrow window |

## Known gaps

- The way through the tab with the keyboard alone is shown by the browser tests, not in the built app.
- When another agent changed an entry after the picked one, and that later change was undone, an undo of the picked agent leaves the entry as it is and names it. The person can edit it.
