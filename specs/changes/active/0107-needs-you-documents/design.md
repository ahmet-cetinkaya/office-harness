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
- **D3 Read in parts.** One wire frame holds at most 1 MiB (`MAX_FRAME_BYTES`), and a document may be 1 MiB before base64. The window reads it with `needs_you.document.read` by offset, as `board.attachment.read` does.
- **D4 Order of the checks.** Hold, role, and rate limit first, without a file read (FR-002); then the file rules; then the office total; then the copy; then the item. A refusal after the rate check gives its slot back.
- **D5 Shown version.** An item already carries `event_id` and the report id (0055). A confirmation item never changes: a newer request makes a new item and ends the old one, so `needs_you.confirm` answers `conflict` with the text of FR-011. `needs_you.dismiss` gets the shown `event_id`.
- **D6 Secrets on show.** The kept file is redacted when written; `needs_you.document.read` redacts again over the whole content before it cuts the part.
- **D7 Rendering in the window.** The preview document is built by the two functions of the files module, exported through its `index.ts`. No second renderer and no new dependency.
- **D8 Open from the detail.** "Open terminal" opens the agent with a flag that skips `notification.read_agent` for an item with a document. Every other route stays.

## Risks

| Risk | Answer |
|---|---|
| A document covers the office's buttons | The frame is a box of its own below the actions; label and border are outside it; e2e test with a covering document |
| A huge table makes the window slow | The frame is loaded after the actions render; SC-011 test |
| The spec has 13 requirements | The tasks are cut so that "documents" (S1 to S3, D1, D2) can ship before "one screen" (D3) if the person asks for the split |
