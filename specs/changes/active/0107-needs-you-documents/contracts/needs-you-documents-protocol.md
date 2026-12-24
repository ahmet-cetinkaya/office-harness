# Protocol: documents and choices of Needs you (0107)

Every request and event uses the existing wire frame. Field names are exact. This file is fixed before the server and the desktop are built; a change to it is agreed by both sides first.

## Agent connection

### `report.send`

Today: `kind`, `text`, `for_person`. Added, both optional:

- `document`: text, the path of one `.md` or `.html` file, relative to the agent's folder now or absolute inside it.
- `choices`: list of 0 to 4 texts, each 1 to 80 characters, not blank, all different.

Answer for a report for the person with a document: `{"receiver":"person","delivery":"needs_you","document":{"name":"plan.md","copied_at":<unix ms>}}`. Without a document the answer is as today.

### Confirmed requests (0074)

`agent.archive`, `agent.restore`, `agent.delete`, `team.delete`, `project.delete`, `project.set_folder`, `secret.grant`, and an own change by `agent.update` take `document` (as above) and no `choices`. Answer: `{"item_id":"…","state":"open"}` plus `document` as above.

### Refusals

Code `refused` unless named. The text is exact.

| Rule | Text |
|---|---|
| Receiver: parent | `a document and choices go only with a report for the person` |
| Receiver: done report of a temp | `a done report ends a temp; send the document with an info report first` |
| One file (`invalid`) | `document is the path of one .md or .html file` |
| Place | `the document is not a file in your folder` |
| Data folder | `the path is in the data folder of the office` |
| Content: empty | `the document is empty` |
| Content: size | `the document is larger than 1 MiB` |
| Content: not text | `the document is not a UTF-8 text file` |
| Office total | `the documents of the office are at their limit of 100 MB` |
| Storage | `the office could not keep the document` |
| Too many refusals | `too many documents of yours were refused; try again in a minute` |
| Choices (`invalid`) | `choices are at most 4 different texts of 1 to 80 characters` |

## User connection

### Item JSON (`needs_you.list`, `needs_you.changed`, the answer of `needs_you.dismiss`)

`report` gets:

- `choices`: list of texts, `[]` when none.
- `document`: `null` or a document object.

A confirmation item gets `document`: `null` or a document object.

Document object:

```json
{"id":"<uuid>","name":"plan.md","format":"markdown","size":1234,"copied_at":1766500000000}
```

`format` is `markdown` or `html`. The fingerprint stays in the action record only.

### `needs_you.document.read`

Fields: `document_id`, `offset` (bytes, 0 or more).

Answer: `{"data":"<base64>","end":true|false,"size":<bytes of the shown content>,"fingerprint":"<sha-256 of the shown content>"}`. A reader that sees another fingerprint than in the first part starts again at offset 0. At most 512 KiB of content in one part, as `board.attachment.read`. Secret values are replaced over the whole content before it is cut, so `size` can differ from the item's `size`. `not_found` with `the document is missing` when no file is there; `refused` with `the document cannot be shown` when it cannot be read.

### `needs_you.answer`

Unchanged. The check of 0055 (`report_id`, `event_id`) already refuses a replaced report with `the item changed`.

### `needs_you.confirm`

Unchanged fields. When the item is no longer open: `conflict`, `the item changed` if a newer item of the same asker, action, and target is open, else `the item is gone`.

### `needs_you.dismiss`

Added: optional `event_id`, the shown latest event. When it is given and is not the latest: `conflict`, `the item changed`.

### `notification.read_agent`

Added: optional `keep_item` (`true` or `false`, default `false`). With `true` the notifications are marked read as today and an item that holds a report stays; any other item leaves as today. The window sends `true` for "Open terminal" of the detail, a switch to the Terminal tab, and the restore of the last view.

## Action record (0107/FR-012)

The office's part stands first, before any text of the agent: `[document <name>, <size> bytes, <sha256>] [<n> choices]` on the entry of an accepted report or request, and `[document <sha256>]` on the entry of the person's answer or decision. That fingerprint is the one of the last part of the copy that the window read. When the window asked for the copy and its file was gone, the part is `[document missing]`; when no window read the copy to its end since the office started, it is `[document not opened]`. The choices themselves follow the agent's text. The name has `[` and `]` shown in visible form there.
