# QA report: 0104 The task page as a panel at the right of the board

Date: 2026-12-23. System: Linux only. The browser tests run the page against a stand-in of the office core.

## Automatic checks

| Criterion | Evidence | Result |
|---|---|---|
| FR-001, FR-002, SC-001, SC-002 | `board-panel.spec.ts`, `window-regions.spec.ts` | pass |
| FR-003, SC-014 | `board-panel.spec.ts`, `window-state.spec.ts`, `agent-actions.spec.ts` | pass |
| FR-004 to FR-007, SC-009 to SC-011 | `board-panel.spec.ts`, `board-card-page.spec.ts`, `board-page-extras.spec.ts`, `window-accessibility.spec.ts`, `region-order.spec.ts` | pass |
| FR-008, FR-009, FR-011, SC-005 to SC-007 | `card-page-state.spec.ts`, `board-writing.spec.ts`, `board-card-page.spec.ts`, `board-comments.spec.ts` | pass |
| FR-010, SC-008 | `board-window-close.spec.ts`, `app-window-close.spec.ts`, `window_close.tests.rs` | pass |
| FR-012, FR-013, SC-012, SC-013 | `board-panel.spec.ts`, `board-page-extras.spec.ts`, `board-card-page.spec.ts` | pass |
| 0090/FR-003, FR-007, FR-009, FR-010, SC-004 | `board-sections.spec.ts`, `board-comments.spec.ts`, `board-attachments.spec.ts`, `board-activity.spec.ts` | pass |
| PB-1 to PB-9 | the board tests of 0027 to 0030 and 0090 | pass |

Screenshots of both forms in the Light and the Dark theme were taken, and the Dark panel was compared with the approved mockup.

`window-regions.spec.ts` and `window-accessibility.spec.ts` are unchanged by this change and last ran before the last merges of the main branch.

## Hands-on in the built app

A debug build on Linux, with an empty home of its own on a virtual display and no window manager. A close was the request that the close button of a window sends; clicks on the buttons of the page and of the question were real pointer clicks. 21 of 21 checks passed.

- With nothing unsaved, a close closed the window at once, and the saved description was there after a restart.
- "Undo changes" by pointer brought back the kept text, a close then asked nothing, and the typed text was never saved.
- With an unsaved description, a close asked and offered three answers, and the window stayed. "Keep writing" returned to the text, "Discard" closed without saving, and "Save and close" closed and kept the text.
- With only a comment that was not posted, a close asked and did not offer "Save and close".
- With a page that did not respond, two closes within 3 seconds kept the window, it did not close by itself, and the next close went through.

## Changed with this change

- A file dropped outside the card page did nothing in the app before, because the window did not pass drops to the page. The window now passes them on, so attaching a file by a drop (0090/FR-010) can work in the built app.

## Found on the way

- The jump to the next agent that needs you left the panel open, so the agent opened behind it. It now closes the panel first, and asks before unsaved text is lost (0104/FR-003).

## Known limit

- On macOS, Cmd+Q, Quit in the app menu or the Dock, and a logout end the app without a close of its window, so no question shows and unsaved text is lost (0104/FR-010). Found by reading the sources of the window library; not run on a Mac.

## Size

- The task page living file passed 400 lines with this change and 0105, so writing on the card page moved to a new capability, task writing.

- The living file of the task board is past the size limit of a living spec, as it was before this change.

## Not done

- A drag of a real file onto the panel in the built app. It needs a person at the app.
- macOS and Windows were not seen.
- A screen reader was not tried.
