# Compare requests (0062)

Two new requests on the user connection, beside the six of the [file view protocol](../../archive/0016-agent-file-browser/contracts/file-view-protocol.md). The envelope, the error codes, the path rules, the content encoding, and the answer budget are those of 0016. The agent connection does not offer them: they are not in its allow list, so an agent that sends one gets the not-allowed refusal (PB-4). Nothing is written, no event is published, and no action record entry is made (PB-3, PB-5). Nothing else about the six requests of 0016 changes (PB-6); this is a breaking change to none of them.

The server reads everything again on each request and keeps nothing between requests. The base, the worktree folder, and the agent's branch come from the agent's record (0010/PB-5), never from the request (FR-008). A request that names an agent without an own worktree is refused as `invalid` ("this agent has no own worktree"); the desktop never sends it, because it offers no choice then (FR-001).

## Terms of the answers

- A commit id in an answer is the full id (40 or 64 lowercase hex digits). The desktop shows the first 7 characters, as the agent's details do for a base that is a commit (0010/FR-003).
- A count is exact up to 10,000. `ahead_more` or `behind_more` is `true` when the count is above 10,000, and the number then is `10000` (FR-002).

## `agent.files.compare`

Fields: `agent_id`.

Result, always an object with `state`:

| `state` | Meaning | Other fields |
|---|---|---|
| `compared` | The comparison was made (FR-002, FR-003). | all of the table below |
| `base_missing` | The base cannot be found (FR-005). | `base`, `base_kind`, `read_at` |
| `no_shared_history` | The base and the tip have no common commit in the local history (FR-005). | `base`, `base_kind`, `read_at` |
| `no_commit` | The checkout has no commit (FR-005). | `read_at` |

Fields of `compared`:

| Field | Type | Meaning |
|---|---|---|
| `base` | string | The base as the office keeps it: a branch name, or a full commit id. |
| `base_kind` | string | `branch` or `commit`. |
| `tip` | object | `{kind: "branch", name}` or `{kind: "detached", commit}`. |
| `agent_branch` | string | The branch of the agent's record. |
| `tip_is_agent_branch` | boolean | `true` when `tip` is the branch `agent_branch` (FR-002). |
| `merge_base` | string | The full id of the merge base that was used. |
| `merge_base_ambiguous` | boolean | `true` when more than one commit qualifies (FR-002). |
| `ahead` / `ahead_more` | number / boolean | Commits that the tip holds and the base lacks, for the whole repository (A10). |
| `behind` / `behind_more` | number / boolean | Commits that the base holds and the tip lacks, for the whole repository. |
| `files` | array | At most 1,000 files inside the root, sorted by path (FR-003). Each is `{path, kind, old_path, secret}` as in `agent.files.changes`. `kind` is `added`, `modified`, `deleted`, `renamed`, `type_changed`, or `submodule`; never `untracked` or `conflicted`. `old_path` is set for `renamed` only. `secret` is `true` when the new or the old name is secret-looking. |
| `more` | number | Files left out, by the cap or by the answer budget. |
| `read_at` | number | Unix ms of the read. |

A `compared` answer with `files: []` and `more: 0` is the "No change against base" state; the desktop shows it from `ahead` (FR-006).

Errors: `not_found` (no such agent), `invalid` (no own worktree), `internal` with the reason for every other failure: git missing, git over 10 seconds, the top of the repository that holds the root is not the recorded worktree or its repository is not the recorded one, the folder is gone, a needed object is missing, the output is too large (FR-006, FR-008). An error is never an empty list.

## `agent.files.compare_diff`

Fields: `agent_id`, `path` (a path inside the root, as in `agent.files.diff`), `reveal` (boolean, default `false`).

The request carries no old path, no commit, no base, and no tip (FR-003, FR-008). The server finds the merge base and the tip again, finds the old name of a rename itself, and compares the path (and its old name) between them.

Result: `{path, state, size, content_base64}` as in `agent.files.diff`:

| `state` | When | `content_base64` |
|---|---|---|
| `secret` | The new name or the old name of a rename is secret-looking and `reveal` is not `true`. Checked before the office reads the file's content or starts its diff (the rename detection of the list reads blobs inside git, but sends none of their bytes). | `null` |
| `too_large` | The diff is over 524,288 bytes; `size` is its size. | `null` |
| `binary` | The first 8,000 bytes of the old or the new content hold a zero byte (FR-004). | `null` |
| `none` | No content change: a mode change, or a rename with the same content. | `null` |
| `diff` | Otherwise. | the unified diff text as `agent.files.diff` sends it: three lines of context, no header lines before the first `@@` |

Errors: those of `agent.files.compare` (a re-read that is not `compared` is an error, never `none`), and `invalid` for a path that is not a path inside the root, as 0016 answers. A path that is not a file of the comparison answers `none`.

A file whose new or old name is also the name of a changed folder in the same comparison (another file's new or old path equals that name or starts with it and `/`) is the error `internal` with the fixed reason "this file has the name of a changed folder, so its diff is not shown alone", for any `reveal`. Git reads a path as a folder prefix too, so its diff would carry the files of that folder, which the secret rule of this file does not cover (FR-004, SC-005). The server reads no content of the file and starts no diff for it. A diff output that holds more file headers than the file allows is refused with the same reason.

## Git runs (for the plan, not for the wire)

Every run is a read run of the office's git runner (hooks, file system monitor, filters, external diff, text conversion, signature check, replace references, lazy fetch, and transports off; the diff also fixes `--text`, three lines of context, the prefixes, and `--submodule=short`). Each is bounded to 10 seconds. The base, the merge base, and the tip reach git only as full commit ids that the server read from the repository or from the office's record, so no text of the request or of a branch name is read as an option or an expression (FR-008, SC-010). A blob id reaches git only as full hex. The plan's tasks T3 to T5 list the commands.
