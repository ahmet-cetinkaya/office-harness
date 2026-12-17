# 0061 contract: office export and import requests

The desktop talks to the server by requests over the one connection (0001). A frame is at most 1 MiB (`MAX_FRAME_BYTES`), and a file can be 32 MiB, so the file moves in chunks. The webview never holds the file text and never holds a path: the desktop core does the chunk transfer and the file work (0009 D6).

The desktop socket drops any message over 1 MiB, so no answer passes `MAX_FRAME_BYTES`. The preview and the result are each serialized to one text, and a page is a slice of at most `PAGE_BYTES` raw bytes of that text (about 683 KiB as base64), so one record of any size spans pages. The desktop core pulls every page, joins the slices, and parses the whole text (`preview_office_import`, `confirm_office_import`). `send_request` of the core refuses every `office.export.*` and `office.import.*` kind from the webview except `office.export.prepare`, `office.export.done`, `office.export.cancel`, and `office.import.cancel`, which carry no file text (an allow list, so a later kind stays with the core).

All requests are for the person's connection. The agent connection offers none of them (default deny of its allowlist, PB-6, 0002/FR-008, 0002/FR-009).

## Constants

| Name | Value | Where |
|---|---|---|
| `FORMAT_VERSION` | 1 | `backup-domain` |
| `MAX_FILE_BYTES` | 33,554,432 (32 MiB) | `backup-domain` (the check) and `src/shared/wire/src/protocol.rs` (the desktop core), FR-004 |
| `CHUNK_BYTES` | 262,144 raw bytes (342 KiB as base64) | `backup-domain` and `src/shared/wire/src/protocol.rs` |
| `SLOT_LIFETIME` | 10 minutes | `backup-application` |
| `PAGE_BYTES` | 524,288 raw bytes (512 KiB) at most per page, about 683 KiB as base64 | `src/shared/wire/src/protocol.rs`, used in `backup-presentation` only |

The three in `wire` sit beside `MAX_FRAME_BYTES`, because the desktop core needs them and may depend on a shared crate but not on a module crate (boundary rule 5). Only presentation crates may use `shared/wire`, so `backup-domain` and `backup-application` use their own two constants, and a host test fails when either differs from the wire value.

## Export

| Request | Fields | Answer | Serves |
|---|---|---|---|
| `office.export.prepare` | none | `export_id`, `size_bytes`, `notice` (`not_held`: list of kinds, `environment_values_emptied`, `placeholders_made_nameless`, `written_as_is`: list), `counts` | FR-001, FR-002 |
| `office.export.chunk` | `export_id`, `index` | `data` (base64), `last` (bool) | FR-001 |
| `office.export.done` | `export_id` | `counts` | FR-008 |
| `office.export.cancel` | `export_id` | none | FR-001 |

- `prepare` reads the office at one moment, writes the text into one in-memory slot, and writes no file. A second `prepare` replaces the slot of the first. The slot ends at `done`, `cancel`, `SLOT_LIFETIME`, or a server stop.
- `done` is the point where the export counts in the action record are written (FR-008): the core sends it after the file is in place. A `cancel` or a write failure records nothing.
- Refusals of `prepare` (an error answer, no slot): `name_collision` (names both records), `too_large` (names the limit and the size), `storage`.

## Import

| Request | Fields | Answer | Serves |
|---|---|---|---|
| `office.import.chunk` | `upload_id` (absent for the first chunk), `index`, `data` (base64), `last` | `upload_id` | FR-004 |
| `office.import.preview` | `upload_id` | `import_id`, `counts`, `preview_pages` (count) | FR-003 |
| `office.import.preview_page` | `import_id`, `index` | `page` (base64 of the next byte slice of the preview text), `last` | FR-003 |
| `office.import.confirm` | `import_id` | `result_pages` (count) and the first `page` | FR-006, FR-007, FR-008 |
| `office.import.result_page` | `import_id`, `index` | `page` (base64 of the next byte slice of the result text), `last` | FR-008 |
| `office.import.cancel` | `upload_id` or `import_id` | none | US2 s2 |

- `chunk` refuses the whole upload the moment the bytes received pass `MAX_FILE_BYTES` (`file_too_large`), so a file that is not an export file is never read to its end (A3). Chunks must arrive in order; a gap or a repeat refuses the upload.
- `preview` parses the whole text, checks it (FR-004), and keeps the one read in an in-memory slot under `import_id`. The slot holds the parsed records and the preview text, not a path. `confirm` drops both and keeps only the result text, which stays until its last page is served, a `cancel`, `SLOT_LIFETIME`, or a server stop; a second `confirm` of the same `import_id` answers `unknown_import`. `confirm` never reads the file again (FR-006).
- `preview` answers the refusals of FR-004 and FR-005 as an error with `record`, `field`, `reason`, and never a value. An unknown format version names the version and the versions that this build reads.
- `preview` is paged; the pages together hold: `agents[]` (name, command, working_folder, flags, env_names, startup_prompt shown through `visible_text`, holds, worktree_branch), `projects[]`, `schedules[]` (target, text, and for a new temp its parent, command, folder, own worktree), `templates[]` (as 0009/FR-008 shows them), `counts` (teams, cards, tasks, task sessions), `settings[]` (only keys whose value differs from the office's current value, with the two permission switches first), and `warnings[]` (one plain sentence each: a project, agent, or new-temp schedule folder that is not an absolute path on this system). Every text goes through `visible_text` (0016/FR-009).
- `confirm` result (paged the same way): `counts`, `placeholders_nameless`, `environment_variables_without_value` (agent and names), `schedules_off` (name and reason), `links_not_carried` (cards, task sessions, schedules), `agents_held` (agent, holds with `set_by`), `secrets_not_carried: true`.
- Refusals of `confirm`: `office_not_empty` (names the kinds), `unknown_import`, `storage`. A refusal writes nothing.

## Action record

Two new kinds in `audit-domain` `ActionKind`: `export` and `import` (the `kind` column takes any text, so no audit script). `ActionKind::ALL` grows by two from its length at the start gate (T1 records it). Detail: the counts of each kind of record, never a command or a value. A refused import records `import` with the result `refused` and the reason name. A completed import writes its `import` entry and one `create` entry per created agent, with the person as actor (FR-008), with `append_in` inside the import transaction (plan D12, OD-10); `action.recorded` is published after the commit.

## Desktop core commands (webview to core)

| Command | Arguments | Behavior |
|---|---|---|
| `export_office_file` | `export_id` | Opens its own save dialog (`office-backup.json`, filter `json`), refuses a target whose file lands inside the data folder of the core (the resolved folder of the target joined with its file name, which the rename writes) or that is a link into it, writes the temp file and renames it at that resolved place, pulls `office.export.chunk` until `last`, writes through `create_new_private_file` (plan D11), and answers the saved file name (the name only, never the path), `None` when the dialog is closed, or an error. The webview then sends `office.export.done`. |
| `import_office_file` | none | Opens its own open dialog, checks that the file is a regular file and not over `MAX_FILE_BYTES`, sends the file as `office.import.chunk` requests, and answers the `upload_id`, or `None` when the dialog is closed. |
| `preview_office_import` | `upload_id` | Sends `office.import.preview`, pulls every `office.import.preview_page`, joins the slices, parses the text, and answers the whole preview, or the refusal of FR-004 or FR-005. |
| `confirm_office_import` | `import_id` | Sends `office.import.confirm`, pulls every `office.import.result_page`, joins the slices, parses the text, and answers the whole result, or the refusal. |

None takes a path. Capabilities `allow-export-office-file`, `allow-import-office-file`, `allow-preview-office-import`, and `allow-confirm-office-import` are added to `capabilities/default.json`, with their permission files; no `dialog:` or `fs:` permission is granted to the webview (0009 D6, tested in `commands.tests.rs`).
