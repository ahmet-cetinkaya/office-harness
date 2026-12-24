# 0107: Design

## Approach

The office already has every piece; this change joins them.

| Need | Reused |
|---|---|
| Read a file an agent names, safely | the attachment file step (`agent_attachment_files.rs`, `DataFolderGuard`, `agent_files.root_of`) |
| Owner-only storage and sweep | the pattern of the attachment folder of cards |
| Items, events, queue order | the notification module (`needs_you_item.rs`, `confirmation_item.rs`) |
| Secret replacement | the `TextRedactor` of 0026 and 0096 |
| Isolated preview | `PREVIEW_SANDBOX`, `htmlPreviewDocument`, `markdownPreviewDocument` of the files module |
| Answer | the 0055 path, unchanged |

## Decisions

- **D1 Where a copy lives.** `private/documents/<document id>` under the data folder, mode 0600, so the 0080 hiding covers it. `documents` becomes a private entry; a legacy layout keeps it beside the database, as the other private files.
- **D2 One store, no blob in the database.** The row of an item or a confirmation item keeps the document metadata; the bytes are a file. The file is written whole (temporary name, then rename) before the row, and the start sweeps files that no row names.
- **D3 Read in parts.** One wire frame holds at most 1 MiB (`MAX_FRAME_BYTES`), and a document may be 1 MiB before base64. The window reads it with `needs_you.document.read` by offset, as `board.attachment.read` does. The id is read as a UUID, and a file is opened only through a row that names it. Each part carries the fingerprint of the shown content; when it changes, the window starts again.
- **D4 Order of the checks.** Hold, role, and rate limit first, without a file read (FR-002); then the file rules; then the office total; then the copy; then the item. A refusal after the rate check gives its slot back.
- **D5 Shown version.** An item already carries `event_id` and the report id (0055). A confirmation item never changes: a newer request makes a new item and ends the old one, so `needs_you.confirm` answers `conflict` with the text of FR-011. `needs_you.dismiss` gets the shown `event_id`.
- **D6 Secrets.** The kept file is redacted when written, after the store was asked to open. A change of a secret rewrites the kept copies, names, and choices in the step of 0096/FR-002. `needs_you.document.read` redacts again over the whole content before it cuts the part.
- **D7 One frame for both views.** The frame of `file-preview.svelte` moves into one component of the files module, with its sandbox, `referrerpolicy`, content policy, and the guard that draws it again when it navigated; both views use it. Markdown is turned into HTML in a web worker with a time limit of 3 seconds (the files view may use the same worker). Before the frame gets its content the window writes the document id to storage that survives a forced end of the window (written through before the drawing starts, not only kept in memory), and removes the note when the frame has loaded, or when the window itself ends the drawing (the person shows another item or leaves the view); a note that is still there means "Show the document" first. If `dns-prefetch` or `preconnect` get through on a platform, the elements are taken out before the frame. No second renderer and no new dependency.
- **D8 Accept and Decline wait.** Accept, Decline, and Dismiss ignore an activation that began before the detail was 500 ms in view (pointer down and key down count); they stay focusable.
- **D9 Refusal limit.** A small in-memory window per agent: 10 refused documents in 60 seconds, then no file is read.
- **D10 Keep on a look.** The window sends `notification.read_agent` with `keep_item` for "Open terminal" of the detail, the Terminal tab switch (`shell/agent-actions.ts`), and the restore (`shell/restore-last-view.ts`). The server keeps an item that holds a report and marks the notifications read. No new state is stored.
- **D11 Full screen without a second frame.** A frame that moves in the page loads again, so the document area itself is a `dialog` element: it lies in the detail while it is closed, and `showModal` puts the same element over the window. That gives the inert page behind it and the rule that the keys of the app rest while a dialog is open. The frame has no rights, so no key pressed inside it reaches the app; Escape works from the bar. For the same reason the app cannot move the document to the line that was read; a style with scroll snap kept the paragraph in WebKitGTK 2.54, but pulled a place inside a paragraph back to its start, so it is not used.

## The screen

The fixed design. Where the mockup differs, the spec and this section hold.

```
+ Needs you (5) ------------+ + Sam · report: question · Payments API · 6m ----+
| [Project: All] [All 5]    | | Should a partial refund be allowed ...?        |
| [Decisions 2] [Reports 1] | | [Allow partial refunds] [Full refunds only]    |
| [Problems 2]              | | [Answer] [Open terminal] [Dismiss]             |
|                           | | (the answer field opens under Answer, 0055)    |
| Payments API            2 | |                                                |
|  Tara  failed: exit 1     | | +- Written by Sam · refund-rules.md · 14:02 -+ |
| >Sam   report: question   | | | Buttons and links in this document do      | |
| CEO office              1 | | | nothing                                    | |
|  Maya  asks to archive    | | | the document, at least 320 px high         | |
+---------------------------+ +------------------------------------------------+
```

- Confirmation item: the sentence of the office, the changes, `[Accept] [Decline] [Open terminal]`, then the document.
- Office-made item: what the office saw, `[Open terminal] [Dismiss]`, and no document area.
- A document whose last drawing did not end shows `[Show the document]` in place of the frame.
- A narrow window shows one of the two boxes; the detail has "Back to the list" at its top.

## Risks

| Risk | Answer |
|---|---|
| A document covers the office's buttons | The frame is a box of its own below the actions; label and border are outside it; e2e test with a covering document |
| A huge table makes the window slow | The frame is loaded after the actions render; SC-011 test |
| The spec has 13 requirements | The tasks are cut so that "documents" (S1 to S3, D1, D2) can ship before "one screen" (D3) if the person asks for the split |
